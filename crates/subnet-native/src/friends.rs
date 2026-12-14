//! Builds the rows for friends, direct chats and server members.

use slint::{Image, SharedString};
use subnet_core::{
    social::{self, Friend},
    userdata::UserData,
    Account,
};

use crate::{activity::Activity, view, App, FriendItem};

/// Songs the test friend "listens" to, one after another.
const TEST_SONGS: &[(&str, &str)] = &[("Orbit", "Neon Drift"), ("Nachtflug", "Lumen"), ("Signal", "Kairo Waves"), ("Funkstille", "Polarlicht"), ("Sternstaub", "Velvet Grid")];
const SONG_SECS: u64 = 200;

pub fn elapsed(since: u64) -> String {
    let s = subnet_core::account::now_secs().saturating_sub(since);
    if s >= 3600 {
        format!("{} Std. {} Min.", s / 3600, (s % 3600) / 60)
    } else if s >= 60 {
        format!("{} Min.", s / 60)
    } else {
        "gerade eben".into()
    }
}

fn mmss(s: u64) -> String {
    format!("{}:{:02}", s / 60, s % 60)
}

fn put_activity(it: &mut FriendItem, a: &Activity) {
    it.act_kind = a.kind.clone().into();
    it.act_name = a.name.clone().into();
    it.act_detail = a.detail.clone().into();
    it.act_artist = a.artist.clone().into();
    it.act_time = if a.kind == "music" { mmss(subnet_core::account::now_secs().saturating_sub(a.since)) } else { elapsed(a.since) }.into();
    it.act_progress = -1.0;
    it.act_song = crate::song_of(a);
}

/// Your own activity, filtered by the settings.
pub fn mine(app: &App, d: &UserData) -> Option<Activity> {
    let a = app.act_now.clone()?;
    match a.kind.as_str() {
        "game" if d.settings.show_games => Some(a),
        "music" if d.settings.show_music => Some(a),
        _ => None,
    }
}

pub fn item(app: &App, f: &Friend, d: &UserData, server_members: &[String]) -> FriendItem {
    let mut it = FriendItem {
        id: f.id.clone().into(),
        name: f.shown_name().to_string().into(),
        username: f.username.clone().into(),
        initials: view::initials(f.shown_name()).into(),
        nickname: f.nickname.clone().into(),
        note: f.note.clone().into(),
        pinned: f.pinned,
        ignored: f.ignored,
        muted: f.is_muted(subnet_core::account::now_secs()),
        accent: view::color(if f.accent.is_empty() { "#6f63d9" } else { &f.accent }),
        bio: f.bio.clone().into(),
        presence: "offline".into(),
        presence_label: "Offline".into(),
        state: f.state.clone().into(),
        days: f.days() as i32,
        since: crate::member_since(f.since).into(),
        test: f.test,
        role: if server_members.contains(&f.id) { "member".into() } else { SharedString::new() },
        ..Default::default()
    };
    it.remote = f.from_server && !f.test && app.accounts.get(&f.id).is_err();
    if let Some(img) = app.image(&f.avatar) {
        it.has_image = true;
        it.img = img;
    }
    if let Some(img) = app.image(&f.banner) {
        it.has_banner = true;
        it.banner = img;
    }
    if !f.test && crate::is_online(&f.id) {
        it.presence = "online".into();
        it.presence_label = "Online".into();
    }
    if f.test {
        it.presence = "online".into();
        it.presence_label = "Online".into();
        it.status = "Zum Testen da".into();
        let now = subnet_core::account::now_secs();
        let (song, artist) = TEST_SONGS[((now / SONG_SECS) as usize) % TEST_SONGS.len()];
        let pos = now % SONG_SECS;
        it.act_kind = "music".into();
        it.act_name = "Spotify".into();
        it.act_detail = song.into();
        it.act_artist = artist.into();
        it.act_time = format!("{} / {}", mmss(pos), mmss(SONG_SECS)).into();
        it.act_progress = pos as f32 / SONG_SECS as f32;
        it.act_song = crate::Song { pos: pos as f32, len: SONG_SECS as f32, stamp: crate::clock(), playing: true, ..Default::default() };
    } else if let Ok(theirs) = app.data.load(&f.id) {
        // Another account on this PC: its picture and status.
        it.status = with_emoji(&theirs.profile).into();
        if !theirs.profile.accent_color.is_empty() {
            it.accent = view::color(&theirs.profile.accent_color);
        }
        if let Some(img) = app.image(&theirs.profile.avatar) {
            it.has_image = true;
            it.img = img;
        }
        if let Some(img) = app.image(&theirs.profile.banner) {
            it.has_banner = true;
            it.banner = img;
        }
        it.bio = theirs.profile.bio.clone().into();
        // their SUBNET is open: how they set themselves and what they do
        if let Some(act) = crate::live::read(&app.dir, &f.id) {
            let kind = view::presence_kind(&theirs);
            it.presence = match view::presence_code(kind) {
                "custom" => "online",
                c => c,
            }
            .into();
            it.presence_label = view::presence_label(kind, &theirs).into();
            if let Some(a) = act {
                put_activity(&mut it, &a);
            }
        }
    }
    // unread direct messages and the newest line
    let mark = app.read.get(&format!("dm:{}", f.id)).copied().unwrap_or(0);
    it.unread = d.dms.iter().filter(|m| m.channel_id == f.id && m.author_id == f.id && m.created_at > mark).count() as i32;
    it.last = d.dms.iter().rev().find(|m| m.channel_id == f.id).map(|m| m.content.chars().take(60).collect::<String>()).unwrap_or_default().into();
    it
}

