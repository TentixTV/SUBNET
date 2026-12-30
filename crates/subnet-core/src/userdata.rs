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
pub const BIO_MAX: usize = 1000;
pub const PRONOUNS_MAX: usize = 40;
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
    /// One emoji in front of the status text, empty for none.
    pub status_emoji: String,
    pub pronouns: String,
    /// Signed badge codes from the SUBNET team (verified by the app with the
    /// team's public key, so editing this file grants nothing).
    pub badge_codes: Vec<String>,
    /// Badges the SUBNET server gave this account (team badges, Fiber Lifetime).
    pub server_badges: Vec<String>,
    /// Bugs you reported that the SUBNET team confirmed.
    pub bugs: u32,
    /// Ideas of yours the SUBNET team took on.
    pub ideas: u32,
    /// Which picture and banner the SUBNET server holds for this profile (0: none yet).
    /// -1: changed here and not sent yet.
    pub avatar_v: i64,
    pub banner_v: i64,
    /// Fingerprint of the status dot the server holds, 0 for none.
    pub dot_sum: u64,
    /// The board on the profile: favourite game, games in rotation, games you like.
    pub fav_game: String,
    pub rotation: Vec<String>,
    pub likes: Vec<String>,
    /// Your own order of the badges on your profile (empty: SUBNET sorts them).
    pub badge_order: Vec<String>,
    /// Badges you chose not to show on your profile.
    pub badge_hidden: Vec<String>,
    /// Second banner colour, name font, picture frame and name plate.
    pub look: Look,
    /// What a newer version wrote here; kept, so going back and forth between versions loses nothing.
    #[serde(flatten)]
    pub rest: serde_json::Map<String, serde_json::Value>,
}

/// How a profile is dressed beyond its colour. Every field is a short id or a colour.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Look {
    /// Second colour of the banner gradient, empty for a plain banner.
    pub accent2: String,
    pub font: String,
    pub frame: String,
    pub plate: String,
    /// How the display name is drawn: "" (solid), gradient, neon, toon, pop, gummy or prism.
    pub fx: String,
    /// The colours of the name effect.
    pub nc1: String,
    pub nc2: String,
    /// The status note and its emoji, so friends on other PCs see it exactly as written.
    pub status: String,
    pub semoji: String,
    /// The name of the status dot they drew, and how fast it runs.
    pub dname: String,
    pub dfps: u32,
}

