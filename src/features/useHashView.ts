import { useCallback, useEffect, useRef, useState } from "react";
import type { CategoryId } from "../backend/contracts";
import { CATEGORY_IDS } from "./categories";
import { directionBetween, transitionPage } from "./pageTransition";

/** The overview, or one category's list. Kept in the URL hash so a reload stays put. */
export type View = "overview" | CategoryId;

/** What each history entry this app pushes remembers: the view it was opened from. */
interface Entry {
  from: View;
}

function parse(hash: string): View {
  const value = hash.replace(/^#/, "");
  return CATEGORY_IDS.find((id) => id === value) ?? "overview";
}

function currentView(): View {
  return parse(window.location.hash);
}

/**
 * The view on screen, a way to open another one, and a way back to the overview. Every view
 * opened is a history entry, so the browser's Back and the window's two-finger swipe move
 * between them. Opening and going back slide the page; a swipe is left to WebKit, which
 * already animates it.
 */
export function useHashView(): [View, (view: View) => void, () => void] {
  const [view, setView] = useState<View>(currentView);
  // Set just before this app steps back in history, so that step slides like the back button.
  const animateNextStep = useRef(false);

  useEffect(() => {
    // Neighbouring entries never share a hash, so every step through history changes it.
    const onHashChange = () => {
      const next = currentView();
      if (animateNextStep.current) {
        animateNextStep.current = false;
        transitionPage("back", () => setView(next));
      } else {
        setView(next);
      }
    };
    window.addEventListener("hashchange", onHashChange);
    return () => window.removeEventListener("hashchange", onHashChange);
  }, []);

  const navigate = useCallback((next: View) => {
    const from = currentView();
    if (next === from) {
      return;
    }
    // Pushed while the current view is still on screen, which is what WebKit snapshots for a
    // later swipe back.
    window.history.pushState({ from } satisfies Entry, "", `#${next}`);
    transitionPage(directionBetween(from, next), () => setView(next));
  }, []);

  /**
   * Goes back to the overview. When that's where this view was opened from, it steps back in
   * history like a swipe would, so swiping forward reopens the view.
   */
  const backToOverview = useCallback(() => {
    const entry = window.history.state as Entry | null;
    if (entry?.from === "overview") {
      animateNextStep.current = true;
      window.history.back();
    } else {
      navigate("overview");
    }
  }, [navigate]);

  return [view, navigate, backToOverview];
}
