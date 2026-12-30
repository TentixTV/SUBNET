//! Builds the rows for friends, direct chats and server members.

use crate::lang::tr;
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

/// A game tile: its first letters and a colour that always comes out the same for that name.
pub fn game(name: &str) -> crate::GameItem {
    let h = name.to_lowercase().bytes().fold(2166136261u32, |h, b| (h ^ b as u32).wrapping_mul(16777619));
    const TONES: [&str; 10] = ["#7c4dff", "#ff5fa2", "#2ec4d6", "#ffb020", "#3ddc97", "#ff6b4a", "#5b8cff", "#c86bff", "#e0508f", "#1db9a0"];
    let art = crate::gameart::art(name);
    crate::GameItem { name: name.into(), initials: view::initials(name).into(), tone: view::color(TONES[(h % 10) as usize]), has_art: art.is_some(), art: art.unwrap_or_default() }
}

/// The two colours of a name effect, with a pleasant default.
pub fn name_colors(l: &subnet_core::userdata::Look) -> (slint::Color, slint::Color) {
    let a = if l.nc1.is_empty() { "#ff5fa2" } else { &l.nc1 };
    let b = if l.nc2.is_empty() { "#7c4dff" } else { &l.nc2 };
    (view::color(a), view::color(b))
}

/// Banner gradient, font, frame and plate of a profile, and its pictures as frames when they are GIFs.
pub fn put_look(app: &App, it: &mut FriendItem, l: &subnet_core::userdata::Look, avatar: &Option<String>, banner: &Option<String>) {
    it.grad = !l.accent2.is_empty();
    if it.grad {
        it.accent2 = view::color(&l.accent2);
    }
    it.font = l.font.clone().into();
    it.fx = l.fx.clone().into();
    // their status, exactly as they wrote it
    if !l.status.is_empty() || !l.semoji.is_empty() {
        let p = subnet_core::userdata::Profile { status_text: l.status.clone(), status_emoji: l.semoji.clone(), ..Default::default() };
        it.status = with_emoji(&p).into();
        it.status_gg = l.semoji.strip_prefix("gg:").unwrap_or_default().into();
    }
    (it.nc1, it.nc2) = name_colors(l);
    // picture frames and name plates are switched off for now
    it.frame = "".into();
    it.plate = "".into();
    (it.anim, it.anim_ms) = crate::moving(app, avatar, 256, 400);
    (it.banim, it.banim_ms) = crate::moving(app, banner, 400, 400);
}

/// The light around the top of the card, for people with Fiber.
fn put_glow(it: &mut FriendItem, fiber: bool, banner: &Option<String>) {
    it.fiber = fiber;
    if let Some(name) = banner.as_ref().filter(|_| fiber && it.has_banner) {
        (it.glow, it.glows) = crate::glow::of(name, &it.banner, &it.banim, it.banim_ms);
    }
}

/// The status dot of someone else: one of the four everyone has, or the one they drew,
/// as soon as its picture is here.
pub fn put_dot(it: &mut FriendItem, code: &str, name: &str) {
    let (dot, label) = match code {
        "busy" => ("busy", tr("Beschäftigt")),
        "dnd" => ("dnd", tr("Nicht stören")),
        "offline" => ("offline", tr("Offline")),
        "custom" => ("custom", if name.is_empty() { tr("Eigener Status") } else { name }),
        _ => ("online", tr("Online")),
    };
    it.presence = dot.into();
    it.presence_label = label.into();
    if dot == "custom" {
        match crate::people::dot(it.id.as_str()) {
            Some((frames, ms)) => (it.dots, it.dot_ms) = (frames, ms),
            None => it.presence = "online".into(),
        }
    }
}

fn games(list: &[String]) -> slint::ModelRc<crate::GameItem> {
    slint::ModelRc::new(slint::VecModel::from(list.iter().map(|g| game(g)).collect::<Vec<_>>()))
}

