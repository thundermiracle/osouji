import { useCallback, useEffect, useRef, useState } from "react";
import { backend } from "../backend/client";
import type {
  CategoryId,
  CategoryScan,
  CleanReport,
  CleanupItem,
  DeleteMode,
  EnvironmentInfo,
} from "../backend/contracts";
import { CATEGORY_IDS } from "./categories";
import {
  defaultIds,
  emptySelection,
  type Selection,
  toggled,
  withCategory,
  withoutIds,
} from "./selection";

export interface CategoryState {
  status: "scanning" | "done" | "failed";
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

const SCANNING: CategoryState = { status: "scanning", scan: null, error: null };

/** Scans every category, tracks what's checked, and cleans what the user confirmed. */
export function useCleanup() {
  const [environment, setEnvironment] = useState<EnvironmentInfo | null>(null);
  const [categories, setCategories] = useState<CategoryStates>({
    appCaches: SCANNING,
    logs: SCANNING,
    projectArtifacts: SCANNING,
  });
  const [selection, setSelection] = useState<Selection>(emptySelection);
  const [cleaning, setCleaning] = useState(false);
  const [outcome, setOutcome] = useState<CleanOutcome | null>(null);
  // A newer scan of a category makes the results of an older one stale.
  const scanGenerations = useRef<Record<CategoryId, number>>({
    appCaches: 0,
    logs: 0,
    projectArtifacts: 0,
  });

  const refreshEnvironment = useCallback(async () => {
    try {
      setEnvironment(await backend.getEnvironment());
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
      void scanCategory(category);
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
    async (items: readonly CleanupItem[], mode: DeleteMode) => {
      setCleaning(true);
      setOutcome(null);
      const byId = new Map(items.map((item) => [item.id, item]));
      try {
        const report = await backend.cleanItems(
          items.map((item) => item.id),
          mode,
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
