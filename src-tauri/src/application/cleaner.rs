use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::Serialize;

use super::apps::{self, AppProbe};
use super::{
    ItemRegistry, RegisteredItem, ScanRoots, Tools, dev_caches, docker, finder, leftovers,
};
use crate::domain::{CategoryId, DeleteMode, ItemHint};
use crate::infra::app_bundle::read_bundle_info;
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
    /// The app is running.
    Running,
    /// Something still uses it, such as a container made from a Docker image.
    InUse,
    /// The app is Apple's, or belongs to another account.
    NotRemovable,
    /// The administrator's password wasn't given.
    Cancelled,
    /// macOS doesn't let this app ask Finder to move things.
    AutomationDenied,
    /// The app went, but some of its leftovers stayed; the detail lists them.
    RelatedNotRemoved,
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

/// How to clean: where things go, and whether an app's leftovers go with it.
#[derive(Clone, Copy, Debug)]
pub struct CleanOptions {
    pub mode: DeleteMode,
    /// Also remove the files each app keeps in `~/Library`, the ones the scan listed.
    pub include_related: bool,
}

/// Removes the scanned items with these ids, one at a time. Each is checked again right before
/// it goes, and a failure is recorded without stopping the rest. Apps always go to the Trash,
/// whatever the mode, so an uninstall can still be undone; what docker and brew remove is
/// always gone for good, as it has no file to move. Apps root owns go last, all together
/// through Finder, which asks once for an administrator's password.
pub fn clean(
    ids: &[String],
    options: CleanOptions,
    registry: &mut ItemRegistry,
    roots: &ScanRoots,
    remover: &dyn Remover,
    probe: &dyn AppProbe,
    tools: &dyn Tools,
) -> CleanReport {
    let mut report = CleanReport::default();
    let mut for_finder: Vec<(String, RegisteredItem, CheckedApp)> = Vec::new();
    for id in ids {
        let Some(item) = registry.get(id).cloned() else {
            report.failed.push(FailedItem {
                id: id.clone(),
                reason: FailureReason::NotScanned,
                detail: None,
            });
            continue;
        };
        let outcome = match item.category {
            CategoryId::Applications => {
                match check_app(&item, options.include_related, roots, probe) {
                    Ok(app) if app.needs_admin => {
                        for_finder.push((id.clone(), item, app));
                        continue;
                    }
                    Ok(app) => remove(remover, &item.path, DeleteMode::Trash)
                        .map(|()| finish_app(&item, app, options.include_related, roots, remover)),
                    Err(failure) => Err(failure),
                }
            }
            CategoryId::Docker => docker::clean(&item, tools).map(|bytes| Removal {
                bytes,
                related_failures: Vec::new(),
            }),
            CategoryId::Leftovers => {
                leftovers::clean(&item, options.mode, roots, remover, probe, tools).map(|bytes| {
                    Removal {
                        bytes,
                        related_failures: Vec::new(),
                    }
                })
            }
            _ => still_a_candidate(&item, roots)
                .and_then(|()| remove(remover, &item.path, options.mode))
                .map(|()| Removal {
                    bytes: item.size_bytes,
                    related_failures: Vec::new(),
                }),
        };
        record(&mut report, registry, id, outcome);
    }
    if !for_finder.is_empty() {
        let paths: Vec<&Path> = for_finder
            .iter()
            .map(|(_, item, _)| item.path.as_path())
            .collect();
        let trashed = finder::trash(&paths, tools);
        for (id, item, app) in for_finder {
            let outcome = match &trashed {
                Ok(()) => Ok(()),
                // Finder stopped partway: what it moved is gone all the same.
                Err(_) if fs::symlink_metadata(&item.path).is_err() => Ok(()),
                Err(failure) => Err(failure.clone()),
            }
            .map(|()| finish_app(&item, app, options.include_related, roots, remover));
            record(&mut report, registry, &id, outcome);
        }
    }
    report
}

