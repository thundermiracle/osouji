use std::env;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use crate::application::ScanRoots;

/// Folders in the home folder that usually hold code projects.
const PROJECT_FOLDER_NAMES: &[&str] = &[
    "Code",
    "Developer",
    "dev",
    "git",
    "GitHub",
    "Projects",
    "repos",
    "src",
    "Study",
    "workspace",
];

pub struct Environment {
    pub roots: ScanRoots,
    /// Whether a stand-in home or project folder was set for testing.
    pub fixture_mode: bool,
}

/// Where to scan. `OSOUJI_HOME` replaces the home folder, and `OSOUJI_PROJECT_ROOTS` and
/// `OSOUJI_APPLICATION_ROOTS` (colon-separated) the project and application folders, so the
/// app can be tried on a throwaway folder. With a stand-in home, apps are looked for only in
/// its `Applications`, never in the real `/Applications`, and its `tmp` stands in for the
/// temporary folder.
pub fn resolve(own_identifier: &str) -> Environment {
    let home_override = non_empty_var("OSOUJI_HOME");
    let roots_override = non_empty_var("OSOUJI_PROJECT_ROOTS");
    let apps_override = non_empty_var("OSOUJI_APPLICATION_ROOTS");
    let fixture_mode =
        home_override.is_some() || roots_override.is_some() || apps_override.is_some();
    let stand_in_home = home_override.is_some();
    let home = home_override
        .map(PathBuf::from)
        .or_else(env::home_dir)
        .unwrap_or_else(|| PathBuf::from("/var/empty"));
    let project_roots = match roots_override {
        Some(value) => absolute_paths(&value),
        None => default_project_roots(&home),
    };
    let application_roots = match apps_override {
        Some(value) => absolute_paths(&value),
        None if stand_in_home => vec![home.join("Applications")],
        None => vec![PathBuf::from("/Applications"), home.join("Applications")],
    };
    let temp_dir = if stand_in_home {
        home.join("tmp")
    } else {
        user_temp_dir()
    };
    Environment {
        roots: ScanRoots {
            home,
            project_roots,
            application_roots,
            temp_dir,
            own_identifier: own_identifier.to_owned(),
        },
        fixture_mode,
    }
}

/// The user's temporary folder, as `getconf DARWIN_USER_TEMP_DIR` prints it.
fn user_temp_dir() -> PathBuf {
    let mut buffer = vec![0u8; 1024];
    // SAFETY: confstr writes at most `buffer.len()` bytes, the last a NUL, and returns how many
    // it needed, that NUL included.
    let needed = unsafe {
        libc::confstr(
            libc::_CS_DARWIN_USER_TEMP_DIR,
            buffer.as_mut_ptr().cast(),
            buffer.len(),
        )
    };
    if needed > 1 && needed <= buffer.len() {
        buffer.truncate(needed - 1);
        if let Ok(path) = String::from_utf8(buffer) {
            return PathBuf::from(path);
        }
    }
    env::temp_dir()
}

fn non_empty_var(name: &str) -> Option<OsString> {
    env::var_os(name).filter(|value| !value.is_empty())
}

fn absolute_paths(value: &OsString) -> Vec<PathBuf> {
    env::split_paths(value)
        .filter(|path| path.is_absolute())
        .collect()
}

/// The usual project folders that exist under `home`, once each even when two names lead to
/// the same folder (the disk ignores case, or one is a link to another).
fn default_project_roots(home: &Path) -> Vec<PathBuf> {
    let mut seen = Vec::new();
    let mut roots = Vec::new();
    for name in PROJECT_FOLDER_NAMES {
        let path = home.join(name);
        let Ok(real) = fs::canonicalize(&path) else {
            continue;
        };
        if real.is_dir() && !seen.contains(&real) {
            seen.push(real);
            roots.push(path);
        }
    }
    roots
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::symlink;

    use super::*;
    use crate::test_support::Fixture;

    #[test]
    fn finds_existing_project_folders_once() {
        let fixture = Fixture::new();
        fixture.dir("Code");
        fixture.dir("repos");
        fixture.dir("Study");
        symlink(fixture.path("Code"), fixture.path("Projects")).expect("symlink");

        let roots = default_project_roots(&fixture.path(""));

        let names: Vec<String> = roots
            .iter()
            .map(|path| fixture.relative(path.to_str().expect("utf-8")))
            .collect();
        assert_eq!(names, ["Code", "repos", "Study"]);
    }
}
