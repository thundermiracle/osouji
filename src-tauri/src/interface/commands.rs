use std::path::Path;
use std::process::Command;

use serde::Serialize;
use tauri::State;

use super::state::AppState;
use crate::application::{self, CategoryScan, CleanOptions, CleanReport};
use crate::domain::{CategoryId, DeleteMode};
use crate::infra::processes::SystemProbe;
use crate::infra::remover::SystemRemover;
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
    EnvironmentInfo {
        home: display(&state.roots.home),
        project_roots: state
            .roots
            .project_roots
            .iter()
            .map(|root| display(root))
            .collect(),
        fixture_mode: state.fixture_mode,
        disk: volume::disk_space(&state.roots.home),
    }
}

#[tauri::command]
pub async fn scan_category(
    category: CategoryId,
    state: State<'_, AppState>,
) -> Result<CategoryScan, String> {
    let roots = state.roots.clone();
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
    let roots = state.roots.clone();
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