/// How long something lasted: "2 Std. 5 Min.", "12 Min." or "unter einer Minute".
pub fn span(secs: u64) -> String {
    if secs >= 3600 {
        crate::lang::say(format!("{} Std. {} Min.", secs / 3600, (secs % 3600) / 60))
    } else if secs >= 60 {
        format!("{} Min.", secs / 60)
    } else {
        tr("unter einer Minute").into()
    }
}

pub fn elapsed(since: u64) -> String {
    let s = subnet_core::account::now_secs().saturating_sub(since);
    if s >= 3600 {
        crate::lang::say(format!("{} Std. {} Min.", s / 3600, (s % 3600) / 60))
    } else if s >= 60 {
        format!("{} Min.", s / 60)
    } else {
        tr("gerade eben").into()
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
    it.act_song = act_song(a);
}

/// The picture of an activity: a song's cover, a game's own picture, or the server with the game in its corner.
pub fn act_song(a: &Activity) -> crate::Song {
    let mut s = crate::song_of(a);
    if let Some(art) = (a.kind == "game").then(|| crate::gameart::art(&a.name)).flatten() {
        if s.has_cover {
            (s.has_badge, s.badge) = (true, art);
        } else {
            (s.has_cover, s.cover) = (true, art);
        }
    }
    s
}

/// Your own activity, filtered by the settings.
pub fn mine(app: &App, d: &UserData) -> Option<Activity> {
    let a = app.act_now.clone()?;
    let ok = |x: &Activity| match x.kind.as_str() {
        "game" => d.settings.show_games,
        "music" => d.settings.show_music,
        _ => false,
    };
    // only what you share, the first one leads and the rest rides along
    let mut list: Vec<Activity> = std::iter::once(a.clone()).chain(a.also.iter().cloned()).filter(|x| ok(x)).collect();
    if list.is_empty() {
        return None;
    }
    let mut first = list.remove(0);
    first.also = list.into_iter().map(|mut x| { x.also.clear(); x }).collect();
    Some(first)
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
        presence_label: tr("Offline").into(),
        state: f.state.clone().into(),
        days: f.days() as i32,
        since: crate::member_since(f.since).into(),
        test: f.test,
        role: if server_members.contains(&f.id) { "member".into() } else { SharedString::new() },
        badges: crate::badge_model(f),
        joined: if f.created > 0 { crate::member_since(f.created).into() } else { SharedString::new() },
        pronouns: f.pronouns.clone().into(),
        has_fav: !f.fav_game.is_empty(),
        fav: game(&f.fav_game),
        rotation: games(&f.rotation),
        likes: games(&f.likes),
        conns: crate::model(crate::conn_items(&f.connections)),
        ..Default::default()
    };
    it.remote = f.from_server && !f.test && app.accounts.get(&f.id).is_err();
    it.banned = f.banned;
    put_look(app, &mut it, &f.look, &f.avatar, &f.banner);
    if let Some(img) = app.image(&f.avatar) {
        it.has_image = true;
        it.img = img;
    }
    if let Some(img) = app.image(&f.banner) {
        it.has_banner = true;
        it.banner = img;
    }
    let fiber = !f.look.fx.is_empty() || f.tiers.iter().any(|t| t.starts_with("fiber")) || f.badges.iter().any(|b| b.starts_with("fiber"));
    put_glow(&mut it, fiber, &f.banner);
    if !f.test && crate::is_online(&f.id) {
        put_dot(&mut it, &crate::dot_of(&f.id), &f.look.dname);
    }
    if f.test {
        it.presence = "online".into();
        it.presence_label = tr("Online").into();
        it.status = tr("Zum Testen da").into();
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
    } else if let (true, Ok(theirs)) = (app.accounts.get(&f.id).is_ok(), app.data.load(&f.id)) {
        // Another account on this PC. What the server says about it is newer than what lies
        // here, since it may be signed in somewhere else too.
        if !f.from_server {
            it.status = with_emoji(&theirs.profile).into();
            it.status_gg = theirs.profile.status_emoji.strip_prefix("gg:").unwrap_or_default().into();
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
            put_look(app, &mut it, &theirs.profile.look, &theirs.profile.avatar, &theirs.profile.banner);
            put_glow(&mut it, crate::has_fiber(&theirs), &theirs.profile.banner);
        }
        // their SUBNET is open: how they set themselves and what they do
        if let Some(act) = crate::live::read(&app.dir, &f.id) {
            let kind = view::presence_kind(&theirs);
            put_dot(&mut it, view::presence_code(kind), &theirs.profile.look.dname);
            if let Some(a) = act {
                put_activity(&mut it, &a);
            }
        }
    }
    // unread direct messages and the newest line
    let mark = app.read.get(&format!("dm:{}", f.id)).copied().unwrap_or(0);
    it.unread = d.dms.iter().filter(|m| m.channel_id == f.id && m.author_id == f.id && m.created_at > mark).count() as i32;
    it.last = d
        .dms
        .iter()
        .rev()
        .find(|m| m.channel_id == f.id)
        .map(|m| {
            let (kind, text) = crate::view::call_note(&m.content, m.author_id != f.id);
            if m.content.starts_with("pic:") { crate::lang::tr("Bild").to_string() } else if kind.is_empty() { m.content.chars().take(60).collect::<String>() } else { text }
        })
        .unwrap_or_default()
        .into();
    it
}

