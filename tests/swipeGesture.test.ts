import { describe, expect, it } from "vitest";
import {
  RELEASE_GAP_MS,
  type SwipeDirection,
  SwipeTracker,
  type SwipeUpdate,
} from "../src/features/swipeGesture";
import { neighbour } from "../src/features/useHashView";

const WIDTH = 800;
const anyWay = () => true;

/** Feeds wheel events `step` ms apart from `start`; returns every update. */
function feed(
  tracker: SwipeTracker,
  deltaXs: number[],
  start: number,
  options: {
    deltaY?: number;
    step?: number;
    allowed?: (direction: SwipeDirection) => boolean;
  } = {},
): SwipeUpdate[] {
  const { deltaY = 0, step = 10, allowed = anyWay } = options;
  return deltaXs.map((deltaX, index) =>
    tracker.wheel({ deltaX, deltaY, time: start + index * step, width: WIDTH }, allowed),
  );
}

/** Sideways deltas that move the page right by `total` px, `each` px at a time. */
function rightBy(total: number, each = 20): number[] {
  return Array.from({ length: Math.ceil(total / each) }, () => -each);
}

describe("SwipeTracker", () => {
  it("becomes a swipe once a sideways gesture has gone 15px, scrolling left going back", () => {
    const tracker = new SwipeTracker();
    const updates = feed(tracker, [-5, -5, -6, -100], 0);
    expect(updates.slice(0, 2)).toEqual([{ kind: "hold" }, { kind: "hold" }]);
    expect(updates[2]).toEqual({ kind: "slide", direction: "back", offset: 16, started: true });
    expect(updates[3]).toEqual({ kind: "slide", direction: "back", offset: 116, started: false });
  });

  it("goes forward the other way, sliding the page left no further than its width", () => {
    const tracker = new SwipeTracker();
    expect(feed(tracker, [20, 2000], 0)).toEqual([
      { kind: "slide", direction: "forward", offset: -20, started: true },
      { kind: "slide", direction: "forward", offset: -WIDTH, started: false },
    ]);
  });

  it("leaves a scroll alone, even if it turns sideways later", () => {
    const tracker = new SwipeTracker();
    expect(feed(tracker, [0], 0, { deltaY: 10 })).toEqual([{ kind: "pass" }]);
    expect(feed(tracker, [-50, -50], 10)).toEqual([{ kind: "pass" }, { kind: "pass" }]);
  });

  it("treats a gesture that drifts too far up or down as a scroll", () => {
    const tracker = new SwipeTracker();
    expect(feed(tracker, [-10], 0, { deltaY: 5 })).toEqual([{ kind: "pass" }]);
  });

  it("lets the gesture scroll when the page can't go that way", () => {
    const tracker = new SwipeTracker();
    const asked: SwipeDirection[] = [];
    const allowed = (direction: SwipeDirection) => {
      asked.push(direction);
      return false;
    };
    expect(feed(tracker, [-10, -10, -10], 0, { allowed }).map((update) => update.kind)).toEqual([
      "hold",
      "pass",
      "pass",
    ]);
    expect(asked).toEqual(["back"]);
  });

  it("starts a new gesture after a pause", () => {
    const tracker = new SwipeTracker();
    feed(tracker, [0], 0, { deltaY: 10 });
    expect(feed(tracker, [-20], 300)[0]).toMatchObject({ kind: "slide", started: true });
  });

  describe("in a browser, where nothing says when the fingers lift", () => {
    it("lets go after a pause, going on past halfway and springing back short of it", () => {
      const far = new SwipeTracker();
      feed(far, rightBy(500), 0);
      expect(far.pause(240 + RELEASE_GAP_MS - 1)).toBeNull();
      expect(far.pause(240 + RELEASE_GAP_MS)).toMatchObject({
        direction: "back",
        offset: 500,
        complete: true,
      });

      const near = new SwipeTracker();
      feed(near, rightBy(300), 0);
      expect(near.pause(140 + RELEASE_GAP_MS)).toMatchObject({ offset: 300, complete: false });
    });
  });

  describe("in the app, where native code says when the fingers start and lift", () => {
    it("lets go when they lift, not when the page rests under resting fingers", () => {
      const tracker = new SwipeTracker();
      tracker.began(0, true);
      feed(tracker, rightBy(500), 1);
      expect(tracker.pause(5000)).toBeNull();
      expect(tracker.sliding).toBe(true);
      expect(tracker.ended(5000)).toMatchObject({ offset: 500, velocity: 0, complete: true });
    });

    it("goes on after a quick flick short of halfway, and not after a slow drag", () => {
      const flick = new SwipeTracker();
      flick.began(0, true);
      feed(flick, rightBy(240, 30), 1);
      const flung = flick.ended(71);
      expect(flung?.offset).toBe(240);
      expect(flung?.velocity).toBeCloseTo(3);
      expect(flung?.complete).toBe(true);

      const drag = new SwipeTracker();
      drag.began(0, true);
      feed(drag, rightBy(300), 1);
      expect(drag.ended(400)).toMatchObject({ offset: 300, complete: false });
    });

    it("ignores the momentum after the fingers lift, until the next gesture", () => {
      const tracker = new SwipeTracker();
      tracker.began(0, true);
      feed(tracker, rightBy(500), 1);
      tracker.ended(300);
      expect(feed(tracker, [-30, -30], 310)).toEqual([{ kind: "pass" }, { kind: "pass" }]);
      tracker.began(400, true);
      expect(feed(tracker, [-20], 401)[0]).toMatchObject({ kind: "slide", started: true });
    });

    it("counts a began that arrives just after the gesture's first wheel events", () => {
      const tracker = new SwipeTracker();
      tracker.began(0, true);
      tracker.ended(100);
      expect(feed(tracker, [-10], 1000)).toEqual([{ kind: "hold" }]);
      tracker.began(1005, true);
      expect(feed(tracker, [-10], 1010)[0]).toMatchObject({ kind: "slide", started: true });
    });

    it("never swipes for a mouse's tilt wheel, which has no began", () => {
      const tracker = new SwipeTracker();
      tracker.began(0, true);
      tracker.ended(100);
      expect(feed(tracker, [-40, -40], 1000, { step: 150 })).toEqual([
        { kind: "hold" },
        { kind: "pass" },
      ]);
    });

    it("doesn't swipe while Swipe between pages is off", () => {
      const tracker = new SwipeTracker();
      tracker.began(0, false);
      expect(feed(tracker, [-20], 1)).toEqual([{ kind: "pass" }]);
    });
  });
});

describe("neighbour", () => {
  it("reads the views either side of a history entry", () => {
    const entry = { from: "overview", forward: "logs" };
    expect(neighbour(entry, "back")).toBe("overview");
    expect(neighbour(entry, "forward")).toBe("logs");
  });

  it("has nothing for the first entry or a state this app didn't write", () => {
    expect(neighbour(null, "back")).toBeNull();
    expect(neighbour({ forward: "logs" }, "back")).toBeNull();
    expect(neighbour({ from: "settings" }, "back")).toBeNull();
  });
});
