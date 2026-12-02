import { describe, expect, it } from "vitest";
import type { CategoryScan, CleanupItem } from "../src/backend/contracts";
import {
  CATEGORY_IDS,
  CATEGORY_INFO,
  dateColumn,
  defaultSort,
  HINT_INFO,
  issueMessage,
  itemTitle,
  refusalMessage,
} from "../src/features/categories";
import { DAY_MS, formatBytes } from "../src/features/format";
import {
  defaultIds,
  emptySelection,
  foundSize,
  idsOlderThan,
  idsWithHint,
  removableItems,
  selectedItems,
  sortItems,
  toggled,
  totalBytes,
  withCategory,
  withoutIds,
} from "../src/features/selection";

function item(path: string, overrides: Partial<CleanupItem> = {}): CleanupItem {
  return {
    id: path,
    category: "appCaches",
    path,
    name: path.slice(path.lastIndexOf("/") + 1),
    project: null,
    tool: null,
    bundleId: null,
    version: null,
    related: [],
    relatedBytes: 0,
    sizeBytes: 1_000,
    fileCount: 1,
    lastModifiedMs: null,
    addedMs: null,
    lastUsedMs: null,
    defaultSelected: true,
    removable: true,
    hint: null,
    command: null,
    ...overrides,
  };
}

describe("apps", () => {
  const now = Date.UTC(2026, 11, 2);
  const apps = [
    item("/Applications/Old.app", {
      category: "applications",
      lastUsedMs: now - 200 * DAY_MS,
    }),
    item("/Applications/OldButRunning.app", {
      category: "applications",
      lastUsedMs: now - 200 * DAY_MS,
      removable: false,
      hint: "appRunning",
    }),
    item("/Applications/Recent.app", { category: "applications", lastUsedMs: now - DAY_MS }),
    item("/Applications/NeverOpened.app", { category: "applications", lastUsedMs: null }),
  ];

  it("picks unused apps among the removable ones only, never the undated", () => {
    const picked = idsOlderThan(removableItems(apps), 90, now, dateColumn("applications").of);
    expect(picked).toEqual(["/Applications/Old.app"]);
  });

  it("names apps without .app", () => {
    expect(itemTitle(apps[0])).toBe("Old");
  });

  it("lets apps that need an administrator be picked, saying Finder asks for the password", () => {
    const store = item("/Applications/Store.app", {
      category: "applications",
      lastUsedMs: now - 200 * DAY_MS,
      hint: "appNeedsAdmin",
    });
    expect(idsOlderThan(removableItems([store]), 90, now, dateColumn("applications").of)).toEqual([
      "/Applications/Store.app",
    ]);
    expect(HINT_INFO.appNeedsAdmin.explanation).toContain("Finder が管理者のパスワードを求めます");
    expect(HINT_INFO.appNeedsAdmin.explanation).toContain("この Mac にないアカウント");
  });
});

describe("selection", () => {
  it("starts from the items the scan preselected", () => {
    const items = [item("/a"), item("/b", { defaultSelected: false })];
    expect([...defaultIds(items)]).toEqual(["/a"]);
  });

  it("toggles within one category only", () => {
    let selection = withCategory(emptySelection(), "logs", ["/l"]);
    selection = toggled(selection, "appCaches", "/a");
    selection = toggled(selection, "logs", "/l");
    expect([...selection.appCaches]).toEqual(["/a"]);
    expect([...selection.logs]).toEqual([]);
  });

  it("drops removed ids from every category", () => {
    const selection = withCategory(
      withCategory(emptySelection(), "appCaches", ["/a", "/b"]),
      "downloads",
      ["/d"],
    );
    const next = withoutIds(selection, new Set(["/a", "/d"]));
    expect([...next.appCaches]).toEqual(["/b"]);
    expect([...next.downloads]).toEqual([]);
  });

  it("sums only what is selected", () => {
    const items = [item("/a", { sizeBytes: 300 }), item("/b", { sizeBytes: 700 })];
    const chosen = selectedItems(items, new Set(["/b"]));
    expect(chosen.map((entry) => entry.id)).toEqual(["/b"]);
    expect(totalBytes(chosen)).toBe(700);
  });
});

describe("idsOlderThan", () => {
  const now = Date.UTC(2026, 11, 2);

  it("picks items whose date is at least the given days old", () => {
    const items = [
      item("/old", { lastModifiedMs: now - 45 * DAY_MS }),
      item("/edge", { lastModifiedMs: now - 30 * DAY_MS }),
      item("/fresh", { lastModifiedMs: now - 2 * DAY_MS }),
      item("/unknown", { lastModifiedMs: null }),
    ];
    expect(idsOlderThan(items, 30, now, dateColumn("projectArtifacts").of)).toEqual([
      "/old",
      "/edge",
    ]);
  });

  it("goes by the date added for downloads, not the modification time", () => {
    const unzippedYesterday = item("/Downloads/old-project", {
      category: "downloads",
      lastModifiedMs: now - 900 * DAY_MS,
      addedMs: now - DAY_MS,
    });
    expect(idsOlderThan([unzippedYesterday], 90, now, dateColumn("downloads").of)).toEqual([]);
  });
});

describe("idsWithHint", () => {
  it("picks items with any of the hints", () => {
    const items = [
      item("/Docker.dmg", { hint: "installer" }),
      item("/video.crdownload", { hint: "partialDownload" }),
      item("/report.pdf"),
    ];
    expect(idsWithHint(items, ["installer", "partialDownload"])).toEqual([
      "/Docker.dmg",
      "/video.crdownload",
    ]);
  });
});