pub fn me_item(app: &App, me: &Account, d: &UserData, owner: bool) -> FriendItem {
    let kind = view::presence_kind(d);
    let code = match view::presence_code(kind) {
        "custom" => "online",
        c => c,
    };
    let mut it = FriendItem {
        id: me.id.clone().into(),
        name: me.display_name.clone().into(),
        username: me.username.clone().into(),
        initials: view::initials(&me.display_name).into(),
        accent: view::color(if d.profile.accent_color.is_empty() { "#6f63d9" } else { &d.profile.accent_color }),
        bio: d.profile.bio.clone().into(),
        presence: code.into(),
        presence_label: view::presence_label(kind, d).into(),
        status: with_emoji(&d.profile).into(),
        state: "friend".into(),
        me: true,
        role: if owner { "owner".into() } else { SharedString::new() },
        ..Default::default()
    };
    if let Some(img) = app.image(&d.profile.avatar) {
        it.has_image = true;
        it.img = img;
    }
    if let Some(img) = app.image(&d.profile.banner) {
        it.has_banner = true;
        it.banner = img;
    }
    if let Some(a) = mine(app, d) {
        put_activity(&mut it, &a);
    }
    it
}

/// A reply from the test friend that fits what you sent.
pub fn test_reply(text: &str, n: usize) -> String {
    let t = text.trim();
    if t.starts_with("gift:") {
        return "Wow, ein Geschenk! Danke dir! Als Testfreund kann ich es nicht öffnen, du kannst es also jederzeit zurücknehmen.".into();
    }
    if crate::gifs::is_gif_message(t) {
        return "Haha, gutes GIF.".into();
    }
    if t.starts_with("sticker:") || t.starts_with("emoji:") {
        return "Der ist süß!".into();
    }
    let low = t.to_lowercase();
    if low.starts_with("hi") || low.starts_with("hallo") || low.starts_with("hey") || low.starts_with("moin") {
        return "Hey! Schön, dass du da bist.".into();
    }
    const LINES: [&str; 6] = ["Angekommen!", "Klingt gut.", "Erzähl mehr!", "Ich bin nur ein Test, aber ich lese alles mit.", "Stimmt.", "Haha, okay."];
    LINES[n % LINES.len()].to_string()
}

#[allow(dead_code)]
pub fn none_image() -> Image {
    Image::default()
}

pub fn is_test(id: &str) -> bool {
    id == social::TEST_ID
}

/// The status as others see it: the emoji in front of the text.
fn with_emoji(p: &subnet_core::userdata::Profile) -> String {
    match (p.status_emoji.is_empty(), p.status_text.is_empty()) {
        (true, _) => p.status_text.clone(),
        (false, true) => p.status_emoji.clone(),
        (false, false) => format!("{}  {}", p.status_emoji, p.status_text),
    }
}
