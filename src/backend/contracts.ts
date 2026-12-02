// What the Rust commands send and receive; field names follow their serde camelCase output.

export type CategoryId =
  | "appCaches"
  | "devCaches"
  | "logs"
  | "projectArtifacts"
  | "downloads"
  | "applications"
  | "docker"
  | "leftovers";
export type ItemHint =
  | "appleService"
  | "keepsState"
  | "virtualEnv"
  | "unknownTool"
  | "mayHoldLocalWork"
  | "readOnlyFiles"
  | "largeDownloads"
  | "installer"
  | "partialDownload"
  | "appleApp"
  | "appRunning"
  | "appNeedsAdmin"
  | "appOtherAccount"
  | "dockerImage"
  | "dockerUsageUnknown"
  | "redownloads"
  | "ownerRunning";
export type ScanIssue =
  | "rootMissing"
  | "permissionDenied"
  | "toolMissing"
  | "notRunning"
  | "toolFailed"
  | "notConfigured";
export type DeleteMode = "trash" | "permanent";
export type FailureReason =
  | "notScanned"
  | "refused"
  | "missing"
  | "permissionDenied"
  | "running"
  | "inUse"
  | "notRemovable"
  | "cancelled"
  | "automationDenied"
  | "relatedNotRemoved"
  | "failed";

export interface CleanupItem {
  id: string;
  category: CategoryId;
  path: string;
  name: string;
  /** The project folder, for project artifacts. */
  project: string | null;
  /** The tool that keeps this cache, for dev caches. */
  tool: string | null;
  /** For apps: the bundle identifier and version from Info.plist. */
  bundleId: string | null;
  version: string | null;
  /** For apps: the files the app keeps in ~/Library, removed with it when the user agrees. */
  related: string[];
  relatedBytes: number;
  sizeBytes: number;
  fileCount: number;
  /** The newest modification time of anything inside, in milliseconds since the Unix epoch. */
  lastModifiedMs: number | null;
  /** When it was put in its folder (Finder's "Date Added"), for downloads. */
  addedMs: number | null;
  /** When the app was last opened, as Spotlight records it, for apps. */
  lastUsedMs: number | null;
  defaultSelected: boolean;
  /** Whether it may be removed at all; apps that are running or not the user's may not. */
  removable: boolean;
  hint: ItemHint | null;
  /**
   * For what Osouji removes by running the tool that keeps it (Docker, Homebrew): that command,
   * shown in place of a path. Such items can't go to the Trash; they are always deleted.
   */
  command: string | null;
}

export interface CategoryScan {
  category: CategoryId;
  roots: string[];
  items: CleanupItem[];
  issue: ScanIssue | null;
}

export interface DiskSpace {
  totalBytes: number;
  availableBytes: number;
}

export interface EnvironmentInfo {
  home: string;
  /** The folders the user chose to look for projects in; none until they choose. */
  projectRoots: string[];
  /** Whether OSOUJI_HOME or another OSOUJI_* variable points the app at a test folder. */
  fixtureMode: boolean;
  disk: DiskSpace | null;
}

/** Why a picked folder can't be a project folder. */
export type FolderRefusal = "home" | "library" | "applications" | "notAFolder";

export interface RefusedFolder {
  path: string;
  reason: FolderRefusal;
}

/** The project folders after a change, and the picked ones that weren't added. */
export interface ProjectFolders {
  folders: string[];
  refused: RefusedFolder[];
}

export interface RemovedItem {
  id: string;
  sizeBytes: number;
}

export interface FailedItem {
  id: string;
  reason: FailureReason;
  detail: string | null;
}

export interface CleanReport {
  removed: RemovedItem[];
  failed: FailedItem[];
}