impl Look {
    /// Drops anything that is not a colour or a short id, so a look from the network can not carry anything else.
    pub fn clean(mut self) -> Look {
        let id = |s: &mut String| {
            if s.len() > 24 || !s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') {
                s.clear();
            }
        };
        if !is_hex_color(&self.accent2) {
            self.accent2.clear();
        }
        id(&mut self.font);
        id(&mut self.frame);
        id(&mut self.plate);
        id(&mut self.fx);
        if !is_hex_color(&self.nc1) {
            self.nc1.clear();
        }
        if !is_hex_color(&self.nc2) {
            self.nc2.clear();
        }
        self.status = self.status.chars().filter(|c| !c.is_control()).take(64).collect();
        self.semoji = self.semoji.chars().filter(|c| !c.is_control()).take(40).collect();
        self.dname = self.dname.chars().filter(|c| !c.is_control()).take(STATUS_NAME_MAX).collect();
        self.dfps = self.dfps.min(30);
        self
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum PresenceKind {
    Busy,
    Dnd,
    Offline,
    Custom,
    /// Also what a kind from a newer version turns into.
    #[default]
    #[serde(other)]
    Online,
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
    /// The version (1 to 5) picked for "mute", "message", "dial" and "ring"; missing means 1.
    pub sound_picks: std::collections::HashMap<String, u8>,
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
    /// Colour theme id, e.g. "night", "candy", "sakura", "github-dark".
    pub theme: String,
    /// "de", "en", "nl" and so on, see `lang.rs`.
    pub language: String,
    /// "auto", "12" or "24".
    pub time_format: String,
    /// Chat text size in px (12 to 24).
    pub text_size: f32,
    /// "compact", "standard" or "spacious".
    pub density: String,
    /// The background of the app: "live" moves, "still" is a standing picture, "plain" is only the colour.
    pub backdrop: String,
    /// "standard" or "compact".
    pub message_display: String,
    /// Space between message groups in px (0 to 24).
    pub group_gap: f32,
    /// Colour saturation 0.0 to 1.0.
    pub saturation: f32,
    pub underline_links: bool,
    pub high_contrast: bool,
    pub dev_mode: bool,
    pub minimize_to_tray: bool,
    pub start_with_windows: bool,
    pub start_minimized: bool,
    /// "off", "standard" or "strong".
    pub noise_suppression: String,
    pub echo_cancellation: bool,
    pub auto_gain: bool,
    /// Input sensitivity 0.0 to 1.0; voice below it is gated.
    pub input_sensitivity: f32,
    pub auto_sensitivity: bool,
    pub input_volume: f32,
    pub output_volume: f32,
    pub quests_claimed: Vec<String>,
    pub gif_favorites: Vec<String>,
    /// The last profile pictures, newest first (files in the media folder).
    pub recent_avatars: Vec<String>,
    pub emoji_favorites: Vec<String>,
    /// Most recently used emoji first.
    pub emoji_recent: Vec<String>,
    /// The last reactions given, newest last; the bar over a message offers the favourites.
    pub react_log: Vec<String>,
    /// Others do not see when you type.
    pub silent_typing: bool,
    /// Show the game you play and the song you hear to friends.
    pub show_games: bool,
    pub show_music: bool,
    /// Keep a history of games and songs, and show it on your profile.
    pub keep_activity: bool,
    pub show_history: bool,
    /// Which kinds the history holds.
    pub history_music: bool,
    pub history_games: bool,
    /// Set once "Weniger Bewegung" was put back to its default (off).
    pub motion_checked: bool,
    /// What a newer version wrote here; kept, so going back and forth between versions loses nothing.
    #[serde(flatten)]
    pub rest: serde_json::Map<String, serde_json::Value>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            ui_sounds: true,
            message_sounds: true,
            startup_sound: true,
            sound_volume: 0.6,
            sound_picks: Default::default(),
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
            theme: "night".into(),
            language: "de".into(),
            time_format: "auto".into(),
            text_size: 15.0,
            density: "standard".into(),
            backdrop: "live".into(),
            message_display: "standard".into(),
            group_gap: 16.0,
            saturation: 1.0,
            underline_links: false,
            high_contrast: false,
            dev_mode: false,
            minimize_to_tray: true,
            start_with_windows: false,
            start_minimized: false,
            noise_suppression: "strong".into(),
            echo_cancellation: true,
            auto_gain: true,
            input_sensitivity: 0.35,
            auto_sensitivity: true,
            input_volume: 1.0,
            output_volume: 1.0,
            quests_claimed: Vec::new(),
            gif_favorites: Vec::new(),
            recent_avatars: Vec::new(),
            emoji_favorites: Vec::new(),
            emoji_recent: Vec::new(),
            react_log: Vec::new(),
            silent_typing: false,
            show_games: true,
            keep_activity: true,
            show_history: true,
            history_music: true,
            history_games: true,
            show_music: true,
            motion_checked: true,
            rest: Default::default(),
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum ChannelKind {
    Voice,
    #[default]
    #[serde(other)]
    Text,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Channel {
    pub id: String,
    pub name: String,
    pub kind: ChannelKind,
    #[serde(default)]
    pub topic: String,
    /// Seconds between two messages of one person, 0 = off.
    #[serde(default)]
    pub slowmode: u32,
    /// "standard", "spoiler" or "age" (18+).
    #[serde(default)]
    pub visibility: String,
    #[serde(default)]
    pub bitrate: u32,
    /// "auto" or "720".
    #[serde(default)]
    pub video: String,
    #[serde(default)]
    pub user_limit: u32,
    #[serde(default)]
    pub region: String,
    #[serde(default)]
    pub private: bool,
    #[serde(default)]
    pub overrides: Vec<crate::guild::Override>,
    /// Id of the category it sits in, empty = above all categories.
    #[serde(default)]
    pub category: String,
    /// Muted: no unread counter, shown dimmed, can be hidden.
    #[serde(default)]
    pub muted: bool,
    /// When the mute ends (seconds), 0 = until switched back on.
    #[serde(default)]
    pub muted_until: u64,
    /// Shown under "Favoriten" at the top of the list.
    #[serde(default)]
    pub favorite: bool,
    /// Pinned to the top of its category.
    #[serde(default)]
    pub pinned: bool,
    /// "all", "mentions" or "none"; empty = all.
    #[serde(default)]
    pub notify: String,
}

impl Channel {
    /// Muted right now (a timed mute runs out by itself).
    pub fn is_muted(&self, now: u64) -> bool {
        self.muted && (self.muted_until == 0 || now < self.muted_until)
    }
}

/// A group of channels in the channel list.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct Category {
    pub id: String,
    pub name: String,
    /// Private: every channel inside is private too.
    #[serde(default)]
    pub private: bool,
}

impl Default for Channel {
    fn default() -> Self {
        Self { id: String::new(), name: String::new(), kind: ChannelKind::Text, topic: String::new(), slowmode: 0, visibility: "standard".into(), bitrate: 64, video: "auto".into(), user_limit: 0, region: "auto".into(), private: false, overrides: Vec::new(), category: String::new(), muted: false, muted_until: 0, favorite: false, pinned: false, notify: String::new() }
    }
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
    /// Emoji reactions under the message, each with who reacted.
    #[serde(default)]
    pub reactions: Vec<Reaction>,
    /// The message this one answers.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub reply_to: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct Reaction {
    pub emoji: String,
    pub users: Vec<String>,
}

/// Adds or takes back `user`'s reaction with `emoji`; an emptied reaction disappears.
pub fn toggle_reaction(m: &mut Message, emoji: &str, user: &str) {
    let emoji = emoji.trim();
    if emoji.is_empty() || emoji.chars().count() > 64 {
        return;
    }
    match m.reactions.iter_mut().position(|r| r.emoji == emoji) {
        Some(i) => {
            let r = &mut m.reactions[i];
            if let Some(j) = r.users.iter().position(|u| u == user) {
                r.users.remove(j);
                if r.users.is_empty() {
                    m.reactions.remove(i);
                }
            } else {
                r.users.push(user.to_owned());
            }
        }
        None if m.reactions.len() < 20 => m.reactions.push(Reaction { emoji: emoji.to_owned(), users: vec![user.to_owned()] }),
        None => {}
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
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
    /// Friends who were invited into this server.
    #[serde(default)]
    pub members: Vec<String>,
    /// Roles top to bottom, @everyone last.
    #[serde(default)]
    pub roles: Vec<crate::guild::Role>,
    #[serde(default)]
    pub member_roles: std::collections::HashMap<String, Vec<String>>,
    #[serde(default)]
    pub audit: Vec<crate::guild::AuditEntry>,
    #[serde(default)]
    pub bans: Vec<crate::guild::Ban>,
    #[serde(default)]
    pub categories: Vec<Category>,
    /// Set once the old fixed text and voice groups became categories.
    #[serde(default)]
    pub categorized: bool,
    /// Hide muted channels in the channel list.
    #[serde(default)]
    pub hide_muted: bool,
    /// Lives on the network (not only on this PC).
    #[serde(default)]
    pub net: bool,
    /// Checked by the SUBNET team, and its partner status.
    #[serde(default)]
    pub verified: bool,
    #[serde(default)]
    pub partner: bool,
    /// Shown in the SUBNET network list.
    #[serde(default)]
    pub listed: bool,
    /// Banner picture file (in the media folder).
    #[serde(default)]
    pub banner: Option<String>,
    /// Automatic moderation for everyone without "manage messages".
    #[serde(default)]
    pub automod: AutoMod,
    /// Emojis from emoji.gg everyone on the server can use.
    #[serde(default)]
    pub emojis: Vec<ServerEmoji>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct AutoMod {
    /// Blocked words, lower case.
    pub words: Vec<String>,
    pub block_links: bool,
    pub block_invites: bool,
    /// Most @mentions in one message, 0 = no limit.
    pub max_mentions: u32,
    pub block_caps: bool,
    /// New accounts wait this many days before they can write, 0 = off.
    pub min_age_days: u32,
    /// Same message twice in a row within a minute is blocked.
    pub block_repeat: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct UserData {
    /// Messages you bookmarked (ids).
    pub bookmarks: Vec<String>,
    /// What you played and heard, newest last.
    pub activity_log: Vec<ActLog>,
    /// Reminders: message id, chat id and when to remind.
    pub reminders: Vec<(String, String, u64)>,
    pub version: u32,
    pub profile: Profile,
    pub presence: Presence,
    pub status_design: Option<StatusDesign>,
    /// Up to three dots kept for later.
    #[serde(default)]
    pub saved_designs: Vec<StatusDesign>,
    pub settings: Settings,
    pub servers: Vec<Server>,
    pub wallet: Wallet,
    pub friends: Vec<crate::social::Friend>,
    /// Direct messages; `channel_id` is the other person's id.
    pub dms: Vec<Message>,
    pub test_friend_removed: bool,
    pub connections: Vec<crate::social::Connection>,
    /// Second account linked to this one (set on the main account).
    pub second: Option<String>,
    /// Main account this one belongs to (set on the second account).
    pub main: Option<String>,
    /// Your own emojis, picked from emoji.gg.
    pub custom_emojis: Vec<CustomEmoji>,
    /// Group chats you are in.
    pub groups: Vec<crate::groups::Group>,
    /// Ids of pinned messages in direct and group chats.
    pub pins: Vec<String>,
    /// Ties this data to what was agreed with the server about the chats (see `history::State`).
    pub hist: String,
    /// What a newer version wrote here; kept, so going back and forth between versions loses nothing.
    #[serde(flatten)]
    pub rest: serde_json::Map<String, serde_json::Value>,
}

/// An emoji of a server, by its emoji.gg name and picture.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct ServerEmoji {
    pub name: String,
    pub slug: String,
    /// The picture on emoji.gg; members load it from there.
    pub image: String,
}

impl ServerEmoji {
    /// Only pictures from emoji.gg itself, so a server can not make members load anything else.
    pub fn safe(&self) -> bool {
        let host = self.image.strip_prefix("https://").and_then(|r| r.split('/').next()).unwrap_or("");
        (host == "emoji.gg" || host.ends_with(".emoji.gg")) && !self.slug.is_empty() && self.slug.len() <= 96 && self.name.len() <= 32
    }
}

/// How many emojis a server can hold.
pub const SERVER_EMOJI_MAX: usize = 50;

/// An emoji of your own: the picture lies in the media folder.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct CustomEmoji {
    /// Short name, used as :name: and shown on hover.
    pub name: String,
    /// The emoji.gg slug it came from, unique per account.
    pub slug: String,
    /// File name in the media folder.
    pub file: String,
    pub animated: bool,
    /// The picture on emoji.gg, so the emoji can also go to a server.
    pub image: String,
}

/// How many own emojis an account may keep: 250 with Fiber Lifetime, 150 with Fiber, 50 with Fiber Classic, 20 without.
pub fn emoji_limit(d: &UserData) -> usize {
    if d.wallet.redeemed.iter().any(|r| r == "fiber-lifetime") {
        250
    } else if d.wallet.active("fiber").is_some() {
        150
    } else if d.wallet.active("fiber-classic").is_some() {
        50
    } else {
        20
    }
}

/// Adds an own emoji unless it is there already or the limit is reached.
pub fn add_custom_emoji(d: &mut UserData, e: CustomEmoji) -> Result<()> {
    if d.custom_emojis.iter().any(|x| x.slug == e.slug) {
        return Ok(());
    }
    if d.custom_emojis.len() >= emoji_limit(d) {
        return Err(DataError::Invalid("emoji_limit"));
    }
    d.custom_emojis.push(e);
    Ok(())
}

/// One running or past subscription period.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Subscription {
    /// "fiber", "fiber-classic" or "uplink".
    pub plan: String,
    pub since: u64,
    pub until: u64,
    /// Months paid in total, used for the tenure badges.
    pub months: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Transaction {
    pub id: String,
    pub ts: u64,
    /// "redeem", "purchase", "topup" or "refund".
    pub kind: String,
    pub label: String,
    /// Change of the SUBNET balance in cent, 0 for things paid by code.
    pub amount_cents: i64,
}

/// A plan bought as a gift. It waits here until the friend gets it, can be
/// taken back for a refund, or redeemed by the buyer.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct SentGift {
    pub id: String,
    /// "fiber" or "fiber-classic".
    pub plan: String,
    pub months: u32,
    pub cents: i64,
    pub note: String,
    /// "confetti", "stars" or "".
    pub effect: String,
    pub ts: u64,
    /// "open", "back" (refunded) or "self" (redeemed by the buyer).
    pub state: String,
}

/// SUBNET balance, gifts, shop items and subscriptions of one account.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Wallet {
    pub balance_cents: i64,
    /// Gift codes already redeemed (their signatures), so none works twice.
    pub redeemed: Vec<String>,
    pub transactions: Vec<Transaction>,
    /// Shop item ids the account owns.
    pub inventory: Vec<String>,
    /// Item shown on the profile, if any.
    pub equipped: Option<String>,
    pub subscriptions: Vec<Subscription>,
    /// Saved payment methods by kind ("visa", "mastercard", "paypal" …), no card numbers.
    pub payment_methods: Vec<String>,
    /// Quest progress counters by quest id.
    pub quest_progress: std::collections::BTreeMap<String, u32>,
    pub sent_gifts: Vec<SentGift>,
    /// Shop item ids the account wishes for.
    pub wishlist: Vec<String>,
}

impl Wallet {
    /// Total months of a plan, across all periods.
    pub fn months(&self, plan: &str) -> u32 {
        self.subscriptions.iter().filter(|s| s.plan == plan).map(|s| s.months).sum()
    }

