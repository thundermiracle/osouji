export const DAY_MS = 24 * 60 * 60 * 1000;

const SIZE_UNITS = ["KB", "MB", "GB", "TB"] as const;
const relativeTime = new Intl.RelativeTimeFormat("ja", { numeric: "auto" });
const countFormat = new Intl.NumberFormat("ja-JP");

/** Bytes as Finder shows them: powers of 1000, with one decimal from MB up. */
export function formatBytes(bytes: number): string {
  if (bytes < 1000) {
    return `${bytes} バイト`;
  }
  const digitsFor = (unit: number) => (unit === 0 ? 0 : 1);
  let value = bytes / 1000;
  let unit = 0;
  while (unit < SIZE_UNITS.length - 1 && Number(value.toFixed(digitsFor(unit))) >= 1000) {
    value /= 1000;
    unit += 1;
  }
  return `${value.toFixed(digitsFor(unit))} ${SIZE_UNITS[unit]}`;
}

/** Roughly how long ago `ms` was: 今日, 昨日, 3 日前, 2 週間前, 5 か月前, 2 年前. */
export function formatAge(ms: number | null, now: number): string {
  if (ms === null) {
    return "—";
  }
  const days = Math.floor((now - ms) / DAY_MS);
  if (days < 1) {
    return "今日";
  }
  if (days < 7) {
    return relativeTime.format(-days, "day");
  }
  if (days < 30) {
    return relativeTime.format(-Math.floor(days / 7), "week");
  }
  if (days < 365) {
    return relativeTime.format(-Math.floor(days / 30), "month");
  }
  return relativeTime.format(-Math.floor(days / 365), "year");
}

export function formatCount(count: number): string {
  return countFormat.format(count);
}

/** `path` with the home folder written as `~`. */
export function shortenHome(path: string, home: string): string {
  if (path === home) {
    return "~";
  }
  const prefix = home.endsWith("/") ? home : `${home}/`;
  return path.startsWith(prefix) ? `~/${path.slice(prefix.length)}` : path;
}

export function baseName(path: string): string {
  return path.slice(path.lastIndexOf("/") + 1);
}
