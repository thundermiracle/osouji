use std::fs;
use std::io;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use super::ScanRoots;
use crate::domain::{AppFacts, ItemHint, LEFTOVER_DIRS, app_block, leftover_candidates};
use crate::infra::app_bundle::{BundleInfo, read_bundle_info};
use crate::infra::listing;

/// What uninstalling needs to know about the running system; tests fake it.
pub trait AppProbe {
    fn my_uid(&self) -> u32;
    /// The uid that owns `path`; root's when that can't be read.
    fn owner_uid(&self, path: &Path) -> u32 {
        fs::symlink_metadata(path).map_or(0, |metadata| metadata.uid())
    }
    /// Whether `uid` is an account on this Mac; yes when that can't be told.
    fn has_account(&self, uid: u32) -> bool;
    /// The executables of every running process, of every account.
    fn running_executables(&self) -> io::Result<Vec<PathBuf>>;
}

/// An app found in an application folder, before its size is known.
pub struct FoundApp {
    pub path: PathBuf,
    pub info: BundleInfo,
    /// The files it keeps in `~/Library` that exist now.
    pub related: Vec<PathBuf>,
    /// Why it can't be removed here, if it can't.
    pub block: Option<ItemHint>,
}

/// The apps in the application folders, each with the files it keeps in `~/Library`, apart from
/// this app itself. When the running processes can't be listed, every app counts as running.
pub fn find(roots: &ScanRoots, probe: &dyn AppProbe) -> Vec<FoundApp> {
    let running = probe.running_executables().ok();
    roots
        .application_roots
        .iter()
        .flat_map(|root| app_bundles(root))
        .filter_map(|path| {
            let info = read_bundle_info(&path)?;
            if info.id == roots.own_identifier {
                return None;
            }
            let block = block_for(&path, &info, probe, running.as_deref());
            let related = existing_leftovers(roots, &info);
            Some(FoundApp {
                path,
                info,
                related,
                block,
            })
        })
        .collect()
}

/// What stands in the way of removing `app` now, if anything. `running` is `None` when it
/// couldn't be told, which counts as running.
pub fn block_for(
    app: &Path,
    info: &BundleInfo,
    probe: &dyn AppProbe,
    running: Option<&[PathBuf]>,
) -> Option<ItemHint> {
    let running = running.is_none_or(|executables| {
        executables
            .iter()
            .any(|executable| executable.starts_with(app))
    });
    let owner_uid = probe.owner_uid(app);
    app_block(
        &AppFacts {
            bundle_id: &info.id,
            owner_uid,
            owner_has_account: probe.has_account(owner_uid),
            running,
        },
        probe.my_uid(),
    )
}

/// The `.app` folders directly in `root`, and one level down inside folders that aren't apps
/// themselves (vendor folders such as "Python 3.14"). Links are not followed.
fn app_bundles(root: &Path) -> Vec<PathBuf> {
    let mut apps = Vec::new();
    for entry in listing::visible_children(root).unwrap_or_default() {
        if is_app_bundle(&entry) {
            apps.push(entry);
        } else if is_real_dir(&entry) {
            apps.extend(
                listing::visible_children(&entry)
                    .unwrap_or_default()
                    .into_iter()
                    .filter(|inner| is_app_bundle(inner)),
            );
        }
    }
    apps
}

fn is_app_bundle(path: &Path) -> bool {
    path.extension().is_some_and(|extension| extension == "app")
        && is_real_dir(path)
        && path.join("Contents/Info.plist").is_file()
}

fn is_real_dir(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|metadata| metadata.is_dir())
}

/// Whether `path` is an app bundle where `find` looks: directly in an application folder, or
/// in a folder directly inside one.
pub fn is_app_location(roots: &ScanRoots, path: &Path) -> bool {
    let Some(parent) = path.parent() else {
        return false;
    };
    let placed = roots
        .application_roots
        .iter()
        .any(|root| parent == root || parent.parent() == Some(root.as_path()));
    placed && is_app_bundle(path)
}

/// The files the app `info` names keeps in `~/Library` that exist now.
pub fn existing_leftovers(roots: &ScanRoots, info: &BundleInfo) -> Vec<PathBuf> {
    let library = roots.library_dir();
    let mut found: Vec<PathBuf> = Vec::new();
    for relative in leftover_candidates(&info.id, &info.name) {
        let path = library.join(relative);
        if fs::symlink_metadata(&path).is_ok() && !found.contains(&path) {
            found.push(path);
        }
    }
    found
}

