//! SUBNET desktop shell: wires the platform-independent core into Tauri.

mod commands;

use subnet_core::AccountStore;
use tauri::Manager;

/// Release channel compiled into this build. Alpha until the official release.
pub const CHANNEL: &str = "alpha";

pub struct AppState {
    pub accounts: AccountStore,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            app.manage(AppState { accounts: AccountStore::open(data_dir) });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::app_info,
            commands::account_list,
            commands::account_create,
            commands::account_login,
        ])
        .run(tauri::generate_context!())
        .expect("error while running SUBNET");
}
