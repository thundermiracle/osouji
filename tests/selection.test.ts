import { describe, expect, it } from "vitest";
import type { CleanupItem } from "../src/backend/contracts";
import { itemTitle } from "../src/features/categories";
import { DAY_MS } from "../src/features/format";
import {
  defaultIds,
  emptySelection,
  idsUntouchedFor,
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
    sizeBytes: 1_000,
    fileCount: 1,
    lastModifiedMs: null,
    defaultSelected: true,
    hint: null,
    ...overrides,
  };
}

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
      "logs",
      ["/l"],
    );
    const next = withoutIds(selection, new Set(["/a", "/l"]));
    expect([...next.appCaches]).toEqual(["/b"]);
    expect([...next.logs]).toEqual([]);
  });

  it("sums only what is selected", () => {
    const items = [item("/a", { sizeBytes: 300 }), item("/b", { sizeBytes: 700 })];
    const chosen = selectedItems(items, new Set(["/b"]));
    expect(chosen.map((entry) => entry.id)).toEqual(["/b"]);
    expect(totalBytes(chosen)).toBe(700);
  });
});

describe("idsUntouchedFor", () => {
  it("picks items unchanged for at least the given days", () => {
    const now = Date.UTC(2026, 11, 2);
    const items = [
      item("/old", { lastModifiedMs: now - 45 * DAY_MS }),
      item("/edge", { lastModifiedMs: now - 30 * DAY_MS }),
      item("/fresh", { lastModifiedMs: now - 2 * DAY_MS }),
      item("/unknown", { lastModifiedMs: null }),
    ];
    expect(idsUntouchedFor(items, 30, now)).toEqual(["/old", "/edge"]);
  });
});

describe("sortItems", () => {
  const items = [
    item("/b", { sizeBytes: 10, lastModifiedMs: 3 }),
    item("/a", { sizeBytes: 30, lastModifiedMs: 1 }),
    item("/c", { sizeBytes: 20, lastModifiedMs: 2 }),
  ];
  const ids = (sorted: CleanupItem[]) => sorted.map((entry) => entry.id);

  it("sorts by size, largest first", () => {
    expect(ids(sortItems(items, { key: "size", descending: true }, itemTitle))).toEqual([
      "/a",
      "/c",
      "/b",
    ]);
  });

  it("sorts by name and by date", () => {
    expect(ids(sortItems(items, { key: "name", descending: false }, itemTitle))).toEqual([
      "/a",
      "/b",
      "/c",
    ]);
    expect(ids(sortItems(items, { key: "modified", descending: true }, itemTitle))).toEqual([
      "/b",
      "/c",
      "/a",
    ]);
  });

  it("does not change the input", () => {
    sortItems(items, { key: "size", descending: false }, itemTitle);
    expect(ids(items)).toEqual(["/b", "/a", "/c"]);
  });
});

describe("itemTitle", () => {
  it("names project artifacts after their project", () => {
    const artifact = item("/Users/me/Code/web/node_modules", {
      category: "projectArtifacts",
      project: "/Users/me/Code/web",
    });
    expect(itemTitle(artifact)).toBe("web");
    expect(itemTitle(item("/Users/me/Library/Caches/Homebrew"))).toBe("Homebrew");
  });
});
