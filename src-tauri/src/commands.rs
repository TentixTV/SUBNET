use serde::Serialize;
use subnet_core::{version::display_version, Account, AccountError};
use tauri::State;

use crate::{AppState, CHANNEL};

/// Errors reach the UI as a stable code (e.g. `username_taken`).
fn code(e: AccountError) -> String {
    e.code().to_owned()
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    version: String,
    display_version: String,
    channel: &'static str,
}

#[tauri::command]
pub fn app_info(app: tauri::AppHandle) -> AppInfo {
    let version = app.package_info().version.to_string();
    AppInfo { display_version: display_version(&version), version, channel: CHANNEL }
}

#[tauri::command]
pub fn account_list(state: State<'_, AppState>) -> Result<Vec<Account>, String> {
    state.accounts.list().map_err(code)
}

#[tauri::command]
pub async fn account_create(
    state: State<'_, AppState>,
    username: String,
    display_name: String,
    password: String,
) -> Result<Account, String> {
    state.accounts.create(&username, &display_name, &password).map_err(code)
}

#[tauri::command]
pub async fn account_login(state: State<'_, AppState>, username: String, password: String) -> Result<Account, String> {
    state.accounts.login(&username, &password).map_err(code)
}
