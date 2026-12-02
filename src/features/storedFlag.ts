// On/off preferences kept in this window's localStorage. They are per-viewer conveniences:
// when storage is unavailable, reads come back off and writes are simply not remembered.

export function readFlag(key: string): boolean {
  try {
    return localStorage.getItem(key) === "1";
  } catch {
    return false;
  }
}

export function writeFlag(key: string, on: boolean): void {
  try {
    if (on) {
      localStorage.setItem(key, "1");
    } else {
      localStorage.removeItem(key);
    }
  } catch {
    // Storage is unavailable; the preference lasts until the window closes.
  }
}
