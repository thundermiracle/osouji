// What the Rust commands send and receive; field names follow their serde camelCase output.

export type CategoryId = "appCaches" | "devCaches" | "logs" | "projectArtifacts" | "downloads";
export type ItemHint =
  | "appleService"
  | "keepsState"
  | "virtualEnv"
  | "unknownTool"
  | "mayHoldLocalWork"
  | "readOnlyFiles"
  | "largeDownloads"
  | "installer"
  | "partialDownload";
export type ScanIssue = "rootMissing" | "permissionDenied";
export type DeleteMode = "trash" | "permanent";
export type FailureReason = "notScanned" | "refused" | "missing" | "permissionDenied" | "failed";

export interface CleanupItem {
  id: string;
  category: CategoryId;
  path: string;
  name: string;
  /** The project folder, for project artifacts. */
  project: string | null;
  /** The tool that keeps this cache, for dev caches. */
  tool: string | null;
  sizeBytes: number;
  fileCount: number;
  /** The newest modification time of anything inside, in milliseconds since the Unix epoch. */
  lastModifiedMs: number | null;
  /** When it was put in its folder (Finder's "Date Added"), for downloads. */
  addedMs: number | null;
  defaultSelected: boolean;
  hint: ItemHint | null;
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
  projectRoots: string[];
  /** Whether OSOUJI_HOME or OSOUJI_PROJECT_ROOTS points the app at a test folder. */
  fixtureMode: boolean;
  disk: DiskSpace | null;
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
