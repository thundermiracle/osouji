/**
 * Two-finger swipes between pages, read from the page's wheel events: whether a scroll gesture
 * is a swipe, how far the page follows it, and whether letting go finishes it. Wheel events
 * don't say when the fingers lift, so in the app native code reports when a scroll gesture
 * begins and ends (interface/scroll_phases.rs). In a plain browser, which has no such word,
 * a pause in the wheel events counts as letting go.
 */

/** back: to the page before, the way the browser's Back goes; forward: the other way. */
export type SwipeDirection = "back" | "forward";

/** Wheel travel (px) along x before a gesture counts as a swipe, as in WebKit's own swipe. */
const START_DISTANCE = 15;
/** A gesture that drifts this far along y for each px along x is a scroll, not a swipe. */
const MAX_DRIFT = 0.5;
/** A pause between wheel events this long ends a gesture, its momentum included. */
const GESTURE_GAP_MS = 200;
/** With no word from native code, a pause this long while swiping counts as letting go. */
export const RELEASE_GAP_MS = 120;
/** How far apart a gesture's first wheel event and native code's "began" for it may arrive. */
const BEGAN_TOLERANCE_MS = 100;
/** The last stretch of a swipe its speed at release is measured over. */
const VELOCITY_WINDOW_MS = 80;
/** Letting go finishes a swipe if the page, kept at its speed, would be past halfway by then. */
const PROJECTION_MS = 200;

export interface WheelInput {
  /** As in WheelEvent, in px: a positive deltaX scrolls right, so it moves the page left. */
  deltaX: number;
  deltaY: number;
  /** In ms, on the clock native code's reports are timed on. */
  time: number;
  /** Width of the page area: how far the page can slide. */
  width: number;
}

export type SwipeUpdate =
  /** Not a swipe: the event scrolls as usual. */
  | { kind: "pass" }
  /** May still become a swipe: the event shouldn't scroll anything. */
  | { kind: "hold" }
  /**
   * The page follows the swipe, `offset` px to the right (left when negative). `started` is
   * set on the event that made the gesture a swipe.
   */
  | { kind: "slide"; direction: SwipeDirection; offset: number; started: boolean };

export interface SwipeRelease {
  direction: SwipeDirection;
  /** Where the page was let go, in px to the right. */
  offset: number;
  /** px per ms, to the right. */
  velocity: number;
  /** Whether the page goes on to the other page; otherwise it springs back. */
  complete: boolean;
}

interface Sample {
  time: number;
  offset: number;
}

type Stage =
  /** Between gestures. */
  | { kind: "idle" }
  /** A gesture that hasn't yet gone far enough to tell whether it's a swipe. */
  | { kind: "pending"; startedAt: number; dx: number; dy: number; began: boolean }
  /** A swipe the page follows. */
  | {
      kind: "sliding";
      direction: SwipeDirection;
      startedAt: number;
      began: boolean;
      width: number;
      /** How far the wheel events have moved the page, before it's kept within the area. */
      travel: number;
      offset: number;
      samples: Sample[];
    }
  /** The rest of a gesture that isn't a swipe, or the momentum after one was let go. */
  | { kind: "ignoring" };

const PASS: SwipeUpdate = { kind: "pass" };
const HOLD: SwipeUpdate = { kind: "hold" };

function clampOffset(direction: SwipeDirection, travel: number, width: number): number {
  return direction === "back"
    ? Math.min(Math.max(travel, 0), width)
    : Math.max(Math.min(travel, 0), -width);
}

export class SwipeTracker {
  private stage: Stage = { kind: "idle" };
  /** Set once native code has reported a phase: then only its "ended" lets go of a swipe. */
  private native = false;
  private lastWheelAt = Number.NEGATIVE_INFINITY;
  private lastBegan: { time: number; swipe: boolean } | null = null;

  get sliding(): boolean {
    return this.stage.kind === "sliding";
  }

  /**
   * Takes a wheel event. `allowed` says whether the page may be swiped that way; it's asked
   * once, when the gesture turns out to be a swipe.
   */
  wheel(input: WheelInput, allowed: (direction: SwipeDirection) => boolean): SwipeUpdate {
    const gap = input.time - this.lastWheelAt;
    this.lastWheelAt = input.time;
    // A pause ends what's left of a gesture that isn't a swipe, momentum and all. Natively a
    // "began" usually comes first, and a gesture that hasn't decided yet may pause while the
    // fingers rest; a sliding page waits for the fingers to lift.
    const stage = this.stage;
    if (
      gap >= GESTURE_GAP_MS &&
      (stage.kind === "ignoring" || (stage.kind === "pending" && !this.native))
    ) {
      this.stage = { kind: "idle" };
    }
    if (this.stage.kind === "idle") {
      this.stage = {
        kind: "pending",
        startedAt: input.time,
        dx: 0,
        dy: 0,
        began:
          this.lastBegan !== null &&
          Math.abs(input.time - this.lastBegan.time) <= BEGAN_TOLERANCE_MS,
      };
    }
    switch (this.stage.kind) {
      case "pending":
        return this.decide(this.stage, input, allowed);
      case "sliding":
        return this.follow(this.stage, input);
      default:
        return PASS;
    }
  }

