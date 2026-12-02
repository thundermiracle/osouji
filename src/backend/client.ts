import { invoke } from "@tauri-apps/api/core";
import type {
  CategoryId,
  CategoryScan,
  CleanReport,
  DeleteMode,
  EnvironmentInfo,
  ProjectFolders,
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
  /** Asks for folders in an open panel and adds them; the window never sends a path to add. */
  addProjectFolders: () => invoke<ProjectFolders>("add_project_folders"),
  /** Stops looking for projects in one of the project folders. */
  removeProjectFolder: (folder: string) =>
    invoke<ProjectFolders>("remove_project_folder", { folder }),
};
