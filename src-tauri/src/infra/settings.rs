use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// What the user chose, kept across launches.
#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// The folders projects are looked for in, in the order they were added.
    pub project_roots: Vec<PathBuf>,
}

/// Where the settings are kept: this app's folder in Application Support under the home
/// folder, or under the stand-in one while testing, so a test never reads or changes the real
/// settings.
pub fn path(home: &Path, identifier: &str) -> PathBuf {
    home.join("Library/Application Support")
        .join(identifier)
        .join("settings.json")
}

/// The settings saved at `path`; the defaults when there are none or they can't be read.
pub fn load(path: &Path) -> Settings {
    fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

/// Saves the settings at `path`, whole or not at all.
pub fn save(path: &Path, settings: &Settings) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let partial = path.with_extension("json.partial");
    fs::write(&partial, serde_json::to_vec_pretty(settings)?)?;
    fs::rename(&partial, path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::Fixture;

    #[test]
    fn saves_and_loads_the_project_folders() {
        let fixture = Fixture::new();
        let path = path(&fixture.path(""), "com.example.osouji");
        let settings = Settings {
            project_roots: vec![fixture.path("Code"), fixture.path("Study")],
        };

        save(&path, &settings).expect("saved");

        assert_eq!(load(&path), settings);
        assert!(fixture.exists("Library/Application Support/com.example.osouji/settings.json"));
        assert!(
            !fixture.exists("Library/Application Support/com.example.osouji/settings.json.partial")
        );
    }

    #[test]
    fn starts_empty_without_settings_or_with_unreadable_ones() {
        let fixture = Fixture::new();
        let path = fixture.path("settings.json");
        assert_eq!(load(&path), Settings::default());

        fs::write(&path, "{ not json").expect("write");
        assert_eq!(load(&path), Settings::default());

        fs::write(
            &path,
            r#"{"projectRoots":["/Users/me/Code"],"somethingNewer":1}"#,
        )
        .expect("write");
        assert_eq!(load(&path).project_roots, [PathBuf::from("/Users/me/Code")]);
    }
}