/// Adds what happened to an item to the report, and forgets the item once it went.
fn record(
    report: &mut CleanReport,
    registry: &mut ItemRegistry,
    id: &str,
    outcome: Result<Removal, Failure>,
) {
    match outcome {
        Ok(removal) => {
            registry.forget(id);
            report.removed.push(RemovedItem {
                id: id.to_owned(),
                size_bytes: removal.bytes,
            });
            if !removal.related_failures.is_empty() {
                report.failed.push(FailedItem {
                    id: id.to_owned(),
                    reason: FailureReason::RelatedNotRemoved,
                    detail: Some(removal.related_failures.join("\n")),
                });
            }
        }
        Err((reason, detail)) => report.failed.push(FailedItem {
            id: id.to_owned(),
            reason,
            detail,
        }),
    }
}

pub(super) type Failure = (FailureReason, Option<String>);

/// What removing one item did.
struct Removal {
    bytes: u64,
    /// For apps: the leftovers that stayed, each with why.
    related_failures: Vec<String>,
}

pub(super) fn remove(remover: &dyn Remover, path: &Path, mode: DeleteMode) -> Result<(), Failure> {
    remover
        .remove(path, mode)
        .map_err(|error| (reason_for(&error), Some(error.to_string())))
}

/// An app checked again right before it goes, with the leftovers that go with it.
struct CheckedApp {
    /// Root owns it, so Finder moves it, asking for an administrator's password.
    needs_admin: bool,
    leftovers: Vec<PathBuf>,
}

/// The first half of uninstalling an app: checks again that it is the app the scan found and
/// that it may go, and works out which of the leftovers the user was shown still belong to it,
/// while its Info.plist can still be read. Once the app is in the Trash, `finish_app` moves
/// those; when it can't go, they stay too.
fn check_app(
    item: &RegisteredItem,
    include_related: bool,
    roots: &ScanRoots,
    probe: &dyn AppProbe,
) -> Result<CheckedApp, Failure> {
    still_a_candidate(item, roots)?;
    let info = read_bundle_info(&item.path).ok_or((
        FailureReason::Refused,
        Some("its Info.plist can't be read".to_owned()),
    ))?;
    if item.bundle_id.as_deref() != Some(info.id.as_str()) {
        return Err((
            FailureReason::Refused,
            Some(format!("it is {} now", info.id)),
        ));
    }
    let running = probe
        .running_executables()
        .map_err(|error| (FailureReason::Failed, Some(error.to_string())))?;
    let needs_admin = match apps::block_for(&item.path, &info, probe, Some(&running)) {
        Some(ItemHint::AppRunning) => return Err((FailureReason::Running, None)),
        Some(ItemHint::AppNeedsAdmin) => true,
        Some(hint) => return Err((FailureReason::NotRemovable, Some(format!("{hint:?}")))),
        None => false,
    };
    let leftovers: Vec<PathBuf> = if include_related {
        let current = apps::existing_leftovers(roots, &info);
        item.related
            .iter()
            .filter(|path| current.contains(path))
            .cloned()
            .collect()
    } else {
        Vec::new()
    };
    Ok(CheckedApp {
        needs_admin,
        leftovers,
    })
}

/// The second half of uninstalling an app, once it is in the Trash: moves its leftovers there
/// too, and says what that freed and which stayed.
fn finish_app(
    item: &RegisteredItem,
    app: CheckedApp,
    include_related: bool,
    roots: &ScanRoots,
    remover: &dyn Remover,
) -> Removal {
    let guard = roots.leftover_guard();
    let related_failures: Vec<String> = app
        .leftovers
        .iter()
        .filter_map(|leftover| {
            let outcome = guard
                .check(leftover)
                .map_err(|error| format!("{error:?}"))
                .and_then(|()| {
                    if apps::is_leftover_location(roots, leftover) {
                        Ok(())
                    } else {
                        Err("not where leftovers are kept".to_owned())
                    }
                })
                .and_then(|()| {
                    remover
                        .remove(leftover, DeleteMode::Trash)
                        .map_err(|error| error.to_string())
                });
            outcome
                .err()
                .map(|detail| format!("{}: {detail}", leftover.display()))
        })
        .collect();
    let bytes = if include_related && related_failures.is_empty() {
        item.size_bytes + item.related_bytes
    } else {
        item.size_bytes
    };
    Removal {
        bytes,
        related_failures,
    }
}

