//! IPC commands. All account data commands act on the signed-in account kept
//! in `AppState`; the UI never passes an account id, so it cannot read or
//! change another local account's data.

use serde::Serialize;
use subnet_core::{
    media::MediaError,
    userdata::{self, Channel, ChannelKind, DataError, Message, PresenceKind, Profile, Server, Settings, StatusDesign, UserData},
    version::display_version,
    Account, AccountError,
};
use tauri::{ipc::Request, State};

use crate::{AppState, CHANNEL};

type Res<T> = Result<T, String>;

fn acc(e: AccountError) -> String {
    e.code().to_owned()
}
fn data(e: DataError) -> String {
    e.code()
}

impl AppState {
    fn current(&self) -> Res<String> {
        self.current.lock().unwrap().clone().ok_or_else(|| "not_signed_in".to_owned())
    }

    fn sign_in(&self, account: &Account, remember: bool) {
        *self.current.lock().unwrap() = Some(account.id.clone());
        if remember {
            let _ = self.session.set(&account.id);
        } else {
            self.session.clear();
        }
    }

    fn update<T>(&self, change: impl FnOnce(&mut UserData, &str) -> Result<T, DataError>) -> Res<T> {
        let id = self.current()?;
        self.data.update(&id, |d| change(d, &id)).map_err(data)
    }
}

// ------------------------------------------------------------------ app

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    version: String,
    display_version: String,
    channel: &'static str,
    media_dir: String,
}

#[tauri::command]
pub fn app_info(app: tauri::AppHandle, state: State<'_, AppState>) -> AppInfo {
    let version = app.package_info().version.to_string();
    AppInfo {
        display_version: display_version(&version),
        version,
        channel: CHANNEL,
        media_dir: state.media.dir().to_string_lossy().into_owned(),
    }
}

// ------------------------------------------------------------------ accounts

#[tauri::command]
pub fn account_list(state: State<'_, AppState>) -> Res<Vec<Account>> {
    state.accounts.list().map_err(acc)
}

#[tauri::command]
pub fn session_restore(state: State<'_, AppState>) -> Option<Account> {
    let id = state.session.get()?;
    match state.accounts.get(&id) {
        Ok(account) => {
            *state.current.lock().unwrap() = Some(account.id.clone());
            Some(account)
        }
        Err(_) => {
            state.session.clear();
            None
        }
    }
}

#[tauri::command]
pub async fn account_create(
    state: State<'_, AppState>,
    username: String,
    display_name: String,
    password: String,
    remember: bool,
) -> Res<Account> {
    let account = state.accounts.create(&username, &display_name, &password).map_err(acc)?;
    state.sign_in(&account, remember);
    Ok(account)
}

#[tauri::command]
pub async fn account_login(state: State<'_, AppState>, username: String, password: String, remember: bool) -> Res<Account> {
    let account = state.accounts.login(&username, &password).map_err(acc)?;
    state.sign_in(&account, remember);
    Ok(account)
}

#[tauri::command]
pub fn account_logout(state: State<'_, AppState>) {
    *state.current.lock().unwrap() = None;
    state.session.clear();
}

#[tauri::command]
pub fn account_set_display_name(state: State<'_, AppState>, display_name: String) -> Res<Account> {
    let id = state.current()?;
    state.accounts.update_display_name(&id, &display_name).map_err(acc)
}

#[tauri::command]
pub async fn account_change_password(state: State<'_, AppState>, current: String, next: String) -> Res<()> {
    let id = state.current()?;
    state.accounts.change_password(&id, &current, &next).map_err(acc)
}

#[tauri::command]
pub async fn account_delete(state: State<'_, AppState>, password: String) -> Res<()> {
    let id = state.current()?;
    state.accounts.delete(&id, &password).map_err(acc)?;
    state.data.delete(&id).map_err(data)?;
    *state.current.lock().unwrap() = None;
    state.session.clear();
    Ok(())
}

// ------------------------------------------------------------------ user data

#[tauri::command]
pub fn data_get(state: State<'_, AppState>) -> Res<UserData> {
    let id = state.current()?;
    state.data.load(&id).map_err(data)
}

#[tauri::command]
pub fn profile_set(state: State<'_, AppState>, profile: Profile) -> Res<()> {
    state.update(|d, _| userdata::set_profile(d, profile))
}

#[tauri::command]
pub fn presence_set(state: State<'_, AppState>, kind: PresenceKind, duration_secs: Option<u64>) -> Res<UserData> {
    state.update(|d, _| {
        userdata::set_presence(d, kind, duration_secs)?;
        Ok(d.clone())
    })
}

