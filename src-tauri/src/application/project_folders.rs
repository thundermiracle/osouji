use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;

/// Why a folder can't be one projects are looked for in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum FolderRefusal {
    /// The home folder, or a folder above it: `~/Library` would be searched too, and what apps
    /// keep there could be listed.
    Home,
    /// Inside `~/Library`, where apps keep their own files.
    Library,
    /// An applications folder, or inside one: apps can carry their own `node_modules`.
    Applications,
    /// Not a folder, or gone.
    NotAFolder,
}

/// A folder the user picked that wasn't added, and why.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RefusedFolder {
    pub path: String,
    pub reason: FolderRefusal,
}

/// Why `folder` can't hold the projects to look in, if it can't. Links are followed, so one
/// that leads to the home folder is refused like the home folder; a folder that's gone is
/// judged by where its path leads.
pub fn refusal(folder: &Path, home: &Path, application_roots: &[PathBuf]) -> Option<FolderRefusal> {
    let path = real_path(folder);
    let home = real_path(home);
    if home.starts_with(&path) {
        return Some(FolderRefusal::Home);
    }
    if path.starts_with(home.join("Library")) {
        return Some(FolderRefusal::Library);
    }
    if application_roots
        .iter()
        .any(|apps| path.starts_with(real_path(apps)))
    {
        return Some(FolderRefusal::Applications);
    }
    (!path.is_dir()).then_some(FolderRefusal::NotAFolder)
}

/// The project folders once `picked` are added after `current`: each that may hold projects,
/// once, even when two names lead to the same folder. The others come back with the reason.
pub fn add(
    current: &[PathBuf],
    picked: Vec<PathBuf>,
    home: &Path,
    application_roots: &[PathBuf],
) -> (Vec<PathBuf>, Vec<RefusedFolder>) {
    let mut folders = current.to_vec();
    let mut seen: Vec<PathBuf> = current.iter().map(|folder| real_path(folder)).collect();
    let mut refused = Vec::new();
    for folder in picked {
        if let Some(reason) = refusal(&folder, home, application_roots) {
            refused.push(RefusedFolder {
                path: folder.to_string_lossy().into_owned(),
                reason,
            });
            continue;
        }
        let real = real_path(&folder);
        if !seen.contains(&real) {
            seen.push(real);
            folders.push(folder);
        }
    }
    (folders, refused)
}

/// The saved project folders that may still be searched. One that now leads to the home
/// folder, into `~/Library` or to apps (a link changed, or the file was edited) is dropped;
/// one that's gone stays, as its drive may just be unplugged.
pub fn still_allowed(
    folders: Vec<PathBuf>,
    home: &Path,
    application_roots: &[PathBuf],
) -> Vec<PathBuf> {
    folders
        .into_iter()
        .filter(|folder| {
            folder.is_absolute()
                && matches!(
                    refusal(folder, home, application_roots),
                    None | Some(FolderRefusal::NotAFolder)
                )
        })
        .collect()
}

/// `path` with links resolved as far as it exists, the rest as written: `/var/x/gone` is
/// `/private/var/x/gone`, as `/var` leads to `/private/var`.
fn real_path(path: &Path) -> PathBuf {
    if let Ok(real) = fs::canonicalize(path) {
        return real;
    }
    match (path.parent(), path.file_name()) {
        (Some(parent), Some(name)) => real_path(parent).join(name),
        _ => path.to_path_buf(),
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::symlink;

    use super::*;
    use crate::test_support::Fixture;

    fn apps(fixture: &Fixture) -> Vec<PathBuf> {
        vec![fixture.path("Applications")]
    }

    #[test]
    fn refuses_the_home_folder_and_what_lies_above_or_in_library_or_apps() {
        let fixture = Fixture::new();
        fixture.dir("Code/web");
        fixture.dir("Library/Application Support/Code");
        fixture.dir("Applications/Editor.app");
        fixture.file("notes.txt", 10);
        symlink(fixture.path(""), fixture.path("Code/home-link")).expect("symlink");
        let home = fixture.path("");
        let refused = |relative: &str| refusal(&fixture.path(relative), &home, &apps(&fixture));

        assert_eq!(refused("Code"), None);
        assert_eq!(refused("Code/web"), None);
        assert_eq!(refused(""), Some(FolderRefusal::Home));
        assert_eq!(
            refusal(home.parent().expect("parent"), &home, &apps(&fixture)),
            Some(FolderRefusal::Home)
        );
        assert_eq!(refused("Code/home-link"), Some(FolderRefusal::Home));
        assert_eq!(
            refused("Library/Application Support/Code"),
            Some(FolderRefusal::Library)
        );
        assert_eq!(
            refused("Applications/Editor.app"),
            Some(FolderRefusal::Applications)
        );
        assert_eq!(refused("notes.txt"), Some(FolderRefusal::NotAFolder));
        assert_eq!(refused("Gone"), Some(FolderRefusal::NotAFolder));
    }

    #[test]
    fn adds_each_folder_once_after_the_ones_there_and_says_why_others_werent() {
        let fixture = Fixture::new();
        fixture.dir("Code");
        fixture.dir("Study");
        symlink(fixture.path("Code"), fixture.path("Projects")).expect("symlink");
        let home = fixture.path("");

        let (folders, refused) = add(
            &[fixture.path("Code")],
            vec![
                fixture.path("Study"),
                fixture.path("Projects"),
                fixture.path("Study"),
                fixture.path("Library"),
            ],
            &home,
            &apps(&fixture),
        );

        assert_eq!(folders, [fixture.path("Code"), fixture.path("Study")]);
        assert_eq!(
            refused,
            [RefusedFolder {
                path: fixture.path("Library").to_string_lossy().into_owned(),
                reason: FolderRefusal::Library,
            }]
        );
    }

    #[test]
    fn keeps_saved_folders_that_are_gone_but_drops_the_unsafe_ones() {
        let fixture = Fixture::new();
        fixture.dir("Code");
        let home = fixture.path("");

        let kept = still_allowed(
            vec![
                fixture.path("Code"),
                fixture.path("Unplugged"),
                fixture.path(""),
                fixture.path("Library/Caches"),
                PathBuf::from("relative/path"),
            ],
            &home,
            &apps(&fixture),
        );

        assert_eq!(kept, [fixture.path("Code"), fixture.path("Unplugged")]);
    }
}