describe("sortItems", () => {
  const items = [
    item("/b", { sizeBytes: 10, lastModifiedMs: 3 }),
    item("/a", { sizeBytes: 30, lastModifiedMs: 1 }),
    item("/c", { sizeBytes: 20, lastModifiedMs: 2 }),
  ];
  const ids = (sorted: CleanupItem[]) => sorted.map((entry) => entry.id);
  const modified = dateColumn("appCaches").of;

  it("sorts by size, largest first", () => {
    expect(ids(sortItems(items, { key: "size", descending: true }, itemTitle, modified))).toEqual([
      "/a",
      "/c",
      "/b",
    ]);
  });

  it("sorts by name and by date", () => {
    expect(ids(sortItems(items, { key: "name", descending: false }, itemTitle, modified))).toEqual([
      "/a",
      "/b",
      "/c",
    ]);
    expect(ids(sortItems(items, { key: "date", descending: true }, itemTitle, modified))).toEqual([
      "/b",
      "/c",
      "/a",
    ]);
  });

  it("does not change the input", () => {
    sortItems(items, { key: "size", descending: false }, itemTitle, modified);
    expect(ids(items)).toEqual(["/b", "/a", "/c"]);
  });

  it("puts items without a date last, whichever way dates go", () => {
    const apps = [
      item("/Unknown.app", { category: "applications", lastUsedMs: null }),
      item("/Recent.app", { category: "applications", lastUsedMs: 300 }),
      item("/Old.app", { category: "applications", lastUsedMs: 100 }),
    ];
    const lastUsed = dateColumn("applications").of;
    expect(ids(sortItems(apps, defaultSort("applications"), itemTitle, lastUsed))).toEqual([
      "/Old.app",
      "/Recent.app",
      "/Unknown.app",
    ]);
    expect(ids(sortItems(apps, { key: "date", descending: true }, itemTitle, lastUsed))).toEqual([
      "/Recent.app",
      "/Old.app",
      "/Unknown.app",
    ]);
  });
});

describe("category order and default sorting", () => {
  it("lists the apps first", () => {
    expect(CATEGORY_IDS[0]).toBe("applications");
  });

  it("sorts apps by last use, the longest unused first, and the rest by size", () => {
    expect(defaultSort("applications")).toEqual({ key: "date", descending: false });
    expect(defaultSort("appCaches")).toEqual({ key: "size", descending: true });
  });
});

describe("itemTitle", () => {
  it("names project artifacts after their project", () => {
    const artifact = item("/Users/me/Code/web/node_modules", {
      category: "projectArtifacts",
      project: "/Users/me/Code/web",
    });
    expect(itemTitle(artifact)).toBe("web");
    expect(itemTitle(item("/Users/me/Library/Caches/com.google.Chrome"))).toBe("com.google.Chrome");
  });

  it("names dev caches after their tool, or their folder when the tool is unknown", () => {
    expect(itemTitle(item("/Users/me/.npm/_cacache", { category: "devCaches", tool: "npm" }))).toBe(
      "npm",
    );
    expect(itemTitle(item("/Users/me/.cache/mystery", { category: "devCaches" }))).toBe("mystery");
  });
});

describe("Docker", () => {
  it("deletes Docker's items for good and moves apps only to the Trash", () => {
    expect(CATEGORY_INFO.docker.modes).toEqual(["permanent"]);
    expect(CATEGORY_INFO.applications.modes).toEqual(["trash"]);
    expect(CATEGORY_INFO.logs.modes).toBeUndefined();
  });

  it("dates images by when they were made", () => {
    expect(dateColumn("docker").label).toBe("作成日");
  });

  it("says when Docker is missing, not running, or answers with an error", () => {
    expect(issueMessage("docker", "toolMissing")).toContain("Docker が見つかりませんでした");
    expect(issueMessage("docker", "notRunning")).toContain("起動していません");
    expect(issueMessage("docker", "toolFailed")).toContain("一覧を読めませんでした");
    expect(issueMessage("docker", "toolFailed")).not.toContain("起動していません");
  });
});

describe("project folders", () => {
  it("asks for them before any are chosen, and names no folder of its own", () => {
    expect(issueMessage("projectArtifacts", "notConfigured")).toContain("まだ選んでいません");
    expect(issueMessage("projectArtifacts", "rootMissing")).toContain("選んだフォルダ");
    expect(issueMessage("projectArtifacts", "rootMissing")).not.toContain("~/Code");
  });

  it("says why a picked folder wasn't added", () => {
    const home = "/Users/me";
    expect(refusalMessage({ path: home, reason: "home" }, home)).toMatch(/^~ はホームフォルダ全体/);
    expect(
      refusalMessage({ path: `${home}/Library/Application Support/Code`, reason: "library" }, home),
    ).toMatch(/^~\/Library\/Application Support\/Code は ~\/Library の中/);
    expect(refusalMessage({ path: "/Applications", reason: "applications" }, home)).toContain(
      "アプリケーションのフォルダ",
    );
    expect(refusalMessage({ path: `${home}/gone`, reason: "notAFolder" }, home)).toContain(
      "~/gone",
    );
  });
});

describe("foundSize", () => {
  const scan = (items: CleanupItem[], issue: CategoryScan["issue"]): CategoryScan => ({
    category: "docker",
    roots: [],
    items,
    issue,
  });

  it("shows a dash before a scan and when the scan couldn't look", () => {
    expect(foundSize(null)).toBe("—");
    expect(foundSize(scan([], "notRunning"))).toBe("—");
  });

  it("shows what was found, even nothing", () => {
    expect(foundSize(scan([], null))).toBe(formatBytes(0));
    expect(foundSize(scan([item("/a", { sizeBytes: 2_000_000 })], null))).toBe(
      formatBytes(2_000_000),
    );
  });
});
