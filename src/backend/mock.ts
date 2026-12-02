// Stands in for the Rust commands when the window runs in a plain browser (`pnpm dev`), so the
// screens can be checked without the app. Nothing here touches the disk.
import { mockIPC } from "@tauri-apps/api/mocks";
import type {
  CategoryId,
  CategoryScan,
  CleanReport,
  CleanupItem,
  DeleteMode,
  EnvironmentInfo,
  FailedItem,
  ItemHint,
  RemovedItem,
} from "./contracts";

const HOME = "/Users/demo";
const DAY_MS = 86_400_000;
const MB = 1_000_000;
const GB = 1_000_000_000;

const SCAN_DELAY_MS: Record<CategoryId, number> = {
  appCaches: 900,
  logs: 400,
  projectArtifacts: 1_400,
};

const environment: EnvironmentInfo = {
  home: HOME,
  projectRoots: [`${HOME}/Code`],
  fixtureMode: false,
  disk: { totalBytes: 245 * GB, availableBytes: 61 * GB },
};

function cleanupItem(
  category: CategoryId,
  path: string,
  sizeBytes: number,
  daysAgo: number,
  hint: ItemHint | null,
  project: string | null,
): CleanupItem {
  return {
    id: path,
    category,
    path,
    name: path.slice(path.lastIndexOf("/") + 1),
    project,
    sizeBytes: Math.round(sizeBytes),
    fileCount: Math.max(1, Math.round(sizeBytes / 48_000)),
    lastModifiedMs: Date.now() - daysAgo * DAY_MS,
    defaultSelected: category !== "projectArtifacts" && hint === null,
    hint,
  };
}

const cache = (name: string, size: number, daysAgo: number, hint: ItemHint | null = null) =>
  cleanupItem("appCaches", `${HOME}/Library/Caches/${name}`, size, daysAgo, hint, null);

const log = (name: string, size: number, daysAgo: number) =>
  cleanupItem("logs", `${HOME}/Library/Logs/${name}`, size, daysAgo, null, null);

const artifact = (
  project: string,
  name: string,
  size: number,
  daysAgo: number,
  hint: ItemHint | null = null,
) =>
  cleanupItem(
    "projectArtifacts",
    `${HOME}/Code/${project}/${name}`,
    size,
    daysAgo,
    hint,
    `${HOME}/Code/${project}`,
  );

const items: Record<CategoryId, CleanupItem[]> = {
  appCaches: [
    cache("Homebrew", 3.2 * GB, 12),
    cache("com.spotify.client", 1.4 * GB, 0),
    cache("Google", 980 * MB, 0),
    cache("ms-playwright", 820 * MB, 40, "keepsState"),
    cache("pnpm", 640 * MB, 3),
    cache("com.microsoft.VSCode.ShipIt", 310 * MB, 25),
    cache("com.apple.Safari", 210 * MB, 1, "appleService"),
    cache("com.tinyspeck.slackmacgap", 180 * MB, 0),
    cache("pip", 120 * MB, 90),
    cache("typescript", 95 * MB, 6),
    cache("CloudKit", 64 * MB, 2, "appleService"),
  ],
  logs: [
    log("DiagnosticReports", 48 * MB, 3),
    log("Claude", 25 * MB, 0),
    log("zoom.us", 12 * MB, 30),
    log("Homebrew", 3.1 * MB, 12),
  ],
  projectArtifacts: [
    artifact("rust-cli", "target", 3.4 * GB, 15),
    artifact("ml-notebook", ".venv", 1.8 * GB, 160, "virtualEnv"),
    artifact("web-shop", "node_modules", 1.2 * GB, 95),
    artifact("blog", "node_modules", 620 * MB, 400),
    artifact("api-server", "node_modules", 480 * MB, 2),
    artifact("ios-app", "Pods", 410 * MB, 240),
    artifact("blog", ".next", 210 * MB, 400),
  ],
};

const ROOTS: Record<CategoryId, string[]> = {
  appCaches: [`${HOME}/Library/Caches`],
  logs: [`${HOME}/Library/Logs`],
  projectArtifacts: [`${HOME}/Code`],
};

function scan(category: CategoryId): CategoryScan {
  return { category, roots: ROOTS[category], items: [...items[category]], issue: null };
}

/** Removes the items from the demo data; Safari's cache fails so the error banner shows too. */
function clean(ids: readonly string[], mode: DeleteMode): CleanReport {
  const removed: RemovedItem[] = [];
  const failed: FailedItem[] = [];
  for (const id of ids) {
    const category = (Object.keys(items) as CategoryId[]).find((key) =>
      items[key].some((item) => item.id === id),
    );
    if (!category) {
      failed.push({ id, reason: "notScanned", detail: null });
      continue;
    }
    if (id.endsWith("/com.apple.Safari")) {
      failed.push({ id, reason: "permissionDenied", detail: "Operation not permitted" });
      continue;
    }
    const item = items[category].find((candidate) => candidate.id === id);
    items[category] = items[category].filter((candidate) => candidate.id !== id);
    removed.push({ id, sizeBytes: item?.sizeBytes ?? 0 });
  }
  if (mode === "permanent" && environment.disk) {
    environment.disk.availableBytes += removed.reduce((sum, item) => sum + item.sizeBytes, 0);
  }
  return { removed, failed };
}

const sleep = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));

export function installBrowserMock() {
  mockIPC(async (command, payload) => {
    const args = (payload ?? {}) as Record<string, unknown>;
    switch (command) {
      case "get_environment":
        return structuredClone(environment);
      case "scan_category": {
        const category = args.category as CategoryId;
        await sleep(SCAN_DELAY_MS[category]);
        return scan(category);
      }
      case "clean_items":
        await sleep(600);
        return clean(args.ids as string[], args.mode as DeleteMode);
      case "reveal_item":
        return null;
      default:
        throw new Error(`no mock for ${command}`);
    }
  });
}
