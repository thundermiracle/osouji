import { describe, expect, it } from "vitest";
import { isBack, isToggleSidebar } from "../src/features/shortcuts";

const press = (
  key: string,
  modifiers: Partial<Record<"meta" | "ctrl" | "alt" | "shift", boolean>>,
) => ({
  key,
  metaKey: modifiers.meta ?? false,
  ctrlKey: modifiers.ctrl ?? false,
  altKey: modifiers.alt ?? false,
  shiftKey: modifiers.shift ?? false,
});

describe("isToggleSidebar", () => {
  it("matches ⌃⌘S", () => {
    expect(isToggleSidebar(press("s", { meta: true, ctrl: true }))).toBe(true);
  });

  it("leaves ⌘S and ⌃⌘⇧S alone", () => {
    expect(isToggleSidebar(press("s", { meta: true }))).toBe(false);
    expect(isToggleSidebar(press("S", { meta: true, ctrl: true, shift: true }))).toBe(false);
  });
});

describe("isBack", () => {
  it("matches ⌘[", () => {
    expect(isBack(press("[", { meta: true }))).toBe(true);
  });

  it("leaves a plain [ and ⌥⌘[ alone", () => {
    expect(isBack(press("[", {}))).toBe(false);
    expect(isBack(press("[", { meta: true, alt: true }))).toBe(false);
  });
});
