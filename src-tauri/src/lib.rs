//! SUBNET desktop shell: wires the platform-independent core into Tauri.

mod commands;

use std::sync::Mutex;

use subnet_core::{media::MediaStore, session::SessionStore, userdata::UserDataStore, AccountStore};
use tauri::Manager;

/// Release channel compiled into this build. Alpha until the official release.
pub const CHANNEL: &str = "alpha";

pub struct AppState {
    pub accounts: AccountStore,
    pub data: UserDataStore,
    pub media: MediaStore,
    pub session: SessionStore,
    /// Id of the signed-in account, if any.
    pub current: Mutex<Option<String>>,
}

/// SUBNET only loads its own bundled page, so the microphone may be used
/// without WebView2's own permission prompt (which looked like a web page).
/// Windows' privacy switch for microphones still applies.
#[cfg(windows)]
fn allow_microphone(app: &tauri::App) {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        COREWEBVIEW2_PERMISSION_KIND, COREWEBVIEW2_PERMISSION_KIND_CAMERA, COREWEBVIEW2_PERMISSION_KIND_MICROPHONE,
        COREWEBVIEW2_PERMISSION_STATE_ALLOW,
    };
    use webview2_com::PermissionRequestedEventHandler;
    let Some(win) = app.get_webview_window("main") else { return };
    let _ = win.with_webview(|wv| unsafe {
        let Ok(core) = wv.controller().CoreWebView2() else { return };
        let handler = PermissionRequestedEventHandler::create(Box::new(|_, args| {
            if let Some(args) = args {
                let mut kind = COREWEBVIEW2_PERMISSION_KIND::default();
                args.PermissionKind(&mut kind)?;
                if kind == COREWEBVIEW2_PERMISSION_KIND_MICROPHONE || kind == COREWEBVIEW2_PERMISSION_KIND_CAMERA {
                    args.SetState(COREWEBVIEW2_PERMISSION_STATE_ALLOW)?;
                }
            }
            Ok(())
        }));
        let mut token = 0i64;
        let _ = core.add_PermissionRequested(&handler, &mut token);
    });
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            app.manage(AppState {
                accounts: AccountStore::open(&dir),
                data: UserDataStore::open(&dir),
                media: MediaStore::open(&dir),
                session: SessionStore::open(&dir),
                current: Mutex::new(None),
            });
            #[cfg(windows)]
            allow_microphone(app);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::app_info,
            commands::account_list,
            commands::session_restore,
            commands::account_create,
            commands::account_login,
            commands::account_logout,
            commands::account_set_display_name,
            commands::account_change_password,
            commands::account_delete,
            commands::data_get,
            commands::profile_set,
            commands::presence_set,
            commands::status_design_set,
            commands::settings_set,
            commands::server_create,
            commands::server_update,
            commands::server_delete,
            commands::channel_create,
            commands::channel_delete,
            commands::message_send,
            commands::message_edit,
            commands::message_delete,
            commands::media_save,
            commands::window_morph,
        ])
        .run(tauri::generate_context!())
        .expect("error while running SUBNET");
}
