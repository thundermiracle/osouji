import type { CategoryId } from "../backend/contracts";
import { readFlag, writeFlag } from "./storedFlag";

// A category macOS guards (Downloads) is scanned at launch only once a scan of it has worked,
// so the permission prompt first appears when the user asks for that scan.

const key = (category: CategoryId) => `osouji.scanAtLaunch.${category}`;

export function scansAtLaunch(category: CategoryId): boolean {
  return readFlag(key(category));
}

export function rememberScanAtLaunch(category: CategoryId, scan: boolean): void {
  writeFlag(key(category), scan);
}
