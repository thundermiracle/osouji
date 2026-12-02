mod application;
mod domain;
mod infra;
mod interface;
#[cfg(test)]
mod test_support;

use interface::commands::{
    add_project_folders, clean_items, get_environment, open_files_and_folders_settings,
    remove_project_folder, reveal_item, scan_category,
};
use interface::state::AppState;
use tauri::Manager;

pub fn run() {
    let context = tauri::generate_context!();
    let environment = infra::environment::resolve(&context.config().identifier);
    tauri::Builder::default()
        // Only Rust opens its panels; the window gets no dialog permissions.
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState::new(environment))
        .setup(|app| {
            if let Some(window) = app.get_webview_window("main") {
                interface::scroll_phases::forward(&window);
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_environment,
            scan_category,
            clean_items,
            reveal_item,
            open_files_and_folders_settings,
            add_project_folders,
            remove_project_folder
        ])
        .run(context)
        .expect("error while running tauri application");
}
