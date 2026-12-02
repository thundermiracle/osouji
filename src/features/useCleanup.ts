import { useCallback, useEffect, useRef, useState } from "react";
import { backend } from "../backend/client";
import type {
  CategoryId,
  CategoryScan,
  CleanReport,
  CleanupItem,
  DeleteMode,
  EnvironmentInfo,
  ProjectFolders,
  RefusedFolder,
} from "../backend/contracts";
import { CATEGORY_IDS, CATEGORY_INFO } from "./categories";
import { rememberScanAtLaunch, scansAtLaunch } from "./onDemandScans";
import {
  defaultIds,
  emptySelection,
  type Selection,
  toggled,
  withCategory,
  withoutIds,
} from "./selection";

export interface CategoryState {
  /** "idle" means not scanned yet: the category waits for the user to ask. */
  status: "idle" | "scanning" | "done" | "failed";
  scan: CategoryScan | null;
  error: string | null;
}

export type CategoryStates = Record<CategoryId, CategoryState>;

export interface CleanOutcome {
  mode: DeleteMode;
  report: CleanReport;
  /** The items as they were when cleaning started, to name the ones that failed. */
  items: ReadonlyMap<string, CleanupItem>;
}

/** Whether a category is scanned without being asked: macOS-guarded ones only once that worked. */
function scansUnasked(category: CategoryId): boolean {
  return !CATEGORY_INFO[category].onDemand || scansAtLaunch(category);
}

function initialStates(): CategoryStates {
  return Object.fromEntries(
    CATEGORY_IDS.map((category) => [
      category,
      { status: scansUnasked(category) ? "scanning" : "idle", scan: null, error: null },
    ]),
  ) as CategoryStates;
}

/** Scans the categories, tracks what's checked, and cleans what the user confirmed. */
export function useCleanup() {
  const [environment, setEnvironment] = useState<EnvironmentInfo | null>(null);
  const [categories, setCategories] = useState<CategoryStates>(initialStates);
  const [selection, setSelection] = useState<Selection>(emptySelection);
  const [cleaning, setCleaning] = useState(false);
  const [outcome, setOutcome] = useState<CleanOutcome | null>(null);
  // A newer scan of a category makes the results of an older one stale.
  const scanGenerations = useRef(
    Object.fromEntries(CATEGORY_IDS.map((category) => [category, 0])) as Record<CategoryId, number>,
  );
  // Read inside scanCategory without making it change whenever the environment does.
  const environmentRef = useRef<EnvironmentInfo | null>(null);

  const refreshEnvironment = useCallback(async () => {
    try {
      const next = await backend.getEnvironment();
      environmentRef.current = next;
      setEnvironment(next);
    } catch (error) {
      console.error("get_environment failed", error);
    }
  }, []);

  const scanCategory = useCallback(async (category: CategoryId) => {
    scanGenerations.current[category] += 1;
    const generation = scanGenerations.current[category];
    setCategories((previous) => ({
      ...previous,
      [category]: { ...previous[category], status: "scanning", error: null },
    }));
    try {
      const scan = await backend.scanCategory(category);
      if (generation !== scanGenerations.current[category]) {
        return;
      }
      // A scan of a test folder says nothing about whether macOS lets the real one be read, and
      // the test shares this storage with the real app.
      if (CATEGORY_INFO[category].onDemand && environmentRef.current?.fixtureMode === false) {
        rememberScanAtLaunch(category, scan.issue !== "permissionDenied");
      }
      setCategories((previous) => ({
        ...previous,
        [category]: { status: "done", scan, error: null },
      }));
      setSelection((previous) => withCategory(previous, category, defaultIds(scan.items)));
    } catch (error) {
      if (generation !== scanGenerations.current[category]) {
        return;
      }
      setCategories((previous) => ({
        ...previous,
        [category]: { status: "failed", scan: null, error: String(error) },
      }));
    }
  }, []);

  const scanAll = useCallback(() => {
    setOutcome(null);
    void refreshEnvironment();
    for (const category of CATEGORY_IDS) {
      if (scansUnasked(category)) {
        void scanCategory(category);
      }
    }
  }, [refreshEnvironment, scanCategory]);

  useEffect(() => {
    scanAll();
  }, [scanAll]);

  const toggle = useCallback((category: CategoryId, id: string) => {
    setSelection((previous) => toggled(previous, category, id));
  }, []);

  const select = useCallback((category: CategoryId, ids: Iterable<string>) => {
    setSelection((previous) => withCategory(previous, category, ids));
  }, []);

  const clean = useCallback(
    async (items: readonly CleanupItem[], mode: DeleteMode, includeRelated: boolean) => {
      setCleaning(true);
      setOutcome(null);
      const byId = new Map(items.map((item) => [item.id, item]));
      try {
        const report = await backend.cleanItems(
          items.map((item) => item.id),
          mode,
          includeRelated,
        );
        const removed = new Set(report.removed.map((item) => item.id));
        setCategories((previous) => withoutItems(previous, removed));
        setSelection((previous) => withoutIds(previous, removed));
        setOutcome({ mode, report, items: byId });
        void refreshEnvironment();
      } catch (error) {
        const failed = items.map((item) => ({
          id: item.id,
          reason: "failed" as const,
          detail: String(error),
        }));
        setOutcome({ mode, report: { removed: [], failed }, items: byId });
      } finally {
        setCleaning(false);
      }
    },
    [refreshEnvironment],
  );

  const dismissOutcome = useCallback(() => setOutcome(null), []);

  /** Changes the project folders, then searches them again; says which picked ones weren't added. */
  const changeProjectFolders = useCallback(
    async (change: () => Promise<ProjectFolders>): Promise<RefusedFolder[]> => {
      const { folders, refused } = await change();
      const current = environmentRef.current;
      // When every folder picked was refused, nothing changed and nothing needs scanning again.
      if (current?.projectRoots.join("\n") !== folders.join("\n")) {
        environmentRef.current = current && { ...current, projectRoots: folders };
        setEnvironment(environmentRef.current);
        void scanCategory("projectArtifacts");
      }
      return refused;
    },
    [scanCategory],
  );

  const addProjectFolders = useCallback(
    () => changeProjectFolders(backend.addProjectFolders),
    [changeProjectFolders],
  );

  const removeProjectFolder = useCallback(
    (folder: string) => changeProjectFolders(() => backend.removeProjectFolder(folder)),
    [changeProjectFolders],
  );

  return {
    environment,
    categories,
    selection,
    cleaning,
    outcome,
    scanAll,
    scanCategory,
    toggle,
    select,
    clean,
    dismissOutcome,
    addProjectFolders,
    removeProjectFolder,
  };
}

function withoutItems(states: CategoryStates, removed: ReadonlySet<string>): CategoryStates {
  const next = { ...states };
  for (const category of CATEGORY_IDS) {
    const { scan } = states[category];
    if (scan) {
      next[category] = {
        ...states[category],
        scan: { ...scan, items: scan.items.filter((item) => !removed.has(item.id)) },
      };
    }
  }
  return next;
}
