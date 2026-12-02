import { type RefObject, useEffect, useRef, useState } from "react";
import { flushSync } from "react-dom";
import {
  RELEASE_GAP_MS,
  type SwipeDirection,
  type SwipeRelease,
  SwipeTracker,
} from "./swipeGesture";
import { neighbour, type View } from "./useHashView";

/** Dispatched on window by native code when a scroll gesture begins and ends (scroll_phases.rs). */
const SCROLL_PHASE_EVENT = "osouji:scroll-phase";

interface ScrollPhase {
  phase: "began" | "ended";
  /** With "began": whether the trackpad setting "Swipe between pages" is on. */
  swipe?: boolean;
}

/** A swipe under way: which way it goes, from the view on screen to the one it leads to. */
export interface Swipe {
  direction: SwipeDirection;
  from: View;
  target: View;
}

/** The property App.css slides the pages by: 0 where the swipe started, 1 at the other page. */
const PROGRESS = "--swipe-progress";
/** How long the page takes to cross the whole width once the fingers lift. */
const SETTLE_MS_PER_WIDTH = 360;
const SETTLE_MIN_MS = 120;
/** A finished swipe that history doesn't follow within this long springs back. */
const COMMIT_TIMEOUT_MS = 1000;

function easeOutCubic(t: number): number {
  return 1 - (1 - t) ** 3;
}

/**
 * Whether something under the pointer can still scroll sideways the way the swipe goes; then
 * that scrolls instead, as in Safari.
 */
function scrollsSideways(from: EventTarget | null, direction: SwipeDirection): boolean {
  for (
    let element = from instanceof Element ? from : null;
    element;
    element = element.parentElement
  ) {
    if (element.scrollWidth <= element.clientWidth) {
      continue;
    }
    const overflow = getComputedStyle(element).overflowX;
    if (overflow !== "auto" && overflow !== "scroll") {
      continue;
    }
    const room =
      direction === "back"
        ? element.scrollLeft
        : element.scrollWidth - element.clientWidth - element.scrollLeft;
    if (room > 1) {
      return true;
    }
  }
  return false;
}

/**
 * Lets a two-finger swipe anywhere in the window go back and forward through history, the way
 * Safari's does, but sliding only the page area (`area`): the sidebar stays put. Returns the
 * swipe under way, if any, for App to show the page it leads to beside the one on screen;
 * App.css places both by the page area's --swipe-progress. Swipes are off while `enabled` is
 * false.
 */
export function useSwipeNavigation(
  area: RefObject<HTMLElement | null>,
  view: View,
  enabled: boolean,
): Swipe | null {
  const [swipe, setSwipe] = useState<Swipe | null>(null);
  // Read by the listeners, which stay the same for as long as the page area does.
  const latest = useRef({ view, enabled });
  const stop = useRef(() => {});

  useEffect(() => {
    // Anything that changes the view ends a swipe: the swipe itself, when history follows it,
    // or a click on the sidebar while the page was still settling.
    if (latest.current.view !== view || !enabled) {
      stop.current();
    }
    latest.current = { view, enabled };
  }, [view, enabled]);

  useEffect(() => {
    const element = area.current;
    if (!element) {
      return;
    }
    const tracker = new SwipeTracker();
    let active: Swipe | null = null;
    let settling = false;
    let frame = 0;
    let pauseTimer: ReturnType<typeof setTimeout> | undefined;
    let commitTimer: ReturnType<typeof setTimeout> | undefined;

    const setProgress = (progress: number) => {
      element.style.setProperty(PROGRESS, String(progress));
    };

    const finish = () => {
      cancelAnimationFrame(frame);
      clearTimeout(pauseTimer);
      clearTimeout(commitTimer);
      active = null;
      settling = false;
      element.style.removeProperty(PROGRESS);
      setSwipe(null);
    };

    const settle = (release: SwipeRelease) => {
      const swiped = active;
      if (!swiped) {
        return;
      }
      settling = true;
      const width = element.clientWidth || 1;
      const from = Math.min(Math.abs(release.offset) / width, 1);
      const to = release.complete ? 1 : 0;
      const duration = Math.max(SETTLE_MIN_MS, Math.abs(to - from) * SETTLE_MS_PER_WIDTH);
      const start = performance.now();
      const step = (now: number) => {
        const t = Math.min(Math.max((now - start) / duration, 0), 1);
        setProgress(from + (to - from) * easeOutCubic(t));
        if (t < 1) {
          frame = requestAnimationFrame(step);
        } else if (!release.complete) {
          finish();
        } else {
          // The view follows history, and its change ends the swipe (see above).
          commitTimer = setTimeout(finish, COMMIT_TIMEOUT_MS);
          if (swiped.direction === "back") {
            window.history.back();
          } else {
            window.history.forward();
          }
        }
      };
      frame = requestAnimationFrame(step);
    };

    const onWheel = (event: WheelEvent) => {
      const width = element.clientWidth;
      // Trackpads scroll by the pixel; ctrl+wheel is a pinch.
      if (event.deltaMode !== WheelEvent.DOM_DELTA_PIXEL || event.ctrlKey || width === 0) {
        return;
      }
      const allowed = (direction: SwipeDirection) => {
        const { view: current, enabled: on } = latest.current;
        const target = neighbour(window.history.state, direction);
        if (!on || settling || active || !target || target === current) {
          return false;
        }
        if (scrollsSideways(event.target, direction)) {
          return false;
        }
        active = { direction, from: current, target };
        return true;
      };
      const update = tracker.wheel(
        { deltaX: event.deltaX, deltaY: event.deltaY, time: performance.now(), width },
        allowed,
      );
      if (update.kind === "pass") {
        return;
      }
      event.preventDefault();
      if (update.kind === "slide") {
        if (update.started && active) {
          // The page it leads to has to be there before the first frame moves.
          const started = active;
          flushSync(() => setSwipe(started));
        }
        setProgress(Math.abs(update.offset) / width);
      }
      clearTimeout(pauseTimer);
      pauseTimer = setTimeout(() => {
        const release = tracker.pause(performance.now());
        if (release) {
          settle(release);
        }
      }, RELEASE_GAP_MS);
    };

    const onPhase = (event: Event) => {
      const detail = (event as CustomEvent<ScrollPhase | null>).detail;
      const now = performance.now();
      let release: SwipeRelease | null = null;
      if (detail?.phase === "began") {
        release = tracker.began(now, detail.swipe !== false);
      } else if (detail?.phase === "ended") {
        release = tracker.ended(now);
      }
      if (release) {
        settle(release);
      }
    };

    stop.current = () => {
      tracker.cancel();
      finish();
    };
    window.addEventListener("wheel", onWheel, { passive: false });
    window.addEventListener(SCROLL_PHASE_EVENT, onPhase);
    return () => {
      window.removeEventListener("wheel", onWheel);
      window.removeEventListener(SCROLL_PHASE_EVENT, onPhase);
      cancelAnimationFrame(frame);
      clearTimeout(pauseTimer);
      clearTimeout(commitTimer);
      stop.current = () => {};
    };
  }, [area]);

  // The same render that shows another view drops the swipe, so the page never flashes back.
  return swipe && swipe.from === view ? swipe : null;
}