/// Checks, right before removing, that the path still is what the scan found.
pub(super) fn still_a_candidate(item: &RegisteredItem, roots: &ScanRoots) -> Result<(), Failure> {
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
        CategoryId::Applications => apps::is_app_location(roots, &item.path),
        // Never a file Osouji removes; docker does.
        CategoryId::Docker => false,
        CategoryId::Leftovers => leftovers::is_leftover(roots, &item.path),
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

    use super::*;
    use crate::application::scanner::scan_with;
    use crate::domain::CleanupItem;
    use crate::test_support::{FakeProbe, FakeTools, Fixture, hdiutil_info, unscanned_item};

    /// Records what it was asked to remove, and how, and deletes it from the fixture instead
    /// of moving it to the Trash.
    #[derive(Default)]
    struct FakeRemover {
        removed: RefCell<Vec<(PathBuf, DeleteMode)>>,
        fail_with: Option<io::ErrorKind>,
        fail_on: Option<PathBuf>,
    }

    impl Remover for FakeRemover {
        fn remove(&self, path: &Path, mode: DeleteMode) -> io::Result<()> {
            if self.fail_on.as_deref() == Some(path) {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "refused by test",
                ));
            }
            if let Some(kind) = self.fail_with {
                return Err(io::Error::new(kind, "refused by test"));
            }
            self.removed.borrow_mut().push((path.to_path_buf(), mode));
            if fs::symlink_metadata(path)?.is_dir() {
                fs::remove_dir_all(path)
            } else {
                fs::remove_file(path)
            }
        }
    }

    impl FakeRemover {
        fn paths(&self) -> Vec<PathBuf> {
            self.removed
                .borrow()
                .iter()
                .map(|(path, _)| path.clone())
                .collect()
        }
    }

    const TRASH: CleanOptions = CleanOptions {
        mode: DeleteMode::Trash,
        include_related: true,
    };
    const PERMANENT: CleanOptions = CleanOptions {
        mode: DeleteMode::Permanent,
        include_related: true,
    };

    fn scanned(fixture: &Fixture, category: CategoryId) -> (ItemRegistry, Vec<CleanupItem>) {
        let mut registry = ItemRegistry::default();
        let items = scan_with(
            category,
            &fixture.roots(),
            &FakeProbe::mine(),
            &FakeTools::default(),
        )
        .items;
        registry.replace_category(category, &items);
        (registry, items)
    }

    fn run(
        ids: &[String],
        options: CleanOptions,
        registry: &mut ItemRegistry,
        fixture: &Fixture,
        remover: &FakeRemover,
    ) -> CleanReport {
        clean(
            ids,
            options,
            registry,
            &fixture.roots(),
            remover,
            &FakeProbe::mine(),
            &FakeTools::default(),
        )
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

        let report = run(
            std::slice::from_ref(&target.id),
            TRASH,
            &mut registry,
            &fixture,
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

        let report = run(&[unscanned], PERMANENT, &mut registry, &fixture, &remover);

        assert_eq!(report.removed, []);
        assert_eq!(report.failed[0].reason, FailureReason::NotScanned);
        assert!(remover.paths().is_empty());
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

        let report = run(&[documents], PERMANENT, &mut registry, &fixture, &remover);

        assert_eq!(report.failed[0].reason, FailureReason::Refused);
        assert!(remover.paths().is_empty());
        assert!(fixture.exists("Documents/thesis.docx"));
    }

    #[test]
    fn refuses_a_project_folder_whose_marker_is_gone() {
        let fixture = Fixture::new();
        fixture.file("Code/web/package.json", 100);
        fixture.file("Code/web/node_modules/react/index.js", 9_000);
        let (mut registry, items) = scanned(&fixture, CategoryId::ProjectArtifacts);
        fs::remove_file(fixture.path("Code/web/package.json")).expect("remove marker");

        let report = run(
            &[items[0].id.clone()],
            TRASH,
            &mut registry,
            &fixture,
            &FakeRemover::default(),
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

        let report = run(
            &ids,
            PERMANENT,
            &mut registry,
            &fixture,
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

        let report = run(
            std::slice::from_ref(&installer.id),
            TRASH,
            &mut registry,
            &fixture,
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

        let report = run(
            &[items[0].id.clone()],
            TRASH,
            &mut registry,
            &fixture,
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

        let report = run(&ids, TRASH, &mut registry, &fixture, &remover);

        assert_eq!(report.failed.len(), 2);
        assert!(
            report
                .failed
                .iter()
                .all(|failed| failed.reason == FailureReason::PermissionDenied)
        );
        assert!(registry.get(&ids[0]).is_some(), "kept for another try");
    }

    /// An app in the fixture's Applications with two leftovers, scanned and registered.
    fn installed_app(fixture: &Fixture) -> (ItemRegistry, CleanupItem) {
        fixture.app("Applications/Foo.app", "com.example.foo", "Foo", 9_000);
        fixture.file("Library/Application Support/Foo/data.db", 4_000);
        fixture.file("Library/Preferences/com.example.foo.plist", 1_000);
        let (registry, items) = scanned(fixture, CategoryId::Applications);
        let app = items.into_iter().next().expect("Foo.app");
        (registry, app)
    }

    #[test]
    fn uninstalls_an_app_then_its_leftovers_into_the_trash() {
        let fixture = Fixture::new();
        let (mut registry, app) = installed_app(&fixture);
        let remover = FakeRemover::default();

        let report = run(
            std::slice::from_ref(&app.id),
            PERMANENT,
            &mut registry,
            &fixture,
            &remover,
        );

        assert_eq!(report.failed, []);
        assert_eq!(
            report.removed[0].size_bytes,
            app.size_bytes + app.related_bytes
        );
        let removed = remover.removed.borrow();
        assert_eq!(
            removed[0].0,
            fixture.path("Applications/Foo.app"),
            "the app first"
        );
        assert_eq!(removed.len(), 3);
        assert!(
            removed.iter().all(|(_, mode)| *mode == DeleteMode::Trash),
            "apps always go to the Trash"
        );
        assert!(!fixture.exists("Library/Application Support/Foo"));
        assert!(!fixture.exists("Library/Preferences/com.example.foo.plist"));
    }

    #[test]
    fn can_leave_the_leftovers_behind() {
        let fixture = Fixture::new();
        let (mut registry, app) = installed_app(&fixture);
        let only_the_app = CleanOptions {
            include_related: false,
            ..TRASH
        };

        let report = run(
            std::slice::from_ref(&app.id),
            only_the_app,
            &mut registry,
            &fixture,
            &FakeRemover::default(),
        );

        assert_eq!(report.removed[0].size_bytes, app.size_bytes);
        assert!(!fixture.exists("Applications/Foo.app"));
        assert!(fixture.exists("Library/Application Support/Foo/data.db"));
    }

    #[test]
    fn refuses_an_app_that_started_running_after_the_scan() {
        let fixture = Fixture::new();
        let (mut registry, app) = installed_app(&fixture);
        let remover = FakeRemover::default();
        let running = FakeProbe {
            running: Some(vec![
                fixture.path("Applications/Foo.app/Contents/MacOS/Foo"),
            ]),
            ..FakeProbe::mine()
        };

        let report = clean(
            std::slice::from_ref(&app.id),
            TRASH,
            &mut registry,
            &fixture.roots(),
            &remover,
            &running,
            &FakeTools::default(),
        );

        assert_eq!(report.failed[0].reason, FailureReason::Running);
        assert!(remover.paths().is_empty());
        assert!(fixture.exists("Applications/Foo.app"));
    }

    #[test]
    fn refuses_an_app_of_another_account() {
        let fixture = Fixture::new();
        let (mut registry, app) = installed_app(&fixture);
        let remover = FakeRemover::default();
        let someone_else = FakeProbe {
            uid: FakeProbe::mine().uid + 1,
            ..FakeProbe::mine()
        };

        let report = clean(
            std::slice::from_ref(&app.id),
            TRASH,
            &mut registry,
            &fixture.roots(),
            &remover,
            &someone_else,
            &FakeTools::default(),
        );

        assert_eq!(report.failed[0].reason, FailureReason::NotRemovable);
        assert!(remover.paths().is_empty());
    }

    #[test]
    fn refuses_an_app_swapped_for_another_since_the_scan() {
        let fixture = Fixture::new();
        let (mut registry, app) = installed_app(&fixture);
        fixture.app("Applications/Foo.app", "com.example.impostor", "Foo", 9_000);
        let remover = FakeRemover::default();

        let report = run(
            std::slice::from_ref(&app.id),
            TRASH,
            &mut registry,
            &fixture,
            &remover,
        );

        assert_eq!(report.failed[0].reason, FailureReason::Refused);
        assert!(remover.paths().is_empty());
    }

    #[test]
    fn keeps_the_leftovers_when_the_app_cannot_go() {
        let fixture = Fixture::new();
        let (mut registry, app) = installed_app(&fixture);
        let remover = FakeRemover {
            fail_on: Some(fixture.path("Applications/Foo.app")),
            ..FakeRemover::default()
        };

        let report = run(
            std::slice::from_ref(&app.id),
            TRASH,
            &mut registry,
            &fixture,
            &remover,
        );

        assert_eq!(report.failed[0].reason, FailureReason::PermissionDenied);
        assert!(remover.paths().is_empty());
        assert!(fixture.exists("Library/Application Support/Foo/data.db"));
    }

    #[test]
    fn has_finder_trash_the_apps_root_owns_all_at_once_then_moves_their_leftovers() {
        let fixture = Fixture::new();
        fixture.app("Applications/Foo.app", "com.example.foo", "Foo", 9_000);
        fixture.app("Applications/Bar.app", "com.example.bar", "Bar", 9_000);
        fixture.file("Library/Application Support/Foo/data.db", 4_000);
        let (mut registry, apps) = scanned(&fixture, CategoryId::Applications);
        let ids: Vec<String> = apps.iter().map(|app| app.id.clone()).collect();
        let root_owned = FakeProbe {
            root_owned: vec![
                fixture.path("Applications/Foo.app"),
                fixture.path("Applications/Bar.app"),
            ],
            ..FakeProbe::mine()
        };
        let tools = FakeTools::default().answer("osascript", "");
        let remover = FakeRemover::default();

        let report = clean(
            &ids,
            TRASH,
            &mut registry,
            &fixture.roots(),
            &remover,
            &root_owned,
            &tools,
        );

        assert_eq!(report.failed, []);
        assert_eq!(report.removed.len(), 2);
        let finder: Vec<String> = tools
            .calls()
            .into_iter()
            .filter(|call| call.starts_with("osascript"))
            .collect();
        assert_eq!(finder.len(), 1, "one password for both");
        for app in ["Applications/Foo.app", "Applications/Bar.app"] {
            assert!(finder[0].contains(fixture.path(app).to_str().expect("utf-8")));
        }
        assert_eq!(
            remover.paths(),
            [fixture.path("Library/Application Support/Foo")],
            "the leftovers go as usual; Finder moved the apps"
        );
    }

    #[test]
    fn keeps_an_app_root_owns_and_its_leftovers_when_the_password_is_cancelled() {
        let fixture = Fixture::new();
        let (mut registry, app) = installed_app(&fixture);
        let root_owned = FakeProbe {
            root_owned: vec![fixture.path("Applications/Foo.app")],
            ..FakeProbe::mine()
        };
        let tools = FakeTools::default().refuse(
            "osascript",
            "execution error: Finder got an error: User canceled. (-128)",
        );
        let remover = FakeRemover::default();

        let report = with_probe_and_tools(
            &app.id,
            &mut registry,
            &fixture,
            &remover,
            &root_owned,
            &tools,
        );

        assert_eq!(report.failed[0].reason, FailureReason::Cancelled);
        assert!(report.removed.is_empty());
        assert!(remover.paths().is_empty());
        assert!(fixture.exists("Library/Application Support/Foo/data.db"));
        assert!(registry.get(&app.id).is_some(), "kept for another try");
    }

    #[test]
    fn removes_only_leftovers_that_still_belong_to_the_app() {
        let fixture = Fixture::new();
        let (mut registry, mut app) = installed_app(&fixture);
        fixture.file("Documents/thesis.docx", 4_000);
        app.related.push(
            fixture
                .path("Documents")
                .to_str()
                .expect("utf-8")
                .to_owned(),
        );
        registry.replace_category(CategoryId::Applications, std::slice::from_ref(&app));

        let report = run(
            std::slice::from_ref(&app.id),
            TRASH,
            &mut registry,
            &fixture,
            &FakeRemover::default(),
        );

        assert_eq!(report.failed, []);
        assert!(fixture.exists("Documents/thesis.docx"));
        assert!(!fixture.exists("Library/Application Support/Foo"));
    }

    #[test]
    fn reports_a_leftover_that_stayed_once_the_app_went() {
        let fixture = Fixture::new();
        let (mut registry, app) = installed_app(&fixture);
        let remover = FakeRemover {
            fail_on: Some(fixture.path("Library/Preferences/com.example.foo.plist")),
            ..FakeRemover::default()
        };

        let report = run(
            std::slice::from_ref(&app.id),
            TRASH,
            &mut registry,
            &fixture,
            &remover,
        );

        assert_eq!(report.removed.len(), 1);
        assert_eq!(report.removed[0].size_bytes, app.size_bytes);
        assert_eq!(report.failed[0].reason, FailureReason::RelatedNotRemoved);
        assert!(
            report.failed[0]
                .detail
                .as_deref()
                .is_some_and(|detail| detail.contains("com.example.foo.plist"))
        );
    }

    /// A Kiro CLI update folder in the fixture's temporary folder, scanned and registered.
    fn kiro_download(fixture: &Fixture) -> (ItemRegistry, CleanupItem, PathBuf) {
        fixture.file("tmp/kiro-cli-downloadAB12CD/Kiro%20CLI.dmg", 9_000);
        fixture.file(
            "tmp/kiro-cli-downloadAB12CD/Kiro CLI.app/Contents/MacOS/kiro",
            9_000,
        );
        let (registry, items) = scanned(fixture, CategoryId::Leftovers);
        let item = items.into_iter().next().expect("the Kiro folder");
        let image = fixture.path("tmp/kiro-cli-downloadAB12CD/Kiro%20CLI.dmg");
        (registry, item, image)
    }

    fn with_probe_and_tools(
        id: &str,
        registry: &mut ItemRegistry,
        fixture: &Fixture,
        remover: &FakeRemover,
        probe: &FakeProbe,
        tools: &FakeTools,
    ) -> CleanReport {
        clean(
            &[id.to_owned()],
            TRASH,
            registry,
            &fixture.roots(),
            remover,
            probe,
            tools,
        )
    }

    #[test]
    fn detaches_a_kiro_downloads_image_then_removes_the_folder() {
        let fixture = Fixture::new();
        let (mut registry, item, image) = kiro_download(&fixture);
        let tools = FakeTools::default()
            .answer(
                "hdiutil info",
                &hdiutil_info(&[
                    (image.to_str().expect("utf-8"), "/dev/disk4"),
                    ("/Users/me/Downloads/Other.dmg", "/dev/disk5"),
                ]),
            )
            .answer("hdiutil detach", "\"disk4\" ejected.\n");
        let remover = FakeRemover::default();

        let report = with_probe_and_tools(
            &item.id,
            &mut registry,
            &fixture,
            &remover,
            &FakeProbe::mine(),
            &tools,
        );

        assert_eq!(report.failed, []);
        let detached: Vec<String> = tools
            .calls()
            .into_iter()
            .filter(|call| call.starts_with("hdiutil detach"))
            .collect();
        assert_eq!(
            detached,
            ["hdiutil detach /dev/disk4"],
            "only its own image"
        );
        assert_eq!(
            remover.paths(),
            [fixture.path("tmp/kiro-cli-downloadAB12CD")]
        );
    }

    #[test]
    fn keeps_a_kiro_download_whose_image_wont_detach() {
        let fixture = Fixture::new();
        let (mut registry, item, image) = kiro_download(&fixture);
        let tools = FakeTools::default()
            .answer(
                "hdiutil info",
                &hdiutil_info(&[(image.to_str().expect("utf-8"), "/dev/disk4")]),
            )
            .refuse(
                "hdiutil detach",
                "hdiutil: couldn't unmount \"disk4\" - Resource busy",
            );
        let remover = FakeRemover::default();

        let report = with_probe_and_tools(
            &item.id,
            &mut registry,
            &fixture,
            &remover,
            &FakeProbe::mine(),
            &tools,
        );

        assert_eq!(report.failed[0].reason, FailureReason::InUse);
        assert!(remover.paths().is_empty());
        assert!(fixture.exists("tmp/kiro-cli-downloadAB12CD/Kiro%20CLI.dmg"));
    }

    #[test]
    fn refuses_chromes_model_while_chrome_runs() {
        let fixture = Fixture::new();
        fixture.file(
            "Library/Application Support/Google/Chrome/OptGuideOnDeviceModel/weights.bin",
            9_000,
        );
        let (mut registry, items) = scanned(&fixture, CategoryId::Leftovers);
        let chrome_running = FakeProbe {
            running: Some(vec![PathBuf::from(
                "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
            )]),
            ..FakeProbe::mine()
        };
        let remover = FakeRemover::default();

        let report = with_probe_and_tools(
            &items[0].id,
            &mut registry,
            &fixture,
            &remover,
            &chrome_running,
            &FakeTools::default(),
        );

        assert_eq!(report.failed[0].reason, FailureReason::Running);
        assert!(remover.paths().is_empty());
    }

    #[test]
    fn removes_homebrews_old_versions_through_brew() {
        let fixture = Fixture::new();
        let tools = FakeTools::default()
            .answer(
                "brew cleanup --dry-run",
                "==> This operation would free approximately 80.2MB of disk space.\n",
            )
            .answer(
                "brew cleanup",
                "==> This operation has freed approximately 81.0MB of disk space.\n",
            );
        let items = scan_with(
            CategoryId::Leftovers,
            &fixture.roots(),
            &FakeProbe::mine(),
            &tools,
        )
        .items;
        let mut registry = ItemRegistry::default();
        registry.replace_category(CategoryId::Leftovers, &items);
        let remover = FakeRemover::default();

        let report = with_probe_and_tools(
            &items[0].id,
            &mut registry,
            &fixture,
            &remover,
            &FakeProbe::mine(),
            &tools,
        );

        assert_eq!(report.failed, []);
        assert_eq!(
            report.removed[0].size_bytes,
            (81.0 * 1024.0 * 1024.0_f64).round() as u64
        );
        assert!(tools.calls().contains(&"brew cleanup".to_owned()));
        assert!(remover.paths().is_empty(), "brew removes it, not the Trash");
    }

    #[test]
    fn refuses_a_temporary_folder_that_isnt_a_kiro_download() {
        let fixture = Fixture::new();
        fixture.file("tmp/kiro-log/kiro.log", 1_000);
        let log = fixture
            .path("tmp/kiro-log")
            .to_str()
            .expect("utf-8")
            .to_owned();
        let mut registry = ItemRegistry::default();
        registry.replace_category(
            CategoryId::Leftovers,
            &[unscanned_item(CategoryId::Leftovers, &log)],
        );
        let remover = FakeRemover::default();

        let report = run(&[log], PERMANENT, &mut registry, &fixture, &remover);

        assert_eq!(report.failed[0].reason, FailureReason::Refused);
        assert!(remover.paths().is_empty());
        assert!(fixture.exists("tmp/kiro-log/kiro.log"));
    }
}