    pub fn active(&self, plan: &str) -> Option<&Subscription> {
        let now = now_secs();
        self.subscriptions.iter().filter(|s| s.plan == plan && s.until > now).max_by_key(|s| s.until)
    }

    /// Adds `months` of a plan; extends the running period if there is one.
    pub fn add_months(&mut self, plan: &str, months: u32) {
        const MONTH: u64 = 30 * 24 * 3600;
        let now = now_secs();
        if let Some(s) = self.subscriptions.iter_mut().filter(|s| s.plan == plan && s.until > now).max_by_key(|s| s.until) {
            s.until += months as u64 * MONTH;
            s.months += months;
        } else {
            self.subscriptions.push(Subscription { plan: plan.into(), since: now, until: now + months as u64 * MONTH, months });
        }
    }

    pub fn log(&mut self, kind: &str, label: &str, amount_cents: i64) {
        let id = format!("{:x}{:04x}", now_secs(), self.transactions.len());
        self.transactions.insert(0, Transaction { id, ts: now_secs(), kind: kind.into(), label: label.into(), amount_cents });
        self.transactions.truncate(200);
    }
}

impl Default for UserData {
    fn default() -> Self {
        Self {
            bookmarks: Vec::new(),
            activity_log: Vec::new(),
            reminders: Vec::new(),
            version: VERSION,
            profile: Profile { accent_color: "#7c4dff".into(), ..Default::default() },
            presence: Presence::default(),
            status_design: None,
            saved_designs: Vec::new(),
            settings: Settings::default(),
            servers: Vec::new(),
            wallet: Wallet::default(),
            friends: Vec::new(),
            dms: Vec::new(),
            test_friend_removed: false,
            connections: Vec::new(),
            second: None,
            main: None,
            custom_emojis: Vec::new(),
            groups: Vec::new(),
            pins: Vec::new(),
            hist: String::new(),
            rest: Default::default(),
        }
    }
}

/// One finished activity: a game you played or a song you heard.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct ActLog {
    pub kind: String,
    pub name: String,
    pub detail: String,
    pub start: u64,
    pub end: u64,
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
        // "Weniger Bewegung" is off unless someone turns it on themselves.
        if !data.settings.motion_checked {
            data.settings.reduce_motion = false;
            data.settings.motion_checked = true;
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
        let bytes = |d: &UserData| serde_json::to_vec(d).map_err(|e| DataError::Storage(e.to_string()));
        let before = bytes(&data)?;
        let out = change(&mut data)?;
        // writing can take 100 ms when a virus scanner looks at the file, and many calls change nothing
        if bytes(&data)? != before {
            self.save(account_id, &data)?;
        }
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
    // an emoji, or "gg:" and the name of one of your own emojis
    if profile.status_emoji.chars().count() > if profile.status_emoji.starts_with("gg:") { 96 } else { 16 } {
        return Err(DataError::Invalid("status_text"));
    }
    if profile.pronouns.chars().count() > PRONOUNS_MAX {
        return Err(DataError::Invalid("pronouns"));
    }
    if !is_hex_color(&profile.accent_color) {
        return Err(DataError::Invalid("color"));
    }
    if profile.look != profile.look.clone().clean() {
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
    data.profile.look.dname = design.name.clone();
    data.profile.look.dfps = design.fps;
    data.status_design = Some(design);
    Ok(())
}

/// How many drawn dots someone can keep.
pub const SAVED_DESIGNS_MAX: usize = 3;

/// Keeps a dot in one of the three slots; a slot past the end is the next free one.
pub fn keep_design(data: &mut UserData, slot: usize, design: StatusDesign) -> Result<()> {
    let mut probe = UserData::default();
    set_status_design(&mut probe, design)?;
    let Some(design) = probe.status_design else { return Err(DataError::Invalid("frames")) };
    if slot >= SAVED_DESIGNS_MAX {
        return Err(DataError::Invalid("slot"));
    }
    match data.saved_designs.get_mut(slot) {
        Some(s) => *s = design,
        None => data.saved_designs.push(design),
    }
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
            Channel { id: new_id(), name: "allgemein".into(), kind: ChannelKind::Text, ..Default::default() },
            Channel { id: new_id(), name: "Lounge".into(), kind: ChannelKind::Voice, ..Default::default() },
        ],
        messages: Vec::new(),
        ..Default::default()
    };
    data.servers.push(server.clone());
    Ok(server)
}

