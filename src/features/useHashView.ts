import { useCallback, useEffect, useState } from "react";
import type { CategoryId } from "../backend/contracts";
import { CATEGORY_IDS } from "./categories";

/** The overview, or one category's list. Kept in the URL hash so a reload stays put. */
export type View = "overview" | CategoryId;

function parse(hash: string): View {
  const value = hash.replace(/^#/, "");
  return CATEGORY_IDS.find((id) => id === value) ?? "overview";
}

export function useHashView(): [View, (view: View) => void] {
  const [view, setView] = useState<View>(() => parse(window.location.hash));

  useEffect(() => {
    const onHashChange = () => setView(parse(window.location.hash));
    window.addEventListener("hashchange", onHashChange);
    return () => window.removeEventListener("hashchange", onHashChange);
  }, []);

  const navigate = useCallback((next: View) => {
    window.location.hash = next;
    setView(next);
  }, []);

  return [view, navigate];
}
