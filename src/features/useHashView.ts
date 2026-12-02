import { useCallback, useEffect, useRef, useState } from "react";
import type { CategoryId } from "../backend/contracts";
import { CATEGORY_IDS } from "./categories";
import { directionBetween, transitionPage } from "./pageTransition";
import type { SwipeDirection } from "./swipeGesture";

/** The overview, or one category's list. Kept in the URL hash so a reload stays put. */
export type View = "overview" | CategoryId;

/**
 * What this app keeps in a history entry: the views on either side of it, which the History
 * API won't tell. A two-finger swipe shows the one it leads to while the fingers move.
 */
interface Entry {
  /** The view this one was opened from: one step back. */
  from?: View;
  /** The view last opened from this one: one step forward, once the user has gone back. */
  forward?: View;
}

function isView(value: unknown): value is View {
  return value === "overview" || CATEGORY_IDS.some((id) => id === value);
}

/** The view one step back or forward from the history entry whose state is `state`. */
export function neighbour(state: unknown, direction: SwipeDirection): View | null {
  if (typeof state !== "object" || state === null) {
    return null;
  }
  const view = (state as Entry)[direction === "back" ? "from" : "forward"];
  return isView(view) ? view : null;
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
 * opened is a history entry, so the browser's Back and a two-finger swipe (useSwipeNavigation)
 * move between them. Opening and going back slide the page; a swipe slides it itself, as the
 * fingers move, and then steps through history without another animation.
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
    // Pushing a new entry drops any that were ahead of this one, so `next` is now forward.
    const here: Entry = { ...(window.history.state as Entry | null), forward: next };
    window.history.replaceState(here, "");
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