/// Turns the old fixed "Textkanäle" and "Sprachkanäle" groups into real categories.
pub fn ensure_categories(data: &mut UserData) {
    for s in data.servers.iter_mut().filter(|s| !s.categorized) {
        s.categorized = true;
        if !s.categories.is_empty() {
            continue;
        }
        let text = Category { id: new_id(), name: "Textkanäle".into(), private: false };
        let voice = Category { id: new_id(), name: "Sprachkanäle".into(), private: false };
        for c in s.channels.iter_mut().filter(|c| c.category.is_empty()) {
            c.category = if c.kind == ChannelKind::Voice { voice.id.clone() } else { text.id.clone() };
        }
        s.categories = vec![text, voice];
    }
}

pub fn create_category(data: &mut UserData, server_id: &str, name: &str, private: bool) -> Result<Category> {
    let server = data.servers.iter_mut().find(|s| s.id == server_id).ok_or(DataError::NotFound)?;
    let name = clean_name(name, CHANNEL_NAME_MAX).ok_or(DataError::Invalid("name"))?;
    let c = Category { id: new_id(), name, private };
    server.categories.push(c.clone());
    server.categorized = true;
    Ok(c)
}

/// Removes a category; its channels move above all categories.
pub fn delete_category(data: &mut UserData, server_id: &str, id: &str) -> Result<()> {
    let server = data.servers.iter_mut().find(|s| s.id == server_id).ok_or(DataError::NotFound)?;
    server.categories.retain(|c| c.id != id);
    for ch in server.channels.iter_mut().filter(|c| c.category == id) {
        ch.category.clear();
    }
    Ok(())
}

