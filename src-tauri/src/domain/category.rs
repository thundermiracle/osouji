use serde::{Deserialize, Serialize};

use super::ItemHint;

/// A kind of cleanup candidate. Each has its own rule for where its items are found.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CategoryId {
    /// Folders and files directly inside `~/Library/Caches`.
    AppCaches,
    /// Folders and files directly inside `~/Library/Logs`.
    Logs,
    /// Dependency and build folders inside projects, such as `node_modules` next to `package.json`.
    ProjectArtifacts,
}

impl CategoryId {
    /// Whether an item starts out checked. Only caches and logs do, and only when nothing about
    /// the item calls for a second look; project folders are always the user's call.
    pub fn preselects(self, hint: Option<ItemHint>) -> bool {
        match self {
            CategoryId::AppCaches | CategoryId::Logs => hint.is_none(),
            CategoryId::ProjectArtifacts => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caches_and_logs_are_preselected_unless_hinted() {
        assert!(CategoryId::AppCaches.preselects(None));
        assert!(CategoryId::Logs.preselects(None));
        assert!(!CategoryId::AppCaches.preselects(Some(ItemHint::AppleService)));
        assert!(!CategoryId::AppCaches.preselects(Some(ItemHint::KeepsState)));
    }

    #[test]
    fn project_artifacts_are_never_preselected() {
        assert!(!CategoryId::ProjectArtifacts.preselects(None));
        assert!(!CategoryId::ProjectArtifacts.preselects(Some(ItemHint::VirtualEnv)));
    }
}