/// Whether `path` sits directly in one of the `~/Library` folders leftovers are looked for in.
pub fn is_leftover_location(roots: &ScanRoots, path: &Path) -> bool {
    let library = roots.library_dir();
    path.parent()
        .is_some_and(|parent| LEFTOVER_DIRS.iter().any(|dir| parent == library.join(dir)))
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::symlink;

    use super::*;
    use crate::test_support::{FakeProbe, Fixture};

    fn names(found: &[FoundApp]) -> Vec<String> {
        let mut names: Vec<String> = found
            .iter()
            .map(|app| app.path.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn finds_apps_with_their_leftovers() {
        let fixture = Fixture::new();
        fixture.app("Applications/Foo.app", "com.example.foo", "Foo", 2_000);
        fixture.file("Library/Application Support/Foo/data.db", 1_000);
        fixture.file("Library/Caches/com.example.foo/cache", 1_000);
        fixture.file("Library/Preferences/com.example.foo.plist", 100);
        fixture.file("Library/Application Support/Food/other-app", 100);

        let found = find(&fixture.roots(), &FakeProbe::mine());

        assert_eq!(names(&found), ["Foo.app"]);
        let mut related: Vec<String> = found[0]
            .related
            .iter()
            .map(|path| fixture.relative(path.to_str().unwrap()))
            .collect();
        related.sort();
        assert_eq!(
            related,
            [
                "Library/Application Support/Foo",
                "Library/Caches/com.example.foo",
                "Library/Preferences/com.example.foo.plist",
            ]
        );
        assert_eq!(found[0].block, None);
    }

    #[test]
    fn looks_one_folder_down_but_not_through_links_or_into_apps() {
        let fixture = Fixture::new();
        fixture.app(
            "Applications/Python 3.14/IDLE.app",
            "org.python.IDLE",
            "IDLE",
            100,
        );
        fixture.app("Applications/Outer.app", "com.example.outer", "Outer", 100);
        fixture.app(
            "Applications/Outer.app/Contents/Helpers/Inner.app",
            "com.example.inner",
            "Inner",
            100,
        );
        fixture.app("Elsewhere/Linked.app", "com.example.linked", "Linked", 100);
        symlink(
            fixture.path("Elsewhere/Linked.app"),
            fixture.path("Applications/Linked.app"),
        )
        .expect("symlink");
        fixture.file("Applications/NotAnApp/readme.txt", 10);

        let found = find(&fixture.roots(), &FakeProbe::mine());

        assert_eq!(names(&found), ["IDLE.app", "Outer.app"]);
    }

    #[test]
    fn leaves_out_this_app() {
        let fixture = Fixture::new();
        fixture.app(
            "Applications/Osouji.app",
            "com.example.osouji",
            "Osouji",
            100,
        );

        assert!(find(&fixture.roots(), &FakeProbe::mine()).is_empty());
    }

    #[test]
    fn blocks_running_apps_and_apps_of_other_accounts() {
        let fixture = Fixture::new();
        fixture.app("Applications/Busy.app", "com.example.busy", "Busy", 100);
        let busy = FakeProbe {
            running: Some(vec![
                fixture.path("Applications/Busy.app/Contents/MacOS/Busy"),
            ]),
            ..FakeProbe::mine()
        };
        assert_eq!(
            find(&fixture.roots(), &busy)[0].block,
            Some(ItemHint::AppRunning)
        );

        let someone_else = FakeProbe {
            uid: FakeProbe::mine().uid + 1,
            ..FakeProbe::mine()
        };
        assert_eq!(
            find(&fixture.roots(), &someone_else)[0].block,
            Some(ItemHint::AppOtherAccount)
        );
    }

    #[test]
    fn lets_an_administrator_remove_apps_of_a_uid_no_account_has() {
        let fixture = Fixture::new();
        fixture.app("Applications/Foo.app", "com.example.foo", "Foo", 100);
        // Foo is this test's, so to the next uid it's an app a migration left behind.
        let migrated = FakeProbe {
            uid: FakeProbe::mine().uid + 1,
            gone_accounts: vec![FakeProbe::mine().uid],
            ..FakeProbe::mine()
        };

        assert_eq!(
            find(&fixture.roots(), &migrated)[0].block,
            Some(ItemHint::AppNeedsAdmin)
        );
    }

    #[test]
    fn counts_every_app_as_running_when_ps_fails() {
        let fixture = Fixture::new();
        fixture.app("Applications/Foo.app", "com.example.foo", "Foo", 100);
        let blind = FakeProbe {
            running: None,
            ..FakeProbe::mine()
        };

        assert_eq!(
            find(&fixture.roots(), &blind)[0].block,
            Some(ItemHint::AppRunning)
        );
    }

    #[test]
    fn knows_where_apps_and_leftovers_may_be() {
        let fixture = Fixture::new();
        let roots = fixture.roots();
        fixture.app("Applications/Foo.app", "com.example.foo", "Foo", 100);
        fixture.app("Applications/Vendor/Bar.app", "com.example.bar", "Bar", 100);
        fixture.app("Applications/A/B/Deep.app", "com.example.deep", "Deep", 100);
        assert!(is_app_location(
            &roots,
            &fixture.path("Applications/Foo.app")
        ));
        assert!(is_app_location(
            &roots,
            &fixture.path("Applications/Vendor/Bar.app")
        ));
        assert!(!is_app_location(
            &roots,
            &fixture.path("Applications/A/B/Deep.app")
        ));
        assert!(!is_app_location(&roots, &fixture.path("Applications")));

        assert!(is_leftover_location(
            &roots,
            &fixture.path("Library/Caches/com.example.foo")
        ));
        assert!(!is_leftover_location(
            &roots,
            &fixture.path("Library/Caches/com.example.foo/deep")
        ));
        assert!(!is_leftover_location(
            &roots,
            &fixture.path("Library/Keychains/login.keychain-db")
        ));
    }
}
