import { describe, expect, it } from "vitest";
import { baseName, DAY_MS, formatAge, formatBytes, shortenHome } from "../src/features/format";

describe("formatBytes", () => {
  it("shows small sizes in bytes", () => {
    expect(formatBytes(0)).toBe("0 バイト");
    expect(formatBytes(999)).toBe("999 バイト");
  });

  it("uses powers of 1000 like Finder", () => {
    expect(formatBytes(1_000)).toBe("1 KB");
    expect(formatBytes(512_400)).toBe("512 KB");
    expect(formatBytes(1_500_000)).toBe("1.5 MB");
    expect(formatBytes(12_345_678_901)).toBe("12.3 GB");
    expect(formatBytes(2_000_000_000_000)).toBe("2.0 TB");
  });

  it("moves up a unit instead of showing 1000", () => {
    expect(formatBytes(999_600)).toBe("1.0 MB");
    expect(formatBytes(999_960_000)).toBe("1.0 GB");
  });
});

describe("formatAge", () => {
  const now = Date.UTC(2026, 11, 2, 12);

  it("says today and yesterday in words", () => {
    expect(formatAge(now - 3_600_000, now)).toBe("今日");
    expect(formatAge(now - DAY_MS, now)).toBe("昨日");
  });

  it("counts days, weeks, months and years", () => {
    expect(formatAge(now - 3 * DAY_MS, now)).toMatch(/3\s?日前/);
    expect(formatAge(now - 15 * DAY_MS, now)).toMatch(/2\s?週間前/);
    expect(formatAge(now - 95 * DAY_MS, now)).toMatch(/3\s?か月前/);
    expect(formatAge(now - 800 * DAY_MS, now)).toMatch(/2\s?年前/);
  });

  it("shows a dash when nothing is known", () => {
    expect(formatAge(null, now)).toBe("—");
  });
});

describe("shortenHome", () => {
  it("writes the home folder as a tilde", () => {
    expect(shortenHome("/Users/me/Library/Caches", "/Users/me")).toBe("~/Library/Caches");
    expect(shortenHome("/Users/me", "/Users/me")).toBe("~");
  });

  it("leaves other paths and look-alike prefixes alone", () => {
    expect(shortenHome("/Users/meg/Code", "/Users/me")).toBe("/Users/meg/Code");
    expect(shortenHome("/opt/cache", "/Users/me")).toBe("/opt/cache");
  });
});

describe("baseName", () => {
  it("returns the last component", () => {
    expect(baseName("/Users/me/Code/web")).toBe("web");
  });
});
