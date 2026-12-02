import type { CategoryId } from "../backend/contracts";

// A category macOS guards (Downloads) is scanned at launch only once a scan of it has worked,
// so the permission prompt first appears when the user asks for that scan. This is a per-viewer
// convenience: without storage the category simply waits to be asked again.

const key = (category: CategoryId) => `osouji.scanAtLaunch.${category}`;

export function scansAtLaunch(category: CategoryId): boolean {
  try {
    return localStorage.getItem(key(category)) === "1";
  } catch {
    return false;
  }
}

export function rememberScanAtLaunch(category: CategoryId, scan: boolean): void {
  try {
    if (scan) {
      localStorage.setItem(key(category), "1");
    } else {
      localStorage.removeItem(key(category));
    }
  } catch {
    // Storage is unavailable; the category will wait to be asked next time.
  }
}
