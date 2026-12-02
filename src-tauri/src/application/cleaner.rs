use std::fs;
use std::io;
use std::path::Path;

use serde::Serialize;

use super::{ItemRegistry, RegisteredItem, ScanRoots, dev_caches};
use crate::domain::{CategoryId, DeleteMode};
use crate::infra::project_walker;

/// Removes one path. The app moves things to the Trash or deletes them; tests use a fake.
pub trait Remover {
    fn remove(&self, path: &Path, mode: DeleteMode) -> io::Result<()>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum FailureReason {
    /// The id isn't among the last scan's items.
    NotScanned,
    /// The path no longer fits the rule that made it a candidate.
    Refused,
    /// It is already gone.
    Missing,
    /// macOS didn't allow it.
    PermissionDenied,
    /// Anything else; the detail says what.
    Failed,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemovedItem {
    pub id: String,
    pub size_bytes: u64,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FailedItem {
    pub id: String,
    pub reason: FailureReason,
    pub detail: Option<String>,
}

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanReport {
    pub removed: Vec<RemovedItem>,
    pub failed: Vec<FailedItem>,
}

/// Removes the scanned items with these ids, one at a time. Each is checked again right before
/// it goes, and a failure is recorded without stopping the rest.
pub fn clean(
    ids: &[String],
    mode: DeleteMode,
    registry: &mut ItemRegistry,
    roots: &ScanRoots,
    remover: &dyn Remover,
) -> CleanReport {
    let mut report = CleanReport::default();
    for id in ids {
        let Some(item) = registry.get(id).cloned() else {
            report.failed.push(FailedItem {
                id: id.clone(),
                reason: FailureReason::NotScanned,
                detail: None,
            });
            continue;
        };
        let outcome =
            still_a_candidate(&item, roots).and_then(|()| match remover.remove(&item.path, mode) {
                Ok(()) => Ok(()),
                Err(error) => Err((reason_for(&error), Some(error.to_string()))),
            });
        match outcome {
            Ok(()) => {
                registry.forget(id);
                report.removed.push(RemovedItem {
                    id: id.clone(),
                    size_bytes: item.size_bytes,
                });
            }
            Err((reason, detail)) => report.failed.push(FailedItem {
                id: id.clone(),
                reason,
                detail,
            }),
        }
    }
    report
}

type Failure = (FailureReason, Option<String>);

/// Checks, right before removing, that the path still is what the scan found.
fn still_a_candidate(item: &RegisteredItem, roots: &ScanRoots) -> Result<(), Failure> {
    roots
        .guard_for(item.category)
        .check(&item.path)
        .map_err(|error| (FailureReason::Refused, Some(format!("{error:?}"))))?;
    let parent = item.path.parent();
    let fits_rule = match item.category {
        CategoryId::AppCaches => parent == Some(roots.caches_dir().as_path()),
        CategoryId::DevCaches => dev_caches::is_dev_cache(roots, &item.path),
        CategoryId::Logs => parent == Some(roots.logs_dir().as_path()),
        CategoryId::ProjectArtifacts => project_walker::artifact_rule_at(&item.path).is_some(),
        CategoryId::Downloads => parent == Some(roots.downloads_dir().as_path()),
    };
    match fs::symlink_metadata(&item.path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            Err((FailureReason::Missing, None))
        }
        Err(error) => Err((reason_for(&error), Some(error.to_string()))),
        Ok(_) if !fits_rule => Err((FailureReason::Refused, None)),
        Ok(_) => Ok(()),
    }
}

fn reason_for(error: &io::Error) -> FailureReason {
    match error.kind() {
        io::ErrorKind::NotFound => FailureReason::Missing,
        io::ErrorKind::PermissionDenied => FailureReason::PermissionDenied,
        _ => FailureReason::Failed,
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::path::PathBuf;

    use super::*;
    use crate::application::scan;
    use crate::domain::CleanupItem;
    use crate::test_support::{Fixture, unscanned_item};

    /// Records what it was asked to remove and deletes it from the fixture, never the Trash.
    #[derive(Default)]
    struct FakeRemover {
        removed: RefCell<Vec<PathBuf>>,
        fail_with: Option<io::ErrorKind>,
    }

    impl Remover for FakeRemover {
        fn remove(&self, path: &Path, _mode: DeleteMode) -> io::Result<()> {
            if let Some(kind) = self.fail_with {
                return Err(io::Error::new(kind, "refused by test"));
            }
            self.removed.borrow_mut().push(path.to_path_buf());
            fs::remove_dir_all(path)
        }
    }

    fn scanned(fixture: &Fixture, category: CategoryId) -> (ItemRegistry, Vec<CleanupItem>) {
        let mut registry = ItemRegistry::default();
        let items = scan(category, &fixture.roots()).items;
        registry.replace_category(category, &items);
        (registry, items)
    }

    #[test]
    fn removes_scanned_items_and_leaves_the_rest() {
        let fixture = Fixture::new();
        fixture.file("Library/Caches/com.example.a/data", 4_000);
        fixture.file("Library/Caches/com.example.b/data", 4_000);
        let (mut registry, items) = scanned(&fixture, CategoryId::AppCaches);
        let target = items
            .iter()
            .find(|item| item.name == "com.example.a")
            .expect("a");
        let remover = FakeRemover::default();

        let report = clean(
            std::slice::from_ref(&target.id),
            DeleteMode::Trash,
            &mut registry,
            &fixture.roots(),
            &remover,
        );

        assert_eq!(report.failed, []);
        assert_eq!(report.removed.len(), 1);
        assert_eq!(report.removed[0].size_bytes, target.size_bytes);
        assert!(!fixture.exists("Library/Caches/com.example.a"));
        assert!(fixture.exists("Library/Caches/com.example.b"));
        assert!(registry.get(&target.id).is_none(), "forgotten once removed");
    }

    #[test]
    fn refuses_ids_no_scan_produced() {
        let fixture = Fixture::new();
        fixture.file("Documents/thesis.docx", 4_000);
        let mut registry = ItemRegistry::default();
        let remover = FakeRemover::default();
        let unscanned = fixture
            .path("Documents")
            .to_str()
            .expect("utf-8")
            .to_owned();

        let report = clean(
            &[unscanned],
            DeleteMode::Permanent,
            &mut registry,
            &fixture.roots(),
            &remover,
        );

        assert_eq!(report.removed, []);
        assert_eq!(report.failed[0].reason, FailureReason::NotScanned);
        assert!(remover.removed.borrow().is_empty());
        assert!(fixture.exists("Documents/thesis.docx"));
    }

    #[test]
    fn refuses_a_registered_path_outside_its_category() {
        let fixture = Fixture::new();
        fixture.file("Documents/thesis.docx", 4_000);
        let documents = fixture
            .path("Documents")
            .to_str()
            .expect("utf-8")
            .to_owned();
        let mut registry = ItemRegistry::default();
        registry.replace_category(
            CategoryId::AppCaches,
            &[unscanned_item(CategoryId::AppCaches, &documents)],
        );
        let remover = FakeRemover::default();

        let report = clean(
            &[documents],
            DeleteMode::Permanent,
            &mut registry,
            &fixture.roots(),
            &remover,
        );

        assert_eq!(report.failed[0].reason, FailureReason::Refused);
        assert!(remover.removed.borrow().is_empty());
        assert!(fixture.exists("Documents/thesis.docx"));
    }

    #[test]
    fn refuses_a_project_folder_whose_marker_is_gone() {
        let fixture = Fixture::new();
        fixture.file("Code/web/package.json", 100);
        fixture.file("Code/web/node_modules/react/index.js", 9_000);
        let (mut registry, items) = scanned(&fixture, CategoryId::ProjectArtifacts);
        fs::remove_file(fixture.path("Code/web/package.json")).expect("remove marker");
        let remover = FakeRemover::default();

        let report = clean(
            &[items[0].id.clone()],
            DeleteMode::Trash,
            &mut registry,
            &fixture.roots(),
            &remover,
        );

        assert_eq!(report.failed[0].reason, FailureReason::Refused);
        assert!(fixture.exists("Code/web/node_modules/react/index.js"));
    }

    #[test]
    fn removes_a_dev_cache_but_refuses_the_tool_beside_it() {
        let fixture = Fixture::new();
        fixture.file(".cargo/registry/cache/index.crates.io/serde.crate", 4_000);
        fixture.file(".cargo/bin/cargo", 4_000);
        let (mut registry, mut items) = scanned(&fixture, CategoryId::DevCaches);
        let cargo_bin = fixture
            .path(".cargo/bin")
            .to_str()
            .expect("utf-8")
            .to_owned();
        items.push(unscanned_item(CategoryId::DevCaches, &cargo_bin));
        registry.replace_category(CategoryId::DevCaches, &items);
        let ids: Vec<String> = items.iter().map(|item| item.id.clone()).collect();

        let report = clean(
            &ids,
            DeleteMode::Permanent,
            &mut registry,
            &fixture.roots(),
            &FakeRemover::default(),
        );

        assert_eq!(report.removed.len(), 1);
        assert_eq!(report.failed.len(), 1);
        assert_eq!(report.failed[0].id, cargo_bin);
        assert_eq!(report.failed[0].reason, FailureReason::Refused);
        assert!(!fixture.exists(".cargo/registry"));
        assert!(fixture.exists(".cargo/bin/cargo"));
    }

    #[test]
    fn removes_a_download_and_nothing_beside_it() {
        let fixture = Fixture::new();
        fixture.file("Downloads/installer/Setup.pkg", 4_000);
        fixture.file("Downloads/keep/notes.md", 4_000);
        let (mut registry, items) = scanned(&fixture, CategoryId::Downloads);
        let installer = items
            .iter()
            .find(|item| item.name == "installer")
            .expect("installer");

        let report = clean(
            std::slice::from_ref(&installer.id),
            DeleteMode::Trash,
            &mut registry,
            &fixture.roots(),
            &FakeRemover::default(),
        );

        assert_eq!(report.removed.len(), 1);
        assert!(!fixture.exists("Downloads/installer"));
        assert!(fixture.exists("Downloads/keep/notes.md"));
    }

    #[test]
    fn reports_items_already_gone() {
        let fixture = Fixture::new();
        fixture.file("Library/Logs/App/app.log", 4_000);
        let (mut registry, items) = scanned(&fixture, CategoryId::Logs);
        fs::remove_dir_all(fixture.path("Library/Logs/App")).expect("remove");

        let report = clean(
            &[items[0].id.clone()],
            DeleteMode::Trash,
            &mut registry,
            &fixture.roots(),
            &FakeRemover::default(),
        );

        assert_eq!(report.failed[0].reason, FailureReason::Missing);
    }

    #[test]
    fn keeps_going_after_a_failure() {
        let fixture = Fixture::new();
        fixture.file("Library/Logs/A/a.log", 4_000);
        fixture.file("Library/Logs/B/b.log", 4_000);
        let (mut registry, items) = scanned(&fixture, CategoryId::Logs);
        let ids: Vec<String> = items.iter().map(|item| item.id.clone()).collect();
        let remover = FakeRemover {
            fail_with: Some(io::ErrorKind::PermissionDenied),
            ..FakeRemover::default()
        };

        let report = clean(
            &ids,
            DeleteMode::Trash,
            &mut registry,
            &fixture.roots(),
            &remover,
        );

        assert_eq!(report.failed.len(), 2);
        assert!(
            report
                .failed
                .iter()
                .all(|failed| failed.reason == FailureReason::PermissionDenied)
        );
        assert!(registry.get(&ids[0]).is_some(), "kept for another try");
    }
}
