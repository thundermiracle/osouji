use serde::Serialize;

use super::CategoryId;

/// Something to know about an item before removing it, shown next to it. Most also explain
/// why the item starts out unchecked, and the app ones why it can't be checked at all.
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
    /// One of Apple's own apps.
    AppleApp,
    /// The app is running.
    AppRunning,
    /// Root owns the app (the App Store or an installer put it there), so moving it needs an
    /// administrator's password. It can be checked; Finder puts it in the Trash and asks for the
    /// password then.
    AppNeedsAdmin,
    /// Another account on this Mac owns the app.
    AppOtherAccount,
    /// A Docker image no container uses. It can be pulled again, but one built on this Mac has
    /// to be built again, and its size counts layers it may share with other images.
    DockerImage,
    /// A Docker image that may be in use: listing the containers failed, so nobody can tell.
    DockerUsageUnknown,
    /// The app that keeps it downloads it again unless told not to, like Chrome's AI model.
    Redownloads,
    /// The app that keeps it is running, so it can't go now.
    OwnerRunning,
}

impl ItemHint {
    /// Whether the hint says the item can't be removed at all, rather than why it starts out
    /// unchecked.
    pub fn blocks_removal(self) -> bool {
        matches!(
            self,
            ItemHint::AppleApp
                | ItemHint::AppRunning
                | ItemHint::AppOtherAccount
                | ItemHint::DockerUsageUnknown
                | ItemHint::OwnerRunning
        )
    }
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
    /// For apps: the bundle identifier and version from Info.plist.
    pub bundle_id: Option<String>,
    pub version: Option<String>,
    /// For apps: the files the app keeps in `~/Library`, removed with it when the user agrees.
    pub related: Vec<String>,
    pub related_bytes: u64,
    pub size_bytes: u64,
    pub file_count: u64,
    /// The newest modification time of anything inside, in milliseconds since the Unix epoch.
    pub last_modified_ms: Option<i64>,
    /// When it was put in its folder (Finder's "Date Added"), for downloads.
    pub added_ms: Option<i64>,
    /// When the app was last opened, as Spotlight records it, for apps.
    pub last_used_ms: Option<i64>,
    pub default_selected: bool,
    /// Whether Osouji may remove it at all; apps that are running or not the user's may not.
    pub removable: bool,
    pub hint: Option<ItemHint>,
    /// For what Osouji removes by running the tool that keeps it (Docker): that command, shown
    /// in place of a path. Such items can't go to the Trash; they are always deleted.
    pub command: Option<String>,
}
