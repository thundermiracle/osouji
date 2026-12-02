import { flushSync } from "react-dom";
import type { View } from "./useHashView";

/** forward: into a category; back: out to the overview; lateral: between categories. */
export type Direction = "forward" | "back" | "lateral";

function depth(view: View): number {
  return view === "overview" ? 0 : 1;
}

export function directionBetween(from: View, to: View): Direction {
  const change = depth(to) - depth(from);
  if (change > 0) {
    return "forward";
  }
  if (change < 0) {
    return "back";
  }
  return "lateral";
}

// Bumped by every transition, so one that ends after a newer one started leaves its direction be.
let latest = 0;

/**
 * Applies `update`, animating the page area (`view-transition-name: page`) in `direction` with
 * the View Transitions API; App.css has the keyframes. Without the API, or when the user asks
 * for reduced motion, the update just happens.
 */
export function transitionPage(direction: Direction, update: () => void): void {
  const reducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  if (!("startViewTransition" in document) || reducedMotion) {
    update();
    return;
  }
  const root = document.documentElement;
  latest += 1;
  const token = latest;
  root.dataset.pageTransition = direction;
  const transition = document.startViewTransition(() => flushSync(update));
  transition.finished
    .catch(() => {
      // A failed update was already reported where it threw.
    })
    .finally(() => {
      if (token === latest) {
        delete root.dataset.pageTransition;
      }
    });
}
