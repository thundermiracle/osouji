import { invoke } from "@tauri-apps/api/core";
import type {
  CategoryId,
  CategoryScan,
  CleanReport,
  DeleteMode,
  EnvironmentInfo,
} from "./contracts";

export const backend = {
  getEnvironment: () => invoke<EnvironmentInfo>("get_environment"),
  scanCategory: (category: CategoryId) => invoke<CategoryScan>("scan_category", { category }),
  /** Cleans items from the last scan by id; the backend refuses anything else. */
  cleanItems: (ids: readonly string[], mode: DeleteMode) =>
    invoke<CleanReport>("clean_items", { ids, mode }),
  revealItem: (id: string) => invoke<void>("reveal_item", { id }),
  /** Opens Privacy & Security → Files and Folders in System Settings. */
  openFilesAndFoldersSettings: () => invoke<void>("open_files_and_folders_settings"),
};
