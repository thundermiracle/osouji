import type { CategoryId, CategoryScan, CleanupItem, ItemHint } from "../backend/contracts";
import { DAY_MS, formatBytes } from "./format";

/** The checked item ids of each category. */
export type Selection = Readonly<Record<CategoryId, ReadonlySet<string>>>;

export function emptySelection(): Selection {
  return {
    appCaches: new Set(),
    devCaches: new Set(),
    logs: new Set(),
    projectArtifacts: new Set(),
    downloads: new Set(),
    applications: new Set(),
    docker: new Set(),
    leftovers: new Set(),
  };
}

/** The ids a fresh scan starts with checked. */
export function defaultIds(items: readonly CleanupItem[]): Set<string> {
  return new Set(items.filter((item) => item.defaultSelected).map((item) => item.id));
}

/** The items that can be checked at all; a running app, say, can't. */
export function removableItems(items: readonly CleanupItem[]): CleanupItem[] {
  return items.filter((item) => item.removable);
}

export function withCategory(
  selection: Selection,
  category: CategoryId,
  ids: Iterable<string>,
): Selection {
  return { ...selection, [category]: new Set(ids) };
}

export function toggled(selection: Selection, category: CategoryId, id: string): Selection {
  const next = new Set(selection[category]);
  if (next.has(id)) {
    next.delete(id);
  } else {
    next.add(id);
  }
  return { ...selection, [category]: next };
}

export function withoutIds(selection: Selection, ids: ReadonlySet<string>): Selection {
  const next = { ...selection };
  for (const category of Object.keys(selection) as CategoryId[]) {
    next[category] = new Set([...selection[category]].filter((id) => !ids.has(id)));
  }
  return next;
}

/** Ids of the items whose date, as `dateOf` reads it, is at least `days` days old. */
export function idsOlderThan(
  items: readonly CleanupItem[],
  days: number,
  now: number,
  dateOf: (item: CleanupItem) => number | null,
): string[] {
  return items
    .filter((item) => {
      const date = dateOf(item);
      return date !== null && now - date >= days * DAY_MS;
    })
    .map((item) => item.id);
}

export function idsWithHint(items: readonly CleanupItem[], hints: readonly ItemHint[]): string[] {
  return items
    .filter((item) => item.hint !== null && hints.includes(item.hint))
    .map((item) => item.id);
}

/**
 * What a category's scan found, as its size shows: "—" before a scan, and also when the scan
 * couldn't look (Docker not running, say), so that doesn't read as "nothing to clean".
 */
export function foundSize(scan: CategoryScan | null): string {
  if (!scan || (scan.issue && scan.items.length === 0)) {
    return "—";
  }
  return formatBytes(totalBytes(scan.items));
}

export function totalBytes(items: readonly CleanupItem[]): number {
  return items.reduce((sum, item) => sum + item.sizeBytes, 0);
}

export function selectedItems(
  items: readonly CleanupItem[],
  selected: ReadonlySet<string>,
): CleanupItem[] {
  return items.filter((item) => selected.has(item.id));
}

export type SortKey = "name" | "date" | "size";

export interface SortOrder {
  key: SortKey;
  descending: boolean;
}

/** Sorts a copy of `items`. Items without a date come last whichever way dates are sorted. */
export function sortItems(
  items: readonly CleanupItem[],
  order: SortOrder,
  titleOf: (item: CleanupItem) => string,
  dateOf: (item: CleanupItem) => number | null,
): CleanupItem[] {
  const direction = order.descending ? -1 : 1;
  const compare = (a: CleanupItem, b: CleanupItem): number => {
    switch (order.key) {
      case "name":
        return (
          direction * (titleOf(a).localeCompare(titleOf(b), "ja") || a.path.localeCompare(b.path))
        );
      case "date": {
        const first = dateOf(a);
        const second = dateOf(b);
        if (first === null || second === null) {
          return Number(first === null) - Number(second === null);
        }
        return direction * (first - second);
      }
      case "size":
        return direction * (a.sizeBytes - b.sizeBytes);
    }
  };
  return [...items].sort(compare);
}
