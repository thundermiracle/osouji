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
  ProjectFolders,
  RemovedItem,
} from "./contracts";

const HOME = "/Users/demo";
const TEMP = "/var/folders/l7/x8r70qzj/T";
const DAY_MS = 86_400_000;
const MB = 1_000_000;
const GB = 1_000_000_000;

const SCAN_DELAY_MS: Record<CategoryId, number> = {
  appCaches: 900,
  devCaches: 1_200,
  logs: 400,
  projectArtifacts: 1_400,
  downloads: 700,
  applications: 1_000,
  docker: 800,
  leftovers: 1_500,
};

// No project folders yet, as on a first launch: the projects page asks for them.
const environment: EnvironmentInfo = {
  home: HOME,
  projectRoots: [],
  fixtureMode: false,
  disk: { totalBytes: 245 * GB, availableBytes: 61 * GB },
};

/** What the open panel "picks", one per click; once both are in, it picks the home folder. */
const PICKED_FOLDERS = [`${HOME}/Code`, `${HOME}/Study`];

interface Demo {
  daysAgo: number;
  hint?: ItemHint;
  project?: string;
  tool?: string;
  /** For a single file; folders get a count that grows with their size. */
  files?: number;
  /** For apps. */
  bundleId?: string;
  related?: string[];
  relatedBytes?: number;
  /** For what a tool removes, which has no file: its name, and the command that removes it. */
  name?: string;
  command?: string;
}

/** Hints that say an item can't be removed at all, as the Rust side marks them. */
const BLOCKING_HINTS: readonly ItemHint[] = [
  "appleApp",
  "appRunning",
  "appNeedsAdmin",
  "appOtherAccount",
  "dockerUsageUnknown",
  "ownerRunning",
];

const UNCHECKED_CATEGORIES: readonly CategoryId[] = [
  "projectArtifacts",
  "downloads",
  "applications",
];

function cleanupItem(
  category: CategoryId,
  path: string,
  sizeBytes: number,
  demo: Demo,
): CleanupItem {
  const hint = demo.hint ?? null;
  const date = Date.now() - demo.daysAgo * DAY_MS;
  const app = category === "applications";
  return {
    id: path,
    category,
    path,
    name: demo.name ?? path.slice(path.lastIndexOf("/") + 1),
    project: demo.project ?? null,
    tool: demo.tool ?? null,
    bundleId: demo.bundleId ?? null,
    version: app ? "2.4.1" : null,
    related: demo.related ?? [],
    relatedBytes: demo.relatedBytes ?? 0,
    sizeBytes: Math.round(sizeBytes),
    fileCount: demo.files ?? Math.max(1, Math.round(sizeBytes / 48_000)),
    lastModifiedMs: date,
    addedMs: category === "downloads" ? date : null,
    lastUsedMs: app ? date : null,
    defaultSelected: !UNCHECKED_CATEGORIES.includes(category) && hint === null,
    removable: hint === null || !BLOCKING_HINTS.includes(hint),
    hint,
    command: demo.command ?? null,
  };
}

const cache = (name: string, size: number, daysAgo: number, hint?: ItemHint) =>
  cleanupItem("appCaches", `${HOME}/Library/Caches/${name}`, size, { daysAgo, hint });

const devCache = (
  relative: string,
  tool: string | undefined,
  size: number,
  daysAgo: number,
  hint?: ItemHint,
) => cleanupItem("devCaches", `${HOME}/${relative}`, size, { daysAgo, hint, tool });

const log = (name: string, size: number, daysAgo: number) =>
  cleanupItem("logs", `${HOME}/Library/Logs/${name}`, size, { daysAgo });

const artifact = (project: string, name: string, size: number, daysAgo: number, hint?: ItemHint) =>
  cleanupItem("projectArtifacts", `${HOME}/Code/${project}/${name}`, size, {
    daysAgo,
    hint,
    project: `${HOME}/Code/${project}`,
  });

const download = (name: string, size: number, daysAgo: number, hint?: ItemHint) =>
  cleanupItem("downloads", `${HOME}/Downloads/${name}`, size, {
    daysAgo,
    hint,
    files: name.includes(".") ? 1 : undefined,
  });

