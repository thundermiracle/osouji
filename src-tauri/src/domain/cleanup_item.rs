use serde::Serialize;

use super::CategoryId;

/// Why an item is listed but left unchecked, shown next to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ItemHint {
    /// macOS or one of Apple's services keeps this cache.
    AppleService,
    /// It lives in Caches but holds state you would miss, such as browser profiles.
    KeepsState,
    /// A Python virtual environment, which may hold packages installed by hand.
    VirtualEnv,
}

/// One file or folder that can be removed, and what it takes on disk.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanupItem {
    /// How the window refers to the item when asking to clean it.
    pub id: String,
    pub category: CategoryId,
    pub path: String,
    pub name: String,
    /// The project folder, for project artifacts.
    pub project: Option<String>,
    pub size_bytes: u64,
    pub file_count: u64,
    /// The newest modification time of anything inside, in milliseconds since the Unix epoch.
    pub last_modified_ms: Option<i64>,
    pub default_selected: bool,
    pub hint: Option<ItemHint>,
}
