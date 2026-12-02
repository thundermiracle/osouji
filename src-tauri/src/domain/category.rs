use serde::{Deserialize, Serialize};

use super::ItemHint;

/// A kind of cleanup candidate. Each has its own rule for where its items are found.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CategoryId {
    /// Folders and files directly inside `~/Library/Caches`, apart from dev tools' caches.
    AppCaches,
    /// Caches that dev tools keep in the home folder, in `~/.cache` and in `~/Library/Caches`.
    DevCaches,
    /// Folders and files directly inside `~/Library/Logs`.
    Logs,
    /// Dependency and build folders inside projects, such as `node_modules` next to `package.json`.
    ProjectArtifacts,
    /// Files and folders directly inside `~/Downloads`.
    Downloads,
    /// App bundles in the application folders, with the files each keeps in `~/Library`.
    Applications,
    /// What Docker keeps in its own disk image: the build cache, and images no container uses.
    Docker,
    /// What apps and tools leave behind once done with it, or can download again: Homebrew's
    /// old versions, Kiro CLI's update leftovers and Chrome's on-device AI model.
    Leftovers,
}

impl CategoryId {
    /// Whether an item starts out checked. Only caches, logs, Docker's build cache and what tools
    /// leave behind do, and only when nothing about the item calls for a second look (Docker's
    /// images and Chrome's model carry a hint); project folders, downloads and apps are always
    /// the user's call.
    pub fn preselects(self, hint: Option<ItemHint>) -> bool {
        match self {
            CategoryId::AppCaches
            | CategoryId::DevCaches
            | CategoryId::Logs
            | CategoryId::Docker
            | CategoryId::Leftovers => hint.is_none(),
            CategoryId::ProjectArtifacts | CategoryId::Downloads | CategoryId::Applications => {
                false
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caches_and_logs_are_preselected_unless_hinted() {
        assert!(CategoryId::AppCaches.preselects(None));
        assert!(CategoryId::DevCaches.preselects(None));
        assert!(CategoryId::Logs.preselects(None));
        assert!(!CategoryId::AppCaches.preselects(Some(ItemHint::AppleService)));
        assert!(!CategoryId::DevCaches.preselects(Some(ItemHint::UnknownTool)));
    }

    #[test]
    fn project_artifacts_and_downloads_are_never_preselected() {
        assert!(!CategoryId::ProjectArtifacts.preselects(None));
        assert!(!CategoryId::ProjectArtifacts.preselects(Some(ItemHint::VirtualEnv)));
        assert!(!CategoryId::Downloads.preselects(None));
        assert!(!CategoryId::Downloads.preselects(Some(ItemHint::Installer)));
    }

    #[test]
    fn names_match_the_ones_the_window_sends() {
        for (category, name) in [
            (CategoryId::AppCaches, "appCaches"),
            (CategoryId::DevCaches, "devCaches"),
            (CategoryId::Logs, "logs"),
            (CategoryId::ProjectArtifacts, "projectArtifacts"),
            (CategoryId::Downloads, "downloads"),
            (CategoryId::Applications, "applications"),
            (CategoryId::Docker, "docker"),
            (CategoryId::Leftovers, "leftovers"),
        ] {
            let json = format!("\"{name}\"");
            assert_eq!(serde_json::to_string(&category).expect("serialize"), json);
            assert_eq!(
                serde_json::from_str::<CategoryId>(&json).expect("deserialize"),
                category
            );
        }
    }
}
