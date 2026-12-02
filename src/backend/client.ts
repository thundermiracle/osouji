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
  /**
   * Cleans items from the last scan by id; the backend refuses anything else. Apps take the
   * files they keep in ~/Library with them when `includeRelated` is set.
   */
  cleanItems: (ids: readonly string[], mode: DeleteMode, includeRelated: boolean) =>
    invoke<CleanReport>("clean_items", { ids, mode, includeRelated }),
  revealItem: (id: string) => invoke<void>("reveal_item", { id }),
  /** Opens Privacy & Security → Files and Folders in System Settings. */
  openFilesAndFoldersSettings: () => invoke<void>("open_files_and_folders_settings"),
};