#[tauri::command]
pub fn status_design_set(state: State<'_, AppState>, design: StatusDesign) -> Res<()> {
    state.update(|d, _| userdata::set_status_design(d, design))
}

#[tauri::command]
pub fn settings_set(state: State<'_, AppState>, settings: Settings) -> Res<()> {
    state.update(|d, _| {
        d.settings = settings;
        Ok(())
    })
}

#[tauri::command]
pub fn server_create(state: State<'_, AppState>, name: String, icon: Option<String>, color: String) -> Res<Server> {
    state.update(|d, me| userdata::create_server(d, me, &name, icon, &color))
}

#[tauri::command]
pub fn server_update(state: State<'_, AppState>, id: String, name: String, icon: Option<String>, color: String) -> Res<Server> {
    state.update(|d, _| userdata::update_server(d, &id, &name, icon, &color))
}

#[tauri::command]
pub fn server_delete(state: State<'_, AppState>, id: String) -> Res<()> {
    state.update(|d, _| userdata::delete_server(d, &id))
}

#[tauri::command]
pub fn channel_create(state: State<'_, AppState>, server_id: String, name: String, kind: ChannelKind) -> Res<Channel> {
    state.update(|d, _| userdata::create_channel(d, &server_id, &name, kind))
}

#[tauri::command]
pub fn channel_delete(state: State<'_, AppState>, server_id: String, channel_id: String) -> Res<()> {
    state.update(|d, _| userdata::delete_channel(d, &server_id, &channel_id))
}

#[tauri::command]
pub fn message_send(state: State<'_, AppState>, server_id: String, channel_id: String, content: String) -> Res<Message> {
    state.update(|d, me| userdata::send_message(d, &server_id, &channel_id, me, &content))
}

#[tauri::command]
pub fn message_edit(state: State<'_, AppState>, server_id: String, message_id: String, content: String) -> Res<Message> {
    state.update(|d, me| userdata::edit_message(d, &server_id, &message_id, me, &content))
}

#[tauri::command]
pub fn message_delete(state: State<'_, AppState>, server_id: String, message_id: String) -> Res<()> {
    state.update(|d, me| userdata::delete_message(d, &server_id, &message_id, me))
}

/// Receives raw image bytes (no base64 round-trip) and stores them.
#[tauri::command]
pub fn media_save(state: State<'_, AppState>, request: Request<'_>) -> Res<String> {
    state.current()?;
    let tauri::ipc::InvokeBody::Raw(bytes) = request.body() else {
        return Err("unsupported_type".into());
    };
    state.media.save(bytes).map_err(|e: MediaError| e.code().to_owned())
}

// ------------------------------------------------------------------ window

/// Smoothly grows/shrinks the window around its centre (auth 600×800 ↔ app 1200×850).
#[tauri::command]
pub fn window_morph(window: tauri::WebviewWindow, width: f64, height: f64, min_width: f64, min_height: f64) -> Res<()> {
    use tauri::{LogicalPosition, LogicalSize};
    let scale = window.scale_factor().map_err(|e| e.to_string())?;
    let size = window.outer_size().map_err(|e| e.to_string())?.to_logical::<f64>(scale);
    let pos = window.outer_position().map_err(|e| e.to_string())?.to_logical::<f64>(scale);
    let (cx, cy) = (pos.x + size.width / 2.0, pos.y + size.height / 2.0);
    let _ = window.set_min_size(Some(LogicalSize::new(min_width.min(size.width), min_height.min(size.height))));

    // Keep the result on screen.
    let (mut tx, mut ty) = (cx - width / 2.0, cy - height / 2.0);
    if let Ok(Some(monitor)) = window.current_monitor() {
        let area = monitor.work_area();
        let m_pos = area.position.to_logical::<f64>(scale);
        let m_size = area.size.to_logical::<f64>(scale);
        tx = tx.clamp(m_pos.x, (m_pos.x + m_size.width - width).max(m_pos.x));
        ty = ty.clamp(m_pos.y, (m_pos.y + m_size.height - height).max(m_pos.y));
    }

    std::thread::spawn(move || {
        const STEPS: u32 = 22;
        for i in 1..=STEPS {
            let t = i as f64 / STEPS as f64;
            let e = 1.0 - (1.0 - t).powi(3);
            let w = size.width + (width - size.width) * e;
            let h = size.height + (height - size.height) * e;
            let x = pos.x + (tx - pos.x) * e;
            let y = pos.y + (ty - pos.y) * e;
            let _ = window.set_size(LogicalSize::new(w, h));
            let _ = window.set_position(LogicalPosition::new(x, y));
            std::thread::sleep(std::time::Duration::from_millis(14));
        }
        let _ = window.set_min_size(Some(LogicalSize::new(min_width, min_height)));
    });
    Ok(())
}
