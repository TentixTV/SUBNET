//! Everything that belongs to one local account: profile, presence, settings,
//! servers with their channels and (for now locally stored) messages.
//!
//! One JSON file per account, written atomically. Message history will move to
//! an encrypted database once peer-to-peer messaging lands; the public API of
//! this module is meant to stay.

use std::{fs, path::PathBuf};

use serde::{Deserialize, Serialize};

use crate::account::{new_id, now_secs};

const VERSION: u32 = 1;
pub const SERVER_NAME_MAX: usize = 48;
pub const CHANNEL_NAME_MAX: usize = 32;
pub const MESSAGE_MAX: usize = 4000;
pub const BIO_MAX: usize = 190;
pub const STATUS_TEXT_MAX: usize = 64;
pub const STATUS_FRAMES_MAX: usize = 60;
pub const STATUS_GRID: usize = 16;

#[derive(Debug, thiserror::Error)]
pub enum DataError {
    #[error("not_found")]
    NotFound,
    #[error("invalid")]
    Invalid(&'static str),
    #[error("storage: {0}")]
    Storage(String),
}

impl DataError {
    pub fn code(&self) -> String {
        match self {
            Self::NotFound => "not_found".into(),
            Self::Invalid(what) => format!("invalid_{what}"),
            Self::Storage(_) => "storage".into(),
        }
    }
}

type Result<T> = std::result::Result<T, DataError>;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Profile {
    pub bio: String,
    /// Hex colour used for the profile card, e.g. `#7c4dff`.
    pub accent_color: String,
    /// File name inside the media folder (png, jpg, webp or animated gif).
    pub avatar: Option<String>,
    pub banner: Option<String>,
    pub status_text: String,
    /// Signed badge codes from the SUBNET team (verified by the app with the
    /// team's public key, so editing this file grants nothing).
    pub badge_codes: Vec<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum PresenceKind {
    #[default]
    Online,
    Busy,
    Dnd,
    Offline,
    Custom,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Presence {
    pub kind: PresenceKind,
    /// Unix seconds when the presence falls back to online; `None` = until changed.
    pub until: Option<u64>,
}

/// A self-designed status dot: up to 60 frames of a 16×16 pixel grid.
/// Each pixel is `#rrggbbaa` packed as u32 (0 = transparent).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct StatusDesign {
    pub fps: u32,
    pub frames: Vec<Vec<u32>>,
    /// Name shown in the hover bubble, e.g. "Im Flow". Empty = "Eigener Status".
    pub name: String,
    /// Colours of the hover bubble the user designed.
    pub bubble: Bubble,
}

/// The hover bubble of a self-designed status.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Bubble {
    pub bg: String,
    pub fg: String,
    pub accent: String,
}

impl Default for Bubble {
    fn default() -> Self {
        Self { bg: "#1b1530".into(), fg: "#ffffff".into(), accent: "#7c4dff".into() }
    }
}

pub const STATUS_NAME_MAX: usize = 32;
pub const BADGE_CODES_MAX: usize = 16;
pub const BADGE_CODE_LEN_MAX: usize = 400;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub ui_sounds: bool,
    pub message_sounds: bool,
    pub startup_sound: bool,
    /// 0.0 – 1.0
    pub sound_volume: f32,
    pub mic_muted: bool,
    pub deafened: bool,
    pub input_device: Option<String>,
    pub output_device: Option<String>,
    pub reduce_motion: bool,
    /// Warn before opening links that look like phishing.
    pub link_protection: bool,
    pub allow_dms: bool,
    /// Messages from people who are not friends land in "Nachrichtenanfragen".
    pub message_requests: bool,
    pub fr_everyone: bool,
    pub fr_friends_of_friends: bool,
    pub fr_server_members: bool,
    /// "all", "strangers" or "off".
    pub spam_filter: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            ui_sounds: true,
            message_sounds: true,
            startup_sound: true,
            sound_volume: 0.6,
            mic_muted: false,
            deafened: false,
            input_device: None,
            output_device: None,
            reduce_motion: false,
            link_protection: true,
            allow_dms: true,
            message_requests: true,
            fr_everyone: true,
            fr_friends_of_friends: true,
            fr_server_members: true,
            spam_filter: "strangers".into(),
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ChannelKind {
    Text,
    Voice,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Channel {
    pub id: String,
    pub name: String,
    pub kind: ChannelKind,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Message {
    pub id: String,
    pub channel_id: String,
    pub author_id: String,
    pub content: String,
    pub created_at: u64,
    pub edited_at: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Server {
    pub id: String,
    pub name: String,
    pub icon: Option<String>,
    pub color: String,
    pub owner_id: String,
    pub created_at: u64,
    pub channels: Vec<Channel>,
    #[serde(default)]
    pub messages: Vec<Message>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct UserData {
    pub version: u32,
    pub profile: Profile,
    pub presence: Presence,
    pub status_design: Option<StatusDesign>,
    pub settings: Settings,
    pub servers: Vec<Server>,
}

impl Default for UserData {
    fn default() -> Self {
        Self {
            version: VERSION,
            profile: Profile { accent_color: "#7c4dff".into(), ..Default::default() },
            presence: Presence::default(),
            status_design: None,
            settings: Settings::default(),
            servers: Vec::new(),
        }
    }
}

/// Per-account storage below `<app data>/users/<account id>.json`.
pub struct UserDataStore {
    dir: PathBuf,
}

impl UserDataStore {
    pub fn open(app_dir: impl Into<PathBuf>) -> Self {
        Self { dir: app_dir.into().join("users") }
    }

    fn path(&self, account_id: &str) -> Result<PathBuf> {
        if account_id.is_empty() || !account_id.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(DataError::Invalid("account"));
        }
        Ok(self.dir.join(format!("{account_id}.json")))
    }

    /// Loads the account's data; an expired timed presence falls back to online.
    pub fn load(&self, account_id: &str) -> Result<UserData> {
        let mut data = match fs::read(self.path(account_id)?) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(|e| DataError::Storage(e.to_string()))?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => UserData::default(),
            Err(e) => return Err(DataError::Storage(e.to_string())),
        };
        if matches!(data.presence.until, Some(until) if until <= now_secs()) {
            data.presence = Presence::default();
        }
        Ok(data)
    }

    pub fn save(&self, account_id: &str, data: &UserData) -> Result<()> {
        let io = |e: std::io::Error| DataError::Storage(e.to_string());
        let path = self.path(account_id)?;
        fs::create_dir_all(&self.dir).map_err(io)?;
        let tmp = path.with_extension("json.tmp");
        fs::write(&tmp, serde_json::to_vec(data).map_err(|e| DataError::Storage(e.to_string()))?).map_err(io)?;
        fs::rename(&tmp, &path).map_err(io)
    }

    pub fn delete(&self, account_id: &str) -> Result<()> {
        match fs::remove_file(self.path(account_id)?) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(DataError::Storage(e.to_string())),
        }
    }

    /// Loads, applies `change`, validates and saves in one step.
    pub fn update<T>(&self, account_id: &str, change: impl FnOnce(&mut UserData) -> Result<T>) -> Result<T> {
        let mut data = self.load(account_id)?;
        let out = change(&mut data)?;
        self.save(account_id, &data)?;
        Ok(out)
    }
}

// ------------------------------------------------------------------ mutations

pub fn set_profile(data: &mut UserData, profile: Profile) -> Result<()> {
    if profile.bio.chars().count() > BIO_MAX {
        return Err(DataError::Invalid("bio"));
    }
    if profile.status_text.chars().count() > STATUS_TEXT_MAX {
        return Err(DataError::Invalid("status_text"));
    }
    if !is_hex_color(&profile.accent_color) {
        return Err(DataError::Invalid("color"));
    }
    if profile.badge_codes.len() > BADGE_CODES_MAX || profile.badge_codes.iter().any(|c| c.len() > BADGE_CODE_LEN_MAX) {
        return Err(DataError::Invalid("badge_codes"));
    }
    data.profile = profile;
    Ok(())
}

pub fn set_presence(data: &mut UserData, kind: PresenceKind, duration_secs: Option<u64>) -> Result<()> {
    if kind == PresenceKind::Custom && data.status_design.is_none() {
        return Err(DataError::Invalid("status_design"));
    }
    data.presence = Presence { kind, until: duration_secs.map(|d| now_secs() + d) };
    Ok(())
}

pub fn set_status_design(data: &mut UserData, design: StatusDesign) -> Result<()> {
    if design.frames.is_empty() || design.frames.len() > STATUS_FRAMES_MAX {
        return Err(DataError::Invalid("frames"));
    }
    if design.frames.iter().any(|f| f.len() != STATUS_GRID * STATUS_GRID) {
        return Err(DataError::Invalid("frame_size"));
    }
    if !(1..=30).contains(&design.fps) {
        return Err(DataError::Invalid("fps"));
    }
    let mut design = design;
    design.name = design.name.trim().chars().take(STATUS_NAME_MAX).collect();
    let b = &design.bubble;
    if ![&b.bg, &b.fg, &b.accent].iter().all(|c| is_hex_color(c)) {
        return Err(DataError::Invalid("bubble"));
    }
    data.status_design = Some(design);
    Ok(())
}

pub fn create_server(data: &mut UserData, owner_id: &str, name: &str, icon: Option<String>, color: &str) -> Result<Server> {
    let name = clean_name(name, SERVER_NAME_MAX).ok_or(DataError::Invalid("name"))?;
    let server = Server {
        id: new_id(),
        name,
        icon,
        color: if is_hex_color(color) { color.to_owned() } else { "#7c4dff".into() },
        owner_id: owner_id.to_owned(),
        created_at: now_secs(),
        channels: vec![
            Channel { id: new_id(), name: "allgemein".into(), kind: ChannelKind::Text },
            Channel { id: new_id(), name: "Lounge".into(), kind: ChannelKind::Voice },
        ],
        messages: Vec::new(),
    };
    data.servers.push(server.clone());
    Ok(server)
}

pub fn update_server(data: &mut UserData, id: &str, name: &str, icon: Option<String>, color: &str) -> Result<Server> {
    let name = clean_name(name, SERVER_NAME_MAX).ok_or(DataError::Invalid("name"))?;
    let server = data.servers.iter_mut().find(|s| s.id == id).ok_or(DataError::NotFound)?;
    server.name = name;
    server.icon = icon;
    if is_hex_color(color) {
        server.color = color.to_owned();
    }
    Ok(server.clone())
}

pub fn delete_server(data: &mut UserData, id: &str) -> Result<()> {
    let before = data.servers.len();
    data.servers.retain(|s| s.id != id);
    if data.servers.len() == before {
        return Err(DataError::NotFound);
    }
    Ok(())
}

pub fn create_channel(data: &mut UserData, server_id: &str, name: &str, kind: ChannelKind) -> Result<Channel> {
    let server = data.servers.iter_mut().find(|s| s.id == server_id).ok_or(DataError::NotFound)?;
    let mut name = clean_name(name, CHANNEL_NAME_MAX).ok_or(DataError::Invalid("name"))?;
    if kind == ChannelKind::Text {
        name = name.to_lowercase().replace(' ', "-");
    }
    let channel = Channel { id: new_id(), name, kind };
    server.channels.push(channel.clone());
    Ok(channel)
}

pub fn delete_channel(data: &mut UserData, server_id: &str, channel_id: &str) -> Result<()> {
    let server = data.servers.iter_mut().find(|s| s.id == server_id).ok_or(DataError::NotFound)?;
    let before = server.channels.len();
    server.channels.retain(|c| c.id != channel_id);
    if server.channels.len() == before {
        return Err(DataError::NotFound);
    }
    server.messages.retain(|m| m.channel_id != channel_id);
    Ok(())
}

pub fn send_message(data: &mut UserData, server_id: &str, channel_id: &str, author_id: &str, content: &str) -> Result<Message> {
    let content = content.trim();
    if content.is_empty() || content.chars().count() > MESSAGE_MAX {
        return Err(DataError::Invalid("content"));
    }
    let server = data.servers.iter_mut().find(|s| s.id == server_id).ok_or(DataError::NotFound)?;
    if !server.channels.iter().any(|c| c.id == channel_id && c.kind == ChannelKind::Text) {
        return Err(DataError::NotFound);
    }
    let message = Message {
        id: new_id(),
        channel_id: channel_id.to_owned(),
        author_id: author_id.to_owned(),
        content: content.to_owned(),
        created_at: now_secs(),
        edited_at: None,
    };
    server.messages.push(message.clone());
    Ok(message)
}

pub fn edit_message(data: &mut UserData, server_id: &str, message_id: &str, author_id: &str, content: &str) -> Result<Message> {
    let content = content.trim();
    if content.is_empty() || content.chars().count() > MESSAGE_MAX {
        return Err(DataError::Invalid("content"));
    }
    let server = data.servers.iter_mut().find(|s| s.id == server_id).ok_or(DataError::NotFound)?;
    let message = server
        .messages
        .iter_mut()
        .find(|m| m.id == message_id && m.author_id == author_id)
        .ok_or(DataError::NotFound)?;
    message.content = content.to_owned();
    message.edited_at = Some(now_secs());
    Ok(message.clone())
}

pub fn delete_message(data: &mut UserData, server_id: &str, message_id: &str, author_id: &str) -> Result<()> {
    let server = data.servers.iter_mut().find(|s| s.id == server_id).ok_or(DataError::NotFound)?;
    let before = server.messages.len();
    server.messages.retain(|m| !(m.id == message_id && m.author_id == author_id));
    if server.messages.len() == before {
        return Err(DataError::NotFound);
    }
    Ok(())
}

fn clean_name(raw: &str, max: usize) -> Option<String> {
    let name: String = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    let len = name.chars().count();
    (len >= 1 && len <= max && !name.chars().any(char::is_control)).then_some(name)
}

fn is_hex_color(value: &str) -> bool {
    value.len() == 7 && value.starts_with('#') && value[1..].chars().all(|c| c.is_ascii_hexdigit())
}

#[cfg(test)]
mod tests {
    use super::*;

    const ME: &str = "0123abcd";

    #[test]
    fn server_lifecycle_and_messages() {
        let dir = tempfile::tempdir().unwrap();
        let store = UserDataStore::open(dir.path());
        let server = store.update(ME, |d| create_server(d, ME, "  Mein   Server ", None, "#112233")).unwrap();
        assert_eq!(server.name, "Mein Server");
        assert_eq!(server.channels.len(), 2);
        let text = server.channels[0].id.clone();

        let msg = store.update(ME, |d| send_message(d, &server.id, &text, ME, " hallo ")).unwrap();
        assert_eq!(msg.content, "hallo");
        let edited = store.update(ME, |d| edit_message(d, &server.id, &msg.id, ME, "hallo welt")).unwrap();
        assert!(edited.edited_at.is_some());
        assert!(store.update(ME, |d| edit_message(d, &server.id, &msg.id, "someone", "x")).is_err());
        store.update(ME, |d| delete_message(d, &server.id, &msg.id, ME)).unwrap();

        let voice = server.channels[1].id.clone();
        assert!(store.update(ME, |d| send_message(d, &server.id, &voice, ME, "nope")).is_err());

        let channel = store.update(ME, |d| create_channel(d, &server.id, "Neue Ideen", ChannelKind::Text)).unwrap();
        assert_eq!(channel.name, "neue-ideen");
        store.update(ME, |d| delete_server(d, &server.id)).unwrap();
        assert!(store.load(ME).unwrap().servers.is_empty());
    }

    #[test]
    fn presence_expires() {
        let dir = tempfile::tempdir().unwrap();
        let store = UserDataStore::open(dir.path());
        store.update(ME, |d| set_presence(d, PresenceKind::Dnd, Some(0))).unwrap();
        assert_eq!(store.load(ME).unwrap().presence.kind, PresenceKind::Online);
        store.update(ME, |d| set_presence(d, PresenceKind::Busy, None)).unwrap();
        assert_eq!(store.load(ME).unwrap().presence.kind, PresenceKind::Busy);
        assert!(store.update(ME, |d| set_presence(d, PresenceKind::Custom, None)).is_err());
    }

    #[test]
    fn status_design_validation() {
        let mut d = UserData::default();
        let frame = vec![0u32; STATUS_GRID * STATUS_GRID];
        assert!(set_status_design(&mut d, StatusDesign { fps: 12, frames: vec![frame.clone(); 61], ..Default::default() }).is_err());
        assert!(set_status_design(&mut d, StatusDesign { fps: 12, frames: vec![vec![0; 3]], ..Default::default() }).is_err());
        set_status_design(&mut d, StatusDesign { fps: 12, frames: vec![frame; 60], ..Default::default() }).unwrap();
        set_presence(&mut d, PresenceKind::Custom, None).unwrap();
    }

    #[test]
    fn rejects_path_tricks_in_account_id() {
        let store = UserDataStore::open(".");
        assert!(store.load("../evil").is_err());
    }
}