  /** Native code: fingers started scrolling. `swipe` is the "Swipe between pages" setting. */
  began(time: number, swipe: boolean): SwipeRelease | null {
    this.native = true;
    this.lastBegan = { time, swipe };
    const stage = this.stage;
    if (
      (stage.kind === "pending" || stage.kind === "sliding") &&
      time - stage.startedAt <= BEGAN_TOLERANCE_MS
    ) {
      // The gesture's first wheel events got here before its "began".
      stage.began = true;
      if (stage.kind === "sliding" && !swipe) {
        return this.letGo(stage, time, false);
      }
      return null;
    }
    // A new gesture. A page still sliding missed its "ended", so it springs back.
    const release = stage.kind === "sliding" ? this.letGo(stage, time, false) : null;
    this.stage = { kind: "idle" };
    return release;
  }

  /** Native code: the fingers lifted. */
  ended(time: number): SwipeRelease | null {
    this.native = true;
    const stage = this.stage;
    if (stage.kind === "sliding") {
      return this.letGo(stage, time);
    }
    if (stage.kind === "pending") {
      // Momentum may follow; it isn't a new gesture.
      this.stage = { kind: "ignoring" };
    }
    return null;
  }

  /** A timer's: no wheel events for RELEASE_GAP_MS, which without native code means let go. */
  pause(time: number): SwipeRelease | null {
    const stage = this.stage;
    if (this.native || stage.kind !== "sliding" || time - this.lastWheelAt < RELEASE_GAP_MS) {
      return null;
    }
    return this.letGo(stage, time);
  }

  /** Drops the gesture under way, if any; what's left of it is ignored. */
  cancel(): void {
    if (this.stage.kind !== "idle") {
      this.stage = { kind: "ignoring" };
    }
  }

  private decide(
    stage: Extract<Stage, { kind: "pending" }>,
    input: WheelInput,
    allowed: (direction: SwipeDirection) => boolean,
  ): SwipeUpdate {
    stage.dx += input.deltaX;
    stage.dy += input.deltaY;
    const dx = Math.abs(stage.dx);
    if (dx === 0 && stage.dy === 0) {
      return HOLD;
    }
    if (Math.abs(stage.dy) >= MAX_DRIFT * dx) {
      this.stage = { kind: "ignoring" };
      return PASS;
    }
    if (dx < START_DISTANCE) {
      return HOLD;
    }
    if (this.native && !stage.began) {
      // Only trackpad gestures have a "began"; a mouse's tilt wheel never does. Its "began"
      // may still be on the way, though.
      if (input.time - stage.startedAt <= BEGAN_TOLERANCE_MS) {
        return HOLD;
      }
      this.stage = { kind: "ignoring" };
      return PASS;
    }
    // Scrolling left goes back, as in WebKit: with natural scrolling the page follows the
    // fingers to the right.
    const direction: SwipeDirection = stage.dx < 0 ? "back" : "forward";
    const swipeOn = !this.native || (this.lastBegan?.swipe ?? true);
    if (!swipeOn || !allowed(direction)) {
      this.stage = { kind: "ignoring" };
      return PASS;
    }
    const travel = -stage.dx;
    const offset = clampOffset(direction, travel, input.width);
    this.stage = {
      kind: "sliding",
      direction,
      startedAt: stage.startedAt,
      began: stage.began,
      width: input.width,
      travel,
      offset,
      samples: [{ time: input.time, offset }],
    };
    return { kind: "slide", direction, offset, started: true };
  }

  private follow(stage: Extract<Stage, { kind: "sliding" }>, input: WheelInput): SwipeUpdate {
    stage.travel -= input.deltaX;
    stage.offset = clampOffset(stage.direction, stage.travel, stage.width);
    stage.samples.push({ time: input.time, offset: stage.offset });
    stage.samples = stage.samples.filter(
      (sample) => input.time - sample.time <= VELOCITY_WINDOW_MS,
    );
    return { kind: "slide", direction: stage.direction, offset: stage.offset, started: false };
  }

  private letGo(
    stage: Extract<Stage, { kind: "sliding" }>,
    time: number,
    mayComplete = true,
  ): SwipeRelease {
    this.stage = { kind: "ignoring" };
    const recent = stage.samples.filter((sample) => time - sample.time <= VELOCITY_WINDOW_MS);
    const first = recent[0];
    const last = recent.at(-1);
    const velocity =
      first && last && last.time > first.time
        ? (last.offset - first.offset) / (last.time - first.time)
        : 0;
    const projected = stage.offset + velocity * PROJECTION_MS;
    const half = stage.width / 2;
    const past = stage.direction === "back" ? projected > half : projected < -half;
    return {
      direction: stage.direction,
      offset: stage.offset,
      velocity,
      complete: mayComplete && past,
    };
  }
}
