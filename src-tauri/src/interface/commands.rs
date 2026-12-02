use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::PoisonError;

use serde::Serialize;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;

use super::state::AppState;
use crate::application::project_folders::{self, RefusedFolder};
use crate::application::{self, CategoryScan, CleanOptions, CleanReport, ScanRoots};
use crate::domain::{CategoryId, DeleteMode};
use crate::infra::processes::SystemProbe;
use crate::infra::remover::SystemRemover;
use crate::infra::settings;
use crate::infra::tools::SystemTools;
use crate::infra::volume::{self, DiskSpace};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EnvironmentInfo {
    home: String,
    project_roots: Vec<String>,
    fixture_mode: bool,
    disk: Option<DiskSpace>,
}

#[tauri::command]
pub fn get_environment(state: State<'_, AppState>) -> EnvironmentInfo {
    let roots = state.roots();
    EnvironmentInfo {
        home: display(&roots.home),
        project_roots: roots
            .project_roots
            .iter()
            .map(|root| display(root))
            .collect(),
        fixture_mode: state.fixture_mode,
        disk: volume::disk_space(&roots.home),
    }
}

/// The project folders after a change, and the folders just picked that weren't added, with
/// why.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectFolders {
    folders: Vec<String>,
    refused: Vec<RefusedFolder>,
}

/// Asks, in an open panel over the window, for folders that hold code projects, and adds the
/// ones that may. The folders come from the panel, never from the window.
#[tauri::command]
pub async fn add_project_folders(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<ProjectFolders, String> {
    let home = state.roots().home;
    let picked = tauri::async_runtime::spawn_blocking(move || {
        let mut panel = app
            .dialog()
            .file()
            .set_title("プロジェクトを置いているフォルダを選択")
            .set_directory(&home);
        if let Some(window) = app.get_webview_window("main") {
            panel = panel.set_parent(&window);
        }
        panel.blocking_pick_folders()
    })
    .await
    .map_err(|error| error.to_string())?;
    let picked: Vec<PathBuf> = picked
        .unwrap_or_default()
        .into_iter()
        .filter_map(|folder| folder.into_path().ok())
        .collect();
    change_project_folders(&state, |roots| {
        project_folders::add(
            &roots.project_roots,
            picked,
            &roots.home,
            &roots.application_roots,
        )
    })
}

/// Stops looking for projects in `folder`, one of the project folders.
#[tauri::command]
pub fn remove_project_folder(
    folder: String,
    state: State<'_, AppState>,
) -> Result<ProjectFolders, String> {
    change_project_folders(&state, |roots| {
        let kept = roots
            .project_roots
            .iter()
            .filter(|root| root.as_path() != Path::new(&folder))
            .cloned()
            .collect();
        (kept, Vec::new())
    })
}

/// Saves the project folders `change` gives, which the next scan then searches.
fn change_project_folders(
    state: &AppState,
    change: impl FnOnce(&ScanRoots) -> (Vec<PathBuf>, Vec<RefusedFolder>),
) -> Result<ProjectFolders, String> {
    let mut roots = state.roots.write().unwrap_or_else(PoisonError::into_inner);
    let (folders, refused) = change(&roots);
    if folders != roots.project_roots {
        let mut saved = settings::load(&state.settings_path);
        saved.project_roots = folders.clone();
        settings::save(&state.settings_path, &saved).map_err(|error| error.to_string())?;
        roots.project_roots = folders;
    }
    Ok(ProjectFolders {
        folders: roots
            .project_roots
            .iter()
            .map(|root| display(root))
            .collect(),
        refused,
    })
}

#[tauri::command]
pub async fn scan_category(
    category: CategoryId,
    state: State<'_, AppState>,
) -> Result<CategoryScan, String> {
    let roots = state.roots();
    let tools = SystemTools::new(&roots.home, state.fixture_mode);
    let scan =
        tauri::async_runtime::spawn_blocking(move || application::scan(category, &roots, &tools))
            .await
            .map_err(|error| error.to_string())?;
    state
        .registry
        .lock()
        .map_err(|error| error.to_string())?
        .replace_category(category, &scan.items);
    Ok(scan)
}

/// Removes items from the last scan by id; the window never sends paths. `include_related`
/// says whether apps take the files they keep in `~/Library` with them.
#[tauri::command]
pub async fn clean_items(
    ids: Vec<String>,
    mode: DeleteMode,
    include_related: bool,
    state: State<'_, AppState>,
) -> Result<CleanReport, String> {
    let roots = state.roots();
    let registry = state.registry.clone();
    let tools = SystemTools::new(&roots.home, state.fixture_mode);
    tauri::async_runtime::spawn_blocking(move || {
        let mut registry = registry.lock().map_err(|error| error.to_string())?;
        Ok(application::clean(
            &ids,
            CleanOptions {
                mode,
                include_related,
            },
            &mut registry,
            &roots,
            &SystemRemover,
            &SystemProbe,
            &tools,
        ))
    })
    .await
    .map_err(|error| error.to_string())?
}

/// Shows an item from the last scan in Finder. What docker removes has no file to show.
#[tauri::command]
pub fn reveal_item(id: String, state: State<'_, AppState>) -> Result<(), String> {
    let path = state
        .registry
        .lock()
        .map_err(|error| error.to_string())?
        .get(&id)
        .map(|item| item.path.clone())
        .ok_or("not in the last scan")?;
    if !path.is_absolute() {
        return Err("it isn't a file".to_owned());
    }
    Command::new("/usr/bin/open")
        .arg("-R")
        .arg(path)
        .status()
        .map_err(|error| error.to_string())?;
    Ok(())
}

/// Opens System Settings at Privacy & Security → Files and Folders, where access to the
/// Downloads folder is turned back on after it was refused.
#[tauri::command]
pub fn open_files_and_folders_settings() -> Result<(), String> {
    Command::new("/usr/bin/open")
        .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_FilesAndFolders")
        .status()
        .map_err(|error| error.to_string())?;
    Ok(())
}

fn display(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}
