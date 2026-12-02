mod application;
mod domain;
mod infra;
mod interface;
#[cfg(test)]
mod test_support;

use interface::commands::{clean_items, get_environment, reveal_item, scan_category};
use interface::state::AppState;

pub fn run() {
    let context = tauri::generate_context!();
    let environment = infra::environment::resolve(&context.config().identifier);
    tauri::Builder::default()
        .manage(AppState::new(environment))
        .invoke_handler(tauri::generate_handler![
            get_environment,
            scan_category,
            clean_items,
            reveal_item
        ])
        .run(context)
        .expect("error while running tauri application");
}