pub fn me_item(app: &App, me: &Account, d: &UserData, owner: bool, badges: slint::ModelRc<crate::ProfileBadge>) -> FriendItem {
    let kind = view::presence_kind(d);
    let code = view::presence_code(kind);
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
        status_gg: d.profile.status_emoji.strip_prefix("gg:").unwrap_or_default().into(),
        state: "friend".into(),
        me: true,
        badges,
        role: if owner { "owner".into() } else { SharedString::new() },
        joined: crate::member_since(me.created_at).into(),
        pronouns: d.profile.pronouns.clone().into(),
        has_fav: !d.profile.fav_game.is_empty(),
        fav: game(&d.profile.fav_game),
        rotation: games(&d.profile.rotation),
        likes: games(&d.profile.likes),
        conns: crate::model(crate::conn_items(&d.connections)),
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
    put_look(app, &mut it, &d.profile.look, &d.profile.avatar, &d.profile.banner);
    put_glow(&mut it, crate::has_fiber(d), &d.profile.banner);
    if let Some(a) = mine(app, d) {
        put_activity(&mut it, &a);
    }
    it
}

/// "ruf an", "ruf mich mal an", "Anruf", "call me": the test friend rings you.
pub fn wants_call(text: &str) -> bool {
    let low = text.trim().to_lowercase();
    let words: Vec<&str> = low.split(|c: char| !c.is_alphanumeric()).collect();
    low.chars().count() <= 60 && (words.iter().any(|w| ["anruf", "anrufen", "call", "bel", "llama", "llámame", "appelle"].contains(w)) || (words.contains(&"ruf") && words.contains(&"an")))
}

/// A reply from the test friend that fits what you sent.
pub fn test_reply(text: &str, n: usize) -> String {
    let t = text.trim();
    if t.starts_with("gift:") {
        return tr("Wow, ein Geschenk! Danke dir! Als Testfreund kann ich es nicht öffnen, du kannst es also jederzeit zurücknehmen.").into();
    }
    if crate::gifs::is_gif_message(t) {
        return tr("Haha, gutes GIF.").into();
    }
    if t.starts_with("sticker:") || t.starts_with("emoji:") {
        return tr("Der ist süß!").into();
    }
    let low = t.to_lowercase();
    if low.starts_with("hi") || low.starts_with("hallo") || low.starts_with("hey") || low.starts_with("moin") {
        return tr("Hey! Schön, dass du da bist.").into();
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
    // your own emojis only show as pictures where SUBNET can draw them
    if p.status_emoji.starts_with("gg:") {
        return p.status_text.clone();
    }
    match (p.status_emoji.is_empty(), p.status_text.is_empty()) {
        (true, _) => p.status_text.clone(),
        (false, true) => p.status_emoji.clone(),
        (false, false) => format!("{}  {}", p.status_emoji, p.status_text),
    }
}
