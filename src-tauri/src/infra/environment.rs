use std::env;
use std::ffi::OsString;
use std::path::PathBuf;

use super::settings;
use crate::application::{ScanRoots, project_folders};

pub struct Environment {
    pub roots: ScanRoots,
    /// Where the user's choices, such as the project folders, are saved.
    pub settings_path: PathBuf,
    /// Whether a stand-in home or application folder was set for testing.
    pub fixture_mode: bool,
}

/// Where to scan. `OSOUJI_HOME` replaces the home folder and `OSOUJI_APPLICATION_ROOTS`
/// (colon-separated) the application folders, so the app can be tried on a throwaway folder.
/// With a stand-in home, apps are looked for only in its `Applications`, never in the real
/// `/Applications`, its `tmp` stands in for the temporary folder, and the settings, the
/// project folders among them, are kept inside it. The user chooses the project folders.
pub fn resolve(own_identifier: &str) -> Environment {
    let home_override = non_empty_var("OSOUJI_HOME");
    let apps_override = non_empty_var("OSOUJI_APPLICATION_ROOTS");
    let fixture_mode = home_override.is_some() || apps_override.is_some();
    let stand_in_home = home_override.is_some();
    let home = home_override
        .map(PathBuf::from)
        .or_else(env::home_dir)
        .unwrap_or_else(|| PathBuf::from("/var/empty"));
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
    let settings_path = settings::path(&home, own_identifier);
    let project_roots = project_folders::still_allowed(
        settings::load(&settings_path).project_roots,
        &home,
        &application_roots,
    );
    Environment {
        roots: ScanRoots {
            home,
            project_roots,
            application_roots,
            temp_dir,
            own_identifier: own_identifier.to_owned(),
        },
        settings_path,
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
