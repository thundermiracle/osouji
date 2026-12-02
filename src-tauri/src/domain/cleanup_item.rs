use serde::Serialize;

use super::CategoryId;

/// Something to know about an item before removing it, shown next to it. Most also explain
/// why the item starts out unchecked.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ItemHint {
    /// macOS or one of Apple's services keeps this cache.
    AppleService,
    /// It lives among caches but holds state you would miss, such as browser profiles.
    KeepsState,
    /// A Python virtual environment, which may hold packages installed by hand.
    VirtualEnv,
    /// A folder in `~/.cache` that no known tool owns.
    UnknownTool,
    /// It may hold things that can't be downloaded again, such as artifacts from `mvn install`.
    MayHoldLocalWork,
    /// Its folders are read-only, so emptying the Trash can fail; the tool's own command is better.
    ReadOnlyFiles,
    /// Large downloads that take long to get again, such as AI models.
    LargeDownloads,
    /// A disk image or installer package.
    Installer,
    /// A download that never finished.
    PartialDownload,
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
    /// The tool that keeps this cache, for dev caches.
    pub tool: Option<String>,
    pub size_bytes: u64,
    pub file_count: u64,
    /// The newest modification time of anything inside, in milliseconds since the Unix epoch.
    pub last_modified_ms: Option<i64>,
    /// When it was put in its folder (Finder's "Date Added"), for downloads.
    pub added_ms: Option<i64>,
    pub default_selected: bool,
    pub hint: Option<ItemHint>,
}