const app = (
  name: string,
  bundleId: string,
  size: number,
  daysAgo: number,
  hint?: ItemHint,
  leftovers: [string, number][] = [],
) =>
  cleanupItem("applications", `/Applications/${name}.app`, size, {
    daysAgo,
    hint,
    bundleId,
    related: leftovers.map(([path]) => `${HOME}/Library/${path}`),
    relatedBytes: leftovers.reduce((sum, [, bytes]) => sum + bytes, 0),
  });

const dockerImage = (name: string, id: string, size: number, daysAgo: number) =>
  cleanupItem("docker", `docker:image:sha256:${id.padEnd(64, "0")}`, size, {
    daysAgo,
    hint: "dockerImage",
    name: name === "<none>" ? `<none> (${id.slice(0, 12)})` : name,
    command: `docker image rm ${name === "<none>" ? id.slice(0, 12) : name}`,
  });

const items: Record<CategoryId, CleanupItem[]> = {
  appCaches: [
    cache("com.spotify.client", 1.4 * GB, 0),
    cache("com.anthropic.claudefordesktop.ShipIt", 1.2 * GB, 5),
    cache("Google", 980 * MB, 0),
    cache("com.microsoft.VSCode.ShipIt", 310 * MB, 25),
    cache("com.apple.Safari", 210 * MB, 1, "appleService"),
    cache("com.tinyspeck.slackmacgap", 180 * MB, 0),
    cache("Firefox", 160 * MB, 1),
    cache("CloudKit", 64 * MB, 2, "appleService"),
  ],
  devCaches: [
    devCache(".cache/huggingface", "Hugging Face", 4.8 * GB, 70, "largeDownloads"),
    devCache("Library/Caches/Homebrew", "Homebrew", 3.2 * GB, 12),
    devCache("Library/pnpm/store", "pnpm（ストア）", 2.0 * GB, 1),
    devCache(".cache/some-tool", undefined, 1.6 * GB, 3, "unknownTool"),
    devCache("Library/Caches/ms-playwright", "Playwright", 820 * MB, 40, "keepsState"),
    devCache(".cargo/registry", "Cargo（レジストリ）", 790 * MB, 4),
    devCache("go/pkg/mod", "Go（モジュール）", 640 * MB, 50, "readOnlyFiles"),
    devCache(".cache/puppeteer", "Puppeteer", 560 * MB, 30),
    devCache(".npm/_cacache", "npm", 420 * MB, 6),
    devCache(".m2/repository", "Maven", 300 * MB, 200, "mayHoldLocalWork"),
    devCache(".cache/uv", "uv", 180 * MB, 2),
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
  downloads: [
    download("Xcode_26.xip", 3.1 * GB, 200, "installer"),
    download("photos-export.zip", 1.4 * GB, 15),
    download("Docker.dmg", 620 * MB, 120, "installer"),
    download("video.mp4.crdownload", 300 * MB, 9, "partialDownload"),
    download("スクリーンショット", 45 * MB, 3),
    download("確定申告2025.pdf", 2 * MB, 280),
  ],
  applications: [
    app("Docker", "com.docker.docker", 1.8 * GB, 140, undefined, [
      ["Application Support/Docker Desktop", 420 * MB],
      ["Caches/com.docker.docker", 96 * MB],
      ["Preferences/com.docker.docker.plist", 4_000],
    ]),
    app("Google Chrome", "com.google.Chrome", 1.6 * GB, 0, "appRunning"),
    app("Blender", "org.blenderfoundation.blender", 920 * MB, 210, undefined, [
      ["Application Support/Blender", 38 * MB],
      ["Saved Application State/org.blenderfoundation.blender.savedState", 120_000],
    ]),
    app("Visual Studio Code", "com.microsoft.VSCode", 900 * MB, 1, "appNeedsAdmin"),
    app("Spotify", "com.spotify.client", 420 * MB, 35, undefined, [
      ["Application Support/Spotify", 1.1 * GB],
      ["Caches/com.spotify.client", 1.4 * GB],
      ["Preferences/com.spotify.client.plist", 8_000],
    ]),
    app("wpsoffice", "com.kingsoft.wpsoffice.mac", 1.2 * GB, 400, "appOtherAccount"),
    app("TablePlus", "com.tinyapp.TablePlus", 180 * MB, 95),
  ],
  docker: [
    cleanupItem("docker", "docker:build-cache", 3.2 * GB, {
      daysAgo: 0,
      name: "build-cache",
      tool: "ビルドキャッシュ",
      command: "docker builder prune --all --force",
    }),
    dockerImage("<none>", "3f2a9c1b7d4e", 1.1 * GB, 200),
    dockerImage("postgres:16.10", "8e1d2c3b4a59", 435 * MB, 120),
    dockerImage("node:22-slim", "5c6d7e8f9a0b", 220 * MB, 30),
    dockerImage("redis:8.2.2", "1a2b3c4d5e6f", 140 * MB, 60),
  ],
  leftovers: [
    cleanupItem(
      "leftovers",
      `${HOME}/Library/Application Support/Google/Chrome/OptGuideOnDeviceModel`,
      4.0 * GB,
      {
        daysAgo: 0,
        hint: "redownloads",
        tool: "Chrome の AI モデル",
      },
    ),
    cleanupItem("leftovers", `${TEMP}/kiro-cli-downloadjRKwrM`, 940 * MB, {
      daysAgo: 6,
      tool: "Kiro CLI（更新の残り）",
    }),
    cleanupItem("leftovers", `${TEMP}/kiro-cli-downloadD7rkN4`, 930 * MB, {
      daysAgo: 5,
      tool: "Kiro CLI（更新の残り）",
    }),
    cleanupItem(
      "leftovers",
      `${HOME}/Library/Application Support/Google/Chrome Beta/OptGuideOnDeviceModel`,
      800 * MB,
      {
        daysAgo: 20,
        hint: "ownerRunning",
        tool: "Chrome Beta の AI モデル",
      },
    ),
    cleanupItem("leftovers", "brew:cleanup", 480 * MB, {
      daysAgo: 0,
      name: "brew cleanup",
      tool: "Homebrew（古いバージョン）",
      command: "brew cleanup",
    }),
  ],
};

const ROOTS: Record<CategoryId, string[]> = {
  appCaches: [`${HOME}/Library/Caches`],
  devCaches: [
    `${HOME}/.npm`,
    `${HOME}/Library/pnpm`,
    `${HOME}/.cargo`,
    `${HOME}/.m2`,
    `${HOME}/go/pkg`,
    `${HOME}/Library/Caches`,
    `${HOME}/.cache`,
  ],
  logs: [`${HOME}/Library/Logs`],
  projectArtifacts: [`${HOME}/Code`],
  downloads: [`${HOME}/Downloads`],
  applications: ["/Applications", `${HOME}/Applications`],
  docker: [],
  leftovers: [TEMP, `${HOME}/Library/Application Support/Google`],
};

function scan(category: CategoryId): CategoryScan {
  if (category === "projectArtifacts") {
    return environment.projectRoots.length === 0
      ? { category, roots: [], items: [], issue: "notConfigured" }
      : { category, roots: environment.projectRoots, items: [...items[category]], issue: null };
  }
  return { category, roots: ROOTS[category], items: [...items[category]], issue: null };
}

function addProjectFolder(): ProjectFolders {
  const next = PICKED_FOLDERS.find((folder) => !environment.projectRoots.includes(folder));
  if (!next) {
    return { folders: environment.projectRoots, refused: [{ path: HOME, reason: "home" }] };
  }
  environment.projectRoots = [...environment.projectRoots, next];
  return { folders: environment.projectRoots, refused: [] };
}

function removeProjectFolder(folder: string): ProjectFolders {
  environment.projectRoots = environment.projectRoots.filter((root) => root !== folder);
  return { folders: environment.projectRoots, refused: [] };
}

/** Removes the items from the demo data; Safari's cache fails so the error banner shows too. */
function clean(ids: readonly string[], mode: DeleteMode, includeRelated: boolean): CleanReport {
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
    if (item && !item.removable) {
      failed.push({ id, reason: "notRemovable", detail: null });
      continue;
    }
    items[category] = items[category].filter((candidate) => candidate.id !== id);
    const related = includeRelated ? (item?.relatedBytes ?? 0) : 0;
    removed.push({ id, sizeBytes: (item?.sizeBytes ?? 0) + related });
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
        return clean(args.ids as string[], args.mode as DeleteMode, args.includeRelated as boolean);
      case "reveal_item":
      case "open_files_and_folders_settings":
        return null;
      case "add_project_folders":
        await sleep(300);
        return addProjectFolder();
      case "remove_project_folder":
        return removeProjectFolder(args.folder as string);
      default:
        throw new Error(`no mock for ${command}`);
    }
  });
}