/// The server's invite code, made once from its id.
pub fn invite_code(server: &Server) -> String {
    let code: String = server.id.chars().filter(|c| c.is_ascii_alphanumeric()).take(8).collect();
    format!("subnet://join/{code}")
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
    create_channel_in(data, server_id, name, kind, "", false)
}

/// A new channel in a category ("" = above all categories), optionally private.
pub fn create_channel_in(data: &mut UserData, server_id: &str, name: &str, kind: ChannelKind, category: &str, private: bool) -> Result<Channel> {
    let server = data.servers.iter_mut().find(|s| s.id == server_id).ok_or(DataError::NotFound)?;
    let mut name = clean_name(name, CHANNEL_NAME_MAX).ok_or(DataError::Invalid("name"))?;
    if kind == ChannelKind::Text {
        name = name.to_lowercase().replace(' ', "-");
    }
    let category = if server.categories.iter().any(|c| c.id == category) { category.to_string() } else { String::new() };
    let channel = Channel { id: new_id(), name, kind, category, private, ..Default::default() };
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
        reactions: Vec::new(),
        reply_to: String::new(),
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
    fn looks_and_server_emojis_stay_clean() {
        let l = Look { accent2: "#12AB9f".into(), font: "bebas".into(), frame: "a b".into(), plate: "<x>".into(), ..Default::default() }.clean();
        assert_eq!((l.accent2.as_str(), l.font.as_str(), l.frame.as_str(), l.plate.as_str()), ("#12AB9f", "bebas", "", ""));
        let e = |img: &str| ServerEmoji { name: "pepe".into(), slug: "1_pepe".into(), image: img.into() };
        assert!(e("https://cdn3.emoji.gg/emojis/1_pepe.png").safe());
        assert!(!e("https://evil.com/emoji.gg/x.png").safe());
        assert!(!e("http://cdn.emoji.gg/x.png").safe());
        assert!(!e("https://emoji.gg.evil.com/x.png").safe());
    }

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
        // three slots: a new one goes behind the others, a used one is replaced
        let one = |n: &str| StatusDesign { fps: 12, name: n.into(), frames: vec![vec![0; STATUS_GRID * STATUS_GRID]], ..Default::default() };
        keep_design(&mut d, 2, one("a")).unwrap();
        keep_design(&mut d, 1, one("b")).unwrap();
        keep_design(&mut d, 0, one("c")).unwrap();
        assert_eq!(d.saved_designs.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["c", "b"]);
        assert!(keep_design(&mut d, 3, one("x")).is_err());
    }

    #[test]
    fn rejects_path_tricks_in_account_id() {
        let store = UserDataStore::open(".");
        assert!(store.load("../evil").is_err());
    }

    #[test]
    fn wallet_months_stack_and_log_is_capped() {
        let mut w = Wallet::default();
        assert!(w.active("fiber").is_none());
        w.add_months("fiber", 2);
        w.add_months("fiber", 3);
        assert_eq!(w.subscriptions.len(), 1);
        assert_eq!(w.months("fiber"), 5);
        assert!(w.active("fiber").is_some());
        assert!(w.active("uplink").is_none());
        for i in 0..250 {
            w.log("test", "x", i);
        }
        assert_eq!(w.transactions.len(), 200);
        assert_eq!(w.transactions[0].amount_cents, 249);
    }

    #[test]
    fn old_profiles_load_with_new_fields() {
        let d: UserData = serde_json::from_str(r#"{"version":1}"#).expect("old file loads");
        assert_eq!(d.settings.theme, "night");
        assert_eq!(d.wallet.balance_cents, 0);
    }

    /// An older version opens data of a newer one and gives everything back that it does not know.
    #[test]
    fn newer_data_survives_an_older_version() {
        let newer = r#"{"version":9,"presence":{"kind":"hologram"},"settings":{"theme":"night","warp":7},"profile":{"bio":"hi","aura":["x"]},"planets":{"a":1}}"#;
        let d: UserData = serde_json::from_str(newer).expect("newer file loads");
        assert_eq!((d.presence.kind, d.profile.bio.as_str()), (PresenceKind::Online, "hi"));
        let back = serde_json::to_value(&d).unwrap();
        assert_eq!((&back["planets"]["a"], &back["settings"]["warp"], &back["profile"]["aura"][0]), (&1.into(), &7.into(), &"x".into()));
    }
}
