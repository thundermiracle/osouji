import { describe, expect, it } from "vitest";
import { directionBetween } from "../src/features/pageTransition";

describe("directionBetween", () => {
  it("goes forward into a category and back out to the overview", () => {
    expect(directionBetween("overview", "devCaches")).toBe("forward");
    expect(directionBetween("downloads", "overview")).toBe("back");
  });

  it("moves sideways between categories", () => {
    expect(directionBetween("logs", "projectArtifacts")).toBe("lateral");
  });
});
