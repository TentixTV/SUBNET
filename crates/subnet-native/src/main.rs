//! SUBNET native desktop app.
//!
//! The whole interface is drawn by Slint directly on the GPU (OpenGL, with a
//! software fallback). There is no browser engine and no web view: the EXE is
//! the app. Data lives in the same place as before (%APPDATA%\net.subnet.desktop),
//! so existing accounts, servers and messages carry over.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod counts;
mod devshot;
mod links;
mod sound;
mod audio;
mod studio;
mod badges;
mod view;
mod tray;
mod wallet;
mod tier_art;
mod scratch;
mod gifs;
mod emojigg;
mod camera;
mod call;
mod updater;
mod fiber;
mod intro;
mod lang;
mod crystal;
#[cfg(windows)]
mod film;
mod net;
mod mail;
mod history;
mod teamcodes;
use crate::lang::tr;
use subnet_core::groups;
mod emoji;
mod activity;
mod mcserver;
mod friends;
mod media;
mod live;
mod servers;
mod mate;
mod netguild;
mod people;
mod guildsync;
mod gameart;
mod glow;
mod pay;
mod pipette;
mod giftbrand;

use std::{cell::RefCell, collections::HashMap, fs, path::PathBuf, rc::Rc};

use slint::{Color, ComponentHandle, Image, Model, ModelRc, SharedString, StyledText, VecModel};
use subnet_core::{
    media::MediaStore,
    social,
    userdata::{self, ChannelKind, PresenceKind, UserData},
    Account, AccountStore,
};

slint::include_modules!();

pub struct App {
    dir: PathBuf,
    accounts: AccountStore,
    data: userdata::UserDataStore,
    media: MediaStore,
    session: subnet_core::session::SessionStore,
    me: Option<Account>,
    server: String,
    channel: String,
    /// Last seen message time per channel, so unread counts survive a restart.
    read: HashMap<String, u64>,
    /// Picture chosen in the server form, not saved to the server yet.
    form_icon: Option<String>,
    /// Everything Ctrl+K can jump to, before and after filtering.
    switch_all: Vec<SwitchItem>,
    switch_shown: Vec<SwitchItem>,
    sound: sound::Sounds,
    /// Pictures picked in the profile editor, not saved yet.
    draft_avatar: Option<String>,
    draft_banner: Option<String>,
    mic: Option<audio::MicTest>,
    /// The microphone while you sit in a voice channel, for the speaking ring.
    voice_mic: Option<audio::MicTest>,
    studio: Option<studio::Studio>,
    /// Frames of the status you wear, ready to draw, and their speed.
    worn: Vec<Image>,
    worn_fps: u32,
    worn_shown: usize,
    clock: std::time::Instant,
    /// The friend whose direct chat is open.
    dm: String,
    /// What you are doing right now, from the background check.
    act: activity::Shared,
    act_now: Option<activity::Activity>,
    replies: usize,
    act_ticks: u32,
    /// Categories folded in the channel list.
    collapsed: std::collections::HashSet<String>,
}

impl App {
    fn data(&self) -> Option<UserData> {
        let me = self.me.as_ref()?;
        self.data.load(&me.id).ok()
    }

    fn update<T>(&self, change: impl FnOnce(&mut UserData, &str) -> Result<T, userdata::DataError>) -> Result<T, String> {
        let me = self.me.as_ref().ok_or("account")?;
        let r = self.data.update(&me.id, |d| change(d, &me.id)).map_err(|e| data_error(&e.code()).to_string());
        // main and second account share balance and quests
        if r.is_ok() {
            if let Ok(mine) = self.data.load(&me.id) {
                if let Some(other) = mine.second.clone().or(mine.main.clone()) {
                    let _ = self.data.update(&other, |o| {
                        subnet_core::multi::share(&mine, o);
                        Ok(())
                    });
                }
            }
        }
        r
    }

    fn read_path(&self) -> Option<PathBuf> {
        self.me.as_ref().map(|m| self.dir.join(format!("read-{}.txt", m.id)))
    }

    fn load_read(&mut self) {
        self.read.clear();
        let Some(path) = self.read_path() else { return };
        for line in fs::read_to_string(path).unwrap_or_default().lines() {
            if let Some((k, v)) = line.split_once('=') {
                if let Ok(v) = v.parse() {
                    self.read.insert(k.to_string(), v);
                }
            }
        }
    }

    fn mark_read(&mut self, channel: &str, at: u64) {
        if self.read.get(channel).copied().unwrap_or(0) >= at {
            return;
        }
        self.set_read(channel, at);
    }

    /// Sets the read mark, also back to an earlier time.
    fn set_read(&mut self, channel: &str, at: u64) {
        self.read.insert(channel.to_string(), at);
        if let Some(path) = self.read_path() {
            let body: String = self.read.iter().map(|(k, v)| format!("{k}={v}\n")).collect();
            let _ = fs::write(path, body);
        }
    }

    fn image(&self, file: &Option<String>) -> Option<Image> {
        thread_local! {
            // a file never changes under its name; without this every refresh unpacks all pictures again
            static SEEN: RefCell<HashMap<String, Image>> = RefCell::new(HashMap::new());
        }
        let name = file.as_ref()?;
        if let Some(img) = SEEN.with(|s| s.borrow().get(name).cloned()) {
            return Some(img);
        }
        let img = Image::load_from_path(&self.media.dir().join(name)).ok()?;
        SEEN.with(|s| s.borrow_mut().insert(name.clone(), img.clone()));
        Some(img)
    }
}

fn app_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("SUBNET_DATA_DIR") {
        return PathBuf::from(dir);
    }
    let base = std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
    base.join("net.subnet.desktop")
}

fn sign_in(ui: &AppWindow, app: &mut App, acc: Account, remember: bool) {
    if remember { let _ = app.session.set(&acc.id); } else { app.session.clear(); }
    app.me = Some(acc);
    app.load_read();
    // the open chat shows the waiting pictures of this account
    ui.global::<Ui>().set_att_peer("".into());
    if let Some(me) = &app.me { load_unsent(&app.dir, &me.id); }
    ui.set_auth_error("".into());
    ui.global::<Ui>().set_view("home".into());
    refresh(ui, app);
    let w = ui.as_weak();
    slint::Timer::single_shot(std::time::Duration::from_millis(50), move || {
        if let Some(ui) = w.upgrade() { sync_friends(&ui); }
    });
}

/// Changes to another account on this PC without typing anything again.
fn switch_to(ui: &AppWindow, app: &mut App, acc: Account) {
    if let Some(me) = &app.me {
        history::start(ui, &app.dir, &me.id);
        live::leave(&app.dir, &me.id);
    }
    if CALL.with(|c| c.borrow().is_some()) {
        end_call(ui, app, None);
    }
    let name = acc.display_name.clone();
    app.server.clear();
    app.channel.clear();
    app.dm.clear();
    let g = ui.global::<Ui>();
    g.set_overlay("".into());
    g.set_is_admin(false);
    g.set_is_mod(false);
    g.set_is_support(false);
    g.set_is_dev(false);
    g.set_is_founder(false);
    g.set_staff(false);
    sign_in(ui, app, acc, true);
    g.set_toast(crate::lang::say(format!("Du bist jetzt als {name} angemeldet.")).into());
}

fn auth_error(code: &str) -> &'static str {
    match code {
        "username_invalid" => tr("Der Benutzername braucht 3 bis 24 Zeichen: Buchstaben, Zahlen, Punkt, Strich oder Unterstrich."),
        "username_taken" => tr("Diesen Benutzernamen gibt es auf diesem PC schon."),
        "display_name_invalid" => tr("Der Anzeigename darf höchstens 32 Zeichen haben."),
        "password_too_short" => tr("Das Passwort braucht mindestens 8 Zeichen."),
        "invalid_credentials" => tr("Benutzername oder Passwort stimmen nicht."),
        "email_invalid" => tr("Das sieht nicht nach einer E-Mail-Adresse aus, z. B. du@beispiel.de."),
        "email_taken" => tr("Diese E-Mail-Adresse gehört auf diesem PC schon zu einem Konto."),
        _ => tr("Das hat nicht geklappt. Versuch es noch einmal."),
    }
}

fn data_error(code: &str) -> &'static str {
    match code {
        "invalid_name" => tr("Der Name braucht 1 bis 48 Zeichen."),
        "invalid_bio" => tr("Die Bio darf höchstens 1000 Zeichen haben."),
        "invalid_pronouns" => tr("Pronomen dürfen höchstens 40 Zeichen haben."),
        "invalid_status_text" => tr("Der Statustext darf höchstens 64 Zeichen haben."),
        "invalid_content" => tr("Nachrichten dürfen höchstens 4000 Zeichen haben."),
        "not_found" => tr("Das gibt es nicht mehr."),
        _ => tr("Das hat nicht geklappt. Versuch es noch einmal."),
    }
}

fn hex(c: Color) -> String {
    format!("#{:02x}{:02x}{:02x}", c.red(), c.green(), c.blue())
}

static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();

/// Seconds since SUBNET started; the UI counts song times from it.
pub fn clock() -> f32 {
    START.get_or_init(std::time::Instant::now).elapsed().as_secs_f32()
}

thread_local! {
    static COVER: RefCell<Vec<(usize, Image)>> = const { RefCell::new(Vec::new()) };
    /// The emoji.gg list once it has been loaded.
    static GG: RefCell<Vec<emojigg::Entry>> = const { RefCell::new(Vec::new()) };
    /// The webcam while it runs.
    static CAM: RefCell<Option<camera::Stream>> = const { RefCell::new(None) };
    /// Friends ticked in the "add to the chat" dialog.
    static PICKED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    /// The dialog makes a new group instead of adding to the open chat.
    static ADD_FRESH: RefCell<bool> = const { RefCell::new(false) };
    /// Looking at a server as one of its roles: (server, role).
    pub static VIEW_AS: RefCell<Option<(String, String)>> = const { RefCell::new(None) };
    /// A server you just joined, opened as soon as it arrives.
    pub static JOINED: RefCell<String> = const { RefCell::new(String::new()) };
    /// The app state, for work that finishes on another thread.
    static APP: RefCell<Option<Rc<RefCell<App>>>> = const { RefCell::new(None) };
}

thread_local! {
    /// The window, for pictures that arrive later and redraw it.
    static WIN: RefCell<Option<slint::Weak<AppWindow>>> = const { RefCell::new(None) };
    /// emoji.gg pictures by name: None while one loads or when there is none.
    static GG_IMG: RefCell<HashMap<String, Option<Image>>> = RefCell::new(HashMap::new());
    /// GIF profile pictures and banners as frames, by file name.
    static MOVING: RefCell<HashMap<String, (ModelRc<Image>, i32)>> = RefCell::new(HashMap::new());
}

/// Redraws with fresh data a moment later, once whatever runs now is done.
pub fn refresh_later() {
    slint::Timer::single_shot(std::time::Duration::from_millis(40), || {
        let (Some(ui), Some(a)) = (WIN.with(|w| w.borrow().as_ref().and_then(|w| w.upgrade())), APP.with(|a| a.borrow().clone())) else { return };
        let Ok(mut app) = a.try_borrow_mut() else { return };
        refresh(&ui, &mut app);
        // the preview while you edit your profile
        if app.me.is_some() {
            draft_pictures(&ui, &app);
        }
        drop(app);
    });
}

/// Fiber in any form: GIFs move and may be uploaded.
fn has_fiber(d: &UserData) -> bool {
    let w = &d.wallet;
    w.active("fiber").is_some() || w.active("fiber-classic").is_some() || w.redeemed.iter().any(|r| r == "fiber-lifetime")
}

/// An emoji.gg emoji by its name: your own file, or the picture loaded once from emoji.gg.
fn gg_image(app: &App, data: &UserData, slug: &str) -> Option<Image> {
    if let Some(i) = data.custom_emojis.iter().find(|e| e.slug == slug).and_then(|e| app.image(&Some(e.file.clone()))) {
        return Some(i);
    }
    if let Some(v) = GG_IMG.with(|c| c.borrow().get(slug).cloned()) {
        return v;
    }
    GG_IMG.with(|c| c.borrow_mut().insert(slug.to_string(), None));
    let known = data.servers.iter().flat_map(|s| s.emojis.iter()).find(|e| e.slug == slug && e.safe()).map(|e| e.image.clone());
    let slug = slug.to_string();
    std::thread::spawn(move || {
        // a friend's own emoji: its picture is found in the emoji.gg list
        let image = known.or_else(|| emojigg::list().ok()?.into_iter().find(|e| e.slug == slug).map(|e| e.image));
        let path = image.and_then(|image| emojigg::image(&emojigg::Entry { category: 0, title: String::new(), slug: slug.clone(), image, faves: 0 }));
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(img) = path.and_then(|p| Image::load_from_path(&p).ok()) {
                GG_IMG.with(|c| c.borrow_mut().insert(slug, Some(img)));
                refresh_later();
            }
        });
    });
    None
}

/// A bio cut into words and emotes ("{e:slug}"); empty when it has none, so the markdown view is used.
fn bio_parts(text: &str, img: impl Fn(&str) -> Option<Image>) -> Vec<BioPart> {
    if !text.contains("{e:") {
        return Vec::new();
    }
    let word = |w: &str| BioPart { text: w.into(), ..Default::default() };
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(i) = rest.find("{e:") {
        out.extend(rest[..i].split_whitespace().map(word));
        let tail = &rest[i + 3..];
        let Some(j) = tail.find('}') else { rest = &rest[i..]; break };
        let slug = &tail[..j];
        match img(slug) {
            Some(img) => out.push(BioPart { gg: true, img, ..Default::default() }),
            None => out.push(word(&rest[i..i + 4 + j])),
        }
        rest = &tail[j + 1..];
    }
    out.extend(rest.split_whitespace().map(word));
    out
}

/// An emote's picture for the UI, while the app is free to look.
fn emote_now(slug: &str) -> Option<Image> {
    let a = APP.with(|a| a.borrow().clone())?;
    let app = a.try_borrow().ok()?;
    let data = app.data()?;
    gg_image(&app, &data, slug)
}

/// The frames of a GIF profile picture or banner; empty for a still picture.
fn moving(app: &App, file: &Option<String>, side: u32, most: usize) -> (ModelRc<Image>, i32) {
    let Some(name) = file.as_ref().filter(|f| f.ends_with(".gif")) else { return (ModelRc::default(), 0) };
    // always the same list for the same file, so a refresh does not redraw what already moves
    if let Some(known) = MOVING.with(|m| m.borrow().get(name).cloned()) {
        return known;
    }
    let Ok(b) = fs::read(app.media.dir().join(name)) else { return (ModelRc::default(), 0) };
    let put = |name: &str, d: Option<gifs::Decoded>| {
        let got = d.filter(|d| d.frames.len() > 1).map(|d| (model(d.frames.into_iter().map(Image::from_rgba8).collect()), d.frame_ms as i32)).unwrap_or_default();
        MOVING.with(|m| m.borrow_mut().insert(name.to_string(), got.clone()));
        got
    };
    if b.len() < 400 * 1024 {
        return put(name, gifs::decode_to(&b, side, most));
    }
    // a big one stands still for a moment and starts moving once its frames are ready
    put(name, None);
    let name = name.clone();
    std::thread::spawn(move || {
        let d = gifs::decode_to(&b, side, most);
        let _ = slint::invoke_from_event_loop(move || {
            put(&name, d);
            refresh_later();
        });
    });
    (ModelRc::default(), 0)
}

/// Without Fiber a GIF becomes its first picture, so it stands still for everyone.
fn still_if_needed(app: &App, file: Option<String>) -> Option<String> {
    let name = file?;
    if !name.ends_with(".gif") || app.data().is_some_and(|d| has_fiber(&d)) {
        return Some(name);
    }
    let png = fs::read(app.media.dir().join(&name)).ok().and_then(|b| gifs::still_png(&b));
    Some(png.and_then(|p| app.media.save(&p).ok()).unwrap_or(name))
}

/// A song for the activity card, with the cover decoded once.
pub fn song_of(a: &activity::Activity) -> Song {
    let mut song = Song { pos: a.pos_ms as f32 / 1000.0, len: a.len_ms as f32 / 1000.0, stamp: a.stamp, playing: a.playing, ..Default::default() };
    if let Some(bytes) = &a.cover {
        let key = std::sync::Arc::as_ptr(bytes) as usize;
        let img = COVER.with(|c| {
            if let Some((_, i)) = c.borrow().iter().find(|(k, _)| *k == key) {
                return Some(i.clone());
            }
            let rgba = image::load_from_memory(bytes).ok()?.thumbnail(160, 160).to_rgba8();
            let buf = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(rgba.as_raw(), rgba.width(), rgba.height());
            let i = Image::from_rgba8(buf);
            let mut c = c.borrow_mut();
            if c.len() >= 12 {
                c.remove(0);
            }
            c.push((key, i.clone()));
            Some(i)
        });
        if let Some(i) = img {
            song.has_cover = true;
            song.cover = i;
        }
    }
    song
}

pub fn model<T: Clone + 'static>(v: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(v))
}

/// Puts new rows into the list that is already on screen. A fresh list would throw away every row
/// and build it again: that costs a frame, and a row under the mouse loses its hover.
pub fn keep<T: Clone + PartialEq + 'static>(old: ModelRc<T>, v: Vec<T>) -> ModelRc<T> {
    match old.as_any().downcast_ref::<VecModel<T>>() {
        Some(m) if m.row_count() == v.len() => {
            for (i, x) in v.into_iter().enumerate() {
                if m.row_data(i).as_ref() != Some(&x) {
                    m.set_row_data(i, x);
                }
            }
            old
        }
        _ => model(v),
    }
}

/// Where the data folder is, written the way this system writes it, and which system it is.
fn data_place() -> (String, &'static str) {
    let dir = app_dir();
    let os = if cfg!(target_os = "macos") { "mac" } else if cfg!(windows) { "windows" } else { "linux" };
    let shown = if cfg!(windows) {
        match std::env::var_os("APPDATA").map(PathBuf::from) {
            Some(base) if dir.starts_with(&base) => format!("%APPDATA%\\{}", dir.strip_prefix(&base).unwrap_or(&dir).display()),
            _ => dir.display().to_string(),
        }
    } else {
        match std::env::var_os("HOME").map(PathBuf::from) {
            Some(home) if dir.starts_with(&home) => format!("~/{}", dir.strip_prefix(&home).unwrap_or(&dir).display()),
            _ => dir.display().to_string(),
        }
    };
    (shown, os)
}

/// Opens a file with the program the system picks for it.
fn open_file(path: &std::path::Path) {
    #[cfg(windows)]
    let _ = std::process::Command::new("rundll32").arg("url.dll,FileProtocolHandler").arg(path).spawn();
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(path).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let _ = std::process::Command::new("xdg-open").arg(path).spawn();
}

/// Kinds that only show something and never run.
fn safe_to_open(path: &std::path::Path) -> bool {
    let kind = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    ["mp4", "webm", "mov", "mkv", "png", "jpg", "jpeg", "gif", "webp", "txt", "log", "pdf"].contains(&kind.as_str())
}

/// Shows a file in its folder without opening it.
fn show_in_folder(path: &std::path::Path) {
    #[cfg(windows)]
    let _ = std::process::Command::new("explorer").arg("/select,").arg(path).spawn();
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg("-R").arg(path).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    if let Some(dir) = path.parent() {
        open_file(dir);
    }
}

/// Where a song opens: Spotify itself when it is on this PC, otherwise its web page.
fn song_link(name: &str, artist: &str, app: bool) -> String {
    let words: String = format!("{name} {artist}").trim().bytes().take(300).map(|b| if b.is_ascii_alphanumeric() { (b as char).to_string() } else { format!("%{b:02X}") }).collect();
    if app { format!("spotify:search:{words}") } else { format!("https://open.spotify.com/search/{words}") }
}

fn open_song(name: &str, artist: &str) {
    if name.is_empty() {
        return;
    }
    let at = |var: &str, rest: &str| std::env::var_os(var).is_some_and(|d| PathBuf::from(d).join(rest).exists());
    let app = at("APPDATA", "Spotify/Spotify.exe") || at("LOCALAPPDATA", "Microsoft/WindowsApps/Spotify.exe");
    open_url(&song_link(name, artist, app));
}

pub fn open_url(url: &str) {
    if url.starts_with("http://") || url.starts_with("https://") || url.starts_with("spotify:search:") {
        // a Mac has no rundll32: there the links did nothing
        #[cfg(windows)]
        let _ = std::process::Command::new("rundll32").args(["url.dll,FileProtocolHandler", url]).spawn();
        #[cfg(target_os = "macos")]
        let _ = std::process::Command::new("open").arg(url).spawn();
        #[cfg(all(unix, not(target_os = "macos")))]
        let _ = std::process::Command::new("xdg-open").arg(url).spawn();
    }
}

thread_local! {
    /// Invite links made in this run, by server.
    static INVITES: RefCell<HashMap<String, String>> = RefCell::new(HashMap::new());
}

/// The link to share for a server; a network invite is made in the background the first time.
fn invite_link(ui: &AppWindow, app: &App, server: &userdata::Server) -> String {
    if !server.net {
        return tr("Der Server geht gerade online. Gleich gibt es hier einen Link.").into();
    }
    if let Some(l) = INVITES.with(|i| i.borrow().get(&server.id).cloned()) {
        return l;
    }
    let (Some(me), gid) = (app.me.as_ref().map(|m| m.id.clone()), server.id.clone()) else { return String::new() };
    let (Some(token), Some(key)) = (net::token(&app.dir, &me), netguild::key(&app.dir, &me, &gid)) else {
        return tr("Dein Schlüssel für diesen Server kommt noch. Gleich gibt es hier einen Link.").into();
    };
    INVITES.with(|i| i.borrow_mut().insert(gid.clone(), tr("Link wird erstellt …").into()));
    let w = ui.as_weak();
    std::thread::spawn(move || {
        let r = netguild::invite(&token, &gid, 0, 0);
        let _ = slint::invoke_from_event_loop(move || {
            match r {
                Ok(code) if !code.is_empty() => {
                    let l = netguild::link(&code, &netguild::hex(&key));
                    INVITES.with(|i| i.borrow_mut().insert(gid.clone(), l.clone()));
                    if let Some(ui) = w.upgrade() {
                        if APP.with(|a| a.borrow().as_ref().is_some_and(|a| a.try_borrow().is_ok_and(|a| a.server == gid))) {
                            ui.global::<Ui>().set_invite_link(l.into());
                        }
                    }
                }
                Err(net::NetError::Said(_, m)) => {
                    INVITES.with(|i| i.borrow_mut().remove(&gid));
                    if let Some(ui) = w.upgrade() { ui.global::<Ui>().set_invite_link(m.into()); }
                }
                _ => {
                    INVITES.with(|i| i.borrow_mut().remove(&gid));
                }
            }
        });
    });
    tr("Link wird erstellt …").into()
}

thread_local! {
    /// Pictures of servers in the network list: (server, kind, version) -> file.
    static NET_PICS: RefCell<HashMap<(String, String, i64), String>> = RefCell::new(HashMap::new());
}

/// The mark before a server's name: partner, verified, or its Uplink stage.
fn server_mark(s: &userdata::Server) -> String {
    if s.partner {
        return "partner".into();
    }
    if s.verified {
        return "verified".into();
    }
    let links = guildsync::snap(&s.id).map(|g| g.links).unwrap_or(0);
    match netguild::stage(links) {
        0 => String::new(),
        n => format!("stage{n}"),
    }
}

/// Puts a picture into the profile draft and remembers it for next time.
fn use_avatar(ui: &AppWindow, app: &mut App, file: String) {
    let g = ui.global::<Ui>();
    app.draft_avatar = Some(file.clone());
    draft_pictures(ui, app);
    g.set_d_media_dirty(true);
    g.set_d_error("".into());
    let _ = app.update(move |d, _| {
        let r = &mut d.settings.recent_avatars;
        r.retain(|x| *x != file);
        r.insert(0, file);
        r.truncate(6);
        Ok(())
    });
}

/// GIF ideas for a profile picture, led by words from the last message someone sent you.
fn avatar_ideas(app: &App) -> Vec<String> {
    let me = app.me.as_ref().map(|m| m.id.clone()).unwrap_or_default();
    let mut last: Option<(u64, String)> = None;
    if let Some(d) = app.data() {
        let all = d.dms.iter().chain(d.servers.iter().flat_map(|s| s.messages.iter()));
        for m in all {
            if m.author_id != me && !gifs::is_gif_message(&m.content) && last.as_ref().map_or(true, |l| m.created_at > l.0) {
                last = Some((m.created_at, m.content.clone()));
            }
        }
    }
    const SKIP: [&str; 24] = ["aber", "auch", "dann", "dass", "denn", "doch", "eine", "einen", "einer", "habe", "hast", "heute", "noch", "nicht", "oder", "schon", "sein", "sind", "über", "und", "wenn", "wird", "mal", "gerade"];
    let mut out: Vec<String> = Vec::new();
    if let Some((_, text)) = last {
        for w in text.split(|c: char| !c.is_alphabetic()) {
            let w = w.to_lowercase();
            if w.chars().count() >= 4 && !SKIP.contains(&w.as_str()) && !out.contains(&w) {
                out.push(w);
            }
            if out.len() == 3 {
                break;
            }
        }
    }
    for w in ["hallo", "cool", "katze", "tanzen", "anime"] {
        if out.len() >= 6 {
            break;
        }
        if !out.iter().any(|x| x == w) {
            out.push(w.to_string());
        }
    }
    out
}

/// Fills the SUBNET Netzwerk list on the Discover page.
fn load_network(ui: &AppWindow, app: &App) {
    let Some(me) = app.me.as_ref().map(|m| m.id.clone()) else { return };
    let Some(token) = net::token(&app.dir, &me) else { return };
    let known: HashMap<(String, String, i64), String> = NET_PICS.with(|p| p.borrow().clone());
    ui.global::<Ui>().set_net_loading(true);
    let w = ui.as_weak();
    std::thread::spawn(move || {
        let v = netguild::network(&token).unwrap_or_default();
        let mode = v["mode"].as_str().unwrap_or("verified").to_string();
        let list: Vec<serde_json::Value> = v["servers"].as_array().cloned().unwrap_or_default();
        let mut pics: Vec<((String, String, i64), Vec<u8>)> = Vec::new();
        for s in &list {
            let id = s["id"].as_str().unwrap_or_default().to_string();
            for kind in ["avatar", "banner"] {
                let ver = s[format!("{kind}_v")].as_i64().unwrap_or(0);
                let key = (id.clone(), kind.to_string(), ver);
                if ver > 0 && !known.contains_key(&key) {
                    if let Some(b) = netguild::picture(&id, kind) {
                        pics.push((key, b));
                    }
                }
            }
        }
        let _ = slint::invoke_from_event_loop(move || {
            let (Some(ui), Some(a)) = (w.upgrade(), APP.with(|a| a.borrow().clone())) else { return };
            let Ok(app) = a.try_borrow() else { return };
            for (key, bytes) in pics {
                if let Ok(f) = app.media.save(&bytes) {
                    NET_PICS.with(|p| p.borrow_mut().insert(key, f));
                }
            }
            guildsync::NET_MODE.with(|m| *m.borrow_mut() = mode);
            let mine: Vec<String> = app.data().map(|d| d.servers.iter().map(|s| s.id.clone()).collect()).unwrap_or_default();
            let pic = |id: &str, kind: &str, ver: i64| NET_PICS.with(|p| p.borrow().get(&(id.to_string(), kind.to_string(), ver)).cloned()).and_then(|f| app.image(&Some(f)));
            let items: Vec<NetServer> = list
                .iter()
                .filter(|s| !s.is_null())
                .map(|s| {
                    let id = s["id"].as_str().unwrap_or_default().to_string();
                    let name = s["name"].as_str().unwrap_or_default().to_string();
                    let avatar = pic(&id, "avatar", s["avatar_v"].as_i64().unwrap_or(0));
                    let banner = pic(&id, "banner", s["banner_v"].as_i64().unwrap_or(0));
                    let stage = netguild::stage(s["links"].as_i64().unwrap_or(0));
                    let partner = s["partner"].as_bool().unwrap_or(false);
                    let verified = s["verified"].as_bool().unwrap_or(false);
                    NetServer {
                        mark: if partner { "partner".into() } else if verified { "verified".into() } else if stage > 0 { format!("stage{stage}").into() } else { "".into() },
                        joined: mine.contains(&id),
                        initials: view::server_initials(&name).into(),
                        name: name.into(),
                        blurb: s["blurb"].as_str().unwrap_or_default().into(),
                        members: s["members"].as_i64().unwrap_or(0) as i32,
                        voice: s["in_voice"].as_i64().unwrap_or(0) as i32,
                        verified: s["verified"].as_bool().unwrap_or(false),
                        partner: s["partner"].as_bool().unwrap_or(false),
                        color: view::color(s["color"].as_str().unwrap_or("#7c4dff")),
                        has_avatar: avatar.is_some(),
                        avatar: avatar.unwrap_or_default(),
                        has_banner: banner.is_some(),
                        banner: banner.unwrap_or_default(),
                        id: id.into(),
                    }
                })
                .collect();
            let g = ui.global::<Ui>();
            g.set_net_list(model(items));
            g.set_net_loading(false);
        });
    });
}

/// Everyone else sitting in a voice channel of a network server.
fn voice_people(app: &App, data: &UserData, me: &str, guild: &str, channel: &str) -> Vec<VoicePerson> {
    guildsync::voice(guild, channel)
        .into_iter()
        .filter(|(id, _)| id != me)
        .map(|(id, mic)| {
            let f = data.friends.iter().find(|f| f.id == id);
            let p = netguild::person(&id);
            let name = f.map(|f| f.shown_name().to_string()).or_else(|| p.as_ref().map(|p| p.0.clone())).unwrap_or_else(|| "SUBNET-Nutzer".into());
            let accent = f.map(|f| f.accent.clone()).or_else(|| p.as_ref().map(|p| p.2.clone())).filter(|a| !a.is_empty()).unwrap_or_else(|| "#8a849e".into());
            let img = f.and_then(|f| app.image(&f.avatar)).or_else(|| guildsync::face(&id).and_then(|x| app.image(&Some(x))));
            VoicePerson { initials: view::initials(&name).into(), name: name.into(), accent: view::color(&accent), has_image: img.is_some(), img: img.unwrap_or_default(), mic, id: id.into() }
        })
        .collect()
}

fn switch_item(label: &str, sub: &str, icon: &str, server: &str, channel: &str, page: &str) -> SwitchItem {
    SwitchItem { label: label.into(), sub: sub.into(), icon: icon.into(), server: server.into(), channel: channel.into(), page: page.into() }
}

pub fn member_since(ts: u64) -> String {
    use chrono::TimeZone;
    chrono::Local.timestamp_opt(ts as i64, 0).single().map(|d| lang::date(d.date_naive())).unwrap_or_default()
}

fn fill_settings(g: &Ui, s: &userdata::Settings) {
    g.set_s_allow_dms(s.allow_dms);
    g.set_s_message_requests(s.message_requests);
    g.set_s_fr_everyone(s.fr_everyone);
    g.set_s_fr_fof(s.fr_friends_of_friends);
    g.set_s_fr_members(s.fr_server_members);
    g.set_s_message_sounds(s.message_sounds);
    g.set_s_ui_sounds(s.ui_sounds);
    g.set_s_startup_sound(s.startup_sound);
    let pick = |k: &str| s.sound_picks.get(k).copied().filter(|v| (1..=5).contains(v)).unwrap_or(1) as i32;
    g.set_s_snd_mute(pick("mute"));
    g.set_s_snd_message(pick("message"));
    g.set_s_snd_dial(pick("dial"));
    g.set_s_snd_ring(pick("ring"));
    g.set_s_reduce_motion(s.reduce_motion);
    g.set_s_spam(s.spam_filter.clone().into());
    g.set_s_volume(s.sound_volume);
    g.set_s_input(s.input_device.clone().unwrap_or_default().into());
    g.set_s_output(s.output_device.clone().unwrap_or_default().into());
    g.set_s_theme(s.theme.clone().into());
    g.set_s_language(s.language.clone().into());
    g.set_s_time_format(s.time_format.clone().into());
    g.set_s_text_size(s.text_size);
    g.set_s_density(s.density.clone().into());
    g.set_s_backdrop(s.backdrop.clone().into());
    g.set_s_msg_display(s.message_display.clone().into());
    g.set_s_group_gap(s.group_gap);
    g.set_s_saturation(s.saturation);
    g.set_s_underline(s.underline_links);
    g.set_s_high_contrast(s.high_contrast);
    g.set_s_dev_mode(s.dev_mode);
    g.set_s_silent_typing(s.silent_typing);
    g.set_s_show_games(s.show_games);
    g.set_s_keep_activity(s.keep_activity);
    g.set_s_show_history(s.show_history);
    g.set_s_history_music(s.history_music);
    g.set_s_history_games(s.history_games);
    g.set_quick_reacts(model(quick_reacts(&s.react_log).into_iter().map(SharedString::from).collect()));
    g.set_s_show_music(s.show_music);
    g.set_s_tray(s.minimize_to_tray);
    g.set_s_autostart(s.start_with_windows);
    g.set_s_start_min(s.start_minimized);
    g.set_s_noise(s.noise_suppression.clone().into());
    g.set_s_echo(s.echo_cancellation);
    g.set_s_agc(s.auto_gain);
    g.set_s_auto_sens(s.auto_sensitivity);
    g.set_s_sens(s.input_sensitivity);
    g.set_s_in_vol(s.input_volume);
    g.set_s_out_vol(s.output_volume);
    g.set_clock_preview(view::clock(chrono::Local::now().timestamp() as u64, s).into());
}

/// Applies the look settings (theme, sizes, density) to a window's Theme global.
pub fn apply_theme(t: &Theme, s: &userdata::Settings) {
    t.set_mode(s.theme.clone().into());
    t.set_chat_size(s.text_size.clamp(12.0, 24.0));
    t.set_density(s.density.clone().into());
    t.set_backdrop(s.backdrop.clone().into());
    t.set_group_gap(s.group_gap.clamp(0.0, 24.0));
    t.set_saturation(s.saturation.clamp(0.0, 1.0));
    t.set_underline_links(s.underline_links);
    t.set_high_contrast(s.high_contrast);
    t.set_compact_messages(s.message_display == "compact");
    t.set_calm(s.reduce_motion);
}

/// Copies the saved profile into the editor's draft.
fn reset_draft(ui: &AppWindow, app: &mut App) {
    let (Some(me), Some(d)) = (app.me.clone(), app.data()) else { return };
    let g = ui.global::<Ui>();
    g.set_d_name(me.display_name.into());
    g.set_d_bio(d.profile.bio.clone().into());
    g.set_d_fav_game(d.profile.fav_game.clone().into());
    g.set_d_rotation(d.profile.rotation.join(", ").into());
    // the games you like hold the favourite and those in rotation too
    let mut likes = d.profile.likes.clone();
    for x in std::iter::once(&d.profile.fav_game).chain(d.profile.rotation.iter()) {
        if !x.is_empty() && !likes.iter().any(|l| l.eq_ignore_ascii_case(x)) {
            likes.push(x.clone());
        }
    }
    g.set_d_likes(likes.join(", ").into());
    board_picks(ui);
    g.set_d_status(d.profile.status_text.clone().into());
    g.set_d_pronouns(d.profile.pronouns.clone().into());
    g.set_d_accent(view::color(&d.profile.accent_color));
    let l = &d.profile.look;
    g.set_d_grad(!l.accent2.is_empty());
    g.set_d_accent2(view::color(if l.accent2.is_empty() { &d.profile.accent_color } else { &l.accent2 }));
    g.set_d_font(l.font.clone().into());
    g.set_d_fx(l.fx.clone().into());
    let (c1, c2) = friends::name_colors(l);
    g.set_d_nc1(c1);
    g.set_d_nc2(c2);
    g.set_d_frame("".into());
    g.set_d_plate("".into());
    app.draft_avatar = d.profile.avatar.clone();
    app.draft_banner = d.profile.banner.clone();
    draft_pictures(ui, app);
    g.set_d_media_dirty(false);
    g.set_d_error("".into());
}

fn game_list(s: &str) -> Vec<String> {
    s.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect()
}

fn game_pick(name: &str, fav: &str, rot: &[String], liked: &[String]) -> GamePick {
    let it = friends::game(name);
    GamePick {
        name: it.name, initials: it.initials, tone: it.tone, has_art: it.has_art, art: it.art,
        fav: !fav.is_empty() && fav.eq_ignore_ascii_case(name),
        rot: rot.iter().any(|r| r.eq_ignore_ascii_case(name)),
        picked: liked.iter().any(|l| l.eq_ignore_ascii_case(name)),
    }
}

/// The picked games of the board draft as tiles, and the search results marked.
fn board_picks(ui: &AppWindow) {
    let g = ui.global::<Ui>();
    let (fav, rot, liked) = (g.get_d_fav_game().to_string(), game_list(&g.get_d_rotation()), game_list(&g.get_d_likes()));
    g.set_d_games(model(liked.iter().map(|n| game_pick(n, &fav, &rot, &liked)).collect()));
    let found: Vec<String> = g.get_game_results().iter().map(|r| r.name.to_string()).collect();
    g.set_game_results(model(found.iter().map(|n| game_pick(n, &fav, &rot, &liked)).collect()));
}

/// The draft picture and banner in the preview, moving with Fiber.
fn draft_pictures(ui: &AppWindow, app: &App) {
    let g = ui.global::<Ui>();
    let fiber = app.data().is_some_and(|d| has_fiber(&d));
    let av = app.image(&app.draft_avatar);
    g.set_d_has_avatar(av.is_some());
    g.set_d_avatar(av.unwrap_or_default());
    let bn = app.image(&app.draft_banner);
    g.set_d_has_banner(bn.is_some());
    g.set_d_banner(bn.unwrap_or_default());
    let (a, ams) = if fiber { moving(app, &app.draft_avatar, 256, 400) } else { (ModelRc::default(), 0) };
    let (b, bms) = if fiber { moving(app, &app.draft_banner, 400, 400) } else { (ModelRc::default(), 0) };
    g.set_d_anim(a);
    g.set_d_anim_ms(ams);
    if let Some(name) = app.draft_banner.as_ref().filter(|_| fiber && g.get_d_has_banner()) {
        let (one, all) = glow::of(name, &g.get_d_banner(), &b, bms);
        g.set_d_glow(one);
        g.set_d_glows(all);
    }
    g.set_d_banim(b);
    g.set_d_banim_ms(bms);
}

fn media_error(code: &str) -> &'static str {
    match code {
        "too_large" => tr("Das Bild ist größer als 10 MB."),
        "unsupported_type" => tr("Das Format geht nicht. Nimm PNG, JPG, WEBP oder GIF."),
        _ => tr("Das Bild konnte nicht gespeichert werden."),
    }
}

/// The dots someone kept, as pictures and names.
fn push_saved(g: &Ui, d: &UserData) {
    // a third into the animation shows more than its first frame
    g.set_st_saved(model(d.saved_designs.iter().map(|s| studio::frame_image(&s.frames[s.frames.len() / 3])).collect()));
    g.set_st_saved_names(model(d.saved_designs.iter().map(|s| s.name.clone().into()).collect()));
}

/// Shows the studio's design in the window.
fn push_studio(ui: &AppWindow, st: &studio::Studio) {
    let g = ui.global::<Ui>();
    let frame = st.frame();
    g.set_st_cells(model(frame.iter().map(|p| studio::pixel_to_color(*p)).collect()));
    let onion: Vec<Color> = if st.current > 0 {
        st.frames[st.current - 1].iter().map(|p| if *p == 0 { Color::from_argb_u8(13, 255, 255, 255) } else { studio::pixel_to_color(*p).with_alpha(0.18) }).collect()
    } else {
        Vec::new()
    };
    g.set_st_onion_cells(model(onion));
    g.set_st_thumbs(model(st.frames.iter().map(|f| studio::frame_image(f)).collect()));
    g.set_st_current(st.current as i32);
    g.set_st_tool(st.tool.clone().into());
    g.set_st_color(view::color(&st.color));
    g.set_st_color_index(studio::PALETTE.iter().position(|c| *c == st.color).map(|i| i as i32).unwrap_or(-1));
    g.set_st_onion(st.onion);
    g.set_st_playing(st.playing);
    g.set_st_fps(st.fps as i32);
    g.set_st_name(st.name.clone().into());
    g.set_st_bubble_bg(view::color(&st.bubble.bg));
    g.set_st_bubble_fg(view::color(&st.bubble.fg));
    g.set_st_bubble_accent(view::color(&st.bubble.accent));
    g.set_st_bubble_index(studio::BUBBLES.iter().position(|b| b.1 == st.bubble.bg && b.2 == st.bubble.fg).map(|i| i as i32).unwrap_or(-1));
    if !(st.playing && st.frames.len() > 1) {
        g.set_st_preview(studio::frame_image(frame));
    }
}

/// Pushes the current state of the signed-in account into the window.
fn refresh(ui: &AppWindow, app: &mut App) {
    let t = std::time::Instant::now();
    refresh_all(ui, app);
    devshot::took("refresh", t);
}

fn refresh_all(ui: &AppWindow, app: &mut App) {
    let g = ui.global::<Ui>();
    fill_saved(ui, app);
    let Some(me) = app.me.clone() else {
        ui.set_signed_in(false);
        return;
    };
    apply_language(ui, app);
    // old servers: the fixed text and voice groups become categories
    if app.data().is_some_and(|d| d.servers.iter().any(|s| !s.categorized)) {
        let _ = app.update(|d, _| {
            userdata::ensure_categories(d);
            Ok(())
        });
    }
    // T3x gets a test friend to try chatting with.
    if me.username == "t3x" || std::env::var_os("SUBNET_STEPS").is_some() {
        let _ = app.update(|d, _| {
            social::ensure_test_friend(d);
            Ok(())
        });
    }
    let Some(data) = app.data() else { return };
    ui.set_signed_in(true);
    g.set_display_name(me.display_name.clone().into());
    g.set_username(me.username.clone().into());
    g.set_email(me.email.clone().into());
    g.set_initials(view::initials(&me.display_name).into());
    g.set_bio(data.profile.bio.clone().into());
    g.set_status_text(data.profile.status_text.clone().into());
    g.set_emoji_limit(userdata::emoji_limit(&data) as i32);
    g.set_own_emojis(model(
        data.custom_emojis
            .iter()
            .filter_map(|e| app.image(&Some(e.file.clone())).map(|img| OwnEmoji { name: e.name.clone().into(), slug: e.slug.clone().into(), img, animated: e.animated }))
            .collect(),
    ));
    fill_emoji_packs(app, &data, &g);
    g.set_me_item(friends::me_item(app, &me, &data, false, g.get_profile_badges()));
    g.set_status_emoji(data.profile.status_emoji.clone().into());
    {
        let slug = data.profile.status_emoji.strip_prefix("gg:").unwrap_or_default();
        let img = data.custom_emojis.iter().find(|e| !slug.is_empty() && e.slug == slug).and_then(|e| app.image(&Some(e.file.clone())));
        g.set_status_emoji_gg(img.is_some());
        g.set_status_emoji_img(img.unwrap_or_default());
    }
    g.set_accent(view::color(&data.profile.accent_color));
    g.set_subnet_id(view::subnet_id(&me.id).into());
    if g.get_my_id() != me.id.as_str() {
        g.set_my_number(0);
    }
    g.set_my_id(me.id.clone().into());
    let kind = view::presence_kind(&data);
    g.set_presence(view::presence_code(kind).into());
    g.set_presence_label(view::presence_label(kind, &data).into());
    let av = app.image(&data.profile.avatar);
    g.set_has_avatar(av.is_some());
    g.set_avatar(av.unwrap_or_default());
    let bn = app.image(&data.profile.banner);
    g.set_has_banner(bn.is_some());
    g.set_banner(bn.unwrap_or_default());
    g.set_member_since(member_since(me.created_at).into());
    fill_settings(&g, &data.settings);
    *app.sound.picks.borrow_mut() = data.settings.sound_picks.clone();
    let mut server = data.profile.server_badges.clone();
    if wallet::has_lifetime(&data.wallet) {
        server.push("fiber-lifetime".into());
    }
    let mine = badges::resolve(&data.profile.badge_codes, &me.id, &server, me.created_at);
    g.set_fiber_lifetime(wallet::has_lifetime(&data.wallet));
    let mut all: Vec<BadgeItem> = badges::BADGES
        .iter()
        // Bug Hunter and Data Distributor have their own stage ladders
        .filter(|b| !b.id.starts_with("bughunter") && !b.id.starts_with("distributor"))
        .map(|b| {
            let holder = HOLDERS.with(|h| h.borrow().iter().find(|(badge, _)| badge == b.id).map(|(_, f)| (f.id.clone(), f.display_name.clone())));
            BadgeItem {
                id: b.id.into(), name: tr(b.name).into(), desc: tr(b.desc).into(), how: tr(b.how).into(), rarity: b.rarity.into(), owned: mine.contains(&b.id),
                holder: holder.as_ref().map(|h| h.1.clone()).unwrap_or_default().into(),
                holder_id: holder.map(|h| h.0).unwrap_or_default().into(),
                count: BADGE_COUNTS.with(|c| c.borrow().iter().find(|(id, _)| id == b.id).map(|(_, n)| *n as i32).unwrap_or(-1)),
            }
        })
        .collect();
    // the ones you have come first, top left; the rest keep their order
    all.sort_by_key(|b| !b.owned);
    g.set_badges(keep(g.get_badges(), all));
    g.set_staff(mine.contains(&"founder") || mine.contains(&"moderator") || g.get_is_admin() || g.get_is_mod() || g.get_is_support());
    g.set_founder(mine.contains(&"founder"));
    g.set_my_badges(model(mine.iter().map(|b| SharedString::from(*b)).collect()));
    match &data.status_design {
        Some(d) if !d.frames.is_empty() => {
            app.worn = d.frames.iter().map(|f| studio::frame_image(f)).collect();
            app.worn_fps = d.fps.clamp(1, 30);
            app.worn_shown = usize::MAX;
            g.set_has_design(true);
            g.set_custom_dot(app.worn[0].clone());
            g.set_st_name_worn(if d.name.is_empty() { tr("Eigener Status").into() } else { d.name.clone().into() });
        }
        _ => {
            app.worn.clear();
            g.set_has_design(false);
        }
    }
    if g.get_st_saved().row_count() != data.saved_designs.len() {
        push_saved(&g, &data);
    }
    fill_wallet(&g, &me, &data);
    ui.global::<Theme>().set_fiber(has_fiber(&data));
    let all_badges = arrange(profile_badges(&me, &data, &mine), &data.profile.badge_order, &data.profile.badge_hidden);
    push_shown(app, &data, &all_badges);
    g.set_badge_arrange(keep(g.get_badge_arrange(), all_badges.clone()));
    g.set_profile_badges(keep(g.get_profile_badges(), all_badges.into_iter().filter(|b| !b.off).collect()));
    if g.get_gif_favs().row_count() != data.settings.gif_favorites.len() {
        fill_gif_favs(ui, &data.settings.gif_favorites);
    }
    fill_emoji(&g, &data.settings);
    apply_theme(&ui.global::<Theme>(), &data.settings);
    g.set_pronouns(data.profile.pronouns.clone().into());
    g.set_mic_muted(data.settings.mic_muted);
    g.set_deafened(data.settings.deafened);
    g.set_link_protection(data.settings.link_protection);
    g.set_spam_filter_label(
        match data.settings.spam_filter.as_str() {
            "all" => tr("alle Nachrichten"),
            "off" => "aus",
            _ => tr("Nachrichten von Fremden"),
        }
        .into(),
    );

    // A server that vanished (deleted) sends you home.
    if !app.server.is_empty() && !data.servers.iter().any(|s| s.id == app.server) {
        app.server.clear();
        app.channel.clear();
        if g.get_view() == "server" {
            g.set_view("home".into());
        }
    }

    // Pick the open channel; reading it marks it read.
    if let Some(server) = data.servers.iter().find(|s| s.id == app.server) {
        let ch = server
            .channels
            .iter()
            .find(|c| c.id == app.channel)
            .or_else(|| server.channels.iter().find(|c| c.kind == ChannelKind::Text))
            .or(server.channels.first());
        if let Some(ch) = ch {
            app.channel = ch.id.clone();
            let last = server.messages.iter().filter(|m| m.channel_id == ch.id).map(|m| m.created_at).max();
            if let (Some(last), true) = (last, g.get_view() == "server") {
                app.mark_read(&ch.id, last);
            }
        }
    }

    let read = app.read.clone();
    let now = subnet_core::account::now_secs();
    let unread = |server: &userdata::Server, channel: &str| -> i32 {
        let mark = read.get(channel).copied().unwrap_or(0);
        let ch = server.channels.iter().find(|c| c.id == channel);
        // muted channels and "Nichts" count nothing, "Nur @Erwähnungen" only mentions
        let mode = match ch {
            Some(c) if c.is_muted(now) => "none",
            Some(c) => c.notify.as_str(),
            None => "",
        };
        if mode == "none" {
            return 0;
        }
        let tag = format!("@{}", me.username);
        server
            .messages
            .iter()
            .filter(|m| m.channel_id == channel && m.author_id != me.id && m.created_at > mark && !m.content.starts_with("unpin:"))
            .filter(|m| mode != "mentions" || m.content.contains("@everyone") || m.content.contains(&tag))
            .count() as i32
    };

    let servers: Vec<ServerItem> = data
        .servers
        .iter()
        .map(|s| {
            let icon = app.image(&s.icon);
            ServerItem {
                id: s.id.clone().into(),
                name: s.name.clone().into(),
                initials: view::server_initials(&s.name).into(),
                color: view::color(&s.color),
                unread: s.channels.iter().map(|c| unread(s, &c.id)).sum(),
                owner: s.owner_id == me.id,
                manage: s.owner_id == me.id || [subnet_core::guild::perm::MANAGE_SERVER, subnet_core::guild::perm::MANAGE_ROLES, subnet_core::guild::perm::MANAGE_CHANNELS, subnet_core::guild::perm::KICK, subnet_core::guild::perm::BAN, subnet_core::guild::perm::AUDIT].iter().any(|b| subnet_core::guild::can(s, &me.id, *b)),
                verified: s.verified,
                partner: s.partner,
                mark: server_mark(s).into(),
                hide_muted: s.hide_muted,
                has_icon: icon.is_some(),
                icon: icon.unwrap_or_default(),
                frames: servers::icon_frames(app, &s.icon).0,
                ms: servers::icon_frames(app, &s.icon).1,
            }
        })
        .collect();
    g.set_servers(keep(g.get_servers(), servers));
    g.set_uplink_servers(model(data.servers.iter().map(|s| SharedString::from(s.name.as_str())).collect()));

    let server = data.servers.iter().find(|s| s.id == app.server);
    g.set_active_server(server.map(|s| s.id.clone()).unwrap_or_default().into());
    g.set_active_channel("".into());
    if let Some(server) = server {
        g.set_server_name(server.name.clone().into());
        g.set_server_owner(server.owner_id == me.id);
        use subnet_core::guild::{self, perm};
        // "view as role": everything below is worked out for someone who has only that role
        let as_role = VIEW_AS.with(|v| v.borrow().clone()).filter(|(sid, r)| *sid == server.id && (r == guild::EVERYONE || server.roles.iter().any(|x| x.id == *r)));
        if as_role.is_none() {
            VIEW_AS.with(|v| *v.borrow_mut() = None);
        }
        g.set_view_as(as_role.as_ref().map(|x| x.1.clone()).unwrap_or_default().into());
        g.set_view_as_name(as_role.as_ref().and_then(|x| server.roles.iter().find(|r| r.id == x.1)).map(|r| r.name.clone()).unwrap_or_else(|| "@everyone".into()).into());
        g.set_view_as_roles(model(server.roles.iter().map(|r| SharedString::from(r.name.as_str())).collect()));
        let sim;
        let (server, who): (&userdata::Server, &str) = match &as_role {
            Some((_, r)) => {
                let mut c = server.clone();
                c.member_roles.insert("view-as".into(), if r == guild::EVERYONE { vec![] } else { vec![r.clone()] });
                sim = c;
                (&sim, "view-as")
            }
            None => (server, me.id.as_str()),
        };
        g.set_can_mod(guild::can(server, who, perm::KICK) || guild::can(server, who, perm::BAN));
        g.set_can_see_settings(server.owner_id == who || [perm::MANAGE_SERVER, perm::MANAGE_ROLES, perm::MANAGE_CHANNELS, perm::KICK, perm::BAN, perm::AUDIT].iter().any(|b| guild::can(server, who, *b)));
        g.set_server_net(server.net);
        g.set_server_verified(server.verified);
        g.set_server_partner(server.partner);
        g.set_server_mark(server_mark(server).into());
        {
            let am = &server.automod;
            g.set_am_words(am.words.join(", ").into());
            g.set_am_links(am.block_links);
            g.set_am_invites(am.block_invites);
            g.set_am_mentions(am.max_mentions as i32);
            g.set_am_caps(am.block_caps);
            g.set_am_age(am.min_age_days as i32);
            g.set_am_repeat(am.block_repeat);
        }
        g.set_server_listed(server.listed);
        g.set_server_blurb(guildsync::BLURBS.with(|b| b.borrow().get(&server.id).cloned()).unwrap_or_default().into());
        let banner = app.image(&server.banner);
        g.set_server_has_banner(banner.is_some());
        g.set_server_banner(banner.unwrap_or_default());
        g.set_net_only_verified(guildsync::NET_MODE.with(|m| m.borrow().as_str() != "all"));
        g.set_can_manage_channels(guild::can(server, who, perm::MANAGE_CHANNELS));
        g.set_can_manage_server(guild::can(server, who, perm::MANAGE_SERVER));
        // channels without "Kanäle ansehen" stay hidden
        let manage = guild::can(server, who, perm::MANAGE_CHANNELS);
        let seen: Vec<&userdata::Channel> = server
            .channels
            .iter()
            .filter(|c| guild::in_channel(server, who, c) & perm::VIEW != 0)
            .filter(|c| !(server.hide_muted && c.is_muted(now)) || c.id == app.channel)
            .collect();
        let cat_private = |id: &str| server.categories.iter().any(|k| k.id == id && k.private);
        let row = |c: &userdata::Channel, hidden: bool| ChannelItem {
            id: c.id.clone().into(),
            name: c.name.clone().into(),
            voice: c.kind == ChannelKind::Voice,
            unread: unread(server, &c.id),
            cat: c.category.clone().into(),
            private: c.private || cat_private(&c.category),
            muted: c.is_muted(now),
            hidden,
            favorite: c.favorite,
            pinned: c.pinned,
            notify: match c.notify.as_str() { "mentions" => tr("Nur @Erwähnungen"), "none" => tr("Nichts"), _ => tr("Alle Nachrichten") }.into(),
            people: if c.kind == ChannelKind::Voice { model(voice_people(app, &data, &me.id, &server.id, &c.id)) } else { Default::default() },
            mute_label: if c.is_muted(now) && c.muted_until > 0 { crate::lang::say(format!("Stumm bis {}", chrono::DateTime::from_timestamp(c.muted_until as i64, 0).map(|t| t.with_timezone(&chrono::Local).format("%H:%M").to_string()).unwrap_or_default())) } else if c.is_muted(now) { tr("Stumm, bis du es wieder einschaltest").into() } else { String::new() }.into(),
            ..Default::default()
        };
        // channels without a category first, then each category with its own
        let known = |id: &str| server.categories.iter().any(|k| k.id == id);
        // favourites on top, pinned channels first inside their group
        let mut seen = seen;
        seen.sort_by_key(|c| !c.pinned);
        let favs: Vec<&&userdata::Channel> = seen.iter().filter(|c| c.favorite).collect();
        let mut channels: Vec<ChannelItem> = Vec::new();
        if !favs.is_empty() {
            let folded = app.collapsed.contains("fav");
            channels.push(ChannelItem { id: "fav".into(), name: tr("Favoriten").into(), head: true, collapsed: folded, ..Default::default() });
            channels.extend(favs.iter().map(|c| row(c, folded && c.id != app.channel)));
        }
        channels.extend(seen.iter().filter(|c| !c.favorite && !known(&c.category)).map(|c| row(c, false)));
        for k in &server.categories {
            let inside: Vec<&&userdata::Channel> = seen.iter().filter(|c| !c.favorite && c.category == k.id).collect();
            if inside.is_empty() && !manage {
                continue;
            }
            let folded = app.collapsed.contains(&k.id);
            channels.push(ChannelItem { id: k.id.clone().into(), name: k.name.clone().into(), head: true, private: k.private, collapsed: folded, ..Default::default() });
            // a folded category still shows the open channel
            channels.extend(inside.iter().map(|c| row(c, folded && c.id != app.channel)));
        }
        g.set_channels(keep(g.get_channels(), channels));
        g.set_hide_muted(server.hide_muted);
        g.set_invite_link(invite_link(&ui, app, server).into());
        g.set_invite_channel(server.channels.iter().find(|c| c.kind == ChannelKind::Text).map(|c| c.name.clone()).unwrap_or_default().into());
        if let Some(channel) = server.channels.iter().find(|c| c.id == app.channel) {
            g.set_active_channel(channel.id.clone().into());
            g.set_channel_name(channel.name.clone().into());
            g.set_channel_voice(channel.kind == ChannelKind::Voice);
            let p = guild::in_channel(server, &me.id, channel);
            g.set_can_send(p & perm::SEND != 0);
            g.set_send_lock(tr("In diesem Kanal darfst du keine Nachrichten senden.").into());
            g.set_messages(model(faces(app, &me, &data, view::messages(server, &channel.id, &me, &data))));
            attach_gifs(ui);
            let list = g.get_messages();
            g.set_pinned(model(list.iter().filter(|m| m.pinned).map(|mut m| { m.head = true; m }).collect()));
            g.set_can_pin(view::may_pin(server, who) && p & perm::SEND != 0);
            let own = server.messages.iter().rev().find(|m| m.channel_id == channel.id && m.author_id == me.id && view::call_note(&m.content, true).0.is_empty());
            g.set_last_own_id(own.map(|m| m.id.clone()).unwrap_or_default().into());
            g.set_last_own_text(own.map(|m| m.content.clone()).unwrap_or_default().into());
        } else {
            g.set_messages(model(vec![]));
        }
    }

    fill_friends(ui, app, &me, &data);
    servers::fill(ui, app, &me, &data);
    fill_accounts(ui, app, &me, &data);

    // Ctrl+K targets.
    let mut items = vec![
        switch_item(tr("Freunde"), tr("Startseite"), "friends", "", "", "friends"),
        switch_item(tr("Nachrichtenanfragen"), tr("Startseite"), "inbox", "", "", "requests"),
    ];
    for s in &data.servers {
        items.push(switch_item(&s.name, "Server", "globe", &s.id, "", ""));
        for c in &s.channels {
            items.push(switch_item(&c.name, &s.name, if c.kind == ChannelKind::Text { "hash" } else { "speaker" }, &s.id, &c.id, ""));
        }
    }
    app.switch_all = items;
}

fn filter_switch(ui: &AppWindow, app: &mut App, q: &str) {
    let needle = q.trim().to_lowercase();
    app.switch_shown = app
        .switch_all
        .iter()
        .filter(|i| needle.is_empty() || i.label.to_lowercase().contains(&needle) || i.sub.to_lowercase().contains(&needle))
        .cloned()
        .collect();
    ui.global::<Ui>().set_switch_items(model(app.switch_shown.clone()));
}

/// Profile pictures next to the messages: yours and everyone else's this PC knows.
fn faces(app: &App, me: &Account, data: &UserData, mut list: Vec<MessageItem>) -> Vec<MessageItem> {
    let mut seen: HashMap<String, Option<Image>> = HashMap::new();
    let mut emo: HashMap<String, Option<Image>> = HashMap::new();
    let mut looks: HashMap<String, userdata::Look> = HashMap::new();
    for m in list.iter_mut() {
        // the author's name in their font and effect
        let author = m.author_id.to_string();
        let l = looks
            .entry(author.clone())
            .or_insert_with(|| {
                if author == me.id {
                    data.profile.look.clone()
                } else if let Some(f) = data.friends.iter().find(|f| f.id == author) {
                    f.look.clone()
                } else if let Some(f) = people::other(&author) {
                    f.look
                } else {
                    netguild::look_of(&author).unwrap_or_default()
                }
            })
            .clone();
        m.nfont = l.font.clone().into();
        m.nfx = l.fx.clone().into();
        (m.nc1, m.nc2) = friends::name_colors(&l);
        // a message that is one of someone's own emojis
        if let Some(slug) = m.raw.trim().strip_prefix("emoji:") {
            let author = m.author_id.to_string();
            let img = emo
                .entry(format!("{author}/{slug}"))
                .or_insert_with(|| {
                    let theirs = if author == me.id { Some(data.clone()) } else { app.data.load(&author).ok() };
                    theirs.and_then(|d| d.custom_emojis.iter().find(|e| e.slug == slug).and_then(|e| app.image(&Some(e.file.clone()))))
                })
                .clone()
                .or_else(|| gg_image(app, data, slug));
            if let Some(i) = img {
                m.has_cemoji = true;
                m.cemoji = i;
            }
        }
        // reactions with an emoji.gg emoji show its picture
        if m.reactions.iter().any(|r| r.emoji.starts_with("gg:")) {
            let list: Vec<ReactItem> = m
                .reactions
                .iter()
                .map(|mut r| {
                    if let Some(img) = r.emoji.strip_prefix("gg:").and_then(|s| gg_image(app, data, s)) {
                        (r.gg, r.img) = (true, img);
                    }
                    r
                })
                .collect();
            m.reactions = model(list);
        }
        if let Some(code) = giftbrand::subnet_code(&m.raw) {
            if let Some(c) = CODES.with(|c| c.borrow().get(&code).cloned()) {
                (m.code_state, m.code_label, m.code_left, m.code_total) = (c.state.into(), c.label.into(), c.left, c.total);
            }
            want_code(app, code);
        }
        if let Some((file, spoiler, name)) = subnet_core::history::picture_parts(&m.raw) {
            // the picture itself may still be on its way to this PC
            m.pic = app.image(&Some(file.to_string())).unwrap_or_default();
            (m.has_pic, m.pic_spoiler, m.pic_name) = (true, spoiler, name.into());
        }
        let id = m.author_id.to_string();
        let img = seen
            .entry(id.clone())
            .or_insert_with(|| {
                if id == me.id {
                    return app.image(&data.profile.avatar);
                }
                face_of(app, data, &id)
            })
            .clone();
        if let Some(i) = img {
            m.has_img = true;
            m.img = i;
        }
    }
    list
}

/// What the server said about a gift code, and when.
#[derive(Clone)]
struct CodeInfo {
    state: String,
    label: String,
    left: i32,
    total: i32,
    at: std::time::Instant,
}

thread_local! {
    static CODES: RefCell<HashMap<String, CodeInfo>> = RefCell::new(HashMap::new());
    static CODES_ASKED: RefCell<HashMap<String, std::time::Instant>> = RefCell::new(HashMap::new());
}

/// Asks whether a code in a message still works, at most once a minute each.
fn want_code(app: &App, code: String) {
    let old = |t: &std::time::Instant| t.elapsed().as_secs() >= 60;
    if CODES.with(|c| c.borrow().get(&code).is_some_and(|c| !old(&c.at))) || CODES_ASKED.with(|c| c.borrow().get(&code).is_some_and(|t| !old(t))) {
        return;
    }
    let Some(token) = app.me.as_ref().and_then(|m| net::token(&app.dir, &m.id)) else { return };
    CODES_ASKED.with(|c| c.borrow_mut().insert(code.clone(), std::time::Instant::now()));
    std::thread::spawn(move || {
        let Ok(v) = net::peek_code(&token, &code) else { return };
        let _ = slint::invoke_from_event_loop(move || {
            let text = |k: &str| v[k].as_str().unwrap_or_default().to_string();
            let num = |k: &str| v[k].as_i64().unwrap_or(0) as i32;
            let info = CodeInfo { state: text("state"), label: if text("title").is_empty() { text("label") } else { text("title") }, left: num("left"), total: num("total"), at: std::time::Instant::now() };
            let same = CODES.with(|c| c.borrow().get(&code).is_some_and(|o| o.state == info.state && o.left == info.left));
            CODES.with(|c| c.borrow_mut().insert(code, info));
            if same {
                return;
            }
            people::again_soon();
        });
    });
}

/// Someone's current picture. What the server last said comes first, so a new picture shows
/// everywhere at once; an account that lies on this PC only counts while the server is silent.
fn face_of(app: &App, data: &UserData, id: &str) -> Option<Image> {
    let friend = data.friends.iter().find(|f| f.id == id);
    if let Some(f) = friend.filter(|f| f.from_server).cloned().or_else(|| people::other(id)) {
        if f.avatar_v == 0 {
            return None;
        }
        if let Some(i) = app.image(&f.avatar) {
            return Some(i);
        }
    }
    friend
        .and_then(|f| app.image(&f.avatar))
        .or_else(|| guildsync::face(id).and_then(|f| app.image(&Some(f))))
        .or_else(|| app.data.load(id).ok().and_then(|d| app.image(&d.profile.avatar)))
}

/// A name for someone in a group: you, a friend, or another account on this PC.
fn name_of(app: &App, me: &Account, data: &UserData, id: &str) -> String {
    if id == me.id {
        return me.display_name.clone();
    }
    if let Some(f) = data.friends.iter().find(|f| f.id == id) {
        return f.display_name.clone();
    }
    if let Some(f) = people::other(id) {
        return f.display_name;
    }
    app.accounts.get(id).ok().map(|a| a.display_name.clone()).unwrap_or_else(|| "Unbekannt".into())
}

/// A group chat as a row in the direct messages.
fn group_item(app: &App, me: &Account, data: &UserData, gr: &groups::Group) -> FriendItem {
    let others: Vec<String> = gr.members.iter().filter(|m| **m != me.id).map(|m| name_of(app, me, data, m)).collect();
    let name = if gr.name.is_empty() { others.join(", ") } else { gr.name.clone() };
    FriendItem {
        id: gr.id.clone().into(),
        name: name.into(),
        username: SharedString::new(),
        initials: SharedString::new(),
        accent: view::color("#7c4dff"),
        presence: SharedString::new(),
        status: format!("{} Mitglieder", gr.members.len()).into(),
        state: "friend".into(),
        group: true,
        members: gr.members.len() as i32,
        ..Default::default()
    }
}

/// Everyone you could put into a group, with who is in it already.
fn fill_pick(ui: &AppWindow, app: &App, query: &str) {
    let g = ui.global::<Ui>();
    let (Some(me), Some(data)) = (app.me.clone(), app.data()) else { return };
    let fresh = ADD_FRESH.with(|f| *f.borrow());
    let dm = if fresh { String::new() } else { app.dm.clone() };
    let group = data.groups.iter().find(|x| x.id == dm);
    let picked = PICKED.with(|p| p.borrow().clone());
    let q = query.trim().to_lowercase();
    let list: Vec<PickItem> = data
        .friends
        .iter()
        .filter(|f| f.state == "friend")
        .filter(|f| q.is_empty() || f.display_name.to_lowercase().contains(&q) || f.username.to_lowercase().contains(&q))
        .map(|f| {
            let it = friends::item(app, f, &data, &[]);
            let locked = group.is_some_and(|gr| gr.members.contains(&f.id)) || (group.is_none() && f.id == dm);
            PickItem { id: it.id, name: it.name, username: it.username, initials: it.initials, accent: it.accent, has_image: it.has_image, img: it.img, on: locked || picked.contains(&f.id), locked }
        })
        .collect();
    let base = group.map(|gr| gr.members.len()).unwrap_or(if dm.is_empty() || dm == me.id { 1 } else { 2 });
    g.set_add_picked(picked.len() as i32);
    g.set_add_left((groups::GROUP_MAX as i32) - (base + picked.len()) as i32);
    g.set_add_to_group(group.is_some());
    g.set_add_list(model(list));
}

fn fill_friends(ui: &AppWindow, app: &mut App, me: &Account, data: &UserData) {
    let g = ui.global::<Ui>();
    let server = data.servers.iter().find(|s| s.id == app.server);
    let members: Vec<String> = server.map(|s| s.members.clone()).unwrap_or_default();
    // reading the open chat marks it read before the counts are made
    if g.get_view() == "dm" {
        if let Some(t) = data.dms.iter().filter(|m| m.channel_id == app.dm).map(|m| m.created_at).max() {
            let key = format!("dm:{}", app.dm);
            app.mark_read(&key, t);
        }
    }
    let mut items: Vec<FriendItem> = data.friends.iter().map(|f| friends::item(app, f, data, &members)).collect();
    // friends first (online before offline), then requests, then blocked; names A to Z inside
    let rank = |f: &FriendItem| match f.state.as_str() {
        "in" => 0,
        "friend" if f.presence != "offline" => 1,
        "friend" => 2,
        "out" => 3,
        _ => 4,
    };
    items.sort_by(|a, b| rank(a).cmp(&rank(b)).then(a.name.to_lowercase().cmp(&b.name.to_lowercase())));
    let count = |p: &dyn Fn(&FriendItem) -> bool| items.iter().filter(|f| p(f)).count() as i32;
    g.set_count_online(count(&|f| f.state == "friend" && f.presence != "offline"));
    g.set_count_all(count(&|f| f.state == "friend"));
    g.set_count_pending(count(&|f| f.state == "in" || f.state == "out"));
    g.set_count_incoming(count(&|f| f.state == "in"));
    g.set_count_blocked(count(&|f| f.state == "blocked"));
    g.set_count_active(count(&|f| f.state == "friend" && !f.act_kind.is_empty()));

    // direct chats: newest conversation first
    let last = |id: &str| data.dms.iter().filter(|m| m.channel_id == id).map(|m| m.created_at).max().unwrap_or(0);
    // a closed chat comes back with the next message; an ignored one stays away
    let closed = |id: &str| data.friends.iter().find(|f| f.id == id).is_some_and(|f| f.ignored || (f.closed_at > 0 && last(id) <= f.closed_at));
    let mut dms: Vec<FriendItem> = items.iter().filter(|f| f.state == "friend" && (!closed(&f.id) || f.id.as_str() == app.dm)).cloned().collect();
    dms.extend(data.groups.iter().map(|gr| group_item(app, me, data, gr)));
    dms.sort_by_key(|f| (!f.pinned, std::cmp::Reverse(last(&f.id).max(data.groups.iter().find(|x| x.id == f.id.as_str()).map(|x| x.created_at).unwrap_or(0)))));
    g.set_dm_list(keep(g.get_dm_list(), dms));

    // the open direct chat
    if g.get_view() == "dm" {
        let group = data.groups.iter().find(|x| x.id == app.dm).map(|gr| group_item(app, me, data, gr));
        match items.iter().find(|f| f.id.as_str() == app.dm && f.state == "friend").cloned().or(group) {
            Some(f) => {
                g.set_dm(f.clone());
                g.set_dm_id(f.id.clone());
                let peer = social::friend(data, &app.dm);
                if g.get_att_peer() != app.dm.as_str() { show_attached(ui, app); }
                g.set_messages(model(faces(app, me, data, view::messages_from(data.dms.iter().filter(|m| m.channel_id == app.dm), me, data, peer))));
                attach_gifs(ui);
                let own = data.dms.iter().rev().find(|m| m.channel_id == app.dm && m.author_id == me.id && view::call_note(&m.content, true).0.is_empty());
                g.set_last_own_id(own.map(|m| m.id.clone()).unwrap_or_default().into());
                g.set_last_own_text(own.map(|m| m.content.clone()).unwrap_or_default().into());
                if let Some(t) = data.dms.iter().filter(|m| m.channel_id == app.dm).map(|m| m.created_at).max() {
                    let key = format!("dm:{}", app.dm);
                    app.mark_read(&key, t);
                }
                g.set_dm_send_block(social::send_block(data, &app.dm, g.get_id_verified()).unwrap_or_default().into());
                let pins: Vec<_> = data.dms.iter().filter(|m| m.channel_id == app.dm && data.pins.contains(&m.id)).collect();
                g.set_pinned(model(faces(app, me, data, view::messages_from(pins.into_iter(), me, data, peer))));
            }
            None => {
                g.set_dm_id("".into());
                g.set_view("home".into());
            }
        }
    }
    // how much waits for you: on the DM button, and with the servers on the app icon
    let direct: i32 = items.iter().filter(|f| !f.muted && f.state == "friend").map(|f| f.unread).sum();
    g.set_dm_unread(direct);
    counts::show(ui, direct + g.get_servers().iter().map(|s| s.unread).sum::<i32>());
    g.set_friends(keep(g.get_friends(), items.clone()));
    g.set_has_friends(items.iter().any(|f| f.state == "friend"));

    // members of the open server: hoisted roles first, then online, then offline
    if let Some(s) = server {
        let mut m = vec![friends::me_item(app, me, data, s.owner_id == me.id, g.get_profile_badges())];
        let mut everyone: Vec<String> = vec![s.owner_id.clone()];
        everyone.extend(members.iter().cloned());
        let online = guildsync::snap(&s.id).map(|x| x.online).unwrap_or_default();
        let mut unknown = false;
        for id in everyone.iter() {
            if *id == me.id || m.iter().any(|x| x.id.as_str() == id) {
                continue;
            }
            if let Some(f) = items.iter().find(|f| f.id.as_str() == id && f.state == "friend") {
                m.push(f.clone());
            } else if let Some((name, username, accent, _)) = netguild::person(id) {
                let mut it = FriendItem {
                    id: id.clone().into(),
                    initials: view::initials(&name).into(),
                    name: name.into(),
                    username: username.into(),
                    accent: view::color(if accent.is_empty() { "#8a849e" } else { &accent }),
                    presence: if online.contains(id) { "online".into() } else { "offline".into() },
                    state: "member".into(),
                    remote: true,
                    ..Default::default()
                };
                // badges, text, banner and colour come from their profile
                let known = people::other(id);
                if let Some(f) = &known {
                    it = member_item(app, f, data, it);
                } else {
                    unknown = true;
                }
                let code = people::seen(id).unwrap_or_else(|| it.presence.to_string());
                friends::put_dot(&mut it, &code, known.as_ref().map(|f| f.look.dname.as_str()).unwrap_or_default());
                if !it.grad && it.font.is_empty() && it.fx.is_empty() && it.frame.is_empty() && it.plate.is_empty() {
                    if let Some(l) = netguild::look_of(id) {
                        friends::put_look(app, &mut it, &l, &None, &None);
                    }
                }
                // until their profile is here, the picture the server's member list came with
                if let Some(face) = guildsync::face(id).filter(|_| known.is_none()) {
                    if let Some(img) = app.image(&Some(face.clone())) {
                        it.has_image = true;
                        it.img = img;
                    }
                    (it.anim, it.anim_ms) = moving(app, &Some(face), 256, 400);
                }
                m.push(it);
            }
        }
        if unknown {
            people::soon(ui);
        }
        let mut roles = s.roles.clone();
        if roles.is_empty() {
            let mut c = s.clone();
            subnet_core::guild::roles(&mut c);
            roles = c.roles;
        }
        let colored = |hex: &str| hex.starts_with('#') && hex.len() == 7 && hex != "#99aab5";
        for x in m.iter_mut() {
            let mine = s.member_roles.get(x.id.as_str()).cloned().unwrap_or_default();
            if let Some(r) = roles.iter().find(|r| r.id != subnet_core::guild::EVERYONE && mine.contains(&r.id) && colored(&r.color)) {
                x.has_role_color = true;
                x.role_color = view::color(&r.color);
            }
            x.role = if x.id.as_str() == s.owner_id { "owner".into() } else { SharedString::new() };
        }
        let n = |p: &str| m.iter().filter(|x| x.presence == p).count() as i32;
        g.set_members_online(n("online"));
        g.set_members_busy(n("busy"));
        g.set_members_dnd(n("dnd"));
        g.set_members_offline(n("offline"));
        let mut left: Vec<FriendItem> = m.clone();
        left.sort_by_key(|x| name_order(&x.name));
        let mut groups: Vec<MemberGroup> = Vec::new();
        for r in roles.iter().filter(|r| r.hoist && r.id != subnet_core::guild::EVERYONE) {
            let (inside, rest): (Vec<FriendItem>, Vec<FriendItem>) = left.into_iter().partition(|x| x.presence != "offline" && s.member_roles.get(x.id.as_str()).is_some_and(|l| l.contains(&r.id)));
            left = rest;
            if !inside.is_empty() {
                groups.push(MemberGroup { title: r.name.clone().into(), count: inside.len() as i32, people: model(inside) });
            }
        }
        let (on, off): (Vec<FriendItem>, Vec<FriendItem>) = left.into_iter().partition(|x| x.presence != "offline");
        if !on.is_empty() {
            groups.push(MemberGroup { title: tr("Online").into(), count: on.len() as i32, people: model(on) });
        }
        if !off.is_empty() {
            groups.push(MemberGroup { title: tr("Offline").into(), count: off.len() as i32, people: model(off) });
        }
        g.set_member_groups(model(groups));
        g.set_members(keep(g.get_members(), m));
    }

    // what you are doing, shown in your profile
    let a = friends::mine(app, data);
    g.set_act_kind(a.as_ref().map(|a| a.kind.clone()).unwrap_or_default().into());
    g.set_act_name(a.as_ref().map(|a| a.name.clone()).unwrap_or_default().into());
    g.set_act_detail(a.as_ref().map(|a| a.detail.clone()).unwrap_or_default().into());
    g.set_act_artist(a.as_ref().map(|a| a.artist.clone()).unwrap_or_default().into());
    g.set_act_time(a.as_ref().map(|a| friends::elapsed(a.since)).unwrap_or_default().into());
    g.set_act_song(a.as_ref().map(friends::act_song).unwrap_or_default());
    g.set_listening(a.as_ref().is_some_and(|a| a.kind == "music"));
    g.set_act_more(a.as_ref().map(|a| a.also.len() as i32).unwrap_or(0));
    g.set_my_history(model(history_items(&data.activity_log, &data.settings)));
    g.set_act_album(a.as_ref().map(|a| a.album.clone()).unwrap_or_default().into());
    g.set_np_shuffle(a.as_ref().is_some_and(|a| a.shuffle));
    g.set_np_repeat(a.as_ref().map(|a| a.repeat as i32).unwrap_or(0));

    // services on the profile
    let avail = OAUTH_AVAIL.with(|a| a.borrow().clone());
    let conns: Vec<ConnItem> = SERVICES
        .iter()
        .map(|(id, label)| {
            let c = data.connections.iter().find(|c| c.service == *id);
            ConnItem {
                service: (*id).into(),
                label: (*label).into(),
                name: c.map(|c| c.name.clone()).unwrap_or_default().into(),
                linked: c.is_some(),
                shown: c.map(|c| c.shown).unwrap_or(false),
                available: avail.iter().any(|a| a == id),
                url: c.map(|c| c.url.clone()).unwrap_or_default().into(),
            }
        })
        .collect();
    g.set_connections(model(conns));
}

/// Services that can go on a profile, in the order the settings list them.
pub const SERVICES: [(&str, &str); 10] = [
    ("x", "X"), ("spotify", "Spotify"), ("steam", "Steam"), ("xbox", "Xbox"), ("twitch", "Twitch"), ("youtube", "YouTube"),
    ("github", "GitHub"), ("battlenet", "Battle.net"), ("epic", "Epic Games"), ("reddit", "Reddit"),
];

/// Fancy letters, symbols and old scripts in names and messages: Windows has a font for
/// nearly every sign, but the text engine only looks in two. The rest would be boxes.
fn all_signs() {
    use slint::fontique_012::{fontique::{FallbackKey, GenericFamily, Script}, shared_collection};
    let mut c = shared_collection();
    let mut find = |names: &[&str]| names.iter().filter_map(|n| c.family_id(n)).collect::<Vec<_>>();
    // the colour font comes first: Segoe UI Symbol has the same emoji in black and white
    let signs = find(&[
        "Segoe UI Emoji", "Segoe UI Symbol", "Segoe UI Historic", "Cambria Math", "Sans Serif Collection", "Microsoft Himalaya", "Mongolian Baiti", "Ebrima", "Gadugi",
        "Nirmala UI", "Leelawadee UI", "Javanese Text", "Myanmar Text", "Microsoft Yi Baiti", "Microsoft PhagsPa", "Microsoft Tai Le", "Microsoft New Tai Lue", "Microsoft Sans Serif",
    ]);
    // only next to Latin text: Chinese, Japanese and Korean keep the font Windows picks for them
    let asia = find(&["Yu Gothic", "Microsoft YaHei", "Malgun Gothic", "Microsoft JhengHei", "MS Gothic", "SimSun"]);
    let all: Vec<_> = c.generic_families(GenericFamily::SansSerif).chain(signs).collect();
    c.set_generic_families(GenericFamily::SansSerif, all.into_iter());
    for script in [*b"Latn", *b"Zyyy"] {
        c.set_fallbacks(FallbackKey::new(Script::from_bytes(script), None), asia.iter().copied());
    }
}

/// Someone's roles on a server, highest first. @everyone stays out, everyone has it.
fn card_roles(s: &subnet_core::userdata::Server, who: &str) -> Vec<RoleItem> {
    let mut s = s.clone();
    let mine = s.member_roles.get(who).cloned().unwrap_or_default();
    subnet_core::guild::roles(&mut s).iter().filter(|r| mine.contains(&r.id)).map(|r| RoleItem { id: r.id.clone().into(), name: r.name.clone().into(), color: view::color(&r.color), ..Default::default() }).collect()
}

/// Order of names in the member list: signs first, then digits, then letters.
fn name_order(name: &str) -> Vec<(u8, char)> {
    name.to_lowercase().chars().map(|c| (if c.is_alphabetic() { 2 } else if c.is_numeric() { 1 } else { 0 }, c)).collect()
}

#[cfg(test)]
mod member_tests {
    use super::*;

    #[test]
    fn names_and_roles_are_in_order() {
        let mut n = vec!["Zoe", "anna", "7up", "_max", "Ben", "42"];
        n.sort_by_key(|x| name_order(x));
        assert_eq!(n, ["_max", "42", "7up", "anna", "Ben", "Zoe"]);
        let role = |id: &str| subnet_core::guild::Role { id: id.into(), name: id.into(), color: "#ff0000".into(), perms: 0, hoist: true, mentionable: false };
        let mut s = subnet_core::userdata::Server { roles: vec![role(subnet_core::guild::EVERYONE), role("boss"), role("mod"), role("fan")], ..Default::default() };
        s.member_roles.insert("me".into(), vec!["fan".into(), "boss".into()]);
        assert_eq!(card_roles(&s, "me").iter().map(|r| r.id.to_string()).collect::<Vec<_>>(), ["boss", "fan"]);
    }
}

thread_local! {
    /// Services the server can link right now.
    static OAUTH_AVAIL: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

pub fn conn_items(list: &[social::Connection]) -> Vec<ConnItem> {
    list.iter()
        .filter(|c| c.shown)
        .filter_map(|c| {
            let label = SERVICES.iter().find(|(id, _)| *id == c.service)?.1;
            Some(ConnItem { service: c.service.clone().into(), label: label.into(), name: c.name.clone().into(), linked: true, shown: true, available: true, url: c.url.clone().into() })
        })
        .collect()
}

thread_local! {
    /// Who holds the badges only one person can have, as a stranger's profile.
    static HOLDERS: RefCell<Vec<(String, social::Friend)>> = const { RefCell::new(Vec::new()) };
}

thread_local! {
    /// How many people have each badge, as the server counted it.
    static BADGE_COUNTS: RefCell<Vec<(String, i64)>> = const { RefCell::new(Vec::new()) };
}

/// A server member with everything their profile shows; name and presence stay as the server knows them.
fn member_item(app: &App, f: &social::Friend, data: &UserData, known: FriendItem) -> FriendItem {
    let mut it = friends::item(app, f, data, &[]);
    (it.presence, it.state, it.remote) = (known.presence, known.state, true);
    if !it.has_image && f.avatar_v != 0 {
        (it.has_image, it.img) = (known.has_image, known.img);
    }
    it
}

/// Someone who is not a friend, as the server shows them to everyone.
fn stranger(acc: net::Account, l: net::Looks) -> social::Friend {
    social::Friend {
        id: acc.id, username: acc.username, display_name: acc.display_name, accent: l.accent, state: "member".into(),
        bio: l.bio, badges: l.badges, created: l.created_at, badge_codes: l.badge_codes, tiers: l.tiers, connections: l.connections, badge_order: l.badge_order, badge_hidden: l.badge_hidden,
        fav_game: l.fav_game, pronouns: l.pronouns, rotation: l.rotation, likes: l.likes, look: l.look, banned: l.banned,
        ..Default::default()
    }
}

fn sync_holders(ui: &AppWindow, token: &str) {
    let (w, token) = (ui.as_weak(), token.to_string());
    std::thread::spawn(move || {
        let Ok((list, counts)) = net::badge_holders(&token) else { return };
        let _ = slint::invoke_from_event_loop(move || {
            BADGE_COUNTS.with(|c| *c.borrow_mut() = counts);
            let list: Vec<(String, social::Friend)> = list
                .into_iter()
                .map(|(badge, acc, l)| {
                    (badge, stranger(acc, l))
                })
                .collect();
            HOLDERS.with(|h| *h.borrow_mut() = list);
            let (Some(ui), Some(a)) = (w.upgrade(), APP.with(|a| a.borrow().clone())) else { return };
            let Ok(mut app) = a.try_borrow_mut() else { return };
            refresh(&ui, &mut app);
        });
    });
}

/// Redeems a XXXX-XXXX-XXXX-XXXX code at the server and gives what it holds.
fn redeem_online(ui: &AppWindow, app: &App, code: &str, badge_page: bool) {
    let g = ui.global::<Ui>();
    let say = |ok: bool, m: String| {
        if badge_page { g.set_badge_ok(ok); g.set_badge_msg(m.into()); } else { g.set_wallet_ok(ok); g.set_wallet_msg(m.into()); }
    };
    let clean: String = code.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    if clean.len() != 16 {
        say(false, tr("Codes sehen so aus: XXXX-XXXX-XXXX-XXXX.").into());
        return;
    }
    let Some(token) = app.me.as_ref().and_then(|m| net::token(&app.dir, &m.id)) else {
        say(false, tr("Melde dich erst beim SUBNET-Server an.").into());
        return;
    };
    let w = ui.as_weak();
    std::thread::spawn(move || {
        let r = net::redeem_code(&token, &clean);
        let _ = slint::invoke_from_event_loop(move || {
            let (Some(ui), Some(a)) = (w.upgrade(), APP.with(|a| a.borrow().clone())) else { return };
            let Ok(mut app) = a.try_borrow_mut() else { return };
            let g = ui.global::<Ui>();
            let (ok, msg) = match r {
                Ok((kind, value, mark)) => {
                    let badge = (kind == "badge").then(|| value["b"].as_str().unwrap_or_default().to_string());
                    let (k2, v2) = (kind.clone(), value.clone());
                    let out = app.update(move |d, _| {
                        if let Some(b) = &badge {
                            if !d.profile.server_badges.contains(b) { d.profile.server_badges.push(b.clone()); }
                        }
                        Ok(wallet::apply_gift(d, &kind, &value, &mark))
                    });
                    if matches!(out, Ok(Ok(_))) {
                        reveal(&ui, &k2, &v2, "");
                    }
                    match out { Ok(Ok(m)) => (true, m), Ok(Err(e)) => (false, e.to_string()), Err(e) => (false, e) }
                }
                Err(net::NetError::Said(_, m)) => (false, m),
                Err(_) => (false, tr("Der SUBNET-Server ist gerade nicht erreichbar.").to_string()),
            };
            // from a card in the chat the answer has nowhere else to go
            if !ok && !badge_page && g.get_overlay().is_empty() {
                g.set_toast(msg.clone().into());
            }
            if badge_page { g.set_badge_ok(ok); g.set_badge_msg(msg.into()); } else { g.set_wallet_ok(ok); g.set_wallet_msg(msg.into()); }
            // cards with this code ask again
            CODES.with(|c| c.borrow_mut().retain(|k, _| k.replace('-', "") != clean.to_uppercase()));
            CODES_ASKED.with(|c| c.borrow_mut().retain(|k, _| k.replace('-', "") != clean.to_uppercase()));
            refresh(&ui, &mut app);
        });
    });
}

/// Takes your linked accounts from the server.
fn sync_connections(ui: &AppWindow, token: &str) {
    let (w, token) = (ui.as_weak(), token.to_string());
    std::thread::spawn(move || {
        let avail = net::oauth_services().ok();
        let mine = net::my_connections(&token).ok();
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(a) = avail {
                OAUTH_AVAIL.with(|x| *x.borrow_mut() = a);
            }
            let (Some(ui), Some(a)) = (w.upgrade(), APP.with(|a| a.borrow().clone())) else { return };
            let Ok(mut app) = a.try_borrow_mut() else { return };
            if let Some(list) = mine {
                let before = app.data().map(|d| d.connections.clone()).unwrap_or_default();
                if before != list {
                    let n = list.len();
                    let _ = app.update(move |d, _| {
                        d.connections = list;
                        Ok(())
                    });
                    let g = ui.global::<Ui>();
                    if !g.get_connecting().is_empty() && n > before.len() {
                        g.set_connecting("".into());
                        g.set_toast(tr("Verknüpft").into());
                    }
                }
            }
            refresh(&ui, &mut app);
        });
    });
}

/// Finds another account on this PC by username or SUBNET-ID.
fn find_account(app: &App, text: &str) -> Option<Account> {
    let t = text.trim().trim_start_matches('@');
    let low = t.to_lowercase();
    let id = t.to_uppercase();
    app.accounts.list().ok()?.into_iter().find(|a| a.username == low || view::subnet_id(&a.id) == id)
}

/// A QR code, one pixel per square; the page draws it larger with hard edges.
fn qr_image(text: &str) -> Image {
    let Ok(q) = qrcode::QrCode::new(text.as_bytes()) else { return Image::default() };
    let n = q.width();
    let side = n + 2;
    let mut buf = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::new(side as u32, side as u32);
    let px = buf.make_mut_slice();
    px.fill(slint::Rgba8Pixel { r: 255, g: 255, b: 255, a: 255 });
    for (i, c) in q.to_colors().into_iter().enumerate() {
        if c == qrcode::Color::Dark {
            px[(i / n + 1) * side + i % n + 1] = slint::Rgba8Pixel { r: 0, g: 0, b: 0, a: 255 };
        }
    }
    Image::from_rgba8(buf)
}

/// The window, if it is up.
pub fn window() -> Option<AppWindow> {
    WIN.with(|w| w.borrow().as_ref().and_then(|w| w.upgrade()))
}

fn my_token() -> Option<String> {
    APP.with(|a| a.borrow().as_ref().and_then(|a| { let app = a.borrow(); net::token(&app.dir, &me_id_of(&app)) }))
}

fn me_id_of(app: &App) -> String {
    app.me.as_ref().map(|m| m.id.clone()).unwrap_or_default()
}

fn friend_of(acc: &Account, state: &str) -> social::Friend {
    social::Friend { id: acc.id.clone(), username: acc.username.clone(), display_name: acc.display_name.clone(), state: state.into(), since: subnet_core::account::now_secs(), ..Default::default() }
}

thread_local! {
    static ADMIN_ALL: RefCell<Vec<AdminUser>> = const { RefCell::new(Vec::new()) };
    /// The version of the picture and the banner of each of them.
    static ADMIN_VERS: RefCell<HashMap<String, (i64, i64)>> = RefCell::new(HashMap::new());
    /// Picture and banner picked for an account the founder is about to create.
    static NEW_PICS: RefCell<(Option<PathBuf>, Option<PathBuf>)> = const { RefCell::new((None, None)) };
}

/// "#0000007"; bots and test accounts count on their own.
fn number_label(n: i64) -> String {
    match n {
        0 => String::new(),
        n if n < 0 => format!("Test #{:07}", -n),
        n => format!("#{n:07}"),
    }
}

fn admin_filter(ui: &AppWindow) {
    let g = ui.global::<Ui>();
    let q = g.get_admin_query().trim().trim_start_matches(['@', '#']).to_lowercase();
    let only = g.get_admin_only().to_string();
    let mut list: Vec<AdminUser> = ADMIN_ALL.with(|a| {
        a.borrow().iter().filter(|u| match only.as_str() {
            "lifetime" => u.lifetime,
            "team" => !u.rank.is_empty(),
            "muted" => !u.muted.is_empty(),
            "banned" => u.banned,
            "warned" => u.strikes.row_count() > 0,
            _ => true,
        }).filter(|u| q.is_empty() || u.name.to_lowercase().contains(&q) || u.username.contains(&q) || u.id.contains(&q) || u.number.to_lowercase().contains(&q) || u.sid.to_lowercase().contains(&q) || u.email.contains(&q)).cloned().collect()
    });
    // who was warned most stands on top
    if only == "warned" {
        list.sort_by_key(|u| std::cmp::Reverse(u.strikes.iter().map(|s| s.weight).sum::<i32>()));
    }
    // the rows stay, so an open account keeps its tab and what is typed in it
    g.set_admin_users(keep(g.get_admin_users(), list));
}

/// The current pictures of accounts in the team list: every profile picture, and the banner of one.
fn admin_pictures(ui: &AppWindow, banner_of: String) {
    thread_local!(static HAVE: RefCell<HashMap<String, Image>> = RefCell::new(HashMap::new()));
    let fill = |ui: &AppWindow| {
        ADMIN_ALL.with(|a| {
            for u in a.borrow_mut().iter_mut() {
                let (av, bv) = ADMIN_VERS.with(|v| v.borrow().get(u.id.as_str()).copied()).unwrap_or_default();
                let get = |kind: &str, v: i64| HAVE.with(|h| h.borrow().get(&format!("{}/{kind}/{v}", u.id)).cloned());
                let (a, b) = (get("avatar", av), get("banner", bv));
                (u.has_img, u.has_bimg) = (a.is_some(), b.is_some());
                (u.img, u.bimg) = (a.unwrap_or_default(), b.unwrap_or_default());
            }
        });
        admin_filter(ui);
    };
    fill(ui);
    let jobs: Vec<(String, &'static str, i64)> = ADMIN_VERS.with(|v| {
        v.borrow()
            .iter()
            .flat_map(|(id, (a, b))| [(id.clone(), "avatar", *a), (id.clone(), "banner", if *id == banner_of { *b } else { 0 })])
            .filter(|(id, k, v)| *v > 0 && !HAVE.with(|h| h.borrow().contains_key(&format!("{id}/{k}/{v}"))))
            .collect()
    });
    if jobs.is_empty() {
        return;
    }
    let w = ui.as_weak();
    std::thread::spawn(move || {
        // a few at a time, so the first ones show right away
        for part in jobs.chunks(8) {
            let got: Vec<(String, slint::SharedPixelBuffer<slint::Rgba8Pixel>)> = part
                .iter()
                .filter_map(|(id, k, v)| {
                    let b = net::picture(id, k)?;
                    let img = still_of(&b)?;
                    let img = if *k == "avatar" { img.thumbnail(160, 160) } else { img.thumbnail(1200, 600) }.to_rgba8();
                    Some((format!("{id}/{k}/{v}"), slint::SharedPixelBuffer::clone_from_slice(img.as_raw(), img.width(), img.height())))
                })
                .collect();
            let _ = w.upgrade_in_event_loop(move |ui| {
                HAVE.with(|h| h.borrow_mut().extend(got.into_iter().map(|(k, b)| (k, Image::from_rgba8(b)))));
                ui.global::<Ui>().invoke_admin_look("".into());
            });
        }
    });
}

/// A picture from its bytes; a GIF gives its first frame.
fn still_of(b: &[u8]) -> Option<image::DynamicImage> {
    image::load_from_memory(b).ok().or_else(|| gifs::still_png(b).and_then(|p| image::load_from_memory(&p).ok()))
}

thread_local! {
    /// Cards waiting to be shown, gathered while the account data is changed.
    static NEWS: RefCell<Vec<NoticeItem>> = RefCell::new(Vec::new());
    /// You answered a team offer this session: don't ask again before the server knows.
    static TEAM_SAID: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Someone's team rank: its badge and its name, the highest one first.
fn rank_of(badges: &[String], admin: bool, moderator: bool) -> (&'static str, &'static str) {
    let has = |b: &str| badges.iter().any(|x| x == b);
    let id = if has("founder") { "founder" } else if admin { "admin" } else if has("developer") { "developer" } else if moderator { "moderator" } else if has("team-supporter") { "team-supporter" } else { "" };
    (id, rank_word(id))
}

fn rank_word(id: &str) -> &'static str {
    match id {
        "founder" => "Founder",
        "admin" => "Administrator",
        "developer" => "Developer",
        "moderator" => "Moderator",
        "team-supporter" => "Supporter",
        _ => "",
    }
}

/// "90 Minuten", "36 Stunden", "10 Tage": the largest unit that fits without a rest.
fn mins_label(m: i32) -> String {
    let (n, one, many) = if m % 1440 == 0 { (m / 1440, tr("Tag"), tr("Tage")) } else if m % 60 == 0 { (m / 60, tr("Stunde"), tr("Stunden")) } else { (m, tr("Minute"), tr("Minuten")) };
    format!("{n} {}", if n == 1 { one } else { many })
}

fn notice(kind: &str, title: &str, detail: &str, badge: &str, tone: &str) -> NoticeItem {
    NoticeItem { kind: kind.into(), title: title.into(), detail: detail.into(), badge: badge.into(), tone: view::color(tone) }
}

fn badge_notice(id: &str) -> NoticeItem {
    let name = badges::BADGES.iter().find(|b| b.id == id).map(|b| tr(b.name)).unwrap_or(tr("Abzeichen"));
    if id.starts_with("bughunter") {
        notice("bug", &crate::lang::say(format!("Danke! {name}")), tr("Du hast einen Fehler gefunden und SUBNET besser gemacht. Das Abzeichen gehört jetzt dir."), id, "#2fae6a")
    } else {
        notice("badge", name, tr("Dir wurde ein neues Abzeichen gutgeschrieben. Es steht jetzt auf deinem Profil."), id, "#e2418a")
    }
}

/// Puts the waiting cards on screen, after the ones already showing.
fn show_news(ui: &AppWindow) {
    let news = NEWS.with(|n| std::mem::take(&mut *n.borrow_mut()));
    if news.is_empty() {
        return;
    }
    let g = ui.global::<Ui>();
    let mut all: Vec<NoticeItem> = g.get_notices().iter().collect();
    all.extend(news);
    g.set_notices(model(all));
}

thread_local! {
    /// Pictures of gifts in the inventory, by their id on the server.
    static GIFT_ART: RefCell<HashMap<String, Image>> = RefCell::new(HashMap::new());
    /// The file names of the reports in the team list, by report.
    static FB_NAMES: RefCell<HashMap<String, String>> = RefCell::new(HashMap::new());
    /// Credit from the team that came in with the last sync: amount and why.
    static CREDITS: RefCell<Vec<(i64, String)>> = const { RefCell::new(Vec::new()) };
    /// A display name the team set on the server, taken over after the sync.
    static RENAMED: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// What a gift code held, shown big: credit to scratch, a parcel to open, or a card.
fn reveal(ui: &AppWindow, kind: &str, value: &serde_json::Value, from: &str) {
    let g = ui.global::<Ui>();
    match kind {
        "credit" => {
            g.set_scratch_from(from.into());
            g.set_scratch_amount(wallet::euro(value["c"].as_i64().unwrap_or(0).clamp(1, 100_000)).into());
        }
        "item" => {
            let name = wallet::item(value["i"].as_str().unwrap_or("")).map(|i| i.name.to_string()).unwrap_or_default();
            g.set_gift_detail(tr("Liegt jetzt in deinem Inventar.").into());
            g.set_gift_name(name.into());
        }
        "badge" => NEWS.with(|n| n.borrow_mut().push(badge_notice(value["b"].as_str().unwrap_or("")))),
        "fiber-lifetime" => NEWS.with(|n| n.borrow_mut().push(notice("fiber", "Fiber Lifetime", tr("Für immer, dazu 25 € SUBNET-Guthaben und 4 Uplinks."), "", "#7c4dff"))),
        "fiber" | "fiber-classic" | "uplink" => {
            let m = value["m"].as_u64().unwrap_or(1).clamp(1, 120);
            let name = match kind { "fiber" => "Fiber", "fiber-classic" => "Fiber Classic", _ => "Uplink" };
            let (k, tone) = if kind == "uplink" { ("uplinks", "#2f8fff") } else { ("fiber", "#7c4dff") };
            NEWS.with(|n| n.borrow_mut().push(notice(k, &format!("{name}, {m} {}", if m == 1 { tr("Monat") } else { tr("Monate") }), tr("Dir wurde das gutgeschrieben. Es ist sofort aktiv."), "", tone)));
        }
        _ => {}
    }
    show_news(ui);
}

/// Fetches admin flag, team badges and Fiber gifts from the SUBNET server,
/// and reports the balance back. A banned account is signed out.
fn sync_me(ui: &AppWindow, me: &str, token: &str) {
    let balance = APP.with(|a| a.borrow().as_ref().and_then(|a| a.borrow().data().map(|d| d.wallet.balance_cents))).unwrap_or(0);
    let (w, me, token) = (ui.as_weak(), me.to_string(), token.to_string());
    let tok2 = token.clone();
    std::thread::spawn(move || {
        let r = net::me(&token);
        if r.is_ok() {
            net::report_balance(&token, balance);
        }
        let _ = slint::invoke_from_event_loop(move || {
            let (Some(ui), Some(a)) = (w.upgrade(), APP.with(|a| a.borrow().clone())) else { return };
            let mut app = a.borrow_mut();
            if app.me.as_ref().map(|m| m.id != me).unwrap_or(true) {
                return;
            }
            match r {
                Ok(info) => {
                    let g = ui.global::<Ui>();
                    let server_looks = info.looks.clone();
                    g.set_is_founder(info.badges.iter().any(|b| b == "founder"));
                    g.set_lifetime_uplinks(info.lifetime_uplinks as i32);
                    g.set_shards(info.shards.min(i32::MAX as i64) as i32);
                    g.set_shards_earned(info.shards_earned.min(i32::MAX as i64) as i32);
                    g.set_shards_spent(info.shards_spent.min(i32::MAX as i64) as i32);
                    g.set_c_email(info.email.clone().into());
                    g.set_c_phone(info.phone.clone().into());
                    g.set_my_standing(info.standing);
                    g.set_my_number(info.number as i32);
                    g.set_my_muted(if info.muted_until > info.now { crate::lang::say(format!("bis {}", stamp_label(info.muted_until))).into() } else { "".into() });
                    g.set_my_strikes(model(info.strikes.iter().map(|(reason, weight, at)| StrikeItem { id: "".into(), reason: reason.clone().into(), weight: *weight, when: stamp_label(*at).into() }).collect()));
                    // count on our own clock, moved by how far it is off the server's
                    let skew = info.now as i64 - subnet_core::account::now_secs() as i64;
                    USERNAME_NEXT.with(|n| n.set(if info.username_next > 0 { (info.username_next as i64 - skew).max(0) as u64 } else { 0 }));
                    g.set_username_locked(info.username_locked);
                    g.set_tf_on(info.twofa);
                    update_username_wait(&ui);
                    if !g.get_ban_preview() {
                        g.set_banned(info.banned);
                        g.set_banned_until(if info.banned_until > 0 { stamp_label(info.banned_until) } else { String::new() }.into());
                        g.set_ban_reason(info.ban_reason.clone().into());
                        g.set_ban_left(if info.banned_until > info.now { time_left(info.banned_until - info.now) } else { String::new() }.into());
                    }
                    if g.get_team_offer().is_empty() && !TEAM_SAID.with(|t| t.get()) {
                        g.set_team_offer(info.team_offer.clone().into());
                    }
                    // developers stand level with admins; supporters see the team pages that fit them
                    let dev = info.badges.iter().any(|b| b == "developer");
                    let support = info.badges.iter().any(|b| b == "team-supporter");
                    g.set_is_dev(dev);
                    g.set_is_admin(info.admin || dev);
                    g.set_is_mod(info.moderator || info.admin || dev);
                    g.set_is_support(support || info.moderator || info.admin || dev);
                    if info.admin || info.moderator || dev || support {
                        g.set_staff(true);
                    }
                    let (standing, strikes) = (info.standing, info.strikes.clone());
                    let changed = app.update(move |d, _| {
                        let mut news: Vec<NoticeItem> = Vec::new();
                        // the very first sync only takes note, so old badges and warnings don't pop up again
                        let first = !d.wallet.redeemed.iter().any(|r| r == "seen:init");
                        if !first {
                            for b in info.badges.iter().filter(|b| !d.profile.server_badges.contains(b)) {
                                news.push(badge_notice(b));
                            }
                        }
                        for (reason, _, at) in &strikes {
                            let mark = format!("strike:{at}");
                            if !d.wallet.redeemed.contains(&mark) {
                                if !first {
                                    news.push(notice("warn", tr("Verwarnung"), &crate::lang::say(format!("Grund: {reason}")), "", "#d9822b"));
                                }
                                d.wallet.redeemed.push(mark);
                            }
                        }
                        let old = d.wallet.redeemed.iter().find_map(|r| r.strip_prefix("stand:").and_then(|n| n.parse::<i32>().ok()));
                        if let Some(old) = old.filter(|o| *o != standing) {
                            if standing > old {
                                news.push(notice("up", tr("Dein Kontostatus ist besser"), &crate::lang::say(format!("Er steht jetzt bei {standing} von 5. Danke, dass du fair bleibst.")), "", "#2fae6a"));
                            } else if !news.iter().any(|n| n.kind == "warn") && standing > 1 {
                                news.push(notice("down", tr("Dein Kontostatus ist gesunken"), &crate::lang::say(format!("Er steht jetzt bei {standing} von 5.")), "", "#c23a5a"));
                            }
                        }
                        d.wallet.redeemed.retain(|r| !r.starts_with("stand:"));
                        d.wallet.redeemed.push(format!("stand:{standing}"));
                        if first {
                            d.wallet.redeemed.push("seen:init".into());
                        }
                        NEWS.with(|n| n.borrow_mut().extend(news));
                        let before = (d.profile.server_badges.clone(), d.profile.bugs, d.wallet.subscriptions.len());
                        d.profile.bugs = info.bugs;
                        d.profile.ideas = info.ideas;
                        d.profile.server_badges = info.badges.clone();
                        if info.looks.badges.iter().any(|b| b == "founder-friend") {
                            d.profile.server_badges.push("founder-friend".into());
                        }
                        for (id, kind, months) in &info.grants {
                            let mark = format!("grant:{id}");
                            if d.wallet.redeemed.contains(&mark) {
                                continue;
                            }
                            d.wallet.redeemed.push(mark);
                            let note = info.grant_notes.iter().find(|(g, _)| g == id).map(|(_, n)| n.clone()).unwrap_or_default();
                            // a note from the team; "profile" also means they changed your profile there
                            if kind == "notice" || kind == "profile" {
                                if kind == "profile" {
                                    d.profile.bio = info.looks.bio.clone();
                                    if !info.looks.accent.is_empty() {
                                        d.profile.accent_color = info.looks.accent.clone();
                                    }
                                    if !info.looks.name.is_empty() {
                                        RENAMED.with(|r| *r.borrow_mut() = Some(info.looks.name.clone()));
                                    }
                                    if info.looks.avatar_v == 0 && note.contains("Profilbild wurde entfernt") {
                                        d.profile.avatar = None;
                                        d.profile.avatar_v = 0;
                                    }
                                    if info.looks.banner_v == 0 && note.contains("Banner wurde entfernt") {
                                        d.profile.banner = None;
                                        d.profile.banner_v = 0;
                                    }
                                }
                                NEWS.with(|n| n.borrow_mut().push(notice(if kind == "profile" { "profile" } else { "team" }, if kind == "profile" { tr("Profil geändert") } else { tr("Vom SUBNET-Team") }, &crate::lang::say(note), "", "#7c4dff")));
                                continue;
                            }
                            if kind == "credit" || kind == "debit" {
                                let cents = (*months as i64).min(10_000_000);
                                if kind == "credit" {
                                    d.wallet.balance_cents += cents;
                                    d.wallet.log("reward", &if note.is_empty() { tr("Gutschrift vom SUBNET-Team").to_string() } else { crate::lang::say(format!("Gutschrift vom SUBNET-Team: {note}")) }, cents);
                                    CREDITS.with(|c| c.borrow_mut().push((cents, note)));
                                } else {
                                    let taken = cents.min(d.wallet.balance_cents.max(0));
                                    d.wallet.balance_cents -= taken;
                                    d.wallet.log("purchase", &if note.is_empty() { tr("Abbuchung durch das SUBNET-Team").to_string() } else { crate::lang::say(format!("Abbuchung durch das SUBNET-Team: {note}")) }, -taken);
                                    let why = if note.is_empty() { String::new() } else { format!(" Grund: {note}") };
                                    NEWS.with(|n| n.borrow_mut().push(notice("debit", &format!("−{}", wallet::euro(taken)), &crate::lang::say(format!("Das SUBNET-Team hat dir Guthaben abgezogen.{why}")), "", "#c23a5a")));
                                }
                                continue;
                            }
                            if kind == "fiber-lifetime" {
                                wallet::grant_lifetime(&mut d.wallet);
                                d.wallet.log("redeem", tr("Geschenk vom SUBNET-Team: Fiber Lifetime"), 0);
                                NEWS.with(|n| n.borrow_mut().push(notice("fiber", "Fiber Lifetime", tr("Dir wurde Fiber Lifetime gutgeschrieben, für immer. Vom SUBNET-Team."), "", "#7c4dff")));
                            } else {
                                d.wallet.add_months("fiber", *months);
                                let label = format!("{months} {}", if *months == 1 { tr("Monat") } else { tr("Monate") });
                                d.wallet.log("redeem", &crate::lang::say(format!("Geschenk vom SUBNET-Team: Fiber, {label}")), 0);
                                NEWS.with(|n| n.borrow_mut().push(notice("fiber", &format!("Fiber, {label}"), tr("Dir wurde Fiber gutgeschrieben. Vom SUBNET-Team."), "", "#7c4dff")));
                            }
                        }
                        Ok(before != (d.profile.server_badges.clone(), d.profile.bugs, d.wallet.subscriptions.len()))
                    });
                    if let Some(name) = RENAMED.with(|r| r.borrow_mut().take()) {
                        if let Ok(acc) = app.accounts.update_display_name(&me, &name) {
                            app.me = Some(acc);
                        }
                        refresh(&ui, &mut app);
                    } else if changed.unwrap_or(false) {
                        refresh(&ui, &mut app);
                    }
                    // credit from the team: shown big, as a voucher to scratch free
                    if let Some((cents, note)) = CREDITS.with(|c| c.borrow_mut().drain(..).reduce(|a, b| (a.0 + b.0, if b.1.is_empty() { a.1 } else { b.1 }))) {
                        refresh(&ui, &mut app);
                        let g = ui.global::<Ui>();
                        g.set_scratch_from(if note.is_empty() { tr("Vom SUBNET-Team").into() } else { crate::lang::say(format!("Vom SUBNET-Team · {note}")).into() });
                        g.set_scratch_amount(wallet::euro(cents).into());
                    }
                    show_news(&ui);
                    sync_looks(&ui, &mut app, &me, &tok2, server_looks);
                    sync_connections(&ui, &tok2);
                    sync_holders(&ui, &tok2);
                }
                Err(net::NetError::Said(403, msg)) => {
                    net::forget_token(&app.dir, &me);
                    drop(app);
                    ui.global::<Ui>().invoke_sign_out();
                    ui.set_auth_error(msg.into());
                }
                _ => {}
            }
        });
    });
}

/// Whether something may go up once more in this run.
fn try_up(what: &str) -> bool {
    thread_local!(static TRIED: RefCell<HashMap<String, u32>> = RefCell::new(HashMap::new()));
    TRIED.with(|t| {
        let mut t = t.borrow_mut();
        let n = t.entry(what.to_string()).or_insert(0);
        *n += 1;
        *n <= 5
    })
}

/// A number that changes with the bytes and stays the same between runs (FNV-1a).
fn fingerprint(b: &[u8]) -> u64 {
    b.iter().fold(0xcbf2_9ce4_8422_2325, |h, x| (h ^ *x as u64).wrapping_mul(0x100_0000_01b3))
}

/// Keeps your picture and banner the same here and on the SUBNET server:
/// a newer one there comes down, one that only lives here goes up.
fn sync_looks(ui: &AppWindow, app: &mut App, me: &str, token: &str, server: net::Looks) {
    let Some(d) = app.data() else { return };
    let mut p = d.profile.clone();
    let mut down: Vec<(String, &'static str, i64)> = Vec::new();
    let mut up: Vec<(&'static str, Vec<u8>)> = Vec::new();
    for (kind, file, local_v, server_v) in [("avatar", &p.avatar, p.avatar_v, server.avatar_v), ("banner", &p.banner, p.banner_v, server.banner_v)] {
        // changed here and not up there yet: the upload failed or never ran
        let mine = local_v < 0;
        if server_v > 0 && server_v != local_v && !mine {
            down.push((me.to_string(), kind, server_v));
        } else if mine || (server_v == 0 && local_v == 0 && file.is_some()) {
            // a few tries per start: one the server refuses would go up again with every sync
            if try_up(&format!("{kind}{}", file.as_deref().unwrap_or_default())) {
                up.push((kind, file.as_ref().and_then(|f| fs::read(app.media.dir().join(f)).ok()).unwrap_or_default()));
            }
        }
    }
    // the status dot you drew, so others see it too
    let mut sum = 0;
    if let Some(design) = d.status_design.as_ref().filter(|x| !x.frames.is_empty()) {
        let strip = people::strip(design);
        sum = fingerprint(&strip);
        if (sum != p.dot_sum || server.dot_v == 0) && try_up(&format!("dot{sum}")) {
            up.push(("dot", strip));
        }
        if p.look.dname != design.name || p.look.dfps != design.fps {
            let (name, fps) = (design.name.clone(), design.fps);
            let _ = app.update(move |d, _| { (d.profile.look.dname, d.profile.look.dfps) = (name, fps); Ok(()) });
            p.look.dname = design.name.clone();
            p.look.dfps = design.fps;
        }
    }
    let text_differs = server.bio != p.bio || (!p.accent_color.is_empty() && server.accent != p.accent_color) || server.look != p.look;
    if down.is_empty() && up.is_empty() && !text_differs {
        return;
    }
    let display = app.me.as_ref().map(|m| m.display_name.clone()).unwrap_or_default();
    let (w, me, token) = (ui.as_weak(), me.to_string(), token.to_string());
    std::thread::spawn(move || {
        if text_differs {
            let _ = net::set_profile(&token, &display, &p.bio, &p.accent_color, &p.look);
        }
        let ups: Vec<(&'static str, i64)> = up.into_iter().filter_map(|(k, b)| net::put_picture(&token, k, b).ok().map(|v| (k, v))).collect();
        let downs: Vec<(&'static str, i64, Vec<u8>)> = down.into_iter().filter_map(|(id, k, v)| net::picture(&id, k).map(|b| (k, v, b))).collect();
        let _ = slint::invoke_from_event_loop(move || {
            let (Some(ui), Some(a)) = (w.upgrade(), APP.with(|a| a.borrow().clone())) else { return };
            let mut app = a.borrow_mut();
            if app.me.as_ref().map(|m| m.id != me).unwrap_or(true) {
                return;
            }
            let saved: Vec<(&'static str, i64, String)> = downs.iter().filter_map(|(k, v, b)| app.media.save(b).ok().map(|n| (*k, *v, n))).collect();
            let _ = app.update(move |d, _| {
                for (k, v) in &ups {
                    match *k {
                        "avatar" => d.profile.avatar_v = *v,
                        "dot" => d.profile.dot_sum = sum,
                        _ => d.profile.banner_v = *v,
                    }
                }
                for (k, v, name) in &saved {
                    if *k == "avatar" {
                        d.profile.avatar = Some(name.clone());
                        d.profile.avatar_v = *v;
                    } else {
                        d.profile.banner = Some(name.clone());
                        d.profile.banner_v = *v;
                    }
                }
                Ok(())
            });
            refresh(&ui, &mut app);
        });
    });
}

/// Fetches your uplinks from the SUBNET server for the Uplinks page.
fn load_uplinks(ui: &AppWindow) {
    let Some(token) = APP.with(|a| a.borrow().as_ref().and_then(|a| { let app = a.borrow(); net::token(&app.dir, &me_id_of(&app)) })) else { return };
    let w = ui.as_weak();
    std::thread::spawn(move || {
        let r = net::uplinks(&token);
        let _ = slint::invoke_from_event_loop(move || {
            let Some(ui) = w.upgrade() else { return };
            let g = ui.global::<Ui>();
            match r {
                Ok((list, now)) => {
                    let items: Vec<UplinkItem> = list
                        .into_iter()
                        .map(|u| UplinkItem {
                            linked: !u.server_id.is_empty(),
                            since: if u.linked_at > 0 { date_label(u.linked_at).into() } else { SharedString::new() },
                            free: if u.free_at > 0 { date_label(u.free_at).into() } else { SharedString::new() },
                            can_move: u.free_at == 0 || now >= u.free_at,
                            who: if !u.held { u.holder.into() } else if !u.mine { u.owner.into() } else { SharedString::new() },
                            server: u.server_name.into(),
                            mine: u.mine,
                            held: u.held,
                            id: u.id.into(),
                        })
                        .collect();
                    let linked = items.iter().filter(|u| u.held && u.linked).count();
                    g.set_uplinks_linked(linked as i32);
                    g.set_uplinks_free(items.iter().filter(|u| u.held && !u.linked).count() as i32);
                    g.set_uplinks(model(items));
                }
                Err(net::NetError::Said(_, m)) => { g.set_uplink_ok(false); g.set_uplink_msg(m.into()); }
                Err(net::NetError::Offline) => { g.set_uplink_ok(false); g.set_uplink_msg(tr("Der SUBNET-Server ist gerade nicht erreichbar.").into()); }
            }
        });
    });
}

/// Sends a saved profile to the SUBNET server, so friends on other PCs see it.
fn push_looks(ui: &AppWindow, app: &mut App, before: (Option<String>, Option<String>)) {
    let Some(me) = app.me.clone() else { return };
    let Some(token) = net::token(&app.dir, &me.id) else { return };
    let Some(d) = app.data() else { return };
    let p = d.profile.clone();
    let read = |f: &Option<String>| f.as_ref().and_then(|f| fs::read(app.media.dir().join(f)).ok()).unwrap_or_default();
    let mut up: Vec<(&'static str, Vec<u8>)> = Vec::new();
    if p.avatar != before.0 { up.push(("avatar", read(&p.avatar))); }
    if p.banner != before.1 { up.push(("banner", read(&p.banner))); }
    let (w, id) = (ui.as_weak(), me.id.clone());
    std::thread::spawn(move || {
        let _ = net::set_profile(&token, &me.display_name, &p.bio, &p.accent_color, &p.look);
        let _ = net::set_board(&token, &p.fav_game, &p.rotation, &p.likes, &p.pronouns);
        let done: Vec<(&'static str, i64)> = up.into_iter().filter_map(|(k, b)| net::put_picture(&token, k, b).ok().map(|v| (k, v))).collect();
        let _ = slint::invoke_from_event_loop(move || {
            let (Some(_ui), Some(a)) = (w.upgrade(), APP.with(|a| a.borrow().clone())) else { return };
            let mut app = a.borrow_mut();
            if app.me.as_ref().map(|m| m.id != id).unwrap_or(true) {
                return;
            }
            let _ = app.update(move |d, _| {
                for (k, v) in &done {
                    if *k == "avatar" { d.profile.avatar_v = *v } else { d.profile.banner_v = *v }
                }
                Ok(())
            });
        });
    });
}

/// Brings down the pictures of friends that changed on the server.
fn fetch_friend_pictures(ui: &AppWindow, me: &str, jobs: Vec<(String, &'static str, i64)>) {
    if jobs.is_empty() {
        return;
    }
    let (w, me) = (ui.as_weak(), me.to_string());
    std::thread::spawn(move || {
        let got: Vec<(String, &'static str, i64, Vec<u8>)> = jobs.into_iter().filter_map(|(id, k, v)| net::picture(&id, k).map(|b| (id, k, v, b))).collect();
        let _ = slint::invoke_from_event_loop(move || {
            let (Some(ui), Some(a)) = (w.upgrade(), APP.with(|a| a.borrow().clone())) else { return };
            let mut app = a.borrow_mut();
            if app.me.as_ref().map(|m| m.id != me).unwrap_or(true) {
                return;
            }
            let saved: Vec<(String, &'static str, i64, String)> = got.iter().filter_map(|(id, k, v, b)| app.media.save(b).ok().map(|n| (id.clone(), *k, *v, n))).collect();
            let _ = app.update(move |d, _| {
                for (id, k, v, name) in &saved {
                    if let Some(f) = d.friends.iter_mut().find(|f| &f.id == id) {
                        if *k == "avatar" {
                            f.avatar = Some(name.clone());
                            f.avatar_v = *v;
                        } else {
                            f.banner = Some(name.clone());
                            f.banner_v = *v;
                        }
                    }
                }
                Ok(())
            });
            refresh(&ui, &mut app);
        });
    });
}

thread_local! {
    /// Friends the server says are online right now.
    static ONLINE: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    /// The dot each online friend chose: busy, dnd, custom or online.
    static DOTS: RefCell<HashMap<String, String>> = RefCell::new(HashMap::new());
    /// Whose key was handed to the server in this run.
    static KEY_SENT: RefCell<String> = const { RefCell::new(String::new()) };
    /// Chat events that could not go out yet; tried again on the next round.
    /// Account, recipient and event; also kept in a file per account, so nothing unsent is lost.
    static OUTBOX: RefCell<Vec<(String, String, serde_json::Value)>> = const { RefCell::new(Vec::new()) };
    /// After a refusal the server gets a minute of rest.
    static OUTBOX_REST: RefCell<Option<std::time::Instant>> = const { RefCell::new(None) };
    /// Whose friends the server told us in this run: before that, mail from them would look like mail from strangers.
    static FRIENDS_OF: RefCell<String> = const { RefCell::new(String::new()) };
    static MAIL_BUSY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

thread_local! {
    /// When the username may change again, on this PC's clock (0: now).
    static USERNAME_NEXT: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// Shows the reminders that are due, then forgets them.
fn check_reminders(ui: &AppWindow) {
    let Some(a) = APP.with(|a| a.borrow().clone()) else { return };
    let Ok(mut app) = a.try_borrow_mut() else { return };
    let now = subnet_core::account::now_secs();
    let due = app.data().map(|d| d.reminders.iter().filter(|r| r.2 <= now).cloned().collect::<Vec<_>>()).unwrap_or_default();
    if due.is_empty() {
        return;
    }
    let _ = app.update(|d, _| { d.reminders.retain(|r| r.2 > now); Ok(()) });
    let first = app.data().and_then(|d| d.dms.iter().chain(d.servers.iter().flat_map(|s| s.messages.iter())).find(|m| m.id == due[0].0).map(|m| m.content.chars().take(60).collect::<String>())).unwrap_or_default();
    if let Some(s) = app.data().map(|d| d.settings) {
        if s.ui_sounds {
            app.sound.play("message", s.sound_volume);
        }
    }
    ui.global::<Ui>().set_toast(crate::lang::say(format!("Erinnerung: {first}")).into());
}

fn update_username_wait(ui: &AppWindow) {
    let next = USERNAME_NEXT.with(|n| n.get());
    let left = next.saturating_sub(subnet_core::account::now_secs());
    let text = if left == 0 {
        String::new()
    } else {
        let (d, h, m, s) = (left / 86_400, (left % 86_400) / 3600, (left % 3600) / 60, left % 60);
        if d > 0 { format!("{d} {}, {h} Std.", if d == 1 { tr("Tag") } else { tr("Tage") }) } else { format!("{h:02}:{m:02}:{s:02}") }
    };
    ui.global::<Ui>().set_username_wait(text.into());
}

pub fn is_online(id: &str) -> bool {
    ONLINE.with(|o| o.borrow().iter().any(|x| x == id))
}

/// The dot an online friend shows.
pub fn dot_of(id: &str) -> String {
    DOTS.with(|d| d.borrow().get(id).cloned()).unwrap_or_else(|| "online".into())
}

/// Whether a person can be reached over the SUBNET server: anyone with a SUBNET
/// account who is not blocked, also a second account on this PC (it can be signed
/// in somewhere else) and people you only write with.
fn remote_peer(app: &App, peer: &str) -> bool {
    if friends::is_test(peer) || app.me.as_ref().is_some_and(|m| m.id == peer) {
        return false;
    }
    let Some(d) = app.data() else { return false };
    if d.friends.iter().any(|f| f.id == peer && f.state == "blocked") {
        return false;
    }
    d.friends.iter().any(|f| f.id == peer && (f.from_server || f.is_friend()))
        || net::token(&app.dir, peer).is_some()
        || d.dms.iter().any(|m| m.author_id == peer || m.channel_id.contains(peer))
}

/// Saves the profile a moment later, once nothing holds the app, and shows the card anew.
fn save_now(ui: &AppWindow) {
    let w = ui.as_weak();
    slint::Timer::single_shot(std::time::Duration::ZERO, move || {
        let Some(ui) = w.upgrade() else { return };
        let g = ui.global::<Ui>();
        g.invoke_save_profile();
        g.set_pv(g.get_me_item());
    });
}

/// A new profile picture or banner, from a file or the clipboard, goes into the draft.
fn draft_picture(ui: &AppWindow, app: &mut App, which: &str, bytes: Vec<u8>) {
    let g = ui.global::<Ui>();
    match app.media.save(&bytes).map_err(|e| e.code().to_string()) {
        Ok(name) => {
            if which == "avatar" {
                use_avatar(ui, app, name);
                return;
            }
            app.draft_banner = Some(name);
            draft_pictures(ui, app);
            g.set_d_media_dirty(true);
            g.set_d_error("".into());
        }
        Err(code) => g.set_d_error(media_error(&code).into()),
    }
}

/// Asks for a picture file, then hands it on.
fn pick_picture(ui: &AppWindow, title: &str, then: impl FnOnce(&AppWindow, &mut App, PathBuf) + 'static) {
    let w = ui.as_weak();
    let give = move |file: PathBuf| {
        let (Some(ui), Some(a)) = (w.upgrade(), APP.with(|a| a.borrow().clone())) else { return };
        let Ok(mut app) = a.try_borrow_mut() else { return };
        then(&ui, &mut app, file);
    };
    pick_file(title, tr("Bilder"), PICTURES, give);
}

const PICTURES: &[&str] = &["png", "jpg", "jpeg", "webp", "gif"];

/// Asks for a file. On a Mac this must not happen while the window is still busy with the click:
/// the dialog sends new events into it, and that brings the app down.
fn pick_file(title: &str, kind: &str, ends: &[&str], then: impl FnOnce(PathBuf) + 'static) {
    let mut ask = rfd::FileDialog::new().set_title(title);
    if !ends.is_empty() {
        ask = ask.add_filter(kind, ends);
    }
    let go = move || {
        if let Some(f) = ask.pick_file() {
            then(f);
        }
    };
    #[cfg(target_os = "macos")]
    after_click(go);
    #[cfg(not(target_os = "macos"))]
    go();
}

/// Runs `f` on the main thread between two events, when the window is done with the current one.
/// A timer is not enough: those run inside the window's own event handling.
#[cfg(target_os = "macos")]
fn after_click(f: impl FnOnce() + 'static) {
    thread_local!(static WAITING: RefCell<Vec<Box<dyn FnOnce()>>> = const { RefCell::new(Vec::new()) });
    WAITING.with(|w| w.borrow_mut().push(Box::new(f)));
    dispatch2::DispatchQueue::main().exec_async(|| {
        let next = WAITING.with(|w| w.borrow_mut().pop());
        if let Some(f) = next {
            f();
        }
    });
}

/// How big a picture in a message may be.
const PIC_MAX: usize = 650_000;

/// Makes a picture small enough to send: a JPEG of at most PIC_MAX bytes.
fn shrink_picture(img: image::DynamicImage) -> Vec<u8> {
    let (mut side, mut q) = (1600u32, 86u8);
    loop {
        let i = if img.width().max(img.height()) > side { img.resize(side, side, image::imageops::FilterType::Triangle) } else { img.clone() };
        let mut out = Vec::new();
        let _ = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, q).encode_image(&i.to_rgb8());
        if out.len() <= PIC_MAX || side <= 320 {
            return out;
        }
        side = side * 3 / 4;
        q = q.saturating_sub(6).max(62);
    }
}

/// The picture on the clipboard, ready to send: a screenshot, a copied picture or a copied picture file.
fn clipboard_picture() -> Option<Vec<u8>> {
    if let Some(b) = devshot::PASTE.take() {
        return Some(b);
    }
    let mut c = arboard::Clipboard::new().ok()?;
    // Word and Excel put a picture of the text next to the text: then the text is meant
    if c.get_text().is_ok_and(|t| !t.trim().is_empty()) {
        return None;
    }
    if let Ok(img) = c.get_image() {
        let buf = image::RgbaImage::from_raw(img.width as u32, img.height as u32, img.bytes.into_owned())?;
        return Some(shrink_picture(image::DynamicImage::ImageRgba8(buf)));
    }
    let files = c.get().file_list().ok()?;
    let file = files.into_iter().find(|f| f.extension().map(|e| e.to_string_lossy().to_lowercase()).is_some_and(|e| matches!(e.as_str(), "png" | "jpg" | "jpeg" | "gif" | "webp")))?;
    let b = fs::read(&file).ok()?;
    // a small GIF stays as it is, so it keeps moving
    if (b.starts_with(b"GIF8") || b.starts_with(&[0xFF, 0xD8, 0xFF])) && b.len() <= PIC_MAX {
        return Some(b);
    }
    image::load_from_memory(&b).ok().map(shrink_picture)
}

/// A picture waiting in the message box: file, name, spoiler.
type Waiting = (String, String, bool);

thread_local! {
    /// Pictures that go out with the next message, by account and chat.
    static ATTACHED: RefCell<HashMap<(String, String), Vec<Waiting>>> = RefCell::new(HashMap::new());
}

/// The pictures waiting in the open chat of the account that is signed in.
fn attached<T>(app: &App, f: impl FnOnce(&mut Vec<Waiting>) -> T) -> T {
    let me = app.me.as_ref().map(|m| m.id.clone()).unwrap_or_default();
    ATTACHED.with(|a| f(a.borrow_mut().entry((me, app.dm.clone())).or_default()))
}

/// As many pictures as one message box holds.
const ATTACH_MAX: usize = 10;

fn show_attached(ui: &AppWindow, app: &App) {
    let g = ui.global::<Ui>();
    g.set_att_peer(app.dm.clone().into());
    attached(app, |a| {
        g.set_atts(model(a.iter().map(|(file, name, spoiler)| Attach { name: name.into(), spoiler: *spoiler, pic: app.image(&Some(file.clone())).unwrap_or_default() }).collect()));
    });
}

/// Puts a picture into the message box of the open direct message. It only goes out with Enter.
fn attach_picture(ui: &AppWindow, app: &App, bytes: Vec<u8>) {
    let g = ui.global::<Ui>();
    if attached(app, |a| a.len() >= ATTACH_MAX) {
        g.set_toast(tr("Mehr als zehn Bilder auf einmal gehen nicht.").into());
        return;
    }
    match app.media.save(&bytes) {
        Ok(file) => attached(app, |a| {
            let name = format!("image.{}", file.rsplit('.').next().unwrap_or("jpg"));
            a.push((file, name, false));
        }),
        Err(e) => g.set_toast(media_error(e.code()).into()),
    }
    show_attached(ui, app);
}

/// Sends a picture into the open direct message.
fn send_picture(ui: &AppWindow, app: &mut App, (file, name, spoiler): Waiting) {
    let peer = app.dm.clone();
    let Ok(bytes) = fs::read(app.media.dir().join(&file)) else {
        ui.global::<Ui>().set_toast(tr("Das hat nicht geklappt. Versuch es noch einmal.").into());
        return;
    };
    let content = subnet_core::history::picture_text(&file, spoiler, &name);
    if let Ok(Some(m)) = app.update(|d, me_id| Ok(social::push_dm(d, &peer, me_id, &content))) {
        let img = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, &bytes);
        send_event(ui, app, &peer, serde_json::json!({ "k": "msg", "id": m.id, "t": m.content, "ts": m.created_at, "img": img, "sp": spoiler, "n": name }));
    }
}

fn outbox_file(dir: &std::path::Path, me: &str) -> PathBuf {
    dir.join("net").join(format!("{me}.outbox"))
}

/// Adds events that could not go out, and writes down what waits for this account.
fn keep_unsent(dir: &std::path::Path, me: &str, more: Vec<(String, serde_json::Value)>) {
    OUTBOX.with(|o| {
        let mut o = o.borrow_mut();
        o.extend(more.into_iter().map(|(to, body)| (me.to_string(), to, body)));
        // a call is over by the next start
        let mine: Vec<_> = o.iter().filter(|x| x.0 == me && !matches!(x.2["k"].as_str(), Some("call" | "call-end"))).map(|x| (&x.1, &x.2)).collect();
        let path = outbox_file(dir, me);
        if mine.is_empty() {
            let _ = fs::remove_file(path);
        } else {
            history::write(&path, serde_json::to_vec(&mine).unwrap_or_default());
        }
    });
}

/// What could not go out the last time this account was here.
fn load_unsent(dir: &std::path::Path, me: &str) {
    let list: Vec<(String, serde_json::Value)> = fs::read(outbox_file(dir, me)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    OUTBOX.with(|o| {
        let mut o = o.borrow_mut();
        if !o.iter().any(|x| x.0 == me) {
            o.extend(list.into_iter().map(|(to, body)| (me.to_string(), to, body)));
        }
    });
}

fn send_event(ui: &AppWindow, app: &App, peer: &str, body: serde_json::Value) {
    if !remote_peer(app, peer) {
        return;
    }
    let Some(me) = app.me.as_ref().map(|m| m.id.clone()) else { return };
    let Some(token) = net::token(&app.dir, &me) else { return };
    let (dir, peer, w) = (app.dir.clone(), peer.to_string(), ui.as_weak());
    std::thread::spawn(move || {
        let r = mail::send(&dir, &me, &token, &peer, body.clone());
        let (keep_dir, keep_me) = (dir, me);
        let _ = slint::invoke_from_event_loop(move || match r {
            Ok(()) => {}
            Err(net::NetError::Offline) => keep_unsent(&keep_dir, &keep_me, vec![(peer, body)]),
            Err(net::NetError::Said(_, m)) => {
                keep_unsent(&keep_dir, &keep_me, vec![(peer, body)]);
                if let Some(ui) = w.upgrade() { ui.global::<Ui>().set_toast(m.into()); }
            }
        });
    });
}

thread_local! {
    static CONN_TIMER: RefCell<Option<slint::Timer>> = const { RefCell::new(None) };
}

thread_local! {
    static CALL: RefCell<Option<call::Call>> = const { RefCell::new(None) };
    /// Your seat in a voice channel of a server on the network, and where it is.
    static VOICE_CALL: RefCell<Option<(call::Call, String, String)>> = const { RefCell::new(None) };
    static CALL_INFO: RefCell<CallInfo> = RefCell::new(CallInfo::default());
}

/// The call going on, or ringing.
#[derive(Default, Clone)]
struct CallInfo {
    room: String,
    peer: String,
    video: bool,
    outgoing: bool,
    rang: Option<std::time::Instant>,
    live_at: Option<std::time::Instant>,
    last_ring: Option<std::time::Instant>,
    seen_their: u64,
    seen_mine: u64,
    /// the voice channel of a Find-your-Mate room: no ringing, no notes in a chat
    mate: bool,
}

fn call_peer_item(app: &App, peer: &str) -> Option<FriendItem> {
    let d = app.data()?;
    let f = social::friend(&d, peer)?;
    Some(friends::item(app, f, &d, &[]))
}

/// Leaves the voice channel first (both would hold the microphone), then joins the call.
/// Must run while nobody holds the app: leaving the channel borrows it too.
fn join_call(ui: &AppWindow) {
    ui.global::<Ui>().invoke_voice_leave();
    if let Some(a) = APP.with(|a| a.borrow().clone()) {
        begin_call(ui, &mut a.borrow_mut());
    }
}

/// Joins the call's room: for the caller right away, for the other side on "Annehmen".
fn begin_call(ui: &AppWindow, app: &mut App) {
    let g = ui.global::<Ui>();
    let info = CALL_INFO.with(|c| c.borrow().clone());
    let (Some(me), Some(d)) = (app.me.clone(), app.data()) else { return };
    if friends::is_test(&info.peer) {
        // nobody is there: the window behaves like in a real call, call_tick plays their side
        if let Some(p) = call_peer_item(app, &info.peer) {
            g.set_call_peer(p);
        }
        g.set_call_video(false);
        g.set_call_cam(false);
        g.set_call_mic(!d.settings.mic_muted && !d.settings.deafened);
        g.set_call_their_mic(true);
        g.set_call_their_cam(false);
        g.set_call_time("0:00".into());
        g.set_call_state(if info.outgoing { "out".into() } else { "join".into() });
        return;
    }
    let Some(token) = net::token(&app.dir, &me.id) else { return };
    let cam = camera::list().iter().position(|c| *c == g.get_cam_device().as_str()).unwrap_or(0) as u32;
    if info.video {
        CAM.with(|c| *c.borrow_mut() = None);
        g.set_cam_on(false);
    }
    match call::Call::start(&token, &info.room, &d.settings, info.video, cam) {
        Ok(c) => {
            let mic = c.shared.mic.load(std::sync::atomic::Ordering::Relaxed);
            CALL.with(|x| *x.borrow_mut() = Some(c));
            if info.mate {
                let q = g.get_mate_room();
                g.set_call_peer(FriendItem { id: q.partner_id.clone(), name: q.partner.clone(), initials: q.partner_initials.clone(), accent: q.partner_accent, ..Default::default() });
                g.set_mate_voice_on(true);
            } else if let Some(p) = call_peer_item(app, &info.peer) {
                g.set_call_peer(p);
            }
            g.set_call_video(info.video);
            g.set_call_mic(mic);
            g.set_call_cam(info.video);
            g.set_call_their_mic(true);
            g.set_call_their_cam(false);
            g.set_call_has_their_img(false);
            g.set_call_has_my_img(false);
            g.set_call_time("0:00".into());
            g.set_call_state(if info.outgoing { "out".into() } else { "join".into() });
            if !mic {
                g.set_toast(tr("Kein Mikrofon gefunden. Die anderen hören dich nicht.").into());
            } else {
                call_quiet(ui, &d.settings);
            }
        }
        Err(_) => {
            g.set_toast(tr("Der Anruf konnte nicht starten.").into());
            CALL_INFO.with(|c| *c.borrow_mut() = CallInfo::default());
            g.set_call_state("".into());
        }
    }
}

/// Muting and turning the sound off count in a call too, not only in a voice channel.
fn call_quiet(ui: &AppWindow, s: &subnet_core::userdata::Settings) {
    let mic = !s.mic_muted && !s.deafened;
    CALL.with(|c| if let Some(c) = c.borrow().as_ref() {
        c.set_mic(mic);
        c.volume.store(if s.deafened { 0.0f32 } else { s.output_volume.clamp(0.0, 2.0) }.to_bits(), std::sync::atomic::Ordering::Relaxed);
        ui.global::<Ui>().set_call_mic(mic);
    });
}

/// Lets go of microphone and speaker before SUBNET ends; left to Windows they crash on the way out.
fn quit() -> ! {
    let _ = CALL.try_with(|c| c.take());
    let _ = VOICE_CALL.try_with(|c| c.take());
    std::process::exit(0)
}

/// Hangs up; `note` goes into the chat as a line both sides see.
fn end_call(ui: &AppWindow, app: &mut App, note: Option<String>) {
    let g = ui.global::<Ui>();
    let info = CALL_INFO.with(|c| std::mem::take(&mut *c.borrow_mut()));
    let was = CALL.with(|c| c.borrow_mut().take()).is_some() || (friends::is_test(&info.peer) && info.live_at.is_some());
    g.set_stream_on(false);
    g.set_call_their_talk(false);
    g.set_call_state("".into());
    g.set_call_has_their_img(false);
    g.set_call_has_my_img(false);
    g.set_mate_voice_on(false);
    if was {
        if let Some(s) = app.data().map(|d| d.settings) {
            if s.ui_sounds { app.sound.play("leave", s.sound_volume); }
        }
    }
    if let (Some(note), false) = (note, info.peer.is_empty()) {
        let sent = app.update(|d, me_id| Ok(social::push_dm(d, &info.peer, me_id, &note)));
        if let Ok(Some(m)) = sent {
            send_event(ui, app, &info.peer, serde_json::json!({ "k": "msg", "id": m.id, "t": m.content, "ts": m.created_at }));
        }
        refresh(ui, app);
    }
}

/// Runs a few times a second: ringing, timeouts, the picture and who talks.
fn call_tick(ui: &AppWindow, app: &mut App) {
    use std::sync::atomic::Ordering::Relaxed;
    use std::time::{Duration, Instant};
    let mut info = CALL_INFO.with(|c| c.borrow().clone());
    if info.room.is_empty() {
        return;
    }
    let g = ui.global::<Ui>();
    let state = g.get_call_state().to_string();
    let kind = if info.video { "video" } else { "voice" };
    let ringing = state == "in" || state == "out";
    if ringing && info.last_ring.is_none_or(|t| t.elapsed() > Duration::from_millis(2200)) {
        if let Some(s) = app.data().map(|d| d.settings) { app.sound.play(if state == "in" { "ring" } else { "dial" }, s.sound_volume.max(0.3)); }
        info.last_ring = Some(Instant::now());
    }
    let waited = info.rang.map(|t| t.elapsed()).unwrap_or_default();
    if state == "in" && waited > Duration::from_secs(40) {
        end_call(ui, app, None);
        return;
    }
    let test = friends::is_test(&info.peer);
    let Some((here, left, broken, their_mic, their_cam, their_lvl, my_lvl, their_seq, my_seq)) = (if test && state != "in" {
        // the test friend picks up after a moment and then talks the whole time
        let here = !info.outgoing || waited > Duration::from_millis(3500);
        if let Some(s) = app.data().map(|d| d.settings) {
            g.set_call_mic(!s.mic_muted && !s.deafened);
        }
        Some((here, false, false, true, false, if here { 1.0 } else { 0.0 }, 0.0, 0, 0))
    } else { CALL.with(|c| {
        c.borrow().as_ref().map(|c| {
            let s = &c.shared;
            (s.here.load(Relaxed), s.left.load(Relaxed), s.broken.load(Relaxed), s.their_mic.load(Relaxed), s.their_cam.load(Relaxed), call::level(&s.their_level), call::level(&s.my_level), s.their_seq.load(Relaxed), s.my_seq.load(Relaxed))
        })
    }) }) else {
        CALL_INFO.with(|c| *c.borrow_mut() = info);
        return;
    };
    if state == "out" && waited > Duration::from_secs(35) && !here {
        send_event(ui, app, &info.peer, serde_json::json!({ "k": "call-end", "id": info.room }));
        end_call(ui, app, Some(format!("call:missed:{kind}")));
        return;
    }
    // in a mate voice channel the other one may step out and come back
    if info.mate && state == "live" && !here {
        g.set_call_state("join".into());
        info.live_at = None;
    }
    if (state == "out" || state == "join") && here {
        g.set_call_state("live".into());
        info.live_at = Some(Instant::now());
        if let Some(s) = app.data().map(|d| d.settings) {
            if s.ui_sounds { app.sound.play("join", s.sound_volume); }
        }
    }
    if broken || (left && !info.mate) || (state == "join" && !info.mate && waited > Duration::from_secs(60) && !here) {
        let note = match (info.outgoing, info.live_at) {
            (true, Some(t)) => Some(format!("call:done:{kind}:{}", t.elapsed().as_secs())),
            (true, None) => Some(format!("call:missed:{kind}")),
            _ => None,
        };
        if broken && info.live_at.is_some() {
            g.set_toast(tr("Die Verbindung zum Anruf ist abgebrochen.").into());
        }
        end_call(ui, app, note);
        return;
    }
    if let Some(t) = info.live_at {
        let s = t.elapsed().as_secs();
        g.set_call_time(if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) }.into());
    }
    g.set_call_their_mic(their_mic);
    g.set_call_their_cam(their_cam);
    g.set_call_their_talk(their_lvl > 0.02);
    g.set_call_my_talk(g.get_call_mic() && my_lvl > 0.02);
    if !their_cam {
        g.set_call_has_their_img(false);
    }
    if their_seq != info.seen_their {
        info.seen_their = their_seq;
        let jpg = CALL.with(|c| c.borrow().as_ref().map(|c| c.shared.their_frame.lock().unwrap().clone())).unwrap_or_default();
        if let Ok(img) = image::load_from_memory(&jpg) {
            let rgb = img.to_rgb8();
            let buf = slint::SharedPixelBuffer::<slint::Rgb8Pixel>::clone_from_slice(rgb.as_raw(), rgb.width(), rgb.height());
            g.set_call_their_img(Image::from_rgb8(buf));
            g.set_call_has_their_img(true);
        }
    }
    if my_seq != info.seen_mine && g.get_call_cam() {
        info.seen_mine = my_seq;
        let (w, h, rgb) = CALL.with(|c| c.borrow().as_ref().map(|c| c.shared.my_frame.lock().unwrap().clone())).unwrap_or_default();
        if w > 0 && rgb.len() == (w * h * 3) as usize {
            let buf = slint::SharedPixelBuffer::<slint::Rgb8Pixel>::clone_from_slice(&rgb, w, h);
            g.set_call_my_img(Image::from_rgb8(buf));
            g.set_call_has_my_img(true);
        }
    }
    CALL_INFO.with(|c| *c.borrow_mut() = info);
}

/// A friend rings, or stops ringing.
fn call_event(ui: &AppWindow, app: &mut App, from: &str, b: &serde_json::Value) {
    let g = ui.global::<Ui>();
    let room = b["id"].as_str().unwrap_or_default().to_string();
    if room.len() < 16 || !room.chars().all(|c| c.is_ascii_alphanumeric()) {
        return;
    }
    let cur = CALL_INFO.with(|c| c.borrow().clone());
    match b["k"].as_str().unwrap_or_default() {
        "call" => {
            let at = b["ts"].as_u64().unwrap_or(0);
            // clocks on two PCs can be a little apart
            if !cur.room.is_empty() || subnet_core::account::now_secs().saturating_sub(at) > 120 {
                return;
            }
            if app.data().is_some_and(|d| d.friends.iter().any(|f| f.id == from && f.state == "blocked")) {
                return;
            }
            // someone you only write with rings too
            let p = call_peer_item(app, from).unwrap_or_else(|| FriendItem {
                id: from.into(),
                name: "SUBNET-Nutzer".into(),
                initials: "S".into(),
                accent: view::color("#6f63d9"),
                ..Default::default()
            });
            let video = b["v"].as_bool().unwrap_or(false);
            CALL_INFO.with(|c| *c.borrow_mut() = CallInfo { room, peer: from.into(), video, outgoing: false, rang: Some(std::time::Instant::now()), ..Default::default() });
            g.set_call_peer(p);
            g.set_call_video(video);
            g.set_call_state("in".into());
            tray::ring(ui);
        }
        "call-end" if cur.room == room && cur.peer == from => {
            if cur.outgoing {
                let kind = if cur.video { "video" } else { "voice" };
                end_call(ui, app, Some(format!("call:missed:{kind}")));
            } else if cur.live_at.is_none() {
                end_call(ui, app, None);
            }
        }
        _ => {}
    }
}

/// Picks up new messages, edits, deletes and reactions from friends on other PCs.
fn poll_mail(ui: &AppWindow) {
    if MAIL_BUSY.with(|b| b.get()) {
        return;
    }
    let Some(a) = APP.with(|a| a.borrow().clone()) else { return };
    let (dir, me) = {
        let app = a.borrow();
        let Some(me) = app.me.clone() else { return };
        (app.dir.clone(), me.id)
    };
    let Some(token) = net::token(&dir, &me) else { return };
    if FRIENDS_OF.with(|f| *f.borrow() != me) {
        return;
    }
    let rest = OUTBOX_REST.with(|r| r.borrow().is_some_and(|t| t.elapsed().as_secs() < 60));
    let waiting: Vec<(String, serde_json::Value)> = OUTBOX.with(|o| if rest { Vec::new() } else { o.borrow_mut().extract_if(.., |x| x.0 == me).map(|x| (x.1, x.2)).collect() });
    MAIL_BUSY.with(|b| b.set(true));
    let w = ui.as_weak();
    std::thread::spawn(move || {
        let (mut still, mut refused, tried) = (Vec::new(), false, !waiting.is_empty());
        for (to, body) in waiting {
            if let Err(e) = mail::send(&dir, &me, &token, &to, body.clone()) {
                refused |= matches!(e, net::NetError::Said(..));
                still.push((to, body));
            }
        }
        let got = mail::fetch(&dir, &me, &token).unwrap_or_default();
        let _ = slint::invoke_from_event_loop(move || {
            MAIL_BUSY.with(|b| b.set(false));
            if tried {
                keep_unsent(&dir, &me, still);
                OUTBOX_REST.with(|r| *r.borrow_mut() = refused.then(std::time::Instant::now));
            }
            if got.is_empty() {
                return;
            }
            let (Some(ui), Some(a)) = (w.upgrade(), APP.with(|a| a.borrow().clone())) else { return };
            let mut app = a.borrow_mut();
            if app.me.as_ref().map(|m| m.id != me).unwrap_or(true) {
                return;
            }
            // a picture in a message is kept as a file, the message only names it
            let got: Vec<mail::Event> = got
                .into_iter()
                .map(|mut e| {
                    if e.body["k"] == "msg" {
                        if let Some(name) = e.body["img"].as_str().and_then(|b| base64::Engine::decode(&base64::engine::general_purpose::STANDARD, b).ok()).filter(|b| b.len() <= PIC_MAX).and_then(|b| app.media.save(&b).ok()) {
                            e.body["t"] = serde_json::json!(subnet_core::history::picture_text(&name, e.body["sp"] == true, e.body["n"].as_str().unwrap_or_default()));
                        }
                    }
                    e
                })
                .collect();
            let mut fresh_from: Vec<String> = Vec::new();
            let calls: Vec<(String, serde_json::Value)> = got
                .iter()
                .filter(|e| matches!(e.body["k"].as_str(), Some("call" | "call-end")))
                .filter(|e| !app.data().is_some_and(|d| d.friends.iter().any(|f| f.id == e.from && f.state == "blocked")))
                .map(|e| (e.from.clone(), e.body.clone()))
                .collect();
            for (from, b) in &calls {
                call_event(&ui, &mut app, from, b);
            }
            // the key of a server you joined, handed on by a member
            for e in got.iter().filter(|e| e.body["k"].as_str() == Some("gkey")) {
                let (g, k) = (e.body["g"].as_str().unwrap_or_default(), e.body["key"].as_str().unwrap_or_default());
                if app.data().is_some_and(|d| d.servers.iter().any(|s| s.id == g)) && netguild::store_key(&app.dir, &me, g, k) {
                    guildsync::soon();
                }
            }
            let ids: Vec<String> = got.iter().map(|e| e.id.clone()).collect();
            let stored = app.update(|d, _| {
                for e in &got {
                    // only friends can write; everything else is dropped
                    if !d.friends.iter().any(|f| f.id == e.from && f.is_friend()) {
                        continue;
                    }
                    let b = &e.body;
                    let id = b["id"].as_str().unwrap_or_default();
                    if id.is_empty() || id.len() > 64 {
                        continue;
                    }
                    match b["k"].as_str().unwrap_or_default() {
                        "msg" => {
                            let text: String = b["t"].as_str().unwrap_or_default().chars().take(userdata::MESSAGE_MAX).collect();
                            if text.trim().is_empty() || d.dms.iter().any(|m| m.id == id) {
                                continue;
                            }
                            let now = subnet_core::account::now_secs();
                            let at = b["ts"].as_u64().unwrap_or(now).min(now);
                            // they pinned something in this chat: it is pinned here too
                            if let Some(p) = text.strip_prefix("pin:").map(str::trim).filter(|p| d.dms.iter().any(|m| m.channel_id == e.from && m.id == **p)) {
                                if !d.pins.iter().any(|x| x == p) { d.pins.push(p.to_string()); }
                            }
                            d.dms.push(subnet_core::userdata::Message { id: id.into(), channel_id: e.from.clone(), author_id: e.from.clone(), content: text, created_at: at, edited_at: None, reactions: Vec::new(), reply_to: b["r"].as_str().unwrap_or_default().chars().take(64).collect() });
                            fresh_from.push(e.from.clone());
                        }
                        "edit" => {
                            if let Some(m) = d.dms.iter_mut().find(|m| m.id == id && m.author_id == e.from && view::call_note(&m.content, false).0.is_empty()) {
                                m.content = b["t"].as_str().unwrap_or_default().chars().take(userdata::MESSAGE_MAX).collect();
                                m.edited_at = Some(subnet_core::account::now_secs());
                            }
                        }
                        "del" => d.dms.retain(|m| !(m.id == id && m.author_id == e.from)),
                        "unpin" => {
                            if d.dms.iter().any(|m| m.channel_id == e.from && m.id == id) { d.pins.retain(|p| p != id); }
                        }
                        "react" => {
                            let emoji: String = b["e"].as_str().unwrap_or_default().chars().take(64).collect();
                            if let Some(m) = d.dms.iter_mut().find(|m| m.id == id && (m.channel_id == e.from || m.author_id == e.from)) {
                                if !emoji.is_empty() { userdata::toggle_reaction(m, &emoji, &e.from); }
                            }
                        }
                        _ => {}
                    }
                }
                d.dms.sort_by_key(|m| m.created_at);
                Ok(())
            });
            // the server forgets a message only once it is safe here
            if stored.is_ok() {
                std::thread::spawn(move || mail::ack(&token, ids));
            }
            if !fresh_from.is_empty() {
                let g = ui.global::<Ui>();
                let open = g.get_view() == "dm" && fresh_from.iter().all(|f| *f == app.dm) && g.get_overlay().is_empty();
                // muted and ignored people stay quiet
                let now = subnet_core::account::now_secs();
                let quiet = app.data().is_some_and(|d| fresh_from.iter().all(|id| d.friends.iter().find(|f| &f.id == id).is_some_and(|f| f.is_muted(now))));
                if let Some(s) = app.data().map(|d| d.settings).filter(|_| !open && !quiet) {
                    if s.ui_sounds {
                        app.sound.play("message", s.sound_volume);
                    }
                }
            }
            refresh(&ui, &mut app);
            if !fresh_from.is_empty() {
                bump_scroll(&ui);
            }
        });
    });
}

fn sync_friends(ui: &AppWindow) {
    let Some(a) = APP.with(|a| a.borrow().clone()) else { return };
    let (dir, me) = {
        let app = a.borrow();
        let Some(me) = app.me.clone() else { return };
        (app.dir.clone(), me.id)
    };
    let Some(token) = net::token(&dir, &me) else { return };
    sync_me(ui, &me, &token);
    let dot = APP.with(|a| a.borrow().as_ref().and_then(|a| a.borrow().data().map(|d| view::presence_code(view::presence_kind(&d)).to_string()))).unwrap_or_else(|| "online".into());
    if history::ready(&dir, &me) && KEY_SENT.with(|k| k.replace(me.clone())) != me {
        let (dir, me, token) = (dir.clone(), me.clone(), token.clone());
        std::thread::spawn(move || mail::publish(&dir, &me, &token));
    }
    // friends that so far only this PC knew: the server learns about them, so badges like
    // "Mit t3x befreundet" are worked out for everyone again
    let local: Vec<String> = APP
        .with(|a| a.borrow().clone())
        .and_then(|a| a.borrow().data())
        .map(|d| d.friends.iter().filter(|f| f.state == "friend" && !f.from_server && !f.test).map(|f| f.id.clone()).collect())
        .unwrap_or_default();
    let w = ui.as_weak();
    std::thread::spawn(move || {
        if !local.is_empty() {
            let _ = net::restore_friends(&token, &local);
        }
        let _ = net::set_presence(&token, &dot);
        let Ok(list) = net::friends(&token) else { return };
        let _ = slint::invoke_from_event_loop(move || {
            let (Some(ui), Some(a)) = (w.upgrade(), APP.with(|a| a.borrow().clone())) else { return };
            let mut app = a.borrow_mut();
            if app.me.as_ref().map(|m| m.id != me).unwrap_or(true) {
                return;
            }
            let ids: Vec<String> = list.iter().map(|(acc, _, _, _)| acc.id.clone()).collect();
            let online: Vec<String> = list.iter().filter(|(_, _, on, _)| *on).map(|(acc, _, _, _)| acc.id.clone()).collect();
            let dots: HashMap<String, String> = list.iter().filter(|(_, _, on, _)| *on).map(|(acc, _, _, l)| (acc.id.clone(), l.presence.clone())).collect();
            let dots_changed = DOTS.with(|d| {
                let mut d = d.borrow_mut();
                let changed = *d != dots;
                *d = dots;
                changed
            });
            let online_changed = ONLINE.with(|o| {
                let mut o = o.borrow_mut();
                let changed = *o != online;
                *o = online;
                changed
            }) || dots_changed;
            let mut jobs: Vec<(String, &'static str, i64)> = Vec::new();
            let drawn: Vec<(String, i64, u32)> = list.iter().map(|(acc, _, _, l)| (acc.id.clone(), l.dot_v, l.look.dfps)).collect();
            if let Some(d) = app.data() {
                for (acc, _, _, l) in &list {
                    let old = d.friends.iter().find(|f| f.id == acc.id);
                    if l.avatar_v > 0 && old.map(|f| f.avatar_v) != Some(l.avatar_v) { jobs.push((acc.id.clone(), "avatar", l.avatar_v)); }
                    if l.banner_v > 0 && old.map(|f| f.banner_v) != Some(l.banner_v) { jobs.push((acc.id.clone(), "banner", l.banner_v)); }
                }
            }
            let changed = app.update(move |d, _| {
                let before = d.friends.clone();
                for (acc, _, _, l) in &list {
                    if let Some(x) = d.friends.iter_mut().find(|x| x.id == acc.id) {
                        x.bio = l.bio.clone();
                        x.badges = l.badges.clone();
                        x.created = l.created_at;
                        x.fav_game = l.fav_game.clone();
                        x.pronouns = l.pronouns.clone();
                        x.rotation = l.rotation.clone();
                        x.likes = l.likes.clone();
                        x.connections = l.connections.clone();
                        x.badge_codes = l.badge_codes.clone();
                        x.badge_order = l.badge_order.clone();
                        x.badge_hidden = l.badge_hidden.clone();
                        x.tiers = l.tiers.clone();
                        x.look = l.look.clone();
                        x.banned = l.banned;
                        x.username = acc.username.clone();
                        x.display_name = acc.display_name.clone();
                        if !l.accent.is_empty() { x.accent = l.accent.clone(); }
                        if l.avatar_v == 0 { x.avatar = None; x.avatar_v = 0; }
                        if l.banner_v == 0 { x.banner = None; x.banner_v = 0; }
                    }
                }
                for (acc, state, _, _) in &list {
                    let state = match state.as_str() { "friends" => "friend", "outgoing" => "out", _ => "in" };
                    let f = friend_of(acc, state);
                    match d.friends.iter_mut().find(|x| x.id == f.id) {
                        Some(x) if state == "friend" && x.state != "friend" && x.state != "blocked" => { x.state = "friend".into(); x.since = f.since; }
                        Some(_) => social::upsert(d, f),
                        None => d.friends.push(f),
                    }
                }
                // someone the server knew before and that is gone there: the request or friendship ended
                d.friends.retain(|x| x.test || x.state == "blocked" || ids.contains(&x.id) || !x.from_server);
                for x in d.friends.iter_mut() {
                    if ids.contains(&x.id) { x.from_server = true; }
                }
                Ok(d.friends != before)
            });
            if changed.is_ok() { FRIENDS_OF.with(|f| *f.borrow_mut() = me.clone()); }
            if changed.unwrap_or(false) || online_changed {
                refresh(&ui, &mut app);
            }
            drop(app);
            fetch_friend_pictures(&ui, &me, jobs);
            people::want_dots(&ui, drawn);
        });
    });
}

fn bump_scroll(ui: &AppWindow) {
    let g = ui.global::<Ui>();
    g.set_scroll_token(g.get_scroll_token() + 1);
}

// ------------------------------------------------------------------ wallet, tiers, legal

thread_local! {
    static TIER_IMAGES: RefCell<HashMap<String, Image>> = RefCell::new(HashMap::new());
}

fn tier_image(id: &str) -> Image {
    TIER_IMAGES.with(|c| c.borrow_mut().entry(id.to_string()).or_insert_with(|| wallet::badge_image(id)).clone())
}

/// Turns a tier ladder into items; `owned` decides per tier.
fn tier_items(tiers: &[wallet::Tier], owned: impl Fn(usize, &wallet::Tier) -> bool, start: Option<u64>) -> (Vec<TierItem>, TierItem, usize) {
    let flags: Vec<bool> = tiers.iter().enumerate().map(|(i, t)| owned(i, t)).collect();
    let top = flags.iter().rposition(|f| *f);
    // the day a step came or comes: counted from when it started
    let when = |i: usize, t: &wallet::Tier| match start {
        Some(s) => {
            let at = if t.id.starts_with("age-") { wallet::age_day(s, t.months) } else { s + t.months as u64 * wallet::MONTH };
            let day = date_label(at);
            match (flags[i], at <= wallet::now()) {
                (true, true) => crate::lang::say(format!("seit {day}")),
                (true, false) => tr("freigeschaltet").to_string(),
                (false, _) => crate::lang::say(format!("am {day}")),
            }
        }
        None => String::new(),
    };
    let items: Vec<TierItem> = tiers
        .iter()
        .enumerate()
        .map(|(i, t)| TierItem { id: t.id.clone().into(), name: t.name.clone().into(), need: t.need.clone().into(), when: when(i, t).into(), months: t.months as i32, owned: flags[i], current: top == Some(i), img: tier_image(&t.id), fx: tier_art::fx(&t.id), rarity: tier_rarity(i, tiers.len()).into() })
        .collect();
    let cur = items[top.unwrap_or(0)].clone();
    (items, cur, top.map(|t| t + 1).unwrap_or(0))
}

/// A ladder for the badge page: the step you have, the next one and the way there.
fn ladder(key: &str, title: &str, tone: &str, items: &[TierItem], reached: usize, months: u32, start_text: &str, since: String) -> LadderInfo {
    let owned = reached > 0;
    let cur = items[reached.saturating_sub(1)].clone();
    let has_next = reached < items.len();
    let next = items[reached.min(items.len() - 1)].clone();
    let from = if reached > 0 { items[reached - 1].months as u32 } else { 0 };
    let (progress, left) = if !has_next {
        (1.0, tr("Höchste Stufe erreicht").to_string())
    } else if months == 0 && !owned {
        (0.0, start_text.to_string())
    } else {
        let to = next.months as u32;
        let p = if to > from { (months.saturating_sub(from)) as f32 / (to - from) as f32 } else { 1.0 };
        let rest = to.saturating_sub(months).max(1);
        let unit = if rest == 1 { tr("1 weiterer Monat").to_string() } else if rest % 12 == 0 { crate::lang::say(format!("{} weitere {}", rest / 12, if rest == 12 { "Jahr" } else { "Jahre" })) } else { crate::lang::say(format!("{rest} weitere Monate")) };
        (p.clamp(0.0, 1.0), unit)
    };
    let share = reached as f32 / items.len() as f32;
    let rarity = if !owned { "" } else if share > 0.85 { "Legendär" } else if share > 0.6 { "Episch" } else if share > 0.3 { "Selten" } else { "Besonders" };
    let sub = match (owned, since.is_empty()) {
        (true, false) => format!("{since} · {}", cur.when),
        (true, true) => cur.when.to_string(),
        _ => since,
    };
    LadderInfo { key: key.into(), title: title.into(), tone: view::color(tone), owned, cur, has_next, next, progress, left: left.into(), sub: sub.trim_matches(|c| c == ' ' || c == '·').into(), rarity: rarity.into() }
}

fn next_text(tiers: &[wallet::Tier], reached: usize, months: u32, start: &str) -> String {
    if reached >= tiers.len() {
        return tr("Höchste Stufe erreicht. Mehr geht nicht.").into();
    }
    let t = &tiers[reached];
    if reached == 0 && months == 0 {
        return start.to_string();
    }
    let left = t.months.saturating_sub(months).max(1);
    crate::lang::say(format!("Nächste Stufe: {} in {}.", t.name, wallet::span(left)))
}

/// The emojis over a message: the two used most, then the latest others, then the usual ones.
fn quick_reacts(log: &[String]) -> Vec<String> {
    let mut by_use: Vec<(&String, usize)> = Vec::new();
    for e in log.iter().rev() {
        match by_use.iter_mut().find(|x| x.0 == e) {
            Some(x) => x.1 += 1,
            None => by_use.push((e, 1)),
        }
    }
    // equal counts keep the newer one first
    let recent: Vec<String> = by_use.iter().map(|x| x.0.clone()).collect();
    by_use.sort_by_key(|x| std::cmp::Reverse(x.1));
    let mut out: Vec<String> = by_use.into_iter().take(2).map(|x| x.0.clone()).collect();
    for e in recent.into_iter().chain(["👍", "❤️", "😂", "🔥", "🎉"].map(String::from)) {
        if out.len() < 5 && !out.contains(&e) {
            out.push(e);
        }
    }
    out
}

/// How many entries the history shows.
const HISTORY: usize = 10;

/// The last entries, newest first. The same game or song again only adds to its time, and a
/// long evening of music does not push out what was played.
fn history_items(log: &[userdata::ActLog], s: &userdata::Settings) -> Vec<HistItem> {
    let mut list: Vec<(&userdata::ActLog, u64)> = Vec::new();
    for h in log.iter().rev().filter(|h| if h.kind == "music" { s.history_music } else { s.history_games }) {
        let secs = h.end.saturating_sub(h.start);
        match list.iter_mut().find(|(o, _)| o.kind == h.kind && o.name == h.name && (h.kind != "music" || o.detail == h.detail)) {
            Some(x) => x.1 += secs,
            None => list.push((h, secs)),
        }
    }
    let games = list.iter().filter(|x| x.0.kind != "music").count();
    let mut songs = (HISTORY - games.min(HISTORY)).max(HISTORY / 2);
    list.retain(|x| x.0.kind != "music" || { let keep = songs > 0; songs = songs.saturating_sub(1); keep });
    list.into_iter()
        .take(HISTORY)
        .map(|(h, secs)| HistItem { kind: h.kind.clone().into(), name: h.name.clone().into(), detail: h.detail.clone().into(), when: stamp_label(h.start).into(), span: friends::span(secs).into() })
        .collect()
}

/// Reads a message aloud with the voice Windows brings along.
fn speak(text: &str) {
    let text: String = text.chars().filter(|c| !c.is_control()).take(800).collect();
    if text.trim().is_empty() {
        return;
    }
    std::thread::spawn(move || {
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            // the text goes in through an environment variable, never into the script
            let _ = std::process::Command::new("powershell")
                .args(["-NoProfile", "-NonInteractive", "-Command", "Add-Type -AssemblyName System.Speech; $s = New-Object System.Speech.Synthesis.SpeechSynthesizer; $s.Speak($env:SUBNET_SAY)"])
                .env("SUBNET_SAY", text)
                .creation_flags(0x0800_0000)
                .status();
        }
    });
}

/// How long something still lasts, in words: "noch 6 Tage und 4 Stunden".
fn time_left(secs: u64) -> String {
    let (d, h, m) = (secs / 86_400, secs % 86_400 / 3600, secs % 3600 / 60);
    let unit = |n: u64, one: &str, many: &str| format!("{n} {}", if n == 1 { one } else { many });
    if d > 0 {
        if h > 0 { crate::lang::say(format!("noch {} und {}", unit(d, "Tag", "Tage"), unit(h, "Stunde", "Stunden"))) } else { crate::lang::say(format!("noch {}", unit(d, "Tag", "Tage"))) }
    } else if h > 0 {
        if m > 0 { crate::lang::say(format!("noch {} und {}", unit(h, "Stunde", "Stunden"), unit(m, "Minute", "Minuten"))) } else { crate::lang::say(format!("noch {}", unit(h, "Stunde", "Stunden"))) }
    } else {
        crate::lang::say(format!("noch {}", unit(m.max(1), "Minute", "Minuten")))
    }
}

/// "14.12.2026, 18:30"
fn stamp_label(ts: u64) -> String {
    use chrono::TimeZone;
    chrono::Local.timestamp_opt(ts as i64, 0).single().map(|d| d.format("%d.%m.%Y, %H:%M").to_string()).unwrap_or_default()
}

/// The words and colour for one line of the team log.
fn log_words(action: &str) -> (&'static str, &'static str) {
    match action {
        "ban" => (tr("hat gesperrt"), "#ff3d6e"),
        "unban" => (tr("hat entsperrt"), "#3ddc97"),
        "warn" => (tr("hat verwarnt"), "#ffd25e"),
        "pardon" => (tr("hat eine Verwarnung aufgehoben"), "#3ddc97"),
        "mute" => (tr("hat stummgeschaltet"), "#ffa24d"),
        "unmute" => (tr("hat die Stummschaltung aufgehoben"), "#3ddc97"),
        "note" => (tr("hat eine Notiz geschrieben zu"), "#9d95b9"),
        "badge_add" => (tr("hat ein Abzeichen vergeben an"), "#ffcf6b"),
        "badge_remove" => (tr("hat ein Abzeichen entfernt bei"), "#ff8fa0"),
        "fiber" => (tr("hat Fiber geschenkt an"), "#ff7fd6"),
        "fiber_revoke" => (tr("hat Fiber Lifetime entzogen bei"), "#ff8fa0"),
        "uplinks" => (tr("hat Uplinks vergeben an"), "#2ec4d6"),
        "shards" => (tr("hat Shards geändert bei"), "#8f7bff"),
        "uplinks_remove" | "uplinks_revoke" => (tr("hat Uplinks entfernt bei"), "#ff8fa0"),
        "role" => (tr("hat den Rang geändert von"), "#7c6cff"),
        "apply_yes" => (tr("hat die Bewerbung angenommen von"), "#3ddc97"),
        "apply_no" => (tr("hat die Bewerbung abgelehnt von"), "#ff8fa0"),
        "rename" => (tr("hat umbenannt"), "#7c6cff"),
        "set_password" => (tr("hat das Passwort gesetzt von"), "#7c6cff"),
        "logout_all" => (tr("hat überall abgemeldet"), "#7c6cff"),
        _ => (tr("hat etwas geändert bei"), "#9d95b9"),
    }
}

fn date_label(ts: u64) -> String {
    use chrono::TimeZone;
    chrono::Local.timestamp_opt(ts as i64, 0).single().map(|d| d.format("%d.%m.%Y").to_string()).unwrap_or_default()
}

fn fill_wallet(g: &Ui, me: &Account, d: &UserData) {
    let w = &d.wallet;
    let now = wallet::now();
    g.set_wallet_balance(wallet::euro(w.balance_cents).into());
    g.set_wallet_cents(w.balance_cents as i32);
    g.set_txs(model(
        w.transactions
            .iter()
            .map(|t| TxItem {
                label: lang::say(t.label.clone()).into(),
                date: date_label(t.ts).into(),
                amount: if t.amount_cents == 0 { tr("Geschenk").into() } else if t.amount_cents > 0 { format!("+{}", wallet::euro(t.amount_cents)).into() } else { wallet::euro(t.amount_cents).into() },
                positive: t.amount_cents > 0,
                kind: t.kind.clone().into(),
            })
            .collect(),
    ));
    let fiber = w.active("fiber");
    let classic = w.active("fiber-classic");
    let uplink = w.active("uplink");
    g.set_fiber_active(fiber.is_some());
    g.set_fiber_until(fiber.map(|s| date_label(s.until)).unwrap_or_default().into());
    g.set_classic_active(classic.is_some());
    g.set_classic_until(classic.map(|s| date_label(s.until)).unwrap_or_default().into());
    g.set_uplink_active(uplink.is_some());
    g.set_uplink_until(uplink.map(|s| date_label(s.until)).unwrap_or_default().into());
    let has_fiber = fiber.is_some();
    g.set_shop(model(
        wallet::SHOP
            .iter()
            .map(|i| ShopItem {
                id: i.id.into(),
                name: i.name.into(),
                kind: i.kind.into(),
                desc: i.desc.into(),
                price: if has_fiber { crate::lang::say(format!("{}  statt {}", wallet::euro(i.cents * 80 / 100), wallet::euro(i.cents))) } else { wallet::euro(i.cents) }.into(),
                a: view::color(i.a),
                b: view::color(i.b),
                fiber_only: i.fiber_only,
                owned: w.inventory.iter().any(|x| x == i.id),
                slot: wallet::SHOP.iter().take_while(|x| x.id != i.id).filter(|x| x.kind == i.kind).count() as i32,
                wished: w.wishlist.iter().any(|x| x == i.id),
                wslot: wallet::SHOP.iter().take_while(|x| x.id != i.id).filter(|x| w.wishlist.iter().any(|y| y == x.id)).count() as i32,
            })
            .collect(),
    ));
    g.set_shop_owned_count(w.inventory.len() as i32);
    g.set_wish_count(w.wishlist.iter().filter(|id| wallet::item(id).is_some()).count() as i32);
    g.set_equipped(w.equipped.clone().unwrap_or_default().into());
    g.set_pay_methods(model(w.payment_methods.iter().map(|m| SharedString::from(m.as_str())).collect()));
    g.set_pay_items(model(
        w.payment_methods
            .iter()
            .enumerate()
            .map(|(i, raw)| {
                let m = pay::parse(raw);
                let sub = match m.kind.as_str() {
                    "paypal" => if m.detail.is_empty() { tr("PayPal-Konto").to_string() } else { m.detail.clone() },
                    "sepa" | "sofort" => if m.last4.is_empty() { tr("Lastschrift").to_string() } else { format!("{} •••• {}", if m.detail.is_empty() { "IBAN" } else { &m.detail }, m.last4) },
                    _ if !m.last4.is_empty() => format!("•••• {}{}", m.last4, if m.expiry.is_empty() { String::new() } else { crate::lang::say(format!("  ·  bis {}", m.expiry)) }),
                    _ => tr("Beim ersten Bezahlen bestätigt").to_string(),
                };
                PayItem {
                    id: m.raw.clone().into(),
                    kind: if m.kind == "sofort" { "sepa".into() } else { m.kind.clone().into() },
                    title: pay::brand_title(&m.kind).into(),
                    sub: sub.into(),
                    holder: m.holder.clone().into(),
                    expiry: m.expiry.clone().into(),
                    last4: m.last4.clone().into(),
                    main: i == 0,
                }
            })
            .collect(),
    ));
    let progress = wallet::quest_progress(d);
    g.set_quests(model(
        wallet::QUESTS
            .iter()
            .enumerate()
            .map(|(i, q)| QuestItem {
                id: q.id.into(),
                title: tr(q.title).into(),
                desc: tr(q.desc).into(),
                goal: q.goal as i32,
                progress: progress[i].min(q.goal) as i32,
                reward: tr(q.reward).into(),
                claimed: d.settings.quests_claimed.iter().any(|c| c == q.id),
            })
            .collect(),
    ));

    // tier badges
    let age = wallet::months_since(me.created_at);
    let fib = w.months("fiber");
    let cla = w.months("fiber-classic");
    let upl = w.months("uplink");
    g.set_age_months(age as i32);
    g.set_fiber_months(fib as i32);
    g.set_classic_months(cla as i32);
    g.set_uplink_months(upl as i32);
    let since_of = |plan: &str| w.subscriptions.iter().filter(|s| s.plan == plan).map(|s| s.since).min();
    let mut mine = Vec::new();
    let mut ladders = Vec::new();

    let t = wallet::age_tiers();
    let (items, cur, r) = tier_items(&t, |_, x| age >= x.months, Some(me.created_at));
    g.set_age_next(next_text(&t, r, age, "").into());
    if cur.owned {
        mine.push(cur.clone());
    }
    let mut l = ladder("age", tr("Account-Alter"), "#b08cff", &items, r, age, "", age_text(age));
    if l.has_next {
        let (way, days) = wallet::age_way(me.created_at, wallet::now());
        l.progress = way;
        l.left = if days == 1 { tr("Noch 1 Tag bis zum nächsten Baum").into() } else { crate::lang::say(format!("Noch {days} Tage bis zum nächsten Baum")).into() };
    }
    ladders.push(l);
    g.set_age_tiers(keep(g.get_age_tiers(), items));
    g.set_age_cur(cur);

    let t = wallet::fiber_tiers();
    let fs = since_of("fiber").filter(|_| fiber.is_some() || fib > 0);
    let (items, cur, r) = tier_items(&t, |i, x| if i == 0 { fiber.is_some() || fib > 0 } else { fib >= x.months }, fs);
    g.set_fiber_next(next_text(&t, r, fib, tr("Mit Fiber bekommst du das erste Abzeichen sofort.")).into());
    if cur.owned {
        mine.push(cur.clone());
    }
    ladders.push(ladder("fiber", "Fiber", "#ff7fd6", &items, r, fib, tr("Mit Fiber bekommst du das erste Abzeichen sofort."), fs.map(|s| crate::lang::say(format!("Abonnent seit {}", date_label(s)))).unwrap_or_default()));
    g.set_fiber_tiers(keep(g.get_fiber_tiers(), items));
    g.set_fiber_cur(cur);

    let t = wallet::classic_tiers();
    let cs = since_of("fiber-classic").filter(|_| classic.is_some() || cla > 0);
    let (items, cur, r) = tier_items(&t, |_, _| classic.is_some() && fiber.is_none(), cs);
    g.set_classic_next(if classic.is_some() && fiber.is_none() { tr("Du hast das Abzeichen, solange Fiber Classic läuft.").to_string() } else { tr("Das Abzeichen gibt es, solange du nur Fiber Classic hast. Mit Fiber zeigt dein Profil das Fiber-Abzeichen.").to_string() }.into());
    if cur.owned {
        mine.push(cur.clone());
    }
    ladders.push(ladder("classic", "Fiber Classic", "#c9d2e3", &items, r, cla, tr("Gibt es, solange du nur Fiber Classic hast. Es hat keine Stufen."), cs.map(|s| crate::lang::say(format!("Abonnent seit {}", date_label(s)))).unwrap_or_default()));
    g.set_classic_tiers(keep(g.get_classic_tiers(), items));
    g.set_classic_cur(cur);

    let t = wallet::uplink_tiers();
    let us = since_of("uplink").filter(|_| uplink.is_some() || upl > 0);
    let (items, cur, r) = tier_items(&t, |_, x| (uplink.is_some() || upl > 0) && upl >= x.months, us);
    g.set_uplink_next(next_text(&t, r, upl, tr("Linke einen Server mit einem Uplink: die erste Stufe gibt es sofort, dann jeden Monat die nächste.")).into());
    if cur.owned && uplink.is_some() {
        mine.push(cur.clone());
    }
    ladders.push(ladder("uplink", "Uplinks", "#2ec4d6", &items, r, upl, tr("Linke einen Server mit einem Uplink: die erste Stufe gibt es sofort, dann jeden Monat die nächste."), us.map(|s| crate::lang::say(format!("Gelinkt seit {}", date_label(s)))).unwrap_or_default()));
    g.set_uplink_tiers(keep(g.get_uplink_tiers(), items));
    g.set_uplink_cur(cur);
    // Bug Hunter: three stages the SUBNET team gives for confirmed finds
    let found = |id: &str| d.profile.server_badges.iter().any(|b| b == id) || badges::resolve(&d.profile.badge_codes, &me.id, &[], me.created_at).contains(&id);
    let stage = if found("bughunter3") { 3 } else if found("bughunter2") { 2 } else if found("bughunter1") { 1 } else { 0 };
    let steps = [("bughunter1", "Bug Hunter", "3 Bugs", 3), ("bughunter2", "Bug Hunter Elite", "10 Bugs", 10), ("bughunter3", tr("Bug Hunter Legende"), "20 Bugs", 20)];
    let items: Vec<TierItem> = steps
        .iter()
        .enumerate()
        .map(|(i, (id, name, need, _))| TierItem {
            rarity: badges::info(id).rarity.into(),
            id: (*id).into(), name: (*name).into(), need: (*need).into(),
            when: if i < stage { tr("freigeschaltet").into() } else { "".into() },
            months: i as i32 + 1, owned: i < stage, current: i + 1 == stage, img: tier_image(id), fx: 80 + i as i32,
        })
        .collect();
    let mut l = ladder("bug", "Bug Hunter", "#ffb35c", &items, stage, stage as u32, "", String::new());
    // the bar fills from one badge to the next
    let bugs = d.profile.bugs;
    let from = if stage > 0 { steps[stage - 1].3 } else { 0 };
    (l.progress, l.left) = match steps.get(stage) {
        Some(next) => (bugs.saturating_sub(from) as f32 / (next.3 - from) as f32, crate::lang::say(format!("{bugs} von {} Bugs bestätigt", next.3)).into()),
        None => (1.0, crate::lang::say(format!("Höchste Stufe erreicht, {} Bugs bestätigt", bugs.max(from))).into()),
    };
    l.progress = l.progress.min(1.0);
    l.sub = if stage > 0 { crate::lang::say(format!("Stufe {stage} von 3")).into() } else { tr("Melde einen Fehler über Rechtsklick oder im Support.").into() };
    if stage > 0 {
        mine.push(items[stage - 1].clone());
    }
    ladders.push(l);
    g.set_bug_tiers(keep(g.get_bug_tiers(), items));
    // Data Distributor: four steps for ideas the team took on
    let steps = [("distributor", "Data Distributor", "10 Ideen", 10u32), ("distributor2", "Elite", "30 Ideen", 30), ("distributor3", tr("Legende"), "60 Ideen", 60), ("distributor4", tr("Ikone"), "100 Ideen", 100)];
    let ideas = d.profile.ideas;
    let dstage = steps.iter().rposition(|s| found(s.0) || ideas >= s.3).map(|i| i + 1).unwrap_or(0);
    let items: Vec<TierItem> = steps
        .iter()
        .enumerate()
        .map(|(i, (id, name, need, _))| TierItem {
            rarity: badges::info(id).rarity.into(),
            id: (*id).into(), name: (*name).into(), need: (*need).into(),
            when: if i < dstage { tr("freigeschaltet").into() } else { "".into() },
            months: i as i32 + 1, owned: i < dstage, current: i + 1 == dstage, img: tier_image(id), fx: 90 + i as i32,
        })
        .collect();
    let mut l = ladder("dist", "Data Distributor", "#ff8a2a", &items, dstage, dstage as u32, "", String::new());
    let from = if dstage > 0 { steps[dstage - 1].3 } else { 0 };
    (l.progress, l.left) = match steps.get(dstage) {
        Some(next) => (ideas.saturating_sub(from) as f32 / (next.3 - from) as f32, crate::lang::say(format!("{ideas} von {} Ideen angenommen", next.3)).into()),
        None => (1.0, crate::lang::say(format!("Höchste Stufe erreicht, {} Ideen angenommen", ideas.max(from))).into()),
    };
    l.progress = l.progress.min(1.0);
    l.sub = if dstage > 0 { crate::lang::say(format!("Stufe {dstage} von 4")).into() } else { tr("Schick Ideen unter „Feedback & Bugs“. Jede angenommene zählt.").into() };
    if dstage > 0 {
        mine.push(items[dstage - 1].clone());
    }
    ladders.push(l);
    g.set_dist_tiers(keep(g.get_dist_tiers(), items));
    g.set_ladders(keep(g.get_ladders(), ladders));
    g.set_my_tiers(keep(g.get_my_tiers(), mine));
    let _ = now;
}

/// "8 Jahre, 10 Monate" for an age in months.
fn age_text(months: u32) -> String {
    let (y, m) = (months / 12, months % 12);
    let ys = if y == 1 { tr("1 Jahr").to_string() } else { crate::lang::say(format!("{y} Jahre")) };
    let ms = if m == 1 { tr("1 Monat").to_string() } else { crate::lang::say(format!("{m} Monate")) };
    match (y, m) {
        (0, 0) => tr("Weniger als ein Monat").into(),
        (0, _) => ms,
        (_, 0) => ys,
        _ => format!("{ys}, {ms}"),
    }
}

/// The badges a profile shows: Alpha, team badges, then the highest step of
/// every ladder the account has reached. Never every step of a ladder.
/// One of the fixed badges (team, Alpha, Beta, friends with t3x) as the badge row shows it.
pub fn team_badge(id: &str, owner: &str, owner_id: &str, created_at: u64) -> ProfileBadge {
    let b = badges::info(id);
    let (kicker, sub) = match id {
        "alpha" | "beta" if created_at > 0 => ("SUBNET".to_string(), crate::lang::say(format!("Dabei seit {}", date_label(created_at)))),
        "alpha" | "beta" => ("SUBNET".to_string(), tr(b.desc).to_string()),
        "founder-friend" => (tr("Freundschaft").to_string(), tr(b.desc).to_string()),
        _ => ("SUBNET-Team".to_string(), tr(b.desc).to_string()),
    };
    ProfileBadge { id: id.into(), kicker: kicker.into(), name: tr(b.name).into(), sub: sub.into(), fx: tier_art::fx(id), owner: owner.into(), owner_id: owner_id.into(), rarity: b.rarity.into(), ..Default::default() }
}

/// The badges anyone can see on someone else: Alpha or Beta and what the server shows.
/// The same list for the same person every time, so a badge under the mouse survives a refresh.
pub fn badge_model(f: &subnet_core::social::Friend) -> ModelRc<ProfileBadge> {
    thread_local!(static LISTS: RefCell<HashMap<String, ModelRc<ProfileBadge>>> = RefCell::new(HashMap::new()));
    LISTS.with(|l| {
        let mut l = l.borrow_mut();
        let list = keep(l.remove(&f.id).unwrap_or_default(), others_badges(f));
        l.insert(f.id.clone(), list.clone());
        list
    })
}

fn others_badges(f: &subnet_core::social::Friend) -> Vec<ProfileBadge> {
    if f.test {
        return Vec::new();
    }
    let ids = badges::resolve(&f.badge_codes, &f.id, &f.badges, f.created);
    let mut out: Vec<ProfileBadge> = ids.iter().map(|id| team_badge(id, f.shown_name(), &f.id, f.created)).collect();
    // account age everyone can work out; subscription steps come from their app
    let age = wallet::months_since(f.created);
    let ages = wallet::age_tiers();
    if f.created > 0 {
        if let Some((i, t)) = ages.iter().enumerate().filter(|(_, t)| age >= t.months).last() {
            out.push(ProfileBadge { id: t.id.clone().into(), kicker: tr("Account-Alter").into(), name: t.name.clone().into(), sub: age_text(age).into(), has_img: true, img: tier_image(&t.id), fx: tier_art::fx(&t.id), rarity: tier_rarity(i, ages.len()).into(), ..Default::default() });
        }
    }
    for (kicker, list) in [("Fiber", wallet::fiber_tiers()), ("Fiber Classic", wallet::classic_tiers()), ("Uplink", wallet::uplink_tiers())] {
        if let Some((i, t)) = list.iter().enumerate().find(|(_, t)| f.tiers.iter().any(|x| *x == t.id)) {
            out.push(ProfileBadge { id: t.id.clone().into(), kicker: kicker.into(), name: if kicker == "Uplink" { format!("Uplink {}", t.name) } else { t.name.clone() }.into(), has_img: true, img: tier_image(&t.id), fx: tier_art::fx(&t.id), rarity: tier_rarity(i, list.len()).into(), ..Default::default() });
        }
    }
    arrange(out, &f.badge_order, &f.badge_hidden).into_iter().filter(|b| !b.off).collect()
}

/// Where a badge sits in someone's arrangement; the climbing ladders keep their place
/// when the next step replaces the last.
pub fn badge_key(b: &ProfileBadge) -> String {
    match b.kicker.as_str() {
        // saved orders still use the old word
        "Account-Alter" => "tier:Konto-Alter".into(),
        "Fiber" | "Fiber Classic" | "Uplink" => format!("tier:{}", b.kicker),
        _ => b.id.to_string(),
    }
}

/// The colour a badge mostly shows, as a hue, so neighbours blend into each other.
fn badge_hue(b: &ProfileBadge) -> u16 {
    match badge_key(b).as_str() {
        "founder" => 0,
        "moderator" => 222,
        "admin" => 350,
        "developer" => 160,
        "team-supporter" => 12,
        "creator" => 300,
        "verified" => 214,
        "partner" => 292,
        "alpha" => 200,
        "beta" => 272,
        "fiber-lifetime" => 262,
        "schwimmer" => 318,
        k if k.starts_with("distributor") => 24,
        "founder-friend" => 338,
        "supporter" => 330,
        "tier:Fiber" => 266,
        "tier:Fiber Classic" => 252,
        "tier:Uplink" => 346,
        "tier:Konto-Alter" => 30,
        k if k.starts_with("bughunter") => 28,
        _ => 180,
    }
}

/// How important a badge is: the team and partnerships first, then the rare ones,
/// then Alpha or Beta, then the ladders.
fn badge_weight(b: &ProfileBadge) -> u8 {
    match b.id.as_str() {
        "founder" => 0,
        "admin" | "developer" => 1,
        "moderator" | "team-supporter" | "partner" | "verified" | "creator" => 1,
        "schwimmer" | "fiber-lifetime" | "founder-friend" | "supporter" => 2,
        x if x.starts_with("distributor") => 2,
        x if x.starts_with("bughunter") => 2,
        "alpha" | "beta" => 3,
        _ => 4,
    }
}

/// Puts badges in order: your own order where you set one, otherwise by importance and
/// colour. Only one of Alpha and Beta stays. Hidden ones come back marked `off`.
pub fn arrange(mut list: Vec<ProfileBadge>, order: &[String], hidden: &[String]) -> Vec<ProfileBadge> {
    if list.iter().any(|b| b.id == "alpha") {
        list.retain(|b| b.id != "beta");
    }
    list.sort_by_key(|b| (badge_weight(b), badge_hue(b)));
    if !order.is_empty() {
        // set ones keep the chosen order; new ones join at their sorted place at the end
        list.sort_by_key(|b| order.iter().position(|k| *k == badge_key(b)).unwrap_or(usize::MAX));
    }
    for b in list.iter_mut() {
        b.off = hidden.contains(&badge_key(b));
    }
    list
}

thread_local! {
    /// What was last told to the server about your own badges.
    static SHOWN_SENT: RefCell<String> = const { RefCell::new(String::new()) };
}

/// Publishes your signed badge codes and subscription steps, when they changed.
fn push_shown(app: &App, d: &UserData, badges: &[ProfileBadge]) {
    let Some(me) = app.me.as_ref() else { return };
    let codes = d.profile.badge_codes.clone();
    let tiers: Vec<String> = badges.iter().filter(|b| matches!(b.kicker.as_str(), "Fiber" | "Fiber Classic" | "Uplink")).map(|b| b.id.to_string()).collect();
    let (order, hidden) = (d.profile.badge_order.clone(), d.profile.badge_hidden.clone());
    let key = format!("{}|{}|{}|{}|{}", me.id, codes.join(","), tiers.join(","), order.join(","), hidden.join(","));
    if SHOWN_SENT.with(|s| *s.borrow() == key) {
        return;
    }
    let Some(token) = net::token(&app.dir, &me.id) else { return };
    SHOWN_SENT.with(|s| *s.borrow_mut() = key);
    std::thread::spawn(move || {
        let _ = net::set_shown(&token, &codes, &tiers, &order, &hidden);
    });
}

/// How rare a ladder step is, by how far up the ladder it sits.
fn tier_rarity(pos: usize, len: usize) -> &'static str {
    if len == 1 { return "Besonders"; } // Fiber Classic has a single stage
    let share = (pos + 1) as f32 / len.max(1) as f32;
    if share > 0.85 { "Legendär" } else if share > 0.6 { "Episch" } else if share > 0.3 { "Selten" } else { "Besonders" }
}

fn profile_badges(me: &Account, d: &UserData, team: &[&str]) -> Vec<ProfileBadge> {
    let mut out = Vec::new();
    let since_of = |plan: &str| d.wallet.subscriptions.iter().filter(|s| s.plan == plan).map(|s| s.since).min();
    let early = |i: &str| i == "alpha" || i == "beta";
    for id in team.iter().filter(|i| early(i)).chain(team.iter().filter(|i| !early(i))) {
        out.push(team_badge(id, &me.display_name, &me.id, me.created_at));
    }
    let top = |tiers: Vec<wallet::Tier>, have: &dyn Fn(usize, &wallet::Tier) -> bool| {
        let len = tiers.len();
        tiers.iter().enumerate().filter(|(i, t)| have(*i, t)).map(|(i, t)| { let mut t = t.clone(); t.rarity = tier_rarity(i, len); t }).last()
    };
    let w = &d.wallet;
    let age = wallet::months_since(me.created_at);
    if let Some(t) = top(wallet::age_tiers(), &|_, t| age >= t.months) {
        out.push(ProfileBadge { id: t.id.clone().into(), kicker: tr("Account-Alter").into(), name: t.name.clone().into(), sub: age_text(age).into(), has_img: true, img: tier_image(&t.id), fx: tier_art::fx(&t.id), rarity: t.rarity.into(), ..Default::default() });
    }
    let fib = w.months("fiber");
    let fib_on = w.active("fiber").is_some();
    if let Some(t) = top(wallet::fiber_tiers(), &|i, t| if i == 0 { fib_on || fib > 0 } else { fib >= t.months }) {
        let sub = since_of("fiber").map(|s| crate::lang::say(format!("Abonnent seit {}", date_label(s)))).unwrap_or_default();
        out.push(ProfileBadge { id: t.id.clone().into(), kicker: "Fiber".into(), name: t.name.clone().into(), sub: sub.into(), has_img: true, img: tier_image(&t.id), fx: tier_art::fx(&t.id), rarity: t.rarity.into(), ..Default::default() });
    }
    let cla_on = w.active("fiber-classic").is_some();
    // only while Classic runs on its own: with Fiber the Fiber badge stands for both
    if let Some(t) = top(wallet::classic_tiers(), &|_, _| cla_on && !fib_on) {
        let sub = since_of("fiber-classic").map(|s| crate::lang::say(format!("Abonnent seit {}", date_label(s)))).unwrap_or_default();
        out.push(ProfileBadge { id: t.id.clone().into(), kicker: "Fiber Classic".into(), name: t.name.clone().into(), sub: sub.into(), has_img: true, img: tier_image(&t.id), fx: tier_art::fx(&t.id), rarity: t.rarity.into(), ..Default::default() });
    }
    let upl = w.months("uplink");
    if w.active("uplink").is_some() {
        if let Some(t) = top(wallet::uplink_tiers(), &|_, t| upl >= t.months) {
            let sub = since_of("uplink").map(|s| crate::lang::say(format!("Uplink seit {}", date_label(s)))).unwrap_or_default();
            out.push(ProfileBadge { id: t.id.clone().into(), kicker: "Uplink".into(), name: format!("Uplink {}", t.name).into(), sub: sub.into(), has_img: true, img: tier_image(&t.id), fx: tier_art::fx(&t.id), rarity: t.rarity.into(), ..Default::default() });
        }
    }
    out
}

/// Documents that still wait for the operator's details and a legal check
/// show as "Bald" and cannot be opened yet.
const LEGAL_SOON: &[&str] = &[];

/// Who runs SUBNET; filled into every legal text in one go.
const OPERATOR: &[(&str, &str)] = &[
    ("[Name des Betreibers]", "®T3x LLC"),
    ("[Anschrift]", "Ludwig-Erhard-Str. 18, 20459 Hamburg"),
    ("[E-Mail-Adresse]", "subnet@support.de"),
    ("[Telefon]", "+49 40 696328451 (auch WhatsApp)"),
    ("[Hosting-Anbieter]", "der netcup GmbH, Daimlerstraße 25, 76185 Karlsruhe"),
    ("[GIF-Anbieter]", "einem externen GIF-Dienst"),
];

fn fill_operator(text: &str) -> String {
    let mut out = text.to_string();
    for (k, v) in OPERATOR {
        if !v.is_empty() {
            out = out.replace(k, v);
        }
    }
    out
}

fn legal_blurb(id: &str) -> &'static str {
    match id {
        "community-richtlinien" => tr("Wie wir miteinander umgehen"),
        "nutzungsbedingungen" => tr("Die Regeln für dein Konto"),
        "datenschutzerklaerung" => tr("Welche Daten wo liegen"),
        "abo-bedingungen" => tr("Fiber, Fiber Classic und Uplinks"),
        "wallet-bedingungen" => tr("Guthaben und Auszahlungen"),
        "geschenk-und-code-bedingungen" => tr("Geschenke und Codes"),
        "shop-und-quest-bedingungen" => tr("Shop und Aufgaben"),
        "impressum" => tr("Wer hinter SUBNET steht"),
        _ => tr("Freie Software in SUBNET"),
    }
}

const LEGAL: &[(&str, &str)] = &[
    ("community-richtlinien", include_str!("../../../docs/legal/community-richtlinien.md")),
    ("nutzungsbedingungen", include_str!("../../../docs/legal/nutzungsbedingungen.md")),
    ("datenschutzerklaerung", include_str!("../../../docs/legal/datenschutzerklaerung.md")),
    ("abo-bedingungen", include_str!("../../../docs/legal/abo-bedingungen.md")),
    ("wallet-bedingungen", include_str!("../../../docs/legal/wallet-bedingungen.md")),
    ("geschenk-und-code-bedingungen", include_str!("../../../docs/legal/geschenk-und-code-bedingungen.md")),
    ("shop-und-quest-bedingungen", include_str!("../../../docs/legal/shop-und-quest-bedingungen.md")),
    ("impressum", include_str!("../../../docs/legal/impressum.md")),
    ("drittanbieter-lizenzen", include_str!("../../../docs/legal/drittanbieter-lizenzen.md")),
];

fn legal_title(text: &str) -> String {
    text.lines().find_map(|l| l.strip_prefix("# ")).unwrap_or("Dokument").trim().to_string()
}

/// A legal text cut into numbered sections, so it reads like a page and not a wall.
fn legal_page(text: &str) -> (String, bool, Vec<LegalSection>) {
    let md = |s: &str| StyledText::from_markdown(s).unwrap_or_else(|_| StyledText::from_plain_text(s));
    let block = |kind: &str, num: &str, text: &str| LegalBlock { kind: kind.into(), num: num.into(), text: md(text) };
    let mut stand = String::new();
    let mut draft = false;
    let mut secs: Vec<(String, String, Vec<LegalBlock>)> = vec![(String::new(), String::new(), Vec::new())];
    let mut para: Vec<String> = Vec::new();
    let flush = |para: &mut Vec<String>, secs: &mut Vec<(String, String, Vec<LegalBlock>)>| {
        if para.is_empty() {
            return;
        }
        let joined = para.join("  \n");
        para.clear();
        // "1.2 Text": the number goes into the margin
        let (num, rest) = match joined.split_once(' ') {
            Some((n, r)) if n.len() <= 6 && n.chars().next().is_some_and(|c| c.is_ascii_digit()) && n.chars().all(|c| c.is_ascii_digit() || c == '.') => (n.trim_end_matches('.').to_string(), r.to_string()),
            _ => (String::new(), joined),
        };
        secs.last_mut().unwrap().2.push(block("p", &num, &rest));
    };
    for line in text.lines() {
        let t = line.trim();
        if t.is_empty() {
            flush(&mut para, &mut secs);
            continue;
        }
        if t.starts_with('*') && t.ends_with('*') && t.contains("Entwurf") {
            draft = true;
            continue;
        }
        if t.starts_with("# ") || t == "---" {
            flush(&mut para, &mut secs);
            continue;
        }
        if let Some(s) = t.strip_prefix("Stand:") {
            flush(&mut para, &mut secs);
            stand = s.trim().to_string();
            continue;
        }
        if let Some(h) = t.strip_prefix("## ") {
            flush(&mut para, &mut secs);
            let (num, title) = match h.split_once(". ") {
                Some((n, r)) if n.chars().all(|c| c.is_ascii_digit()) => (n.to_string(), r.to_string()),
                _ => (String::new(), h.to_string()),
            };
            secs.push((num, title, Vec::new()));
            continue;
        }
        if let Some(h) = t.strip_prefix("### ") {
            flush(&mut para, &mut secs);
            let h = h.trim_start_matches(|c: char| c.is_ascii_digit() || c == '.').trim();
            secs.last_mut().unwrap().2.push(block("h3", "", &format!("**{h}**")));
            continue;
        }
        if let Some(li) = t.strip_prefix("- ") {
            flush(&mut para, &mut secs);
            secs.last_mut().unwrap().2.push(block("li", "", li));
            continue;
        }
        if t.starts_with('|') {
            flush(&mut para, &mut secs);
            if t.chars().all(|c| matches!(c, '|' | '-' | ':' | ' ')) {
                continue;
            }
            let cells: Vec<&str> = t.trim_matches('|').split('|').map(|c| c.trim()).collect();
            let first = secs.last().unwrap().2.last().is_none_or(|b| b.kind != "row" && b.kind != "head");
            let txt = if first { cells.iter().map(|c| format!("**{c}**")).collect::<Vec<_>>().join("   ·   ") } else { format!("**{}**   {}", cells[0], cells[1..].join("   ·   ")) };
            secs.last_mut().unwrap().2.push(block(if first { "head" } else { "row" }, "", &txt));
            continue;
        }
        para.push(t.to_string());
    }
    flush(&mut para, &mut secs);
    let out = secs
        .into_iter()
        .filter(|(_, title, b)| !title.is_empty() || !b.is_empty())
        .map(|(num, title, blocks)| LegalSection { num: num.into(), title: title.into(), blocks: model(blocks) })
        .collect();
    (stand, draft, out)
}

fn show_legal(g: &Ui, key: &str, text: &str) {
    let text = &fill_operator(text);
    let (stand, draft, secs) = legal_page(text);
    g.set_legal_title(legal_title(text).into());
    g.set_legal_stand(stand.into());
    g.set_legal_draft(draft);
    g.set_legal_sections(model(secs));
    g.set_legal_soon(LEGAL_SOON.contains(&key));
}

/// Registers or removes SUBNET under the Windows autostart key.
fn autostart(on: bool, minimized: bool) {
    if std::env::var_os("SUBNET_DATA_DIR").is_some() {
        return;
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const NO_WINDOW: u32 = 0x0800_0000;
        let key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
        let mut cmd = std::process::Command::new("reg");
        if on {
            let Ok(exe) = std::env::current_exe() else { return };
            let value = format!("\"{}\"{}", exe.display(), if minimized { " --minimized" } else { "" });
            cmd.args(["add", key, "/v", "SUBNET", "/t", "REG_SZ", "/d", &value, "/f"]);
        } else {
            cmd.args(["delete", key, "/v", "SUBNET", "/f"]);
        }
        let _ = cmd.creation_flags(NO_WINDOW).status();
    }
}

/// The app language. English texts follow; the setting is kept already.
fn apply_language(ui: &AppWindow, app: &App) {
    if lang::set(app.data().map(|d| d.settings.language).as_deref().unwrap_or("de")) {
        EMOJI_KEY.with_borrow_mut(|k| k.0 = vec!["-".into()]);
        fill_words(&ui.global::<Ui>());
    }
}

/// The lists that only hold words: filled at the start and again when the language changes.
fn fill_words(g: &Ui) {
    g.set_templates(model(view::templates()));
    g.set_durations(model(view::durations()));
    g.set_sample_activity(model(view::sample_activity()));
    g.set_legal_docs(model(LEGAL.iter().map(|(k, t)| LegalDoc { id: (*k).into(), title: legal_title(t).into(), soon: LEGAL_SOON.contains(k), blurb: legal_blurb(k).into() }).collect()));
}

fn dev_info(ui: &AppWindow, app: &App) -> String {
    let sf = ui.window().scale_factor();
    let size = ui.window().size().to_logical(sf);
    let d = app.data();
    let s = d.as_ref().map(|d| d.settings.clone()).unwrap_or_default();
    format!(
        "Version {}\nWindows, Slint {}\nFenster {} x {} bei {}% Skalierung\nDaten: {}\nThema {}, Sprache {}, Dichte {}\nServer: {}, Inventar: {}",
        env!("CARGO_PKG_VERSION"),
        "1.19",
        size.width.round(),
        size.height.round(),
        (sf * 100.0).round(),
        app.dir.display(),
        s.theme,
        s.language,
        s.density,
        d.as_ref().map(|d| d.servers.len()).unwrap_or(0),
        d.as_ref().map(|d| d.wallet.inventory.len()).unwrap_or(0),
    )
}

// ------------------------------------------------------------------ gifs

thread_local! {
    static GIF_CACHE: RefCell<HashMap<String, (Vec<Image>, i32)>> = RefCell::new(HashMap::new());
    static GIF_PENDING: RefCell<std::collections::HashSet<String>> = RefCell::new(Default::default());
}

fn gif_frames(url: &str) -> Option<(ModelRc<Image>, i32)> {
    GIF_CACHE.with(|c| c.borrow().get(url).map(|(f, ms)| (model(f.clone()), *ms)))
}

/// Starts loading a GIF unless it is cached or on its way; fills it in everywhere when done.
fn request_gif(ui: &AppWindow, url: &str) {
    if url.is_empty() || GIF_CACHE.with(|c| c.borrow().contains_key(url)) || !GIF_PENDING.with(|p| p.borrow_mut().insert(url.to_string())) {
        return;
    }
    let (w, url) = (ui.as_weak(), url.to_string());
    std::thread::spawn(move || {
        let decoded = gifs::load(&url);
        let _ = slint::invoke_from_event_loop(move || {
            GIF_PENDING.with(|p| p.borrow_mut().remove(&url));
            let Some(d) = decoded else { return };
            let frames: Vec<Image> = d.frames.into_iter().map(Image::from_rgba8).collect();
            GIF_CACHE.with(|c| {
                let mut c = c.borrow_mut();
                if c.len() > 120 {
                    c.clear();
                }
                c.insert(url.clone(), (frames, d.frame_ms as i32));
            });
            if let Some(ui) = w.upgrade() {
                patch_gifs(&ui, &url);
            }
        });
    });
}

fn patch_gifs(ui: &AppWindow, url: &str) {
    let g = ui.global::<Ui>();
    let Some((frames, ms)) = gif_frames(url) else { return };
    let msgs = g.get_messages();
    for i in 0..msgs.row_count() {
        if let Some(mut m) = msgs.row_data(i) {
            if m.gif && m.gif_url == url {
                m.frames = frames.clone();
                m.ms = ms;
                msgs.set_row_data(i, m);
            }
        }
    }
    for list in [g.get_gif_results(), g.get_gif_favs()] {
        for i in 0..list.row_count() {
            if let Some(mut it) = list.row_data(i) {
                if it.preview == url {
                    it.frames = frames.clone();
                    it.ms = ms;
                    list.set_row_data(i, it);
                }
            }
        }
    }
}

/// Every account that signed in on this PC and still has its sign-in kept.
fn saved_items(app: &App) -> Vec<AccItem> {
    let me = app.me.as_ref().map(|m| m.id.clone()).unwrap_or_default();
    let mut list: Vec<Account> = app.accounts.list().unwrap_or_default().into_iter().filter(|a| net::token(&app.dir, &a.id).is_some()).collect();
    list.sort_by_key(|a| a.display_name.to_lowercase());
    list.into_iter()
        .map(|acc| {
            let theirs = app.data.load(&acc.id).ok();
            let accent = theirs.as_ref().map(|x| x.profile.accent_color.clone()).unwrap_or_default();
            let pic = theirs.as_ref().and_then(|x| app.image(&x.profile.avatar));
            AccItem {
                since: member_since(acc.created_at).into(),
                has_img: pic.is_some(),
                img: pic.unwrap_or_default(),
                id: acc.id.clone().into(),
                initials: view::initials(&acc.display_name).into(),
                name: acc.display_name.into(),
                username: acc.username.into(),
                accent: view::color(&accent),
                current: acc.id == me,
                saved: true,
                ..Default::default()
            }
        })
        .collect()
}

fn fill_saved(ui: &AppWindow, app: &App) {
    ui.global::<Ui>().set_saved_accounts(model(saved_items(app)));
}

fn fill_accounts(ui: &AppWindow, app: &App, me: &Account, d: &UserData) {
    use subnet_core::multi;
    let g = ui.global::<Ui>();
    let main_id = d.main.clone().unwrap_or_else(|| me.id.clone());
    let main_data = if main_id == me.id { Some(d.clone()) } else { app.data.load(&main_id).ok() };
    let second_id = main_data.as_ref().and_then(|m| m.second.clone());
    let locked = main_data.as_ref().map(multi::locked).unwrap_or(false) && second_id.is_some();
    let mut list = Vec::new();
    for (id, second) in [(Some(main_id.clone()), false), (second_id.clone(), true)] {
        let Some(id) = id else { continue };
        let Ok(acc) = app.accounts.get(&id) else { continue };
        let theirs = app.data.load(&id).ok();
        let accent = theirs.as_ref().map(|x| x.profile.accent_color.clone()).unwrap_or_default();
        let pic = theirs.as_ref().and_then(|x| app.image(&x.profile.avatar));
        list.push(AccItem {
            since: member_since(acc.created_at).into(),
            has_img: pic.is_some(),
            img: pic.unwrap_or_default(),
            bio: theirs.as_ref().map(|x| x.profile.bio.lines().next().unwrap_or_default().chars().take(80).collect::<String>()).unwrap_or_default().into(),
            id: id.clone().into(),
            initials: view::initials(&acc.display_name).into(),
            name: acc.display_name.into(),
            username: acc.username.into(),
            accent: view::color(&accent),
            current: id == me.id,
            locked: second && locked && id != me.id,
            second,
            saved: false,
        });
    }
    // other accounts saved on this PC
    for s in saved_items(app) {
        if !list.iter().any(|a| a.id == s.id) {
            list.push(s);
        }
    }
    g.set_accounts(model(list));
    g.set_acc_locked(locked);
    match main_data.as_ref().map(multi::can_add) {
        Some(Ok(())) => {
            g.set_acc_can_add(true);
            g.set_acc_why("".into());
        }
        Some(Err(e)) => {
            g.set_acc_can_add(false);
            g.set_acc_why(if second_id.is_some() { "".into() } else { e.into() });
        }
        None => g.set_acc_can_add(false),
    }
}

fn attach_gifs(ui: &AppWindow) {
    let msgs = ui.global::<Ui>().get_messages();
    for i in 0..msgs.row_count() {
        let Some(mut m) = msgs.row_data(i) else { continue };
        if !m.gif {
            continue;
        }
        match gif_frames(&m.gif_url) {
            Some((f, ms)) => {
                m.frames = f;
                m.ms = ms;
                msgs.set_row_data(i, m);
            }
            None => request_gif(ui, &m.gif_url),
        }
    }
}

fn gif_item(ui: &AppWindow, url: &str, preview: &str, fav: bool) -> GifItem {
    let (frames, ms) = gif_frames(preview).unwrap_or_else(|| {
        request_gif(ui, preview);
        (ModelRc::default(), 100)
    });
    GifItem { url: url.into(), preview: preview.into(), frames, ms, fav }
}

/// The Pippa stickers; the order matches ui/stickers.slint.
pub const STICKERS: [&str; 12] = [
    "orbi-hallo", "orbi-verliebt", "orbi-lol", "orbi-wow", "orbi-traurig", "orbi-muede",
    "orbi-party", "orbi-daumen", "orbi-wuetend", "orbi-cool", "orbi-danke", "orbi-hmm",
];

thread_local! {
    static EMOJI_KEY: RefCell<(Vec<String>, Vec<String>)> = RefCell::new((vec!["-".into()], Vec::new()));
}

/// Emoji categories for the picker: favourites, recently used, then the set.
/// Only rebuilt when favourites or recent ones changed.
fn fill_emoji(g: &Ui, s: &userdata::Settings) {
    let key = (s.emoji_favorites.clone(), s.emoji_recent.clone());
    if EMOJI_KEY.with(|k| *k.borrow() == key) {
        return;
    }
    EMOJI_KEY.with(|k| *k.borrow_mut() = key);
    let item = |e: &str| EmojiItem { e: e.into(), name: emoji::name_of(e).into() };
    let ic = |id: &str| -> SharedString {
        match id {
            "favs" => "M10 2.6l2.2 4.6 5 .7-3.6 3.5.9 5-4.5-2.4-4.5 2.4.9-5L2.8 7.9l5-.7z",
            "recent" => "M3 10a7 7 0 1 0 14 0a7 7 0 1 0 -14 0M10 6v4l2.6 1.6",
            "smileys" => "M3 10a7 7 0 1 0 14 0a7 7 0 1 0 -14 0M7 11.8a3.6 3.6 0 006 0M7.6 8.2v.1M12.4 8.2v.1",
            "people" => "M10 9.5a3.2 3.2 0 1 0 0 -6.4a3.2 3.2 0 1 0 0 6.4zM4 17c0-3.3 2.7-5.5 6-5.5s6 2.2 6 5.5",
            "nature" => "M4 16C4 9 8 4 16 4c0 8-5 12-12 12zM4 16l7-7",
            "food" => "M10 6.6c-1.6-1.4-6-1.6-6 3.4 0 3.7 2.6 6.6 4.3 6.6.8 0 1.1-.4 1.7-.4s.9.4 1.7.4c1.7 0 4.3-2.9 4.3-6.6 0-5-4.4-4.8-6-3.4zM10 6.6c0-2 1-3.2 2.6-3.6",
            "activity" => "M3 10a7 7 0 1 0 14 0a7 7 0 1 0 -14 0M10 3c-2.4 2-2.4 12 0 14M3.6 7.5c4 1.3 8.8 1.3 12.8 0M3.6 12.5c4-1.3 8.8-1.3 12.8 0",
            "travel" => "M3.5 13v-2.5l1.6-4a1.5 1.5 0 0 1 1.4 -1h7a1.5 1.5 0 0 1 1.4 1l1.6 4V13a1 1 0 0 1 -1 1h-11a1 1 0 0 1 -1 -1zM3.5 10.5h13M6 14v1.5M14 14v1.5",
            "objects" => "M7.5 14.5h5M8 17h4M10 2.8a5 5 0 0 0 -3 9c.6.5 1 1.2 1 2v.7h4v-.7c0-.8.4-1.5 1-2a5 5 0 0 0 -3 -9z",
            _ => "M5 15L15 5M6.5 4.8a1.6 1.6 0 1 0 0 3.2a1.6 1.6 0 1 0 0 -3.2M13.5 12a1.6 1.6 0 1 0 0 3.2a1.6 1.6 0 1 0 0 -3.2",
        }
        .into()
    };
    let mut cats: Vec<(&str, &str, Vec<EmojiItem>)> = vec![
        ("favs", tr("Favoriten"), s.emoji_favorites.iter().map(|e| item(e)).collect()),
        ("recent", tr("Häufig verwendet"), s.emoji_recent.iter().take(18).map(|e| item(e)).collect()),
    ];
    for c in emoji::CATS.iter() {
        let items = emoji::all().filter(|(id, _, _)| *id == c.id).map(|(_, e, w)| EmojiItem { e: e.into(), name: w.split(' ').next().unwrap_or("").into() }).collect();
        cats.push((c.id, tr(c.label), items));
    }
    let mut top = 0.0f32;
    let out: Vec<EmojiCat> = cats
        .into_iter()
        .map(|(id, label, items)| {
            let n = items.len();
            let c = EmojiCat { id: id.into(), label: label.into(), icon: ic(id), items: ModelRc::new(VecModel::from(items)), top };
            let header = if n > 0 || id == "favs" { 32.0 } else { 0.0 };
            let empty_note = if n == 0 && id == "favs" { 40.0 } else { 0.0 };
            let rows = (n as f32 / 9.0).ceil() * 40.0 + if n > 0 { 8.0 } else { 0.0 };
            top += header + empty_note + rows;
            c
        })
        .collect();
    g.set_emoji_cats(ModelRc::new(VecModel::from(out)));
    let favs: Vec<SharedString> = s.emoji_favorites.iter().map(|e| e.into()).collect();
    g.set_emoji_favs(ModelRc::new(VecModel::from(favs)));
    let list = s.emoji_favorites.clone();
    g.on_emoji_is_fav(move |e, _| list.iter().any(|f| f.as_str() == e.as_str()));
}

/// Your own emojis and those of your servers as groups for the pickers, and the open server's for its settings.
fn fill_emoji_packs(app: &App, data: &UserData, g: &Ui) {
    let item = |name: &str, slug: &str, img: Image| OwnEmoji { name: name.into(), slug: slug.into(), img, animated: false };
    let mut packs: Vec<EmojiPack> = Vec::new();
    let own: Vec<OwnEmoji> = data.custom_emojis.iter().filter_map(|e| app.image(&Some(e.file.clone())).map(|i| item(&e.name, &e.slug, i))).collect();
    if !own.is_empty() {
        packs.push(EmojiPack { id: "mine".into(), name: tr("Deine Emojis").into(), initials: "".into(), items: model(own), ..Default::default() });
    }
    for s in data.servers.iter().filter(|s| !s.emojis.is_empty()) {
        let items: Vec<OwnEmoji> = s.emojis.iter().filter(|e| e.safe()).filter_map(|e| gg_image(app, data, &e.slug).map(|i| item(&e.name, &e.slug, i))).collect();
        if items.is_empty() {
            continue;
        }
        let icon = app.image(&s.icon);
        packs.push(EmojiPack {
            id: s.id.clone().into(),
            name: s.name.clone().into(),
            initials: view::initials(&s.name).into(),
            color: view::color(if s.color.is_empty() { "#6f63d9" } else { &s.color }),
            has_icon: icon.is_some(),
            icon: icon.unwrap_or_default(),
            items: model(items),
            top: 0.0,
        });
    }
    // where each group starts in a picker 9 emojis wide: a 32 px head, rows of 40 px and 8 px below
    let mut top = 0.0f32;
    for p in packs.iter_mut() {
        p.top = top;
        top += 32.0 + (p.items.row_count() as f32 / 9.0).ceil() * 40.0 + 8.0;
    }
    g.set_emoji_packs(model(packs));
    g.set_emoji_packs_h(top);
    let here: Vec<OwnEmoji> = data.servers.iter().find(|s| s.id == app.server).map(|s| s.emojis.iter().filter(|e| e.safe()).map(|e| item(&e.name, &e.slug, gg_image(app, data, &e.slug).unwrap_or_default())).collect()).unwrap_or_default();
    g.set_server_emojis(model(here));
}

fn fill_gif_favs(ui: &AppWindow, favs: &[String]) {
    let items: Vec<GifItem> = favs.iter().map(|u| gif_item(ui, u, u, true)).collect();
    ui.global::<Ui>().set_gif_favs(model(items));
    let res = ui.global::<Ui>().get_gif_results();
    for i in 0..res.row_count() {
        if let Some(mut it) = res.row_data(i) {
            let f = favs.iter().any(|u| *u == it.url.as_str());
            if f != it.fav {
                it.fav = f;
                res.set_row_data(i, it);
            }
        }
    }
}

/// Wires one Ui callback with the window and the app state at hand.
macro_rules! on {
    ($ui:expr, $app:expr, $name:ident, |$u:ident, $a:ident $(, $arg:ident)*| $body:block) => {{
        let (w, a) = ($ui.as_weak(), $app.clone());
        $ui.global::<Ui>().$name(move |$($arg),*| {
            #[allow(unused_variables)]
            let Some($u) = w.upgrade() else { return };
            #[allow(unused_mut, unused_variables)]
            let mut $a = a.borrow_mut();
            $body
        });
    }};
}

const AUTH_SIZE: (f32, f32) = (600.0, 800.0);
const APP_SIZE: (f32, f32) = (1200.0, 850.0);

#[cfg(windows)]
#[link(name = "user32")]
extern "system" {
    fn GetSystemMetrics(index: i32) -> i32;
    fn GetDpiForSystem() -> u32;
}

/// Width and height of the main screen in pixels, and its scale. It always starts at 0, 0.
fn main_screen(ui: &AppWindow) -> (f32, f32, f32) {
    use slint::winit_030::WinitWindowAccessor;
    let seen = ui.window().with_winit_window(|win| win.primary_monitor().map(|m| (m.size().width as f32, m.size().height as f32, m.scale_factor() as f32))).flatten();
    // before the window exists only Windows itself knows
    #[cfg(windows)]
    let seen = seen.or_else(|| unsafe { Some((GetSystemMetrics(0) as f32, GetSystemMetrics(1) as f32, GetDpiForSystem() as f32 / 96.0)) });
    seen.unwrap_or((1920.0, 1080.0, 1.0))
}

/// How big the window was last: width, height (logical) and whether it was maximized.
fn load_placement() -> Option<(f32, f32, bool)> {
    if PLACED.with(|l| l.borrow().is_empty()) {
        let t = fs::read_to_string(app_dir().join("window.txt")).ok()?;
        PLACED.with(|l| *l.borrow_mut() = t);
    }
    let t = PLACED.with(|l| l.borrow().clone());
    let v: Vec<&str> = t.split_whitespace().collect();
    if v.len() < 5 {
        return None;
    }
    let n = |i: usize| v[i].parse::<f32>().ok();
    // the smallest size the app allows, see ui/app.slint
    Some((n(2)?.max(960.0), n(3)?.max(620.0), v[4] == "1"))
}

/// Opens the big window as large as it was last, in the middle of the main screen.
fn place_big(ui: &AppWindow) {
    let (w, h, max) = load_placement().unwrap_or((APP_SIZE.0, APP_SIZE.1, false));
    center_window(ui, w, h);
    if max {
        ui.window().set_maximized(true);
        ui.set_is_maximized(true);
    }
}

thread_local! {
    /// What window.txt says.
    static PLACED: RefCell<String> = const { RefCell::new(String::new()) };
}

/// Remembers how big the window is, so it opens that way next time.
fn save_placement(ui: &AppWindow) {
    if ui.get_compact() || ui.get_intro() || !ui.get_signed_in() {
        return;
    }
    let win = ui.window();
    let max = win.is_maximized();
    let sf = win.scale_factor();
    let line = if max {
        // keep the last normal size, only note the maximize
        let old = load_placement();
        match old {
            Some((w, h, _)) => format!("0 0 {w:.0} {h:.0} 1"),
            None => return,
        }
    } else {
        if win.is_minimized() {
            return;
        }
        let z = win.size().to_logical(sf);
        format!("0 0 {:.0} {:.0} 0", z.width, z.height)
    };
    if PLACED.with(|l| *l.borrow() == line) {
        return;
    }
    PLACED.with(|l| *l.borrow_mut() = line.clone());
    let _ = fs::write(app_dir().join("window.txt"), line);
}

/// Where a window of this size starts so that it sits exactly in the middle, above the taskbar if it is tall.
fn centered(screen: (f32, f32, f32), w: f32, h: f32) -> (i32, i32, u32, u32) {
    let (sw, sh, sf) = screen;
    let free = sh - 48.0 * sf;
    let (w, h) = ((w * sf).min(sw), (h * sf).min(free));
    (((sw - w) / 2.0) as i32, ((sh - h) / 2.0).min(free - h) as i32, w as u32, h as u32)
}

fn center_window(ui: &AppWindow, w: f32, h: f32) {
    let (x, y, w, h) = centered(main_screen(ui), w, h);
    ui.window().set_position(slint::PhysicalPosition::new(x, y));
    ui.window().set_size(slint::PhysicalSize::new(w, h));
}

thread_local!(static UPDATE_EXE: RefCell<Option<std::path::PathBuf>> = const { RefCell::new(None) });
static UPDATE_BUSY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Looks for a newer SUBNET in the background. At start the update screen comes up, loads it
/// with a progress bar and restarts into it. While SUBNET runs (`quiet`) it loads in silence and
/// a green download sign in the title bar restarts into it.
fn start_update_check(ui: &AppWindow, quiet: bool) {
    use std::sync::atomic::Ordering;
    if UPDATE_BUSY.swap(true, Ordering::SeqCst) {
        return;
    }
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        let Some(latest) = updater::check(env!("CARGO_PKG_VERSION")) else {
            UPDATE_BUSY.store(false, Ordering::SeqCst);
            return;
        };
        let shown = subnet_core::version::display_version(&latest.version);
        if quiet {
            let result = updater::install(&latest, |_| {});
            let _ = slint::invoke_from_event_loop(move || {
                let Some(ui) = weak.upgrade() else { return };
                match result {
                    Ok(exe) => {
                        UPDATE_EXE.with(|e| *e.borrow_mut() = Some(exe));
                        ui.global::<Ui>().set_update_ready(shown.into());
                    }
                    // try again at the next check
                    Err(_) => UPDATE_BUSY.store(false, Ordering::SeqCst),
                }
            });
            return;
        }
        let w = weak.clone();
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(ui) = w.upgrade() {
                ui.set_update_version(shown.into());
                ui.set_update_progress(0.0);
                ui.set_update_state("load".into());
            }
        });
        let w = weak.clone();
        let result = updater::install(&latest, move |p| {
            let w = w.clone();
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(ui) = w.upgrade() {
                    ui.set_update_progress(p);
                }
            });
        });
        let _ = slint::invoke_from_event_loop(move || {
            let Some(ui) = weak.upgrade() else { return };
            match result {
                Ok(exe) => {
                    ui.set_update_state("restart".into());
                    let t = slint::Timer::default();
                    t.start(slint::TimerMode::SingleShot, std::time::Duration::from_millis(700), move || {
                        let _ = std::process::Command::new(&exe).spawn();
                        let _ = slint::quit_event_loop();
                        quit();
                    });
                    std::mem::forget(t);
                }
                Err(e) => {
                    UPDATE_BUSY.store(false, std::sync::atomic::Ordering::SeqCst);
                    ui.set_update_error(crate::lang::say(format!("{e} Du kannst SUBNET in dieser Version weiter nutzen.")).into());
                    ui.set_update_state("error".into());
                }
            }
        });
    });
}

fn main() -> Result<(), slint::PlatformError> {
    // a Mac has no APPDATA, and an app opened from the Finder starts in "/", where it may not write
    #[cfg(target_os = "macos")]
    if let Some(home) = std::env::var_os("HOME") {
        std::env::set_var("APPDATA", PathBuf::from(home).join("Library/Application Support"));
    }
    updater::cleanup();
    let dir = app_dir();
    let accounts = AccountStore::open(&dir);
    let session = subnet_core::session::SessionStore::open(&dir);
    let me = session.get().and_then(|id| accounts.get(&id).ok());
    let app = Rc::new(RefCell::new(App {
        dir: dir.clone(),
        accounts,
        data: userdata::UserDataStore::open(&dir),
        media: MediaStore::open(&dir),
        session,
        me,
        server: String::new(),
        channel: String::new(),
        read: HashMap::new(),
        form_icon: None,
        switch_all: Vec::new(),
        switch_shown: Vec::new(),
        sound: sound::Sounds::new(),
        draft_avatar: None,
        draft_banner: None,
        mic: None,
        studio: None,
        worn: Vec::new(),
        worn_fps: 12,
        worn_shown: usize::MAX,
        clock: std::time::Instant::now(),
        dm: String::new(),
        act: activity::start(),
        voice_mic: None,
        act_now: None,
        replies: 0,
        act_ticks: 0,
        collapsed: Default::default(),
    }));
    APP.with(|a| *a.borrow_mut() = Some(app.clone()));
    app.borrow_mut().load_read();

    let ui = AppWindow::new()?;
    ui.set_mac(cfg!(target_os = "macos"));
    WIN.with(|w| *w.borrow_mut() = Some(ui.as_weak()));
    ui.global::<Ui>().on_bio_parts(|t| model(bio_parts(&t, emote_now)));
    ui.global::<Ui>().on_emote(|s| emote_now(s.strip_prefix("gg:").unwrap_or(&s)).unwrap_or_default());
    all_signs();
    start_update_check(&ui, false);
    {
        let weak = ui.as_weak();
        let t = slint::Timer::default();
        t.start(slint::TimerMode::Repeated, std::time::Duration::from_secs(30 * 60), move || {
            if let Some(ui) = weak.upgrade() {
                start_update_check(&ui, true);
            }
        });
        std::mem::forget(t);
    }
    ui.global::<Ui>().on_update_now(|| {
        if let Some(exe) = UPDATE_EXE.with(|e| e.borrow().clone()) {
            let _ = std::process::Command::new(&exe).spawn();
            let _ = slint::quit_event_loop();
            quit();
        }
    });
    {
        // signed in from an older version: sign in once more so the account moves to the server
        let mut a = app.borrow_mut();
        if let Some(me) = a.me.clone() {
            if net::token(&a.dir, &me.id).is_none() {
                a.session.clear();
                a.me = None;
                ui.set_auth_error(crate::lang::say(format!("Melde dich bitte einmal neu als @{} an. Dabei zieht dein Konto auf den SUBNET-Server um, deine Daten bleiben.", me.username)).into());
            }
        }
    }
    let place_tick = slint::Timer::default();
    {
        let w = ui.as_weak();
        place_tick.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(1500), move || {
            if let Some(ui) = w.upgrade() { save_placement(&ui); }
        });
    }
    let guild_poll = slint::Timer::default();
    {
        let w = ui.as_weak();
        let ticks = std::cell::Cell::new(0u32);
        guild_poll.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(500), move || {
            ticks.set(ticks.get() + 1);
            let now = guildsync::NOW.with(|n| n.replace(false));
            if now || ticks.get() % 6 == 0 {
                if let Some(ui) = w.upgrade() { guildsync::poll(&ui); }
            }
        });
    }
    let chat_sync = slint::Timer::default();
    {
        let w = ui.as_weak();
        chat_sync.start(slint::TimerMode::Repeated, std::time::Duration::from_secs(5), move || {
            if let Some(ui) = w.upgrade() { history::tick(&ui); }
        });
    }
    let mail_poll = slint::Timer::default();
    {
        let w = ui.as_weak();
        mail_poll.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(2500), move || {
            if let Some(ui) = w.upgrade() { poll_mail(&ui); }
        });
    }
    let name_tick = slint::Timer::default();
    {
        let w = ui.as_weak();
        name_tick.start(slint::TimerMode::Repeated, std::time::Duration::from_secs(1), move || {
            if let Some(ui) = w.upgrade() { update_username_wait(&ui); check_reminders(&ui); }
        });
    }
    let call_timer = slint::Timer::default();
    {
        let w = ui.as_weak();
        call_timer.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(80), move || {
            if CALL_INFO.with(|c| c.borrow().room.is_empty()) { return; }
            let (Some(ui), Some(a)) = (w.upgrade(), APP.with(|a| a.borrow().clone())) else { return };
            let Ok(mut app) = a.try_borrow_mut() else { return };
            call_tick(&ui, &mut app);
        });
    }
    let friend_sync = slint::Timer::default();
    {
        let w = ui.as_weak();
        friend_sync.start(slint::TimerMode::Repeated, std::time::Duration::from_secs(10), move || {
            if let Some(ui) = w.upgrade() { sync_friends(&ui); }
        });
    }
    let people_sync = slint::Timer::default();
    {
        let w = ui.as_weak();
        people_sync.start(slint::TimerMode::Repeated, std::time::Duration::from_secs(15), move || {
            if let Some(ui) = w.upgrade() { people::sync(&ui); }
        });
    }
    let version: SharedString = subnet_core::version::display_version(env!("CARGO_PKG_VERSION")).into();
    ui.set_version(version.clone());
    {
        let g = ui.global::<Ui>();
        g.set_version(version);
        g.set_glow_plain(glow::plain());
        let (place, os) = data_place();
        g.set_data_place(place.into());
        g.set_data_os(os.into());
        g.on_open_data(|| open_file(&app_dir()));
        fill_words(&g);
        g.on_initials_of(|n| view::server_initials(&n).into());
        g.on_slug(|n| view::slug(&n).into());
        g.on_user_initials(|n| view::initials(&n).into());
        g.on_rich(|t| view::bio(&t));
        g.on_format_code(|t| wallet::format_code(&t).into());
        g.set_legal_id(LEGAL[0].0.into());
        show_legal(&g, LEGAL[0].0, LEGAL[0].1);
        g.on_matches(|hay, q| hay.to_lowercase().contains(q.trim().to_lowercase().as_str()));
    }
    refresh(&ui, &mut app.borrow_mut());
    {
        let a = app.borrow();
        let settings = a.data().map(|d| d.settings);
        let sound_on = settings.as_ref().map(|s| s.startup_sound).unwrap_or(true);
        let volume = settings.as_ref().map(|s| s.sound_volume).unwrap_or(0.6);
        if std::env::var_os("SUBNET_NO_INTRO").is_some() {
            ui.set_intro(false);
        } else {
            if sound_on && std::env::var_os("SUBNET_STEPS").is_none() {
                let a2 = app.clone();
                ui.on_intro_started(move || a2.borrow().sound.play("startup", volume));
            }
        }
    }
    {
        let compact = ui.get_intro() || !ui.get_signed_in();
        ui.set_compact(compact);
        // before the window opens, so it never shows up anywhere else, and once more when its real scale is known
        let place = move |ui: &AppWindow| if compact { center_window(ui, AUTH_SIZE.0, AUTH_SIZE.1) } else { place_big(ui) };
        place(&ui);
        // read now: opening a file while the window grows can hold up the animation for over a second
        load_placement();
        let w = ui.as_weak();
        slint::Timer::single_shot(std::time::Duration::from_millis(1), move || {
            if let Some(ui) = w.upgrade() {
                place(&ui);
            }
        });
    }
    {
        let w = ui.as_weak();
        // from the small sign-in window to the app and back, at once
        ui.on_morph(move |to_app| {
            let Some(ui) = w.upgrade() else { return };
            if ui.get_compact() != to_app {
                return;
            }
            if to_app {
                place_big(&ui);
                ui.set_compact(false);
            } else {
                save_placement(&ui);
                ui.window().set_maximized(false);
                ui.set_is_maximized(false);
                ui.set_compact(true);
                center_window(&ui, AUTH_SIZE.0, AUTH_SIZE.1);
            }
        });
    }

    // ------------------------------------------------------------ accounts
    // Sign-in goes to the SUBNET server first. Without a connection the
    // accounts on this PC still work, and an account that only lives here
    // is moved to the server the next time it signs in online.
    {
        let w = ui.as_weak();
        ui.on_login(move |user, pass, remember, code| {
            let Some(ui) = w.upgrade() else { return };
            ui.set_auth_busy(true);
            let (user, pass, code, w) = (user.trim().to_string(), pass.to_string(), code.trim().to_string(), w.clone());
            let dir = app_dir();
            std::thread::spawn(move || {
                let r = net::login(&user, &pass, &code);
                // the keys to the chats of this account
                if let Ok((acc, tok, _)) = &r {
                    let _ = history::unlock(&dir, &acc.id, tok, Some(&pass));
                }
                let _ = slint::invoke_from_event_loop(move || {
                    let Some(ui) = w.upgrade() else { return };
                    ui.set_auth_busy(false);
                    let Some(a) = APP.with(|a| a.borrow().clone()) else { return };
                    let mut app = a.borrow_mut();
                    if r.is_ok() {
                        ui.set_auth_code(false);
                    }
                    match r {
                        // the password is right, the second step is missing
                        Err(net::NetError::Said(net::NEEDS_CODE, msg)) => {
                            ui.set_auth_code(true);
                            ui.set_auth_error(if code.is_empty() { SharedString::new() } else { msg.into() });
                        }
                        Ok((acc, tok, film)) => {
                            let email = app.accounts.get(&acc.id).map(|l| l.email).unwrap_or_default();
                            let full = Account { email, ..acc };
                            let acc = app.accounts.mirror(&full, &pass).unwrap_or(full);
                            net::save_token(&app.dir, &acc.id, &tok);
                            sign_in(&ui, &mut app, acc, remember);
                            if film {
                                ui.global::<Ui>().set_film_open(true);
                            }
                        }
                        Err(net::NetError::Said(code, msg)) => match app.accounts.login(&user, &pass) {
                            // only on this PC so far: move it to the server
                            Ok(acc) if code == 401 => {
                                let (dir, mv) = (app.dir.clone(), acc.clone());
                                let p = pass.clone();
                                std::thread::spawn(move || {
                                    if let Ok((_, tok)) = net::register(&mv.id, &mv.username, &mv.display_name, &mv.email, "", &p, false) {
                                        let _ = history::unlock(&dir, &mv.id, &tok, Some(&p));
                                        net::save_token(&dir, &mv.id, &tok);
                                    }
                                });
                                sign_in(&ui, &mut app, acc, remember);
                            }
                            _ => ui.set_auth_error(msg.into()),
                        },
                        Err(net::NetError::Offline) => match app.accounts.login(&user, &pass) {
                            Ok(acc) => sign_in(&ui, &mut app, acc, remember),
                            Err(e) => ui.set_auth_error(auth_error(e.code()).into()),
                        },
                    }
                });
            });
        });
    }
    {
        let w = ui.as_weak();
        ui.on_create_account(move |user, name, email, phone, pass, remember| {
            let Some(ui) = w.upgrade() else { return };
            let email = match subnet_core::account::normalize_email(&email) {
                Ok(e) => e,
                Err(_) if email.trim().is_empty() => String::new(),
                Err(e) => return ui.set_auth_error(auth_error(e.code()).into()),
            };
            ui.set_auth_busy(true);
            let (user, name, pass, phone, w) = (user.trim().to_lowercase(), name.trim().to_string(), pass.to_string(), phone.to_string(), w.clone());
            let id = subnet_core::account::new_id();
            let dir = app_dir();
            std::thread::spawn(move || {
                let r = net::register(&id, &user, if name.is_empty() { &user } else { &name }, &email, &phone, &pass, true);
                if let Ok((acc, tok)) = &r {
                    let _ = history::unlock(&dir, &acc.id, tok, Some(&pass));
                }
                let _ = slint::invoke_from_event_loop(move || {
                    let Some(ui) = w.upgrade() else { return };
                    ui.set_auth_busy(false);
                    let Some(a) = APP.with(|a| a.borrow().clone()) else { return };
                    let mut app = a.borrow_mut();
                    match r {
                        Ok((acc, tok)) => match app.accounts.mirror(&Account { email: email.clone(), ..acc }, &pass) {
                            Ok(acc) => {
                                net::save_token(&app.dir, &acc.id, &tok);
                                sign_in(&ui, &mut app, acc, remember);
                                ui.global::<Ui>().set_film_open(true);
                            }
                            Err(e) => ui.set_auth_error(auth_error(e.code()).into()),
                        },
                        Err(net::NetError::Said(_, msg)) => ui.set_auth_error(msg.into()),
                        // no connection: the account starts on this PC and moves to the server later
                        Err(net::NetError::Offline) => match app.accounts.create_with_email(&user, &name, &email, &pass) {
                            Ok(acc) => {
                                sign_in(&ui, &mut app, acc, remember);
                                ui.global::<Ui>().set_film_open(true);
                            }
                            Err(e) => ui.set_auth_error(auth_error(e.code()).into()),
                        },
                    }
                });
            });
        });
    }
    on!(ui, app, on_sign_out, |ui, app| {
        if let Some(me) = &app.me {
            history::start(&ui, &app.dir, &me.id);
            live::leave(&app.dir, &me.id);
        }
        app.voice_mic = None;
        end_call(&ui, &mut app, None);
        VOICE_CALL.with(|v| *v.borrow_mut() = None);
            ui.global::<Ui>().set_stream_on(false);
        CAM.with(|c| *c.borrow_mut() = None);
        ui.global::<Ui>().set_is_admin(false);
        ui.global::<Ui>().set_is_support(false);
        ui.global::<Ui>().set_is_dev(false);
        USERNAME_NEXT.with(|n| n.set(0));
        ui.global::<Ui>().set_is_founder(false);
        ui.global::<Ui>().set_is_mod(false);
        ui.global::<Ui>().set_cam_on(false);
        ui.global::<Ui>().set_voice_on(false);
        ui.global::<Ui>().set_voice_id("".into());
        app.session.clear();
        app.me = None;
        app.server.clear();
        app.channel.clear();
        ui.global::<Ui>().set_overlay("".into());
        // the look of the account goes with it: signed out, SUBNET looks like itself again
        let plain = userdata::Settings::default();
        apply_theme(&ui.global::<Theme>(), &plain);
        fill_settings(&ui.global::<Ui>(), &plain);
        refresh(&ui, &mut app);
    });

    // ------------------------------------------------------------ navigation
    on!(ui, app, on_select_server, |ui, app, id| {
        app.server = id.to_string();
        app.channel.clear();
        ui.global::<Ui>().set_view("server".into());
        refresh(&ui, &mut app);
        bump_scroll(&ui);
    });
    on!(ui, app, on_select_channel, |ui, app, id| {
        if let (Some(d), Some(me)) = (app.data(), app.me.clone()) {
            use subnet_core::guild::{self, perm};
            if let Some((s, c)) = d.servers.iter().find(|s| s.id == app.server).and_then(|s| s.channels.iter().find(|c| c.id == id.as_str()).map(|c| (s, c))) {
                if c.kind == ChannelKind::Voice && guild::in_channel(s, &me.id, c) & perm::CONNECT == 0 {
                    ui.global::<Ui>().set_toast(tr("Du darfst diesem Sprachkanal nicht beitreten.").into());
                    return;
                }
            }
        }
        app.channel = id.to_string();
        refresh(&ui, &mut app);
        bump_scroll(&ui);
    });
    on!(ui, app, on_go_home, |ui, app, page| {
        let g = ui.global::<Ui>();
        g.set_view("home".into());
        g.set_home_page(page);
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_go_discover, |ui, app| {
        ui.global::<Ui>().set_view("discover".into());
        load_network(&ui, &app);
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_net_join, |ui, app, id| {
        let Some(me) = app.me.as_ref().map(|m| m.id.clone()) else { return };
        let Some(token) = net::token(&app.dir, &me) else { return };
        let (gid, dir, w) = (id.to_string(), app.dir.clone(), ui.as_weak());
        std::thread::spawn(move || {
            let r = netguild::join_open(&token, &gid);
            let _ = slint::invoke_from_event_loop(move || {
                let Some(ui) = w.upgrade() else { return };
                let g = ui.global::<Ui>();
                match r {
                    Ok(()) => {
                        let _ = dir;
                        g.set_toast(tr("Du bist dem Server beigetreten. Er erscheint gleich links.").into());
                        JOINED.with(|j| *j.borrow_mut() = gid);
                        guildsync::soon();
                    }
                    Err(net::NetError::Said(_, m)) => g.set_toast(m.into()),
                    Err(_) => g.set_toast(tr("Keine Verbindung zum SUBNET-Server.").into()),
                }
            });
        });
    });
    on!(ui, app, on_filter_switch, |ui, app, q| {
        filter_switch(&ui, &mut app, &q);
    });
    on!(ui, app, on_switch_go, |ui, app, i| {
        let Some(item) = app.switch_shown.get(i as usize).cloned() else { return };
        let g = ui.global::<Ui>();
        if !item.page.is_empty() {
            g.set_view("home".into());
            g.set_home_page(item.page);
        } else {
            app.server = item.server.to_string();
            app.channel = item.channel.to_string();
            g.set_view("server".into());
        }
        refresh(&ui, &mut app);
        bump_scroll(&ui);
    });

    // ------------------------------------------------------------ messages
    let app_for_reply = app.clone();
    on!(ui, app, on_send, |ui, app, text| {
        let (server, channel) = (app.server.clone(), app.channel.clone());
        let text = text.trim().to_string();
        if text.is_empty() {
            return;
        }
        if ui.global::<Ui>().get_view() == "dm" && groups::is_group(&app.dm) {
            let gid = app.dm.clone();
            let Some(me) = app.me.clone() else { return };
            let t = text.clone();
            let _ = app.update(|d, me_id| Ok(social::push_dm(d, &gid, me_id, &t)));
            let members = app.data().and_then(|d| d.groups.iter().find(|x| x.id == gid).cloned());
            if let Some(gr) = members {
                // everyone in it on this PC gets it in their own file too
                for m in gr.members.iter().filter(|m| **m != me.id && !friends::is_test(m)) {
                    let _ = app.data.update(m, |d| {
                        groups::store(d, &gr);
                        Ok(social::push_dm(d, &gid, &me.id, &text))
                    });
                }
                if gr.members.iter().any(|m| friends::is_test(m)) {
                    app.replies += 1;
                    let reply = friends::test_reply(&text, app.replies);
                    let (w, a, gid) = (ui.as_weak(), app_for_reply.clone(), gid.clone());
                    slint::Timer::single_shot(std::time::Duration::from_millis(1400), move || {
                        let (Some(ui), Ok(mut app)) = (w.upgrade(), a.try_borrow_mut()) else { return };
                        let _ = app.update(|d, _| Ok(social::push_dm(d, &gid, social::TEST_ID, &reply)));
                        refresh(&ui, &mut app);
                        bump_scroll(&ui);
                    });
                }
            }
            refresh(&ui, &mut app);
            bump_scroll(&ui);
            return;
        }
        if ui.global::<Ui>().get_view() == "dm" && !app.dm.is_empty() {
            let peer = app.dm.clone();
            let Some(me) = app.me.clone() else { return };
            let t = text.clone();
            // an answer to a message keeps which one it answers
            let reply = ui.global::<Ui>().get_reply_id().to_string();
            ui.global::<Ui>().set_reply_id("".into());
            let sent = app.update(|d, me_id| {
                let m = social::push_dm(d, &peer, me_id, &t);
                if let (Some(m), false) = (&m, reply.is_empty()) {
                    if let Some(x) = d.dms.iter_mut().find(|x| x.id == m.id) {
                        x.reply_to = reply.clone();
                    }
                }
                Ok(m)
            });
            if let Ok(Some(m)) = sent {
                send_event(&ui, &app, &peer, serde_json::json!({ "k": "msg", "id": m.id, "t": m.content, "ts": m.created_at, "r": reply }));
            }
            if friends::is_test(&peer) {
                // the test friend types for a moment, then answers
                let g = ui.global::<Ui>();
                g.set_dm_typing(true);
                app.replies += 1;
                let rings = friends::wants_call(&text);
                let reply = if rings { tr("Klar, ich rufe dich an!").to_string() } else { friends::test_reply(&text, app.replies) };
                let wait = 900 + (reply.chars().count() as u64 * 25).min(1800);
                let (w, a) = (ui.as_weak(), app_for_reply.clone());
                slint::Timer::single_shot(std::time::Duration::from_millis(wait), move || {
                    let (Some(ui), Ok(mut app)) = (w.upgrade(), a.try_borrow_mut()) else { return };
                    let _ = app.update(|d, _| Ok(social::push_dm(d, social::TEST_ID, social::TEST_ID, &reply)));
                    ui.global::<Ui>().set_dm_typing(false);
                    // no sound while this chat is open: you already see the answer
                    let open = ui.global::<Ui>().get_view() == "dm" && app.dm == social::TEST_ID && ui.global::<Ui>().get_overlay().is_empty();
                    if let Some(s) = app.data().map(|d| d.settings).filter(|_| !open) {
                        if s.ui_sounds {
                            app.sound.play("message", s.sound_volume);
                        }
                    }
                    refresh(&ui, &mut app);
                    bump_scroll(&ui);
                    if rings {
                        let call = serde_json::json!({ "k": "call", "id": call::new_room(), "v": false, "ts": subnet_core::account::now_secs() });
                        call_event(&ui, &mut app, social::TEST_ID, &call);
                    }
                });
            } else {
                // another account on this PC gets it in its own file too
                let _ = app.data.update(&peer, |d| Ok(social::push_dm(d, &me.id, &me.id, &text)));
            }
            refresh(&ui, &mut app);
            bump_scroll(&ui);
            return;
        }
        if let (Some(d), Some(me)) = (app.data(), app.me.clone()) {
            use subnet_core::guild::{self, perm};
            if let Some((s, c)) = d.servers.iter().find(|s| s.id == server).and_then(|s| s.channels.iter().find(|c| c.id == channel).map(|c| (s, c))) {
                let p = guild::in_channel(s, &me.id, c);
                let g = ui.global::<Ui>();
                if p & perm::SEND == 0 {
                    g.set_toast(tr("In diesem Kanal darfst du keine Nachrichten senden.").into());
                    return;
                }
                if p & perm::ATTACH == 0 && (gifs::is_gif_message(&text) || text.starts_with("sticker:") || text.starts_with("emoji:")) {
                    g.set_toast(tr("In diesem Kanal darfst du keine Bilder, GIFs oder Sticker schicken.").into());
                    return;
                }
                if p & perm::MENTION_EVERYONE == 0 && text.contains("@everyone") {
                    g.set_toast(tr("Du darfst hier nicht @everyone erwähnen. Die Nachricht wurde nicht gesendet.").into());
                    return;
                }
                let now = subnet_core::account::now_secs();
                if let Some(why) = guild::automod(s, &me.id, &text, now.saturating_sub(me.created_at), now) {
                    g.set_toast(why.into());
                    return;
                }
                if c.slowmode > 0 && p & perm::MANAGE_MESSAGES == 0 {
                    let now = subnet_core::account::now_secs();
                    let last = s.messages.iter().rev().find(|m| m.channel_id == channel && m.author_id == me.id).map(|m| m.created_at).unwrap_or(0);
                    let wait = (last + c.slowmode as u64).saturating_sub(now);
                    if wait > 0 {
                        g.set_toast(crate::lang::say(format!("Slow-Modus: Du kannst in {wait} s wieder schreiben.")).into());
                        return;
                    }
                }
            }
        }
        let reply = ui.global::<Ui>().get_reply_id().to_string();
        match app.update(|d, me| {
            let m = userdata::send_message(d, &server, &channel, me, &text)?;
            if !reply.is_empty() {
                if let Some(x) = d.servers.iter_mut().find(|s| s.id == server).and_then(|s| s.messages.iter_mut().find(|x| x.id == m.id)) {
                    x.reply_to = reply.clone();
                }
            }
            Ok(m)
        }) {
            Ok(m) => {
                ui.global::<Ui>().set_reply_id("".into());
                guildsync::send(&app, &server, "msg", &m.id, &channel, serde_json::json!({ "t": m.content, "r": reply, "ts": m.created_at }), "");
            }
            Err(e) => ui.global::<Ui>().set_toast(e.into()),
        }
        refresh(&ui, &mut app);
        bump_scroll(&ui);
    });
    on!(ui, app, on_edit_message, |ui, app, id, text| {
        // a note about a call stays as it is
        if app.data().is_some_and(|d| d.dms.iter().any(|m| m.id == id.as_str() && !view::call_note(&m.content, true).0.is_empty())) {
            return;
        }
        if ui.global::<Ui>().get_view() == "dm" {
            let t = text.trim().to_string();
            let t2 = t.clone();
            let peer = app.update(|d, me| {
                Ok(d.dms.iter_mut().find(|m| m.id == id.as_str() && m.author_id == me).map(|m| {
                    m.content = t2;
                    m.edited_at = Some(subnet_core::account::now_secs());
                    m.channel_id.clone()
                }))
            });
            if let Ok(Some(peer)) = peer {
                send_event(&ui, &app, &peer, serde_json::json!({ "k": "edit", "id": id.to_string(), "t": t }));
            }
            refresh(&ui, &mut app);
            return;
        }
        let server = app.server.clone();
        if app.update(|d, me| userdata::edit_message(d, &server, &id, me, text.trim()).map(|_| ())).is_ok() {
            let ch = app.channel.clone();
            guildsync::send(&app, &server, "edit", "", &ch, serde_json::json!({ "t": text.trim() }), &id);
        }
        refresh(&ui, &mut app);
    });
    // ------------------------------------------------------------ camera
    {
        let w = ui.as_weak();
        ui.global::<Ui>().on_cam_refresh(move || {
            let Some(ui) = w.upgrade() else { return };
            let w2 = ui.as_weak();
            std::thread::spawn(move || {
                let list = camera::list();
                let _ = slint::invoke_from_event_loop(move || {
                    let Some(ui) = w2.upgrade() else { return };
                    let g = ui.global::<Ui>();
                    let cur = g.get_cam_device().to_string();
                    if !list.iter().any(|c| *c == cur) {
                        g.set_cam_device(list.first().cloned().unwrap_or_default().into());
                    }
                    g.set_cam_devices(model(list.into_iter().map(SharedString::from).collect()));
                });
            });
        });
    }
    {
        let w = ui.as_weak();
        ui.global::<Ui>().on_cam_toggle(move || {
            let Some(ui) = w.upgrade() else { return };
            let g = ui.global::<Ui>();
            if g.get_cam_on() {
                CAM.with(|c| *c.borrow_mut() = None);
                g.set_cam_on(false);
                g.set_cam_live(false);
                return;
            }
            let name = g.get_cam_device().to_string();
            let list = camera::list();
            if list.is_empty() {
                g.set_cam_error(tr("Keine Kamera gefunden.").into());
                g.set_toast(tr("Keine Kamera gefunden.").into());
                return;
            }
            let index = list.iter().position(|c| *c == name).unwrap_or(0) as u32;
            g.set_cam_error("".into());
            g.set_cam_on(true);
            g.set_cam_live(false);
            let (wf, we) = (ui.as_weak(), ui.as_weak());
            let stream = camera::start(
                index,
                move |f| {
                    let wf = wf.clone();
                    let _ = slint::invoke_from_event_loop(move || {
                        let Some(ui) = wf.upgrade() else { return };
                        let g = ui.global::<Ui>();
                        if !g.get_cam_on() {
                            return;
                        }
                        let buf = slint::SharedPixelBuffer::<slint::Rgb8Pixel>::clone_from_slice(&f.rgb, f.w, f.h);
                        g.set_cam_frame(Image::from_rgb8(buf));
                        g.set_cam_live(true);
                    });
                },
                move |e| {
                    let _ = slint::invoke_from_event_loop(move || {
                        let Some(ui) = we.upgrade() else { return };
                        let g = ui.global::<Ui>();
                        g.set_cam_on(false);
                        g.set_cam_live(false);
                        let msg = if e.to_lowercase().contains("access") || e.to_lowercase().contains("zugriff") {
                            tr("Windows lässt SUBNET nicht an die Kamera. Erlaube es unter Einstellungen, Datenschutz, Kamera.").to_string()
                        } else {
                            tr("Die Kamera ließ sich nicht starten. Vielleicht nutzt sie gerade ein anderes Programm.").to_string()
                        };
                        g.set_cam_error(msg.clone().into());
                        g.set_toast(msg.into());
                    });
                },
            );
            CAM.with(|c| *c.borrow_mut() = Some(stream));
        });
    }
    {
        let w = ui.as_weak();
        ui.global::<Ui>().on_cam_pick(move |name| {
            let Some(ui) = w.upgrade() else { return };
            let g = ui.global::<Ui>();
            g.set_cam_device(name);
            // switch over while it runs
            if g.get_cam_on() {
                g.invoke_cam_toggle();
                g.invoke_cam_toggle();
            }
        });
    }
    // ------------------------------------------------------------ group chats
    on!(ui, app, on_open_add, |ui, app, fresh| {
        PICKED.with(|p| p.borrow_mut().clear());
        ADD_FRESH.with(|f| *f.borrow_mut() = fresh || ui.global::<Ui>().get_view() != "dm");
        let g = ui.global::<Ui>();
        g.set_add_msg("".into());
        fill_pick(&ui, &app, "");
        g.set_add_open(true);
    });
    on!(ui, app, on_add_search, |ui, app, q| {
        fill_pick(&ui, &app, &q);
    });
    on!(ui, app, on_add_toggle, |ui, app, id| {
        let left = ui.global::<Ui>().get_add_left();
        PICKED.with(|p| {
            let mut p = p.borrow_mut();
            if let Some(i) = p.iter().position(|x| *x == id.as_str()) {
                p.remove(i);
            } else if left > 0 {
                p.push(id.to_string());
            }
        });
        fill_pick(&ui, &app, "");
    });
    on!(ui, app, on_add_confirm, |ui, app| {
        let g = ui.global::<Ui>();
        let picked = PICKED.with(|p| p.borrow().clone());
        let Some(me) = app.me.clone() else { return };
        if picked.is_empty() {
            return;
        }
        let fresh = ADD_FRESH.with(|f| *f.borrow());
        let dm = if fresh { String::new() } else { app.dm.clone() };
        let current = app.data().and_then(|d| d.groups.iter().find(|x| x.id == dm).cloned());
        let result = match current {
            Some(mut gr) => groups::add(&mut gr, &picked).map(|_| gr),
            None => {
                let mut others = picked.clone();
                if !dm.is_empty() && !groups::is_group(&dm) {
                    others.insert(0, dm.clone());
                }
                groups::create(&me.id, &others)
            }
        };
        match result {
            Err(e) => g.set_add_msg(e.into()),
            Ok(gr) => {
                let _ = app.update(|d, _| {
                    groups::store(d, &gr);
                    Ok(())
                });
                for m in gr.members.iter().filter(|m| **m != me.id && !friends::is_test(m)) {
                    let _ = app.data.update(m, |d| {
                        groups::store(d, &gr);
                        Ok(())
                    });
                }
                PICKED.with(|p| p.borrow_mut().clear());
                g.set_add_open(false);
                app.dm = gr.id.clone();
                g.set_view("dm".into());
                refresh(&ui, &mut app);
                bump_scroll(&ui);
            }
        }
    });
    on!(ui, app, on_group_rename, |ui, app, name| {
        let gid = app.dm.clone();
        let Some(mut gr) = app.data().and_then(|d| d.groups.iter().find(|x| x.id == gid).cloned()) else { return };
        groups::rename(&mut gr, &name);
        let Some(me) = app.me.clone() else { return };
        for m in gr.members.iter().filter(|m| !friends::is_test(m)) {
            if *m == me.id {
                let _ = app.update(|d, _| {
                    groups::store(d, &gr);
                    Ok(())
                });
            } else {
                let _ = app.data.update(m, |d| {
                    groups::store(d, &gr);
                    Ok(())
                });
            }
        }
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_group_leave, |ui, app| {
        let gid = app.dm.clone();
        let Some(me) = app.me.clone() else { return };
        let gr = app.data().and_then(|d| d.groups.iter().find(|x| x.id == gid).cloned());
        let _ = app.update(|d, _| {
            d.groups.retain(|x| x.id != gid);
            d.dms.retain(|m| m.channel_id != gid);
            Ok(())
        });
        if let Some(mut gr) = gr {
            gr.members.retain(|m| *m != me.id);
            for m in gr.members.iter().filter(|m| !friends::is_test(m)) {
                let _ = app.data.update(m, |d| {
                    groups::store(d, &gr);
                    Ok(())
                });
            }
        }
        app.dm.clear();
        ui.global::<Ui>().set_view("home".into());
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_pin, |ui, app, id| {
        let g = ui.global::<Ui>();
        let now = if g.get_view() == "dm" {
            let now = app.update(|d, _| Ok(groups::toggle_pin(d, &id))).unwrap_or(false);
            if !now {
                let peer = app.dm.clone();
                send_event(&ui, &app, &peer, serde_json::json!({ "k": "unpin", "id": id.to_string() }));
            }
            now
        } else {
            !g.get_pinned().iter().any(|m| m.id == id)
        };
        g.set_toast(if now { tr("Nachricht angepinnt.") } else { tr("Nachricht losgelöst.") }.into());
        // the note in the chat says who pinned it; in a server it is also what pins it for everyone
        let note = if now { Some(format!("pin:{id}")) } else if g.get_view() == "dm" { None } else { Some(format!("unpin:{id}")) };
        refresh(&ui, &mut app);
        drop(app);
        if let Some(n) = note {
            // not an answer to anything
            g.set_reply_id("".into());
            g.invoke_send(n.into());
        }
    });
    on!(ui, app, on_start_call, |ui, app, video| {
        let g = ui.global::<Ui>();
        let peer = app.dm.clone();
        if CALL_INFO.with(|c| !c.borrow().room.is_empty()) {
            g.set_toast(tr("Du bist schon in einem Anruf.").into());
            return;
        }
        if peer.is_empty() || app.data().is_some_and(|d| d.groups.iter().any(|x| x.id == peer)) {
            g.set_toast(tr("Anrufe gehen im Direktchat mit einer Person.").into());
            return;
        }
        if !friends::is_test(&peer) && !remote_peer(&app, &peer) {
            g.set_toast(tr("Mit diesem Kontakt geht kein Anruf.").into());
            return;
        }
        let room = call::new_room();
        send_event(&ui, &app, &peer, serde_json::json!({ "k": "call", "id": room, "v": video, "ts": subnet_core::account::now_secs() }));
        CALL_INFO.with(|c| *c.borrow_mut() = CallInfo { room, peer, video, outgoing: true, rang: Some(std::time::Instant::now()), ..Default::default() });
        drop(app);
        join_call(&ui);
    });
    on!(ui, app, on_mate_voice, |ui, app, room| {
        let g = ui.global::<Ui>();
        if CALL_INFO.with(|c| !c.borrow().room.is_empty()) {
            g.set_toast(tr("Du bist schon in einem Anruf.").into());
            return;
        }
        if room.len() < 16 {
            return;
        }
        let peer = g.get_mate_room().partner_id.to_string();
        CALL_INFO.with(|c| *c.borrow_mut() = CallInfo { room: room.to_string(), peer, video: false, outgoing: false, mate: true, rang: Some(std::time::Instant::now()), ..Default::default() });
        drop(app);
        join_call(&ui);
    });
    on!(ui, app, on_call_accept, |ui, app| {
        drop(app);
        join_call(&ui);
        let g = ui.global::<Ui>();
        if g.get_call_state() == "join" {
            // the chat with the caller, the call sits on top of it
            g.set_overlay("".into());
            g.invoke_open_dm(g.get_call_peer().id);
        }
    });
    on!(ui, app, on_call_decline, |ui, app| {
        let info = CALL_INFO.with(|c| c.borrow().clone());
        if !info.room.is_empty() {
            send_event(&ui, &app, &info.peer, serde_json::json!({ "k": "call-end", "id": info.room }));
        }
        end_call(&ui, &mut app, None);
    });
    on!(ui, app, on_call_hangup, |ui, app| {
        let info = CALL_INFO.with(|c| c.borrow().clone());
        let kind = if info.video { "video" } else { "voice" };
        let note = match (info.outgoing, info.live_at) {
            (true, None) => {
                send_event(&ui, &app, &info.peer, serde_json::json!({ "k": "call-end", "id": info.room }));
                Some(format!("call:missed:{kind}"))
            }
            (true, Some(t)) => Some(format!("call:done:{kind}:{}", t.elapsed().as_secs())),
            (false, _) => None,
        };
        end_call(&ui, &mut app, note);
    });
    // the same switch as the one next to your name
    on!(ui, app, on_call_toggle_mic, |ui, app| {
        drop(app);
        ui.global::<Ui>().invoke_toggle_mic();
    });
    on!(ui, app, on_call_toggle_cam, |ui, app| {
        let g = ui.global::<Ui>();
        let on = !g.get_call_cam();
        if on && friends::is_test(&g.get_call_peer().id) {
            g.set_toast(tr("Im Testanruf bleibt die Kamera aus.").into());
            return;
        }
        if on {
            // the camera preview in the settings would hold the camera
            CAM.with(|c| *c.borrow_mut() = None);
            g.set_cam_on(false);
        }
        CALL.with(|c| if let Some(c) = c.borrow_mut().as_mut() { c.set_cam(on) });
        g.set_call_cam(on);
        if !on { g.set_call_has_my_img(false); }
    });
    // ------------------------------------------------------------ screen share
    on!(ui, app, on_stream_start, |ui, app, res, fps| {
        let g = ui.global::<Ui>();
        // what Fiber allows: 1080p and 1440p at 60, 4K at 30; without it 720p at 60 or 1080p at 30
        let fiber = g.get_fiber_active();
        let fps = fps.clamp(1, 60);
        let allowed = if fiber { res != "4K" || fps <= 30 } else { res == "720p" || (res == "1080p" && fps <= 30) };
        if !allowed {
            g.set_toast(tr("Diese Einstellung gibt es mit Fiber.").into());
            return;
        }
        let width = match res.as_str() { "1080p" => 1920, "1440p" => 2560, "4K" => 3840, _ => 1280 };
        let r = CALL.with(|c| c.borrow_mut().as_mut().map(|c| c.set_screen(true, width, fps as u32)))
            .or_else(|| VOICE_CALL.with(|v| v.borrow_mut().as_mut().map(|(c, _, _)| c.set_screen(true, width, fps as u32))));
        match r {
            Some(Ok(())) => {
                g.set_stream_on(true);
                g.set_stream_res(res.clone());
                g.set_stream_fps(fps);
                g.set_call_cam(false);
                g.set_toast(crate::lang::say(format!("Du überträgst deinen Bildschirm in {res} mit {fps} FPS.")).into());
            }
            Some(Err(e)) => g.set_toast(e.into()),
            None => g.set_toast(tr("Dafür musst du in einem Anruf oder Sprachkanal sein.").into()),
        }
    });
    on!(ui, app, on_stream_stop, |ui, app| {
        CALL.with(|c| if let Some(c) = c.borrow_mut().as_mut() { let _ = c.set_screen(false, 0, 0); });
        VOICE_CALL.with(|v| if let Some((c, _, _)) = v.borrow_mut().as_mut() { let _ = c.set_screen(false, 0, 0); });
        ui.global::<Ui>().set_stream_on(false);
    });
    // ------------------------------------------------------------ own emojis
    on!(ui, app, on_gg_search, |ui, app, q| {
        let g = ui.global::<Ui>();
        g.set_gg_busy(true);
        g.set_gg_msg("".into());
        let owned: Vec<String> = app.data().map(|d| d.custom_emojis.iter().map(|e| e.slug.clone()).collect()).unwrap_or_default();
        let (w, q) = (ui.as_weak(), q.to_string());
        std::thread::spawn(move || {
            let found = emojigg::list().map(|all| {
                let hits = emojigg::search(&all, &q, 40);
                (all, hits)
            });
            let w2 = w.clone();
            let hits = found.as_ref().map(|(_, h)| h.clone()).unwrap_or_default();
            let _ = slint::invoke_from_event_loop(move || {
                let Some(ui) = w2.upgrade() else { return };
                let g = ui.global::<Ui>();
                g.set_gg_busy(false);
                match found {
                    Err(_) => g.set_gg_msg(tr("emoji.gg ist gerade nicht erreichbar. Versuch es gleich noch mal.").into()),
                    Ok((all, hits)) => {
                        GG.with(|c| *c.borrow_mut() = all);
                        if hits.is_empty() {
                            g.set_gg_msg(tr("Dazu gibt es nichts. Probier ein anderes Wort oder füge einen Link von emoji.gg ein.").into());
                        }
                        g.set_gg_hits(model(
                            hits.iter()
                                .map(|e| GgHit { slug: e.slug.clone().into(), title: e.title.clone().into(), img: Image::default(), loaded: false, animated: e.animated(), added: owned.contains(&e.slug) })
                                .collect(),
                        ));
                    }
                }
            });
            // pictures come in one after the other
            for e in hits {
                let path = emojigg::image(&e);
                let w3 = w.clone();
                let _ = slint::invoke_from_event_loop(move || {
                    let Some(ui) = w3.upgrade() else { return };
                    let img = path.and_then(|p| Image::load_from_path(&p).ok());
                    let hits = ui.global::<Ui>().get_gg_hits();
                    let mut rows: Vec<GgHit> = hits.iter().collect();
                    match img {
                        // a picture that does not load is left out
                        None => rows.retain(|h| h.slug.as_str() != e.slug),
                        Some(img) => {
                            for h in rows.iter_mut().filter(|h| h.slug.as_str() == e.slug) {
                                h.img = img.clone();
                                h.loaded = true;
                            }
                        }
                    }
                    ui.global::<Ui>().set_gg_hits(model(rows));
                });
            }
        });
    });
    on!(ui, app, on_gg_add, |ui, app, slug| {
        let g = ui.global::<Ui>();
        let Some(d) = app.data() else { return };
        if d.custom_emojis.len() >= userdata::emoji_limit(&d) {
            g.set_gg_msg(crate::lang::say(format!("Du hast schon {} von {} Emojis. Mit Fiber Classic sind es 50, mit Fiber 150.", d.custom_emojis.len(), userdata::emoji_limit(&d))).into());
            return;
        }
        let Some(entry) = GG.with(|c| c.borrow().iter().find(|e| e.slug == slug.as_str()).cloned()) else { return };
        let w = ui.as_weak();
        std::thread::spawn(move || {
            let bytes = emojigg::image(&entry).and_then(|p| fs::read(p).ok());
            let _ = slint::invoke_from_event_loop(move || {
                let Some(ui) = w.upgrade() else { return };
                let g = ui.global::<Ui>();
                let Some(bytes) = bytes else {
                    g.set_gg_msg(tr("Das Bild ließ sich nicht laden.").into());
                    return;
                };
                let app = APP.with(|a| a.borrow().clone());
                let Some(app) = app else { return };
                let mut app = app.borrow_mut();
                let file = match app.media.save(&bytes) {
                    Ok(f) => f,
                    Err(_) => {
                        g.set_gg_msg(tr("Dieses Bild kann SUBNET nicht speichern.").into());
                        return;
                    }
                };
                let name: String = entry.title.chars().filter(|c| c.is_alphanumeric() || *c == '_').take(32).collect();
                let e = userdata::CustomEmoji { name, slug: entry.slug.clone(), file, animated: entry.animated(), image: entry.image.clone() };
                match app.update(|d, _| userdata::add_custom_emoji(d, e)) {
                    Ok(()) => {
                        let hits = g.get_gg_hits();
                        for i in 0..hits.row_count() {
                            if let Some(mut h) = hits.row_data(i) {
                                if h.slug.as_str() == entry.slug {
                                    h.added = true;
                                    hits.set_row_data(i, h);
                                }
                            }
                        }
                        g.set_gg_msg(crate::lang::say(format!(":{}: ist jetzt dein Emoji.", entry.title)).into());
                    }
                    Err(m) => g.set_gg_msg(m.into()),
                }
                refresh(&ui, &mut app);
            });
        });
    });
    on!(ui, app, on_own_emoji_remove, |ui, app, slug| {
        let _ = app.update(|d, _| {
            d.custom_emojis.retain(|e| e.slug != slug.as_str());
            Ok(())
        });
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_react, |ui, app, id, emoji| {
        let dm = ui.global::<Ui>().get_view() == "dm";
        let server = app.server.clone();
        let peer = app.update(|d, me| {
            let list = if dm { Some(&mut d.dms) } else { d.servers.iter_mut().find(|s| s.id == server).map(|s| &mut s.messages) };
            let done = list.and_then(|l| l.iter_mut().find(|m| m.id == id.as_str())).map(|m| {
                userdata::toggle_reaction(m, &emoji, me);
                (m.channel_id.clone(), m.reactions.iter().any(|r| r.emoji == emoji.as_str() && r.users.iter().any(|u| u == me)))
            });
            if done.as_ref().is_some_and(|x| x.1) {
                let log = &mut d.settings.react_log;
                log.push(emoji.to_string());
                let n = log.len();
                log.drain(..n.saturating_sub(40));
            }
            Ok(done.map(|x| x.0))
        });
        if let (true, Ok(Some(peer))) = (dm, peer.clone()) {
            send_event(&ui, &app, &peer, serde_json::json!({ "k": "react", "id": id.to_string(), "e": emoji.to_string() }));
        }
        if let (false, Ok(Some(ch))) = (dm, peer) {
            let on = app.data().and_then(|d| d.servers.iter().find(|s| s.id == server).and_then(|s| s.messages.iter().find(|m| m.id == id.as_str())).map(|m| m.reactions.iter().any(|r| r.emoji == emoji.as_str() && app.me.as_ref().is_some_and(|me| r.users.contains(&me.id))))).unwrap_or(true);
            guildsync::send(&app, &server, "react", "", &ch, serde_json::json!({ "e": emoji.to_string(), "on": on }), &id);
        }
        ui.global::<Ui>().set_react_for("".into());
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_delete_message, |ui, app, id| {
        if ui.global::<Ui>().get_view() == "dm" {
            let peer = app.update(|d, me| {
                let peer = d.dms.iter().find(|m| m.id == id.as_str() && m.author_id == me).map(|m| m.channel_id.clone());
                d.dms.retain(|m| !(m.id == id.as_str() && m.author_id == me));
                Ok(peer)
            });
            if let Ok(Some(peer)) = peer {
                send_event(&ui, &app, &peer, serde_json::json!({ "k": "del", "id": id.to_string() }));
            }
            refresh(&ui, &mut app);
            return;
        }
        let server = app.server.clone();
        if app.update(|d, me| userdata::delete_message(d, &server, &id, me)).is_ok() {
            let ch = app.channel.clone();
            guildsync::send(&app, &server, "del", "", &ch, serde_json::json!({}), &id);
        }
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_open_link, |ui, app, url| {
        let check = links::check(&url);
        let protect = app.data().map(|d| d.settings.link_protection).unwrap_or(true);
        if !protect || check.risk == links::Risk::Ok {
            open_url(&url);
            return;
        }
        let g = ui.global::<Ui>();
        g.set_guard_url(url);
        g.set_guard_host(check.host.into());
        g.set_guard_danger(check.risk == links::Risk::Danger);
        g.set_guard_reasons(check.reasons.iter().map(|r| format!("•  {r}")).collect::<Vec<_>>().join("\n").into());
        g.set_overlay("link-guard".into());
    });
    ui.global::<Ui>().on_open_url(|url| open_url(&url));
    ui.global::<Ui>().on_open_song(|name, artist| open_song(&name, &artist));
    ui.global::<Ui>().on_copy(|text| {
        if let Ok(mut c) = arboard::Clipboard::new() {
            let _ = c.set_text(text.to_string());
        }
    });
    {
        let w = ui.as_weak();
        ui.global::<Ui>().on_fmt_subnet_id(|id| view::subnet_id(&id).into());
        ui.global::<Ui>().on_copy_subnet_id(move |id| {
            let Some(ui) = w.upgrade() else { return };
            if let Ok(mut c) = arboard::Clipboard::new() {
                let _ = c.set_text(view::subnet_id(&id));
            }
            ui.global::<Ui>().set_toast(tr("SUBNET-ID kopiert").into());
        });
    }

    // ------------------------------------------------------------ servers + channels
    on!(ui, app, on_open_server_form, |ui, app, id| {
        let g = ui.global::<Ui>();
        g.set_form_error("".into());
        app.form_icon = None;
        g.set_overlay_server(id.clone());
        if let Some(s) = app.data().and_then(|d| d.servers.into_iter().find(|s| s.id == id.as_str())) {
            g.set_overlay_server_name(s.name.clone().into());
            g.set_overlay_server_color(view::color(&s.color));
            app.form_icon = s.icon.clone();
        }
        let img = app.image(&app.form_icon);
        g.set_form_has_icon(img.is_some());
        g.set_form_icon(img.unwrap_or_default());
    });
    on!(ui, app, on_pick_icon, |ui, app| {
        drop(app);
        pick_picture(&ui, tr("Serverbild wählen"), |ui, app, file| {
            let g = ui.global::<Ui>();
            let saved = fs::read(&file).map_err(|_| "storage".to_string()).and_then(|b| app.media.save(&b).map_err(|e| e.code().to_string()));
            match saved {
                Ok(name) => {
                    app.form_icon = Some(name);
                    let img = app.image(&app.form_icon);
                    g.set_form_has_icon(img.is_some());
                    g.set_form_icon(img.unwrap_or_default());
                    g.set_form_error("".into());
                }
                Err(code) => g.set_form_error(
                    match code.as_str() {
                        "too_large" => tr("Das Bild ist größer als 10 MB."),
                        "unsupported_type" => tr("Das Format geht nicht. Nimm PNG, JPG, WEBP oder GIF."),
                        _ => tr("Das Bild konnte nicht gespeichert werden."),
                    }
                    .into(),
                ),
            }
        });
    });
    on!(ui, app, on_clear_icon, |ui, app| {
        app.form_icon = None;
        let g = ui.global::<Ui>();
        g.set_form_has_icon(false);
        g.set_form_icon(Image::default());
    });
    on!(ui, app, on_create_server, |ui, app, name, color, template| {
        let t = view::template(&template);
        let icon = app.form_icon.clone();
        let color = hex(color);
        let created = app.update(|d, me| {
            let s = userdata::create_server(d, me, &name, icon, &color)?;
            for c in t.2 {
                userdata::create_channel(d, &s.id, c, ChannelKind::Text)?;
            }
            for c in t.3 {
                userdata::create_channel(d, &s.id, c, ChannelKind::Voice)?;
            }
            Ok(s.id)
        });
        let g = ui.global::<Ui>();
        match created {
            Ok(id) => {
                app.server = id;
                app.channel.clear();
                g.set_view("server".into());
                g.set_overlay("".into());
            }
            Err(e) => g.set_form_error(e.into()),
        }
        refresh(&ui, &mut app);
        bump_scroll(&ui);
    });
    on!(ui, app, on_update_server, |ui, app, id, name, color| {
        let icon = app.form_icon.clone();
        let color = hex(color);
        let g = ui.global::<Ui>();
        let before = app.data().and_then(|d| d.servers.iter().find(|s| s.id == id.as_str()).map(|s| (s.net, s.icon.clone())));
        match app.update(|d, _| userdata::update_server(d, &id, &name, icon.clone(), &color).map(|_| ())) {
            Ok(()) => {
                g.set_overlay("".into());
                // a new picture goes to the network too
                if let Some((true, old)) = before {
                    if old != icon {
                        let bytes = icon.as_ref().and_then(|f| fs::read(app.media.dir().join(f)).ok()).unwrap_or_default();
                        guildsync::upload(&ui, &app, &id, "avatar", bytes, "");
                    }
                }
            }
            Err(e) => g.set_form_error(e.into()),
        }
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_delete_server, |ui, app, id| {
        let net = app.data().is_some_and(|d| d.servers.iter().any(|s| s.id == id.as_str() && s.net));
        if net {
            guildsync::act(&ui, &app, &id, serde_json::json!({ "action": "delete" }), tr("Der Server wurde gelöscht."));
        }
        let _ = app.update(|d, _| userdata::delete_server(d, &id));
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_net_set_listed, |ui, app, on| {
        let sid = app.server.clone();
        let Some(me) = app.me.as_ref().map(|m| m.id.clone()) else { return };
        // a listed server can be joined from the list, so its key travels openly
        let key = if on { netguild::key(&app.dir, &me, &sid).map(|k| netguild::hex(&k)).unwrap_or_default() } else { String::new() };
        guildsync::put(&ui, &app, &sid, serde_json::json!({ "listed": on, "open_key": key }), if on { tr("Dein Server ist jetzt im SUBNET Netzwerk.") } else { tr("Dein Server ist nicht mehr im SUBNET Netzwerk.") });
    });
    on!(ui, app, on_net_save_blurb, |ui, app, text| {
        let sid = app.server.clone();
        let t: String = text.trim().chars().take(300).collect();
        guildsync::BLURBS.with(|b| b.borrow_mut().insert(sid.clone(), t.clone()));
        guildsync::put(&ui, &app, &sid, serde_json::json!({ "blurb": t }), tr("Gespeichert."));
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_net_pick_banner, |ui, app| {
        drop(app);
        pick_file(tr("Banner wählen"), tr("PNG oder GIF"), &["png", "gif"], move |file| {
            let Some(a) = APP.with(|a| a.borrow().clone()) else { return };
            let Ok(mut app) = a.try_borrow_mut() else { return };
            let g = ui.global::<Ui>();
            let Ok(bytes) = fs::read(&file) else { return };
            if bytes.len() > 10 * 1024 * 1024 {
                g.set_toast(tr("Der Banner darf höchstens 10 MB groß sein.").into());
                return;
            }
            let png = bytes.starts_with(&[0x89, b'P', b'N', b'G']);
            let gif = bytes.starts_with(b"GIF8");
            if !png && !gif {
                g.set_toast(tr("Ein Banner muss ein PNG oder GIF sein.").into());
                return;
            }
            // the size sits right in the file header
            let size = if png && bytes.len() > 24 {
                Some((u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]), u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]])))
            } else if gif && bytes.len() > 10 {
                Some((u16::from_le_bytes([bytes[6], bytes[7]]) as u32, u16::from_le_bytes([bytes[8], bytes[9]]) as u32))
            } else {
                None
            };
            match size {
                Some((w, h)) if w >= 960 && h >= 540 => {}
                Some((w, h)) => {
                    g.set_toast(crate::lang::say(format!("Der Banner ist {w} × {h} Pixel groß. Er braucht mindestens 960 × 540.")).into());
                    return;
                }
                None => {
                    g.set_toast(tr("Dieses Bild kann SUBNET nicht lesen.").into());
                    return;
                }
            }
            let sid = app.server.clone();
            if let Ok(name) = app.media.save(&bytes) {
                let _ = app.update(|d, _| {
                    if let Some(s) = d.servers.iter_mut().find(|s| s.id == sid) {
                        s.banner = Some(name);
                    }
                    Ok(())
                });
            }
            guildsync::upload(&ui, &app, &sid, "banner", bytes, tr("Der Banner ist hochgeladen."));
            refresh(&ui, &mut app);
        });
    });
    on!(ui, app, on_net_clear_banner, |ui, app| {
        let sid = app.server.clone();
        let _ = app.update(|d, _| {
            if let Some(s) = d.servers.iter_mut().find(|s| s.id == sid) {
                s.banner = None;
            }
            Ok(())
        });
        guildsync::upload(&ui, &app, &sid, "banner", Vec::new(), tr("Der Banner ist entfernt."));
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_net_apply, |ui, app, kind, note| {
        let sid = app.server.clone();
        guildsync::act(&ui, &app, &sid, serde_json::json!({ "action": "apply", "target": kind.to_string(), "note": note.to_string() }), tr("Deine Bewerbung ist beim SUBNET-Team."));
    });
    on!(ui, app, on_server_act, |ui, app, id, what| {
        let id = id.to_string();
        let g = ui.global::<Ui>();
        let open = |app: &mut App| {
            if app.server != id {
                app.server = id.clone();
                app.channel = app.data().and_then(|d| d.servers.iter().find(|s| s.id == id).and_then(|s| s.channels.iter().find(|c| c.kind == ChannelKind::Text).map(|c| c.id.clone()))).unwrap_or_default();
            }
        };
        match what.as_str() {
            "read" => {
                let chans: Vec<(String, u64)> = app.data().and_then(|d| d.servers.iter().find(|s| s.id == id).map(|s| s.channels.iter().map(|c| (c.id.clone(), s.messages.iter().filter(|m| m.channel_id == c.id).map(|m| m.created_at).max().unwrap_or(0))).collect())).unwrap_or_default();
                for (c, at) in chans {
                    if at > 0 {
                        app.mark_read(&c, at);
                    }
                }
            }
            "invite" => {
                open(&mut app);
                g.set_view("server".into());
                refresh(&ui, &mut app);
                g.set_overlay("invite".into());
                return;
            }
            "hide-muted" => {
                let _ = app.update(|d, _| {
                    if let Some(s) = d.servers.iter_mut().find(|s| s.id == id) {
                        s.hide_muted = !s.hide_muted;
                    }
                    Ok(())
                });
            }
            "channel" | "category" => {
                open(&mut app);
                g.set_view("server".into());
                refresh(&ui, &mut app);
                if what.as_str() == "channel" {
                    g.set_overlay_server(id.clone().into());
                    g.set_channel_kind("text".into());
                    g.set_channel_category("".into());
                    g.set_channel_category_name("".into());
                    g.set_overlay("channel-create".into());
                } else {
                    g.set_overlay("category-create".into());
                }
                return;
            }
            "leave" => {
                let net = app.data().is_some_and(|d| d.servers.iter().any(|s| s.id == id && s.net));
                if net {
                    guildsync::act(&ui, &app, &id, serde_json::json!({ "action": "leave" }), tr("Du hast den Server verlassen."));
                }
                let _ = app.update(|d, _| {
                    d.servers.retain(|s| s.id != id);
                    Ok(())
                });
                if app.server == id {
                    app.server.clear();
                    app.channel.clear();
                    g.set_view("home".into());
                }
            }
            _ => {}
        }
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_create_category, |ui, app, name, private| {
        let server = app.server.clone();
        let g = ui.global::<Ui>();
        match app.update(|d, _| userdata::create_category(d, &server, &name, private)) {
            Ok(_) => {
                g.set_overlay("".into());
                g.set_form_error("".into());
            }
            Err(e) => g.set_form_error(e.into()),
        }
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_delete_category, |ui, app, id| {
        let server = app.server.clone();
        let _ = app.update(|d, _| userdata::delete_category(d, &server, &id));
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_toggle_category, |ui, app, id| {
        let id = id.to_string();
        if !app.collapsed.remove(&id) {
            app.collapsed.insert(id);
        }
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_channel_action, |ui, app, id, action, arg| {
        let server = app.server.clone();
        let g = ui.global::<Ui>();
        let now = subnet_core::account::now_secs();
        match action.as_str() {
            "read" => {
                if let Some(t) = app.data().and_then(|d| d.servers.iter().find(|s| s.id == server).and_then(|s| s.messages.iter().filter(|m| m.channel_id == id.as_str()).map(|m| m.created_at).max())) {
                    app.mark_read(&id, t);
                }
            }
            "link" => {
                let _ = arboard::Clipboard::new().and_then(|mut c| c.set_text(format!("subnet://channel/{server}/{id}")));
                g.set_toast(tr("Link kopiert.").into());
            }
            "listen" => {
                if let (Some(a), Some(me)) = (app.act_now.clone().filter(|a| a.kind == "music"), app.me.clone()) {
                    let text = crate::lang::say(format!("Ich höre gerade {} von {} auf Spotify. Hör mit!", a.detail, a.artist));
                    let _ = app.update(|d, _| userdata::send_message(d, &server, &id, &me.id, &text).map(|_| ()));
                    app.channel = id.to_string();
                }
            }
            "duplicate" => {
                let me = app.me.as_ref().map(|m| m.id.clone()).unwrap_or_default();
                let r = app.update(|d, _| {
                    let s = d.servers.iter_mut().find(|s| s.id == server).ok_or(userdata::DataError::NotFound)?;
                    subnet_core::guild::duplicate_channel(s, &me, &id).map(|_| ()).ok_or(userdata::DataError::NotFound)
                });
                if let Err(e) = r {
                    g.set_toast(e.into());
                }
            }
            _ => {
                let _ = app.update(|d, _| {
                    let Some(s) = d.servers.iter_mut().find(|s| s.id == server) else { return Ok(()) };
                    let known = s.categories.iter().any(|k| k.id == arg.as_str());
                    let Some(c) = s.channels.iter_mut().find(|c| c.id == id.as_str()) else { return Ok(()) };
                    match action.as_str() {
                        "fav" => c.favorite = !c.favorite,
                        "pin" => c.pinned = !c.pinned,
                        "notify" => c.notify = arg.to_string(),
                        "unmute" => {
                            c.muted = false;
                            c.muted_until = 0;
                        }
                        "mute" => {
                            let mins: u64 = arg.parse().unwrap_or(0);
                            c.muted = true;
                            c.muted_until = if mins == 0 { 0 } else { now + mins * 60 };
                        }
                        "move" => c.category = if known { arg.to_string() } else { String::new() },
                        _ => {}
                    }
                    Ok(())
                });
            }
        }
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_set_hide_muted, |ui, app, on| {
        let server = app.server.clone();
        let _ = app.update(|d, _| {
            if let Some(s) = d.servers.iter_mut().find(|s| s.id == server) {
                s.hide_muted = on;
            }
            Ok(())
        });
        refresh(&ui, &mut app);
    });
    {
        let w = ui.as_weak();
        ui.global::<Ui>().on_any_friend_matches(move |q| {
            let Some(ui) = w.upgrade() else { return true };
            let q = q.to_lowercase();
            ui.global::<Ui>().get_friends().iter().any(|f| f.state == "friend" && (f.name.to_lowercase().contains(&q) || f.username.to_lowercase().contains(&q)))
        });
    }
    ui.global::<Ui>().on_euro_cents(|t| {
        let t = t.trim().trim_end_matches('€').trim().replace('.', "").replace(',', ".");
        t.parse::<f64>().ok().filter(|v| v.is_finite() && *v > 0.0 && *v < 1_000_000.0).map(|v| (v * 100.0).round() as i32).unwrap_or(0)
    });
    ui.global::<Ui>().on_text_has(|t, q| t.to_lowercase().contains(&q.to_lowercase()));
    on!(ui, app, on_create_channel, |ui, app, server, kind, name, category, private| {
        let kind = if kind == "voice" { ChannelKind::Voice } else { ChannelKind::Text };
        let g = ui.global::<Ui>();
        match app.update(|d, _| userdata::create_channel_in(d, &server, &name, kind, &category, private).map(|c| c.id)) {
            Ok(id) => {
                app.server = server.to_string();
                app.channel = id;
                g.set_view("server".into());
                g.set_overlay("".into());
                g.set_form_error("".into());
            }
            Err(e) => g.set_form_error(e.into()),
        }
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_delete_channel, |ui, app, server, channel| {
        let _ = app.update(|d, _| userdata::delete_channel(d, &server, &channel));
        if app.channel == channel.as_str() {
            app.channel.clear();
        }
        refresh(&ui, &mut app);
    });
    ui.global::<Ui>().on_check_invite({
        let w = ui.as_weak();
        move |value| {
            let Some(ui) = w.upgrade() else { return };
            let g = ui.global::<Ui>();
            let Some((code, key)) = netguild::parse_link(&value) else {
                g.set_invite_ok(false);
                g.set_invite_msg(tr("Das ist keine gültige Einladung. Sie sieht aus wie in den Beispielen unten.").into());
                return;
            };
            let Some(a) = APP.with(|a| a.borrow().clone()) else { return };
            let (dir, me) = {
                let app = a.borrow();
                let Some(me) = app.me.clone() else { return };
                (app.dir.clone(), me.id)
            };
            let Some(token) = net::token(&dir, &me) else {
                g.set_invite_ok(false);
                g.set_invite_msg(tr("Melde dich mit deinem SUBNET-Konto an, um Servern beizutreten.").into());
                return;
            };
            g.set_invite_ok(true);
            g.set_invite_msg(tr("Einladung wird geprüft …").into());
            let w = ui.as_weak();
            std::thread::spawn(move || {
                let r = netguild::join(&token, &code);
                let _ = slint::invoke_from_event_loop(move || {
                    let Some(ui) = w.upgrade() else { return };
                    let g = ui.global::<Ui>();
                    match r {
                        Ok(gid) if !gid.is_empty() => {
                            if !key.is_empty() {
                                netguild::store_key(&dir, &me, &gid, &key);
                            }
                            g.set_invite_ok(true);
                            g.set_invite_msg("".into());
                            g.set_overlay("".into());
                            g.set_toast(tr("Du bist dem Server beigetreten. Er erscheint gleich links.").into());
                            JOINED.with(|j| *j.borrow_mut() = gid);
                            guildsync::soon();
                        }
                        Err(net::NetError::Said(_, m)) => {
                            g.set_invite_ok(false);
                            g.set_invite_msg(m.into());
                        }
                        _ => {
                            g.set_invite_ok(false);
                            g.set_invite_msg(tr("Keine Verbindung zum SUBNET-Server. Versuch es gleich noch mal.").into());
                        }
                    }
                });
            });
        }
    });

    // ------------------------------------------------------------ profile, voice + status
    on!(ui, app, on_set_status_text, |ui, app, text| {
        // kept as written, spaces inside included; only the ends are trimmed
        let text: String = text.trim().chars().take(64).collect();
        let before = app.data().map(|d| (d.profile.avatar.clone(), d.profile.banner.clone())).unwrap_or_default();
        let _ = app.update(|d, _| {
            let mut p = d.profile.clone();
            p.status_text = text.clone();
            p.look.status = text;
            userdata::set_profile(d, p)
        });
        push_looks(&ui, &mut app, before);
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_set_status_emoji, |ui, app, emoji| {
        let emoji: String = emoji.trim().chars().take(40).collect();
        let before = app.data().map(|d| (d.profile.avatar.clone(), d.profile.banner.clone())).unwrap_or_default();
        let _ = app.update(|d, _| {
            let mut p = d.profile.clone();
            p.status_emoji = emoji.clone();
            p.look.semoji = emoji;
            userdata::set_profile(d, p)
        });
        push_looks(&ui, &mut app, before);
        refresh(&ui, &mut app);
    });
    // ------------------------------------------------------------ voice and player
    {
        let meter = Rc::new(slint::Timer::default());
        let (w, a, t) = (ui.as_weak(), app.clone(), meter.clone());
        ui.global::<Ui>().on_voice_join(move |id| {
            let Some(ui) = w.upgrade() else { return };
            let g = ui.global::<Ui>();
            let mut app = a.borrow_mut();
            let (Some(d), Some(me)) = (app.data(), app.me.clone()) else { return };
            use subnet_core::guild::{self, perm};
            let Some(s) = d.servers.iter().find(|s| s.id == app.server) else { return };
            let Some(c) = s.channels.iter().find(|c| c.id == id.as_str() && c.kind == ChannelKind::Voice) else { return };
            if guild::in_channel(s, &me.id, c) & perm::CONNECT == 0 {
                g.set_toast(tr("Du darfst diesem Sprachkanal nicht beitreten.").into());
                return;
            }
            if g.get_voice_on() && g.get_voice_id() == id {
                return;
            }
            // already talking somewhere else: ask first
            let in_call = CALL.with(|c| c.borrow().is_some()) || !g.get_call_state().is_empty();
            let other = g.get_voice_on() && g.get_voice_id() != id;
            if (in_call || other) && g.get_voice_ask() != id {
                let there = if in_call { tr("Du bist gerade in einem Anruf").to_string() } else { crate::lang::say(format!("Du bist gerade in „{}“ auf {}", g.get_voice_name(), g.get_voice_where())) };
                g.set_voice_ask(id.clone());
                g.set_voice_ask_text(crate::lang::say(format!("{there}. Willst du wirklich zu „{}“ wechseln? Dein jetziger Anruf wird dabei beendet.", c.name)).into());
                g.set_overlay("voice-switch".into());
                return;
            }
            g.set_voice_ask("".into());
            g.set_voice_on(true);
            g.set_voice_id(id.clone());
            g.set_voice_name(c.name.clone().into());
            g.set_voice_where(s.name.clone().into());
            g.set_voice_secs(0);
            g.set_voice_level(0.0);
            // a server on the network: real voice with everyone in the channel
            VOICE_CALL.with(|v| *v.borrow_mut() = None);
            ui.global::<Ui>().set_stream_on(false);
            let token = if s.net { net::token(&app.dir, &me.id) } else { None };
            match token.and_then(|t| call::Call::join_channel(&t, &s.id, &c.id, &me.id, &d.settings).ok()) {
                Some(vc) => {
                    let quiet = d.settings.mic_muted || d.settings.deafened;
                    if quiet {
                        vc.set_mic(false);
                    }
                    if d.settings.deafened {
                        vc.volume.store(0f32.to_bits(), std::sync::atomic::Ordering::Relaxed);
                    }
                    VOICE_CALL.with(|v| *v.borrow_mut() = Some((vc, s.id.clone(), c.id.clone())));
                    guildsync::act(&ui, &app, &s.id, serde_json::json!({ "action": "voice", "channel": c.id, "mic": !quiet }), "");
                    app.voice_mic = None;
                }
                None => {
                    app.voice_mic = audio::MicTest::start(d.settings.input_device.as_deref(), d.settings.output_device.as_deref(), &d.settings, false).ok();
                }
            }
            if d.settings.ui_sounds {
                app.sound.play("join", d.settings.sound_volume);
            }
            let (w2, a2) = (w.clone(), a.clone());
            t.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(60), move || {
                let (Some(ui), Ok(app)) = (w2.upgrade(), a2.try_borrow()) else { return };
                let g = ui.global::<Ui>();
                let quiet = g.get_mic_muted() || g.get_deafened();
                let net = VOICE_CALL.with(|v| v.borrow().as_ref().map(|(c, _, _)| (call::level(&c.shared.my_level), c.shared.speaking())));
                let level = match (&app.voice_mic, &net) {
                    (_, Some((l, _))) if !quiet => *l * 3.0,
                    (Some(m), None) if !quiet && m.voice() => m.level(),
                    _ => 0.0,
                };
                g.set_voice_level(level);
                let talking = net.map(|(_, t)| if t.is_empty() { String::new() } else { format!(",{},", t.join(",")) }).unwrap_or_default();
                if g.get_voice_talking() != talking.as_str() {
                    g.set_voice_talking(talking.into());
                }
            });
        });
        {
            let w = ui.as_weak();
            ui.global::<Ui>().on_voice_switch_go(move || {
                let Some(ui) = w.upgrade() else { return };
                let g = ui.global::<Ui>();
                let target = g.get_voice_ask();
                if CALL.with(|c| c.borrow().is_some()) || !g.get_call_state().is_empty() {
                    g.invoke_call_hangup();
                }
                g.invoke_voice_leave();
                g.set_voice_ask(target.clone());
                g.invoke_voice_join(target);
            });
        }
        let (w, a, t) = (ui.as_weak(), app.clone(), meter.clone());
        ui.global::<Ui>().on_voice_leave(move || {
            let Some(ui) = w.upgrade() else { return };
            let g = ui.global::<Ui>();
            let mut app = a.borrow_mut();
            t.stop();
            app.voice_mic = None;
            ui.global::<Ui>().set_stream_on(false);
            if let Some((_, gid, _)) = VOICE_CALL.with(|v| v.borrow_mut().take()) {
                guildsync::act(&ui, &app, &gid, serde_json::json!({ "action": "voice", "channel": "" }), "");
            }
            g.set_voice_talking("".into());
            if !g.get_voice_on() {
                return;
            }
            g.set_voice_on(false);
            g.set_voice_id("".into());
            g.set_voice_level(0.0);
            // leaving the channel switches the camera off too
            if g.get_cam_on() {
                CAM.with(|c| *c.borrow_mut() = None);
                g.set_cam_on(false);
                g.set_cam_live(false);
            }
            g.set_voice_board(false);
            if let Some(d) = app.data() {
                if d.settings.ui_sounds {
                    app.sound.play("leave", d.settings.sound_volume);
                }
            }
        });
    }
    on!(ui, app, on_board_play, |ui, app, name| {
        if ui.global::<Ui>().get_deafened() {
            return;
        }
        let vol = app.data().map(|d| d.settings.sound_volume).unwrap_or(0.8);
        app.sound.play(&format!("board-{name}"), vol);
    });
    on!(ui, app, on_media_cmd, |ui, app, cmd, arg| {
        let g = ui.global::<Ui>();
        let clock = g.get_clock();
        let mut song = g.get_act_song();
        match cmd.as_str() {
            "toggle" => {
                if song.playing {
                    song.pos += clock - song.stamp;
                    if song.len > 0.0 {
                        song.pos = song.pos.min(song.len);
                    }
                }
                song.stamp = clock;
                song.playing = !song.playing;
                g.set_act_song(song);
            }
            "seek" => {
                song.pos = arg.max(0.0);
                song.stamp = clock;
                g.set_act_song(song);
            }
            "shuffle" => g.set_np_shuffle(!g.get_np_shuffle()),
            "repeat" => g.set_np_repeat((g.get_np_repeat() + 1) % 3),
            _ => {}
        }
        let c = cmd.to_string();
        std::thread::spawn(move || {
            crate::media::command(&c, arg);
            std::thread::sleep(std::time::Duration::from_millis(300));
            activity::poke();
        });
    });
    on!(ui, app, on_toggle_mic, |ui, app| {
        let Some(d) = app.data() else { return };
        let s = d.settings.clone();
        let (muted, snd) = if s.deafened { (false, "undeafen") } else if s.mic_muted { (false, "unmute") } else { (true, "mute") };
        let _ = app.update(|d, _| {
            d.settings.mic_muted = muted;
            d.settings.deafened = false;
            Ok(())
        });
        if let Some(d) = app.data() { call_quiet(&ui, &d.settings); }
        let seat = VOICE_CALL.with(|v| v.borrow().as_ref().map(|(c, gid, ch)| {
            c.set_mic(!muted);
            c.volume.store(s.output_volume.clamp(0.0, 2.0).to_bits(), std::sync::atomic::Ordering::Relaxed);
            (gid.clone(), ch.clone())
        }));
        if let Some((gid, ch)) = seat {
            guildsync::act(&ui, &app, &gid, serde_json::json!({ "action": "voice", "channel": ch, "mic": !muted }), "");
        }
        if s.ui_sounds {
            app.sound.play(snd, s.sound_volume);
        }
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_toggle_deafen, |ui, app| {
        let Some(d) = app.data() else { return };
        let s = d.settings.clone();
        let deaf = !s.deafened;
        let _ = app.update(|d, _| {
            d.settings.deafened = deaf;
            Ok(())
        });
        if let Some(d) = app.data() { call_quiet(&ui, &d.settings); }
        let seat = VOICE_CALL.with(|v| v.borrow().as_ref().map(|(c, gid, ch)| {
            c.set_mic(!deaf && !s.mic_muted);
            c.volume.store(if deaf { 0.0f32 } else { s.output_volume.clamp(0.0, 2.0) }.to_bits(), std::sync::atomic::Ordering::Relaxed);
            (gid.clone(), ch.clone())
        }));
        if let Some((gid, ch)) = seat {
            guildsync::act(&ui, &app, &gid, serde_json::json!({ "action": "voice", "channel": ch, "mic": !deaf && !s.mic_muted }), "");
        }
        if s.ui_sounds {
            app.sound.play(if deaf { "deafen" } else { "undeafen" }, s.sound_volume);
        }
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_set_presence, |ui, app, kind, secs| {
        let kind = match kind.as_str() {
            "busy" => PresenceKind::Busy,
            "dnd" => PresenceKind::Dnd,
            "offline" => PresenceKind::Offline,
            "custom" => PresenceKind::Custom,
            _ => PresenceKind::Online,
        };
        let dur = if secs > 0 { Some(secs as u64) } else { None };
        let _ = app.update(|d, _| userdata::set_presence(d, kind, dur));
        refresh(&ui, &mut app);
        // friends see the new dot right away, not only at the next round
        let w = ui.as_weak();
        slint::Timer::single_shot(std::time::Duration::ZERO, move || {
            if let Some(ui) = w.upgrade() {
                sync_friends(&ui);
            }
        });
    });

    // ------------------------------------------------------------ settings
    on!(ui, app, on_load_settings, |ui, app| {
        let g = ui.global::<Ui>();
        g.set_input_devices(model(audio::inputs().into_iter().map(SharedString::from).collect()));
        g.set_output_devices(model(audio::outputs().into_iter().map(SharedString::from).collect()));
        g.set_test_risk("".into());
        g.set_mic_error("".into());
        g.set_account_dialog("".into());
        reset_draft(&ui, &mut app);
    });
    on!(ui, app, on_open_name_style, |ui, app| {
        reset_draft(&ui, &mut app);
        ui.global::<Ui>().set_ns_open(true);
    });
    on!(ui, app, on_set_flag, |ui, app, key, v| {
        let _ = app.update(|d, _| {
            let s = &mut d.settings;
            match key.as_str() {
                "link_protection" => s.link_protection = v,
                "allow_dms" => s.allow_dms = v,
                "message_requests" => s.message_requests = v,
                "fr_everyone" => s.fr_everyone = v,
                "fr_friends_of_friends" => s.fr_friends_of_friends = v,
                "fr_server_members" => s.fr_server_members = v,
                "message_sounds" => s.message_sounds = v,
                "ui_sounds" => s.ui_sounds = v,
                "startup_sound" => s.startup_sound = v,
                "reduce_motion" => s.reduce_motion = v,
                "underline_links" => s.underline_links = v,
                "high_contrast" => s.high_contrast = v,
                "dev_mode" => s.dev_mode = v,
                "silent_typing" => s.silent_typing = v,
                "show_games" => s.show_games = v,
                "keep_activity" => s.keep_activity = v,
                "show_history" => s.show_history = v,
                "history_music" => s.history_music = v,
                "history_games" => s.history_games = v,
                "show_music" => s.show_music = v,
                "minimize_to_tray" => s.minimize_to_tray = v,
                "start_with_windows" => {
                    s.start_with_windows = v;
                    autostart(v, s.start_minimized);
                }
                "start_minimized" => {
                    s.start_minimized = v;
                    if s.start_with_windows {
                        autostart(true, v);
                    }
                }
                "echo_cancellation" => s.echo_cancellation = v,
                "auto_gain" => s.auto_gain = v,
                "auto_sensitivity" => s.auto_sensitivity = v,
                _ => {}
            }
            Ok(())
        });
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_set_text, |ui, app, key, v| {
        let v = v.to_string();
        let _ = app.update(|d, _| {
            let s = &mut d.settings;
            match key.as_str() {
                "theme" => s.theme = v,
                "language" if lang::known(&v) => s.language = v,
                "time_format" if ["auto", "12", "24"].contains(&v.as_str()) => s.time_format = v,
                "density" if ["compact", "standard", "spacious"].contains(&v.as_str()) => s.density = v,
                "backdrop" if ["live", "still", "plain"].contains(&v.as_str()) => s.backdrop = v,
                "message_display" if v == "standard" || v == "compact" => s.message_display = v,
                "noise_suppression" if ["off", "standard", "strong"].contains(&v.as_str()) => s.noise_suppression = v,
                _ => {}
            }
            Ok(())
        });
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_set_number, |ui, app, key, v| {
        let _ = app.update(|d, _| {
            let s = &mut d.settings;
            match key.as_str() {
                "text_size" => s.text_size = v.clamp(12.0, 24.0).round(),
                "group_gap" => s.group_gap = v.clamp(0.0, 24.0).round(),
                "saturation" => s.saturation = v.clamp(0.0, 1.0),
                k if k.strip_prefix("snd_").is_some_and(|k| sound::PICKS.contains(&k)) => {
                    s.sound_picks.insert(k[4..].to_string(), v.clamp(1.0, 5.0) as u8);
                }
                "input_sensitivity" => s.input_sensitivity = v.clamp(0.0, 1.0),
                "input_volume" => s.input_volume = v.clamp(0.0, 2.0),
                "output_volume" => s.output_volume = v.clamp(0.0, 2.0),
                _ => {}
            }
            Ok(())
        });
        if let Some(m) = app.mic.as_ref() {
            if let Some(d) = app.data() {
                m.configure(&d.settings);
            }
        }
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_set_volume, |ui, app, v| {
        let _ = app.update(|d, _| {
            d.settings.sound_volume = v.clamp(0.0, 1.0);
            Ok(())
        });
    });
    on!(ui, app, on_preview_sound, |ui, app, name| {
        let vol = app.data().map(|d| d.settings.sound_volume).unwrap_or(0.6);
        app.sound.solo(&name, vol);
        // muting is heard with its way back
        if name.starts_with("mute") {
            let back = format!("un{name}");
            slint::Timer::single_shot(std::time::Duration::from_millis(520), move || {
                if let Some(a) = APP.with(|a| a.borrow().clone()) {
                    a.borrow().sound.solo(&back, vol);
                }
            });
        }
    });
    on!(ui, app, on_set_spam, |ui, app, v| {
        let _ = app.update(|d, _| {
            d.settings.spam_filter = v.to_string();
            Ok(())
        });
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_set_device, |ui, app, which, name| {
        let value = if name.is_empty() { None } else { Some(name.to_string()) };
        let _ = app.update(|d, _| {
            if which == "input" {
                d.settings.input_device = value;
            } else {
                d.settings.output_device = value;
            }
            Ok(())
        });
        refresh(&ui, &mut app);
    });
    {
        let mic_timer = Rc::new(slint::Timer::default());
        let (w, a, t) = (ui.as_weak(), app.clone(), mic_timer.clone());
        ui.global::<Ui>().on_mic_test(move |on| {
            let Some(ui) = w.upgrade() else { return };
            let g = ui.global::<Ui>();
            let mut app = a.borrow_mut();
            app.mic = None;
            t.stop();
            g.set_mic_level(0.0);
            g.set_mic_raw(0.0);
            g.set_mic_voice(false);
            g.set_mic_testing(false);
            if !on {
                return;
            }
            let settings = app.data().map(|d| d.settings).unwrap_or_default();
            let listen = g.get_mic_loopback();
            match audio::MicTest::start(settings.input_device.as_deref(), settings.output_device.as_deref(), &settings, listen) {
                Ok(test) => {
                    app.mic = Some(test);
                    g.set_mic_testing(true);
                    g.set_mic_error("".into());
                    let (w2, a2) = (w.clone(), a.clone());
                    t.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(50), move || {
                        let (Some(ui), Ok(app)) = (w2.upgrade(), a2.try_borrow()) else { return };
                        if let Some(m) = &app.mic {
                            let g = ui.global::<Ui>();
                            g.set_mic_level(m.level());
                            g.set_mic_raw(m.raw());
                            g.set_mic_voice(m.voice());
                        }
                    });
                }
                Err(_) => g.set_mic_error(
                    tr("Kein Zugriff aufs Mikrofon. Prüfe in Windows unter Einstellungen > Datenschutz und Sicherheit > Mikrofon, ob Desktop-Apps es nutzen dürfen.").into(),
                ),
            }
        });
    }
    {
        let w = ui.as_weak();
        ui.global::<Ui>().on_test_link(move |text| {
            let Some(ui) = w.upgrade() else { return };
            let g = ui.global::<Ui>();
            let t = text.trim();
            if t.is_empty() {
                g.set_test_risk("".into());
                return;
            }
            let url = if t.starts_with("http") { t.to_string() } else { format!("https://{t}") };
            let c = links::check(&url);
            g.set_test_risk(
                match c.risk {
                    links::Risk::Ok => "ok",
                    links::Risk::Caution => "caution",
                    links::Risk::Danger => "danger",
                }
                .into(),
            );
            g.set_test_reasons(c.reasons.join(" ").into());
        });
    }
    {
        let w = ui.as_weak();
        ui.global::<Ui>().on_toggle_fullscreen(move || {
            use slint::winit_030::{winit::window::Fullscreen, WinitWindowAccessor};
            if let Some(ui) = w.upgrade() {
                ui.window().with_winit_window(|win| {
                    let next = if win.fullscreen().is_some() { None } else { Some(Fullscreen::Borderless(None)) };
                    win.set_fullscreen(next);
                });
            }
        });
    }
    on!(ui, app, on_change_name, |ui, app, name| {
        let g = ui.global::<Ui>();
        let Some(id) = app.me.as_ref().map(|m| m.id.clone()) else { return };
        match app.accounts.update_display_name(&id, &name) {
            Ok(acc) => {
                app.me = Some(acc);
                g.set_account_dialog("".into());
                reset_draft(&ui, &mut app);
            }
            Err(e) => g.set_account_error(auth_error(e.code()).into()),
        }
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_change_username, |ui, app, user, pass| {
        let g = ui.global::<Ui>();
        let Some(me) = app.me.clone() else { return };
        let Some(token) = net::token(&app.dir, &me.id) else {
            g.set_account_error(tr("Melde dich einmal neu an, dann geht das.").into());
            return;
        };
        let (w, user, pass) = (ui.as_weak(), user.to_string(), pass.to_string());
        std::thread::spawn(move || {
            let r = net::change_username(&token, &user, &pass);
            let _ = slint::invoke_from_event_loop(move || {
                let (Some(ui), Some(a)) = (w.upgrade(), APP.with(|a| a.borrow().clone())) else { return };
                let mut app = a.borrow_mut();
                let g = ui.global::<Ui>();
                match r {
                    Ok(name) => {
                        USERNAME_NEXT.with(|n| n.set(subnet_core::account::now_secs() + 360 * 86_400));
                        update_username_wait(&ui);
                        let acc = Account { username: name.clone(), ..me.clone() };
                        if let Ok(acc) = app.accounts.mirror(&acc, &pass) {
                            app.me = Some(acc);
                        }
                        g.set_account_dialog("".into());
                        g.set_toast(crate::lang::say(format!("Du heißt jetzt @{name}")).into());
                    }
                    Err(net::NetError::Said(_, m)) => g.set_account_error(m.into()),
                    Err(net::NetError::Offline) => g.set_account_error(tr("Der SUBNET-Server ist gerade nicht erreichbar.").into()),
                }
                refresh(&ui, &mut app);
            });
        });
    });
    on!(ui, app, on_change_email, |ui, app, email, phone| {
        let g = ui.global::<Ui>();
        let Some(id) = app.me.as_ref().map(|m| m.id.clone()) else { return };
        let Some(token) = net::token(&app.dir, &id) else {
            g.set_account_error(tr("Melde dich einmal neu an, dann geht das.").into());
            return;
        };
        let (w, email, phone) = (ui.as_weak(), email.trim().to_string(), phone.trim().to_string());
        std::thread::spawn(move || {
            let r = net::set_contact(&token, &email, &phone);
            let _ = slint::invoke_from_event_loop(move || {
                let (Some(ui), Some(a)) = (w.upgrade(), APP.with(|a| a.borrow().clone())) else { return };
                let mut app = a.borrow_mut();
                let g = ui.global::<Ui>();
                match r {
                    Ok(()) => {
                        if let Ok(acc) = app.accounts.set_email(&id, &email) {
                            app.me = Some(acc);
                        }
                        g.set_c_email(email.into());
                        g.set_c_phone(phone.into());
                        g.set_account_dialog("".into());
                        g.set_toast(tr("Kontaktdaten gespeichert").into());
                    }
                    Err(net::NetError::Said(_, m)) => g.set_account_error(m.into()),
                    Err(net::NetError::Offline) => g.set_account_error(tr("Der SUBNET-Server ist gerade nicht erreichbar.").into()),
                }
                refresh(&ui, &mut app);
            });
        });
    });
    // ---------------------------------------------------------------- two-factor
    {
        let w = ui.as_weak();
        ui.global::<Ui>().on_tf_begin(move || {
            let Some(ui) = w.upgrade() else { return };
            let Some(token) = my_token() else {
                return ui.global::<Ui>().set_account_error(tr("Melde dich erst beim SUBNET-Server an.").into());
            };
            let w = ui.as_weak();
            std::thread::spawn(move || {
                let r = net::twofa_begin(&token);
                let _ = w.upgrade_in_event_loop(move |ui| {
                    let g = ui.global::<Ui>();
                    match r {
                        Ok((secret, url)) => {
                            g.set_tf_qr(qr_image(&url));
                            g.set_tf_secret(secret.into());
                        }
                        Err(e) => g.set_account_error(e.text().into()),
                    }
                });
            });
        });
        let w = ui.as_weak();
        ui.global::<Ui>().on_tf_confirm(move |code| {
            let (Some(ui), Some(token)) = (w.upgrade(), my_token()) else { return };
            ui.global::<Ui>().set_tf_busy(true);
            let (w, code) = (ui.as_weak(), code.trim().to_string());
            std::thread::spawn(move || {
                let r = net::twofa_confirm(&token, &code);
                let _ = w.upgrade_in_event_loop(move |ui| {
                    let g = ui.global::<Ui>();
                    g.set_tf_busy(false);
                    match r {
                        Ok(backup) => {
                            g.set_account_error("".into());
                            g.set_tf_on(true);
                            g.set_tf_backup(model(backup.into_iter().map(SharedString::from).collect()));
                        }
                        Err(e) => g.set_account_error(e.text().into()),
                    }
                });
            });
        });
        let w = ui.as_weak();
        ui.global::<Ui>().on_tf_off(move |pass, code| {
            let (Some(ui), Some(token)) = (w.upgrade(), my_token()) else { return };
            ui.global::<Ui>().set_tf_busy(true);
            let (w, pass, code) = (ui.as_weak(), pass.to_string(), code.trim().to_string());
            std::thread::spawn(move || {
                let r = net::twofa_off(&token, &pass, &code);
                let _ = w.upgrade_in_event_loop(move |ui| {
                    let g = ui.global::<Ui>();
                    g.set_tf_busy(false);
                    match r {
                        Ok(()) => {
                            g.set_tf_on(false);
                            g.set_account_dialog("".into());
                            g.set_toast(tr("Zwei-Faktor ist getrennt").into());
                        }
                        Err(e) => g.set_account_error(e.text().into()),
                    }
                });
            });
        });
        let w = ui.as_weak();
        ui.global::<Ui>().on_tf_all(move || {
            w.upgrade().map(|ui| ui.global::<Ui>().get_tf_backup().iter().map(|c| c.to_string()).collect::<Vec<_>>().join("\n")).unwrap_or_default().into()
        });
    }

    on!(ui, app, on_change_password, |ui, app, current, next, confirm| {
        let g = ui.global::<Ui>();
        if next != confirm {
            g.set_account_error(tr("Die neuen Passwörter stimmen nicht überein.").into());
            return;
        }
        let Some(me) = app.me.clone() else { return };
        let id = me.id.clone();
        if let Some(token) = net::token(&app.dir, &id) {
            let (w, current, next, dir) = (ui.as_weak(), current.to_string(), next.to_string(), app.dir.clone());
            std::thread::spawn(move || {
                let r = net::change_password(&token, &current, &next, history::wraps(&dir, &id, &next));
                let _ = slint::invoke_from_event_loop(move || {
                    let (Some(ui), Some(a)) = (w.upgrade(), APP.with(|a| a.borrow().clone())) else { return };
                    let app = a.borrow_mut();
                    let g = ui.global::<Ui>();
                    match r {
                        Ok(()) => {
                            let _ = app.accounts.mirror(&me, &next);
                            g.set_account_dialog("".into());
                            g.set_toast(tr("Passwort geändert").into());
                        }
                        Err(net::NetError::Said(_, m)) => g.set_account_error(m.into()),
                        Err(net::NetError::Offline) => g.set_account_error(tr("Der SUBNET-Server ist gerade nicht erreichbar. Dein Passwort bleibt wie es ist.").into()),
                    }
                });
            });
            return;
        }
        match app.accounts.change_password(&id, &current, &next) {
            Ok(()) => {
                g.set_account_dialog("".into());
                g.set_toast(tr("Passwort geändert").into());
            }
            Err(e) => g.set_account_error(
                match e.code() {
                    "invalid_credentials" => tr("Das aktuelle Passwort stimmt nicht."),
                    c => auth_error(c),
                }
                .into(),
            ),
        }
    });
    on!(ui, app, on_delete_account, |ui, app, password| {
        let g = ui.global::<Ui>();
        let Some(id) = app.me.as_ref().map(|m| m.id.clone()) else { return };
        match app.accounts.delete(&id, &password) {
            Ok(()) => {
                let _ = app.data.delete(&id);
                history::forget(&app.dir, &id);
                let _ = fs::remove_file(outbox_file(&app.dir, &id));
                if let Some(p) = app.read_path() {
                    let _ = fs::remove_file(p);
                }
                live::leave(&app.dir, &id);
                app.session.clear();
                app.me = None;
                app.server.clear();
                app.channel.clear();
                g.set_account_dialog("".into());
                g.set_overlay("".into());
            }
            Err(e) => g.set_account_error(
                match e.code() {
                    "invalid_credentials" => tr("Das Passwort stimmt nicht."),
                    c => auth_error(c),
                }
                .into(),
            ),
        }
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_am_save, |ui, app| {
        let g = ui.global::<Ui>();
        let sid = app.server.clone();
        let am = userdata::AutoMod {
            words: g.get_am_words().split(',').map(|w| w.trim().to_lowercase()).filter(|w| !w.is_empty()).take(200).collect(),
            block_links: g.get_am_links(),
            block_invites: g.get_am_invites(),
            max_mentions: g.get_am_mentions().max(0) as u32,
            block_caps: g.get_am_caps(),
            min_age_days: g.get_am_age().max(0) as u32,
            block_repeat: g.get_am_repeat(),
        };
        let r = app.update(|d, me| {
            let Some(s) = d.servers.iter_mut().find(|s| s.id == sid) else { return Ok(false) };
            if !(s.owner_id == me || subnet_core::guild::can(s, me, subnet_core::guild::perm::MANAGE_SERVER)) {
                return Ok(false);
            }
            s.automod = am;
            Ok(true)
        });
        match r {
            Ok(true) => g.set_toast(tr("AutoMod gespeichert.").into()),
            _ => g.set_toast(tr("Dafür fehlt dir das Recht.").into()),
        }
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_server_emoji_add, |ui, app, slug| {
        let g = ui.global::<Ui>();
        let sid = app.server.clone();
        let Some(entry) = GG.with(|c| c.borrow().iter().find(|e| e.slug == slug.as_str()).cloned()) else { return };
        let name: String = entry.title.chars().filter(|c| c.is_alphanumeric() || *c == '_').take(32).collect();
        let e = userdata::ServerEmoji { name, slug: entry.slug.clone(), image: entry.image.clone() };
        let r = app.update(|d, me| {
            let Some(s) = d.servers.iter_mut().find(|s| s.id == sid) else { return Ok("") };
            if !(s.owner_id == me || subnet_core::guild::can(s, me, subnet_core::guild::perm::MANAGE_SERVER)) {
                return Ok(tr("Dafür fehlt dir das Recht."));
            }
            if s.emojis.len() >= userdata::SERVER_EMOJI_MAX {
                return Ok(tr("Der Server hat schon 50 Emojis."));
            }
            if !e.safe() || s.emojis.iter().any(|x| x.slug == e.slug) {
                return Ok("");
            }
            s.emojis.push(e);
            Ok("ok")
        });
        match r {
            Ok("ok") => g.set_gg_msg(crate::lang::say(format!(":{}: gehört jetzt zum Server.", entry.title)).into()),
            Ok(m) if !m.is_empty() => g.set_gg_msg(m.into()),
            _ => {}
        }
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_server_emoji_remove, |ui, app, slug| {
        let sid = app.server.clone();
        let _ = app.update(|d, me| {
            if let Some(s) = d.servers.iter_mut().find(|s| s.id == sid && (s.owner_id == me || subnet_core::guild::can(s, me, subnet_core::guild::perm::MANAGE_SERVER))) {
                s.emojis.retain(|e| e.slug != slug.as_str());
            }
            Ok(())
        });
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_ap_open, |ui, app| {
        let g = ui.global::<Ui>();
        let recent = app.data().map(|d| d.settings.recent_avatars).unwrap_or_default();
        let imgs: Vec<slint::Image> = recent.iter().filter_map(|f| app.image(&Some(f.clone()))).collect();
        g.set_ap_recent(model(imgs));
        g.set_ap_suggest(model(avatar_ideas(&app).into_iter().map(SharedString::from).collect()));
        g.set_ap_busy(false);
        g.set_ap_shown(true);
    });
    on!(ui, app, on_ap_use_recent, |ui, app, i| {
        let recent = app.data().map(|d| d.settings.recent_avatars).unwrap_or_default();
        let Some(f) = recent.into_iter().filter(|f| app.image(&Some(f.clone())).is_some()).nth(i as usize) else { return };
        use_avatar(&ui, &mut app, f);
        ui.global::<Ui>().set_ap_shown(false);
    });
    on!(ui, app, on_ap_use_gif, |ui, app, url| {
        let g = ui.global::<Ui>();
        if g.get_ap_busy() {
            return;
        }
        g.set_ap_busy(true);
        let (w, url) = (ui.as_weak(), url.to_string());
        drop(app);
        std::thread::spawn(move || {
            let b = gifs::bytes(&url);
            let _ = slint::invoke_from_event_loop(move || {
                let (Some(ui), Some(a)) = (w.upgrade(), APP.with(|a| a.borrow().clone())) else { return };
                let Ok(mut app) = a.try_borrow_mut() else { return };
                let g = ui.global::<Ui>();
                g.set_ap_busy(false);
                let saved = b.ok_or_else(|| "offline".to_string()).and_then(|b| app.media.save(&b).map_err(|e| e.code().to_string()));
                match saved {
                    Ok(f) => {
                        use_avatar(&ui, &mut app, f);
                        g.set_ap_shown(false);
                    }
                    Err(_) => g.set_toast(tr("Das GIF konnte nicht geladen werden.").into()),
                }
            });
        });
    });
    on!(ui, app, on_draft_pick, |ui, app, which| {
        drop(app);
        let title = if which == "avatar" { tr("Profilbild wählen") } else { tr("Banner wählen") };
        pick_picture(&ui, title, move |ui, app, file| {
            let b = fs::read(&file).unwrap_or_default();
            draft_picture(ui, app, &which, b);
        });
    });
    // the profile card: pick a picture and keep it right away
    on!(ui, app, on_quick_pick, |ui, app, which| {
        drop(app);
        if which == "test" {
            pick_picture(&ui, tr("Profilbild wählen"), |ui, app, file| {
                let g = ui.global::<Ui>();
                let pic = match app.media.save(&fs::read(&file).unwrap_or_default()) {
                    Ok(name) => name,
                    Err(e) => {
                        g.set_toast(media_error(e.code()).into());
                        return;
                    }
                };
                let _ = app.update(|d, _| {
                    if let Some(f) = d.friends.iter_mut().find(|f| f.test) { f.avatar = Some(pic); }
                    Ok(())
                });
                refresh(ui, app);
                if let (true, Some(it)) = (g.get_card_open(), call_peer_item(app, social::TEST_ID)) {
                    g.set_card(it);
                }
            });
            return;
        }
        let title = if which == "avatar" { tr("Profilbild wählen") } else { tr("Banner wählen") };
        pick_picture(&ui, title, move |ui, app, file| {
            let g = ui.global::<Ui>();
            reset_draft(ui, app);
            draft_picture(ui, app, &which, fs::read(&file).unwrap_or_default());
            if g.get_d_media_dirty() {
                save_now(ui);
            }
        });
    });
    on!(ui, app, on_quick_paste, |ui, app, which| {
        let Some(bytes) = clipboard_picture() else {
            ui.global::<Ui>().set_toast(tr("In der Zwischenablage ist kein Bild.").into());
            return;
        };
        reset_draft(&ui, &mut app);
        draft_picture(&ui, &mut app, &which, bytes);
        if ui.global::<Ui>().get_d_media_dirty() {
            save_now(&ui);
        }
    });
    on!(ui, app, on_quick_clear, |ui, app, which| {
        reset_draft(&ui, &mut app);
        if which == "avatar" {
            app.draft_avatar = None;
        } else {
            app.draft_banner = None;
        }
        draft_pictures(&ui, &app);
        ui.global::<Ui>().set_d_media_dirty(true);
        save_now(&ui);
    });
    {
        let (w, a) = (ui.as_weak(), app.clone());
        ui.global::<Ui>().on_paste_pic(move || {
            let Some(ui) = w.upgrade() else { return false };
            let Ok(mut app) = a.try_borrow_mut() else { return false };
            let Some(bytes) = clipboard_picture() else { return false };
            let g = ui.global::<Ui>();
            if g.get_view() != "dm" || app.dm.is_empty() || groups::is_group(&app.dm) {
                g.set_toast(tr("Bilder kannst du bisher in Direktnachrichten schicken.").into());
                return true;
            }
            attach_picture(&ui, &app, bytes);
            true
        });
    }
    on!(ui, app, on_att_do, |ui, app, i, what, arg| {
        attached(&app, |list| {
            let i = i.max(0) as usize;
            let Some(x) = list.get_mut(i) else { return };
            match what.as_str() {
                "spoiler" => x.2 = !x.2,
                "name" if !arg.trim().is_empty() => x.1 = arg.trim().chars().take(80).collect(),
                "remove" => {
                    let _ = fs::remove_file(app.media.dir().join(&list.remove(i).0));
                }
                _ => {}
            }
        });
        show_attached(&ui, &app);
    });
    on!(ui, app, on_att_send, |ui, app| {
        for x in attached(&app, std::mem::take) {
            send_picture(&ui, &mut app, x);
        }
        show_attached(&ui, &app);
        refresh(&ui, &mut app);
        bump_scroll(&ui);
    });
    {
        let (w, a) = (ui.as_weak(), app.clone());
        ui.global::<Ui>().on_paste_draft(move |which| {
            let Some(ui) = w.upgrade() else { return false };
            let Ok(mut app) = a.try_borrow_mut() else { return false };
            let Some(bytes) = clipboard_picture() else { return false };
            draft_picture(&ui, &mut app, &which, bytes);
            true
        });
    }
    on!(ui, app, on_draft_clear, |ui, app, which| {
        let g = ui.global::<Ui>();
        if which == "avatar" {
            app.draft_avatar = None;
        } else {
            app.draft_banner = None;
        }
        draft_pictures(&ui, &app);
        g.set_d_media_dirty(true);
    });
    on!(ui, app, on_draft_reset, |ui, app| {
        reset_draft(&ui, &mut app);
    });
    on!(ui, app, on_save_profile, |ui, app| {
        let g = ui.global::<Ui>();
        let Some(id) = app.me.as_ref().map(|m| m.id.clone()) else { return };
        let name = g.get_d_name().to_string();
        if app.me.as_ref().map(|m| m.display_name != name).unwrap_or(false) {
            match app.accounts.update_display_name(&id, &name) {
                Ok(acc) => app.me = Some(acc),
                Err(e) => {
                    g.set_d_error(auth_error(e.code()).into());
                    return;
                }
            }
        }
        let (avatar, banner) = (still_if_needed(&app, app.draft_avatar.clone()), still_if_needed(&app, app.draft_banner.clone()));
        let look = userdata::Look {
            accent2: if g.get_d_grad() { hex(g.get_d_accent2()) } else { String::new() },
            font: g.get_d_font().to_string(),
            frame: g.get_d_frame().to_string(),
            plate: g.get_d_plate().to_string(),
            // name effects come with Fiber
            fx: if g.get_fiber_active() || g.get_fiber_lifetime() { g.get_d_fx().to_string() } else { String::new() },
            nc1: hex(g.get_d_nc1()),
            nc2: hex(g.get_d_nc2()),
            status: g.get_d_status().trim().chars().take(64).collect(),
            semoji: app.data().map(|d| d.profile.status_emoji.clone()).unwrap_or_default(),
            dname: app.data().map(|d| d.profile.look.dname).unwrap_or_default(),
            dfps: app.data().map(|d| d.profile.look.dfps).unwrap_or_default(),
        }
        .clean();
        let before = app.data().map(|d| (d.profile.avatar.clone(), d.profile.banner.clone())).unwrap_or_default();
        let (bio, status, accent) = (g.get_d_bio().trim().to_string(), g.get_d_status().trim().to_string(), hex(g.get_d_accent()));
        let pronouns = g.get_d_pronouns().trim().to_string();
        let games = |s: SharedString| s.split(',').map(|x| x.trim().chars().take(48).collect::<String>()).filter(|x| !x.is_empty()).take(8).collect::<Vec<_>>();
        let (fav, rotation, likes) = (g.get_d_fav_game().trim().chars().take(48).collect::<String>(), games(g.get_d_rotation()), games(g.get_d_likes()));
        let r = app.update(|d, _| {
            let mut p = d.profile.clone();
            p.fav_game = fav;
            p.rotation = rotation;
            p.likes = likes;
            p.pronouns = pronouns;
            p.bio = bio;
            p.status_text = status;
            p.accent_color = accent;
            // -1 until the server has it; the sync tries again when the upload fails
            if p.avatar != avatar { p.avatar_v = -1; }
            if p.banner != banner { p.banner_v = -1; }
            p.avatar = avatar;
            p.banner = banner;
            p.look = look;
            userdata::set_profile(d, p)
        });
        refresh(&ui, &mut app);
        match r {
            Ok(()) => {
                push_looks(&ui, &mut app, before);
                reset_draft(&ui, &mut app);
            }
            Err(e) => g.set_d_error(e.into()),
        }
    });

    on!(ui, app, on_gif_search, |ui, app, q| {
        let g = ui.global::<Ui>();
        g.set_gif_loading(true);
        g.set_gif_status("".into());
        g.set_gif_results(model(vec![]));
        let customer: String = app.me.as_ref().map(|m| m.id.chars().take(16).collect()).unwrap_or_default();
        let favs = app.data().map(|d| d.settings.gif_favorites).unwrap_or_default();
        let (w, q) = (ui.as_weak(), q.to_string());
        std::thread::spawn(move || {
            let r = gifs::search(&q, &customer);
            let _ = slint::invoke_from_event_loop(move || {
                let Some(ui) = w.upgrade() else { return };
                let g = ui.global::<Ui>();
                g.set_gif_loading(false);
                match r {
                    Ok(hits) if hits.is_empty() => g.set_gif_status(tr("Nichts gefunden. Versuch ein anderes Wort.").into()),
                    Ok(hits) => {
                        let items: Vec<GifItem> = hits.iter().map(|h| gif_item(&ui, &h.url, &h.preview, favs.contains(&h.url))).collect();
                        g.set_gif_results(model(items));
                    }
                    Err(e) => g.set_gif_status(
                        match e.as_str() {
                            "no_key" => tr("Die GIF-Suche wird gerade eingerichtet. Deine Favoriten gehen schon."),
                            "offline" => tr("Keine Verbindung. Prüf dein Internet und versuch es nochmal."),
                            _ => tr("Die Suche hat gerade nicht geklappt. Versuch es gleich nochmal."),
                        }
                        .into(),
                    ),
                }
            });
        });
    });
    on!(ui, app, on_emoji_search, |ui, app, q| {
        drop(app);
        let items: Vec<EmojiItem> = emoji::search(&q).into_iter().map(|(e, n)| EmojiItem { e: e.into(), name: n.into() }).collect();
        ui.global::<Ui>().set_emoji_results(ModelRc::new(VecModel::from(items)));
    });
    on!(ui, app, on_emoji_used, |ui, app, e| {
        let e = e.to_string();
        let _ = app.update(move |d, _| {
            let r = &mut d.settings.emoji_recent;
            r.retain(|x| *x != e);
            r.insert(0, e);
            r.truncate(27);
            Ok(())
        });
    });
    on!(ui, app, on_emoji_fav, |ui, app, e| {
        let e = e.to_string();
        let r = app.update(move |d, _| {
            let f = &mut d.settings.emoji_favorites;
            if f.contains(&e) {
                f.retain(|x| *x != e);
            } else {
                f.insert(0, e);
                f.truncate(36);
            }
            Ok(d.settings.clone())
        });
        if let Ok(s) = r {
            fill_emoji(&ui.global::<Ui>(), &s);
        }
    });
    on!(ui, app, on_sticker_send, |ui, app, id| {
        drop(app);
        if STICKERS.contains(&id.as_str()) {
            ui.global::<Ui>().invoke_send(format!("sticker:{id}").into());
        }
    });
    on!(ui, app, on_gift_buy, |ui, app| {
        let g = ui.global::<Ui>();
        let (plan, months, note, effect) = (g.get_gift_plan().to_string(), g.get_gift_months().max(1) as u32, g.get_gift_note().to_string(), g.get_gift_effect().to_string());
        let r = app.update(move |d, _| Ok(wallet::buy_gift(&mut d.wallet, &plan, months, &note, &effect)));
        match r {
            Ok(Ok(id)) => {
                g.set_gift_error("".into());
                g.set_gift_step(1);
                g.set_overlay("".into());
                drop(app);
                g.invoke_send(format!("gift:{id}").into());
            }
            Ok(Err(e)) => g.set_gift_error(crate::lang::say(format!("{e} Lade Guthaben auf oder löse einen Code ein.")).into()),
            Err(e) => g.set_gift_error(e.into()),
        }
    });
    // ------------------------------------------------------------ server settings
    {
        let g = ui.global::<Ui>();
        g.on_hex_color(|h| view::color(&h));
        let w = ui.as_weak();
        g.on_pipette(move || {
            let w = w.clone();
            std::thread::spawn(move || {
                if let Some(c) = pipette::pick() {
                    let _ = w.upgrade_in_event_loop(move |ui| {
                        let g = ui.global::<Ui>();
                        g.set_pipette_color(c);
                        g.set_pipette_n(g.get_pipette_n() + 1);
                    });
                }
            });
        });
        g.on_contains(|a, b| a.to_lowercase().contains(&b.to_lowercase()));
        g.on_member_has_role(|m, r, _| servers::SNAP.with(|c| c.borrow().0.get(m.as_str()).map(|l| l.iter().any(|x| x == r.as_str())).unwrap_or(false)));
        g.on_member_can(|m, k, _| servers::SNAP.with(|c| if k == "kick" { c.borrow().1.contains(m.as_str()) } else { c.borrow().2.contains(m.as_str()) }));
    }
    on!(ui, app, on_open_server_settings, |ui, app, id| {
        app.server = id.to_string();
        let sid = app.server.clone();
        let _ = app.update(|d, _| {
            if let Some(s) = d.servers.iter_mut().find(|s| s.id == sid) {
                subnet_core::guild::roles(s);
            }
            Ok(())
        });
        let g = ui.global::<Ui>();
        g.set_view("server".into());
        g.set_ss_tab("overview".into());
        g.set_role_sel("".into());
        g.set_overlay("server-settings".into());
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_pick_role, |ui, app, id| {
        ui.global::<Ui>().set_role_sel(id);
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_role_create, |ui, app| {
        let sid = app.server.clone();
        let id = app.update(|d, me| Ok(d.servers.iter_mut().find(|s| s.id == sid).map(|s| subnet_core::guild::create_role(s, me, tr("Neue Rolle"))))).ok().flatten();
        if let Some(id) = id {
            ui.global::<Ui>().set_role_sel(id.into());
        }
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_role_save, |ui, app, id, name, hex| {
        let sid = app.server.clone();
        let _ = app.update(|d, me| {
            if let Some(s) = d.servers.iter_mut().find(|s| s.id == sid) {
                if let Some(mut r) = s.roles.iter().find(|r| r.id == id.as_str()).cloned() {
                    r.name = name.to_string();
                    r.color = hex.to_string();
                    subnet_core::guild::update_role(s, me, r);
                }
            }
            Ok(())
        });
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_drop_channel, |ui, app, id, head, target, after| {
        let sid = app.server.clone();
        let (id, target) = (id.to_string(), target.to_string());
        let _ = app.update(|d, me| {
            let Some(s) = d.servers.iter_mut().find(|s| s.id == sid) else { return Ok(()) };
            if !subnet_core::guild::can(s, me, subnet_core::guild::perm::MANAGE_CHANNELS) {
                return Ok(());
            }
            let is_cat = |s: &userdata::Server, x: &str| s.categories.iter().any(|k| k.id == x);
            // the category a target row belongs to ("" = no category)
            let home = |s: &userdata::Server, x: &str| if is_cat(s, x) { x.to_string() } else { s.channels.iter().find(|c| c.id == x).map(|c| c.category.clone()).unwrap_or_default() };
            if head {
                // a category moves with everything inside it
                let Some(from) = s.categories.iter().position(|k| k.id == id) else { return Ok(()) };
                let k = s.categories.remove(from);
                let t = home(s, &target);
                let at = match s.categories.iter().position(|x| x.id == t) {
                    // on a category head: before or after it; on a channel: after its category
                    Some(i) if is_cat(s, &target) && !after => i,
                    Some(i) => i + 1,
                    None => 0,
                };
                s.categories.insert(at.min(s.categories.len()), k);
            } else {
                let Some(from) = s.channels.iter().position(|c| c.id == id) else { return Ok(()) };
                let mut ch = s.channels.remove(from);
                if is_cat(s, &target) {
                    if after {
                        // first channel of that category
                        ch.category = target.clone();
                        let at = s.channels.iter().position(|c| c.category == target).unwrap_or(s.channels.len());
                        s.channels.insert(at, ch);
                    } else {
                        // last channel of the category above it
                        let i = s.categories.iter().position(|k| k.id == target).unwrap_or(0);
                        let above = if i == 0 { String::new() } else { s.categories[i - 1].id.clone() };
                        ch.category = above.clone();
                        let at = s.channels.iter().rposition(|c| c.category == above).map(|p| p + 1).unwrap_or(s.channels.len());
                        s.channels.insert(at, ch);
                    }
                } else if let Some(t) = s.channels.iter().position(|c| c.id == target) {
                    ch.category = s.channels[t].category.clone();
                    // a channel dropped onto a pinned or favourite one keeps its own marks
                    s.channels.insert(if after { t + 1 } else { t }, ch);
                } else {
                    s.channels.insert(from.min(s.channels.len()), ch);
                }
            }
            Ok(())
        });
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_set_view_as, |ui, app, role| {
        let sid = app.server.clone();
        let role = role.to_string();
        // the role chooser hands over a name
        let id = app.data().and_then(|d| d.servers.iter().find(|s| s.id == sid).and_then(|s| s.roles.iter().find(|r| r.id == role || r.name == role).map(|r| r.id.clone())));
        VIEW_AS.with(|v| *v.borrow_mut() = if role.is_empty() { None } else { id.map(|r| (sid.clone(), r)) });
        if !role.is_empty() {
            ui.global::<Ui>().set_overlay("".into());
            ui.global::<Ui>().set_view("server".into());
        }
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_role_flag, |ui, app, id, flag, on| {
        let sid = app.server.clone();
        let _ = app.update(|d, me| {
            if let Some(s) = d.servers.iter_mut().find(|s| s.id == sid) {
                if let Some(mut r) = s.roles.iter().find(|r| r.id == id.as_str()).cloned() {
                    if flag.as_str() == "hoist" { r.hoist = on; } else { r.mentionable = on; }
                    subnet_core::guild::update_role(s, me, r);
                }
            }
            Ok(())
        });
        refresh(&ui, &mut app);
    });
    {
        // searching Steam for games: the newest search wins
        thread_local!(static SEARCH: std::cell::Cell<u32> = const { std::cell::Cell::new(0) });
        let w = ui.as_weak();
        ui.global::<Ui>().on_game_search(move |term| {
            let Some(ui) = w.upgrade() else { return };
            let n = SEARCH.with(|s| { s.set(s.get() + 1); s.get() });
            let term = term.trim().to_string();
            let g = ui.global::<Ui>();
            if term.chars().count() < 2 {
                g.set_game_results(model(Vec::new()));
                g.set_game_searching(false);
                return;
            }
            g.set_game_searching(true);
            let w = w.clone();
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(300));
                let latest = move |w: &slint::Weak<AppWindow>, f: Box<dyn FnOnce(&AppWindow) + Send>| {
                    let _ = w.upgrade_in_event_loop(move |ui| if SEARCH.with(|s| s.get()) == n { f(&ui) });
                };
                let hits = gameart::search(&term);
                let names: Vec<String> = hits.iter().map(|h| h.1.clone()).collect();
                let first = names.clone();
                latest(&w, Box::new(move |ui| {
                    let g = ui.global::<Ui>();
                    g.set_game_results(model(first.iter().map(|n| GamePick { name: n.into(), ..Default::default() }).collect()));
                    g.set_game_searching(false);
                    board_picks(ui);
                }));
                // then each game's store picture
                for (id, name) in &hits {
                    gameart::keep(name, *id);
                }
                latest(&w, Box::new(move |ui| {
                    for n in &names {
                        gameart::forget(n);
                    }
                    board_picks(ui);
                }));
            });
        });
        let w = ui.as_weak();
        ui.global::<Ui>().on_game_do(move |what, name| {
            let Some(ui) = w.upgrade() else { return };
            let g = ui.global::<Ui>();
            let name = name.trim().to_string();
            let (mut fav, mut rot, mut liked) = (g.get_d_fav_game().to_string(), game_list(&g.get_d_rotation()), game_list(&g.get_d_likes()));
            let has = |l: &[String]| l.iter().any(|x| x.eq_ignore_ascii_case(&name));
            match what.as_str() {
                "add" if !has(&liked) && liked.len() < 8 => liked.push(name.clone()),
                "remove" => {
                    liked.retain(|x| !x.eq_ignore_ascii_case(&name));
                    rot.retain(|x| !x.eq_ignore_ascii_case(&name));
                    if fav.eq_ignore_ascii_case(&name) { fav.clear(); }
                }
                "fav" => {
                    fav = if fav.eq_ignore_ascii_case(&name) { String::new() } else { name.clone() };
                    if !has(&liked) && liked.len() < 8 { liked.push(name.clone()); }
                }
                "rot" => {
                    if has(&rot) { rot.retain(|x| !x.eq_ignore_ascii_case(&name)); } else if rot.len() < 8 { rot.push(name.clone()); }
                    if !has(&liked) && liked.len() < 8 { liked.push(name.clone()); }
                }
                _ => {}
            }
            g.set_d_fav_game(fav.into());
            g.set_d_rotation(rot.join(", ").into());
            g.set_d_likes(liked.join(", ").into());
            board_picks(&ui);
        });
    }
    ui.global::<Ui>().on_color_hex(|c| {
        let c = c.to_argb_u8();
        format!("#{:02x}{:02x}{:02x}", c.red, c.green, c.blue).into()
    });
    on!(ui, app, on_role_perm, |ui, app, id, bit, on| {
        let sid = app.server.clone();
        let _ = app.update(|d, me| {
            if let Some(s) = d.servers.iter_mut().find(|s| s.id == sid) {
                if let Some(mut r) = s.roles.iter().find(|r| r.id == id.as_str()).cloned() {
                    if on {
                        r.perms |= bit as u64;
                    } else {
                        r.perms &= !(bit as u64);
                    }
                    subnet_core::guild::update_role(s, me, r);
                }
            }
            Ok(())
        });
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_role_move, |ui, app, id, dir| {
        let sid = app.server.clone();
        let _ = app.update(|d, _| {
            if let Some(s) = d.servers.iter_mut().find(|s| s.id == sid) {
                subnet_core::guild::move_role(s, &id, dir);
            }
            Ok(())
        });
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_role_delete, |ui, app, id| {
        let sid = app.server.clone();
        let _ = app.update(|d, me| Ok(d.servers.iter_mut().find(|s| s.id == sid).map(|s| subnet_core::guild::delete_role(s, me, &id))));
        ui.global::<Ui>().set_role_sel("".into());
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_member_role, |ui, app, member, role| {
        let sid = app.server.clone();
        let Some(me) = app.me.clone() else { return };
        let _ = app.update(|d, me_id| {
            let dc = d.clone();
            if let Some(s) = d.servers.iter_mut().find(|s| s.id == sid) {
                let name = servers::name_of(s, &dc, &me, &member);
                subnet_core::guild::toggle_member_role(s, me_id, &member, &role, &name);
            }
            Ok(())
        });
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_unban, |ui, app, id| {
        let sid = app.server.clone();
        let _ = app.update(|d, me| {
            if let Some(s) = d.servers.iter_mut().find(|s| s.id == sid) {
                subnet_core::guild::unban(s, me, &id);
            }
            Ok(())
        });
        if app.data().map_or(false, |d| d.servers.iter().any(|s| s.id == sid && s.net)) {
            guildsync::act(&ui, &app, &sid, serde_json::json!({ "action": "unban", "target": id.as_str() }), "");
        }
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_mod_do, |ui, app, reason| {
        let g = ui.global::<Ui>();
        let (kind, target, name) = (g.get_mod_kind().to_string(), g.get_mod_target().to_string(), g.get_mod_name().to_string());
        let sid = app.server.clone();
        let r: Result<(), String> = if kind == "channel" {
            let ch = g.get_cs_id().to_string();
            let res = app.update(|d, _| userdata::delete_channel(d, &sid, &ch));
            if app.channel == ch {
                app.channel.clear();
            }
            g.set_cs_open(false);
            res
        } else {
            app.update(|d, me| {
                let Some(s) = d.servers.iter_mut().find(|s| s.id == sid) else { return Ok(Err(tr("Server nicht gefunden."))) };
                Ok(match kind.as_str() {
                    "kick" => subnet_core::guild::kick(s, me, &target, &name, &reason),
                    "ban" => subnet_core::guild::ban(s, me, &target, &name, &reason),
                    _ => subnet_core::guild::transfer(s, me, &target, &name),
                })
            })
            .and_then(|r| r.map_err(|e| e.to_string()))
        };
        if r.is_ok() && kind != "channel" && app.data().map_or(false, |d| d.servers.iter().any(|s| s.id == sid && s.net)) {
            guildsync::act(&ui, &app, &sid, serde_json::json!({ "action": kind.as_str(), "target": target.as_str(), "reason": reason.as_str() }), "");
        }
        match r {
            Ok(()) => {
                g.set_mod_kind("".into());
                g.set_toast(
                    match kind.as_str() {
                        "kick" => crate::lang::say(format!("{name} wurde gekickt.")),
                        "ban" => crate::lang::say(format!("{name} wurde gebannt.")),
                        "owner" => crate::lang::say(format!("{name} ist jetzt Inhaber.")),
                        _ => tr("Kanal gelöscht.").to_string(),
                    }
                    .into(),
                );
            }
            Err(e) => g.set_mod_error(e.into()),
        }
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_open_channel_settings, |ui, app, id| {
        let Some(d) = app.data() else { return };
        if servers::load_channel(&ui, &d, &app.server, &id) {
            let g = ui.global::<Ui>();
            g.set_cs_tab("overview".into());
            g.set_cs_target("everyone".into());
            g.set_cs_open(true);
            refresh(&ui, &mut app);
        }
    });
    on!(ui, app, on_cs_save, |ui, app| {
        let g = ui.global::<Ui>();
        let sid = app.server.clone();
        let id = g.get_cs_id().to_string();
        let ch = (
            g.get_cs_name().to_string(),
            g.get_cs_topic().to_string(),
            g.get_cs_slow().max(0) as u32,
            g.get_cs_vis().to_string(),
            g.get_cs_bitrate().clamp(8, 96) as u32,
            g.get_cs_video().to_string(),
            g.get_cs_limit().clamp(0, 99) as u32,
            g.get_cs_region().to_string(),
        );
        let _ = app.update(|d, me| {
            if let Some(s) = d.servers.iter_mut().find(|s| s.id == sid) {
                if let Some(mut c) = s.channels.iter().find(|c| c.id == id).cloned() {
                    let mut name = ch.0.clone();
                    if c.kind == ChannelKind::Text {
                        name = name.to_lowercase().replace(' ', "-");
                    }
                    c.name = name;
                    c.topic = ch.1.chars().take(200).collect();
                    c.slowmode = ch.2;
                    c.visibility = ch.3.clone();
                    c.bitrate = ch.4;
                    c.video = ch.5.clone();
                    c.user_limit = ch.6;
                    c.region = ch.7.clone();
                    subnet_core::guild::edit_channel(s, me, c);
                }
            }
            Ok(())
        });
        g.set_toast(tr("Kanal gespeichert.").into());
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_cs_pick_target, |ui, app, id| {
        ui.global::<Ui>().set_cs_target(id);
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_cs_override, |ui, app, bit, state| {
        let g = ui.global::<Ui>();
        let (sid, ch, target) = (app.server.clone(), g.get_cs_id().to_string(), g.get_cs_target().to_string());
        let _ = app.update(|d, me| {
            if let Some(s) = d.servers.iter_mut().find(|s| s.id == sid) {
                subnet_core::guild::set_override(s, me, &ch, &target, bit as u64, state);
            }
            Ok(())
        });
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_cs_set_private, |ui, app, on| {
        let g = ui.global::<Ui>();
        let (sid, ch) = (app.server.clone(), g.get_cs_id().to_string());
        let _ = app.update(|d, me| {
            if let Some(s) = d.servers.iter_mut().find(|s| s.id == sid) {
                if let Some(mut c) = s.channels.iter().find(|c| c.id == ch).cloned() {
                    c.private = on;
                    subnet_core::guild::edit_channel(s, me, c);
                }
            }
            Ok(())
        });
        refresh(&ui, &mut app);
    });
    // ------------------------------------------------------------ second account
    on!(ui, app, on_switch_account, |ui, app, id| {
        let Some(me) = app.me.clone() else { return };
        let Some(d) = app.data() else { return };
        // only between the two linked accounts, and not into a locked one
        let main_id = d.main.clone().unwrap_or_else(|| me.id.clone());
        let Ok(main) = app.data.load(&main_id) else { return };
        let linked = id.as_str() == main_id || main.second.as_deref() == Some(id.as_str());
        let saved = net::token(&app.dir, &id).is_some();
        if linked && id.as_str() != main_id && subnet_core::multi::locked(&main) {
            return;
        }
        if !linked && !saved {
            return;
        }
        let Ok(acc) = app.accounts.get(&id) else { return };
        switch_to(&ui, &mut app, acc);
    });
    // ---------------------------------------------------------------- badge order
    on!(ui, app, on_move_badge, |ui, app, from, to| {
        let mut keys: Vec<String> = ui.global::<Ui>().get_badge_arrange().iter().map(|b| badge_key(&b)).collect();
        let (from, to) = (from.max(0) as usize, to.max(0) as usize);
        if from >= keys.len() || to >= keys.len() || from == to { return };
        let k = keys.remove(from);
        keys.insert(to, k);
        let _ = app.update(move |d, _| { d.profile.badge_order = keys; Ok(()) });
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_toggle_badge, |ui, app, i| {
        let Some(b) = ui.global::<Ui>().get_badge_arrange().row_data(i.max(0) as usize) else { return };
        let key = badge_key(&b);
        let _ = app.update(move |d, _| {
            if d.profile.badge_hidden.contains(&key) { d.profile.badge_hidden.retain(|k| *k != key); } else { d.profile.badge_hidden.push(key); }
            Ok(())
        });
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_reset_badge_order, |ui, app| {
        let _ = app.update(|d, _| { d.profile.badge_order.clear(); Ok(()) });
        refresh(&ui, &mut app);
    });
    mate::install(&ui);
    on!(ui, app, on_quick_login, |ui, app, id| {
        if net::token(&app.dir, &id).is_none() { return };
        let Ok(acc) = app.accounts.get(&id) else { return };
        switch_to(&ui, &mut app, acc);
    });
    on!(ui, app, on_forget_saved, |ui, app, id| {
        if app.me.as_ref().is_some_and(|m| m.id == id.as_str()) { return };
        net::forget_token(&app.dir, &id);
        refresh(&ui, &mut app);
        if let (Some(me), Some(d)) = (app.me.clone(), app.data()) { fill_accounts(&ui, &app, &me, &d); }
    });
    on!(ui, app, on_add_other_account, |ui, app| {
        // the sign-in of this account stays saved, so it comes back with one click
        if let Some(me) = &app.me {
            live::leave(&app.dir, &me.id);
        }
        drop(app);
        let g = ui.global::<Ui>();
        g.set_overlay("".into());
        g.invoke_sign_out();
    });
    on!(ui, app, on_add_second, |ui, app, user, name, pass| {
        let g = ui.global::<Ui>();
        let Some(d) = app.data() else { return };
        if let Err(e) = subnet_core::multi::can_add(&d) {
            g.set_acc_error(e.into());
            return;
        }
        let user = user.trim().to_lowercase();
        if user.chars().count() < 3 {
            g.set_acc_error(tr("Der Benutzername braucht mindestens 3 Zeichen.").into());
            return;
        }
        let display = if name.trim().is_empty() { user.clone() } else { name.trim().to_string() };
        let pass = pass.to_string();
        g.set_acc_error("".into());
        g.set_acc_busy(true);
        let w = ui.as_weak();
        let id = subnet_core::account::new_id();
        // the second account is a real SUBNET account, so friends, calls and
        // everything else work for it just like for the main one
        let dir = app.dir.clone();
        std::thread::spawn(move || {
            let r = net::register(&id, &user, &display, "", "", &pass, true);
            if let Ok((acc, tok)) = &r {
                let _ = history::unlock(&dir, &acc.id, tok, Some(&pass));
            }
            let _ = slint::invoke_from_event_loop(move || {
                let Some(ui) = w.upgrade() else { return };
                let g = ui.global::<Ui>();
                g.set_acc_busy(false);
                let Some(a) = APP.with(|a| a.borrow().clone()) else { return };
                let mut app = a.borrow_mut();
                let Some(me) = app.me.clone() else { return };
                let acc = match r {
                    Ok((acc, tok)) => match app.accounts.mirror(&acc, &pass) {
                        Ok(acc) => {
                            net::save_token(&app.dir, &acc.id, &tok);
                            acc
                        }
                        Err(e) => return g.set_acc_error(auth_error(e.code()).into()),
                    },
                    Err(net::NetError::Said(_, msg)) => return g.set_acc_error(msg.into()),
                    Err(net::NetError::Offline) => match app.accounts.create(&user, &display, &pass) {
                        Ok(a) => a,
                        Err(e) => return g.set_acc_error(auth_error(e.code()).into()),
                    },
                };
                let Some(d) = app.data() else { return };
                let mut mine = d.clone();
                let mut second = app.data.load(&acc.id).unwrap_or_default();
                subnet_core::multi::link(&mut mine, &me.id, &mut second, &acc.id);
                let _ = app.data.update(&me.id, |x| {
                    x.second = mine.second.clone();
                    Ok(())
                });
                let _ = app.data.update(&acc.id, |x| {
                    *x = second.clone();
                    Ok(())
                });
                let remember = app.session.get().is_some();
                g.set_overlay("".into());
                g.set_view("home".into());
                sign_in(&ui, &mut app, acc, remember);
                g.set_toast(tr("Zweitkonto erstellt. Guthaben und Aufgaben teilt es mit deinem Hauptkonto.").into());
            });
        });
    });
    on!(ui, app, on_merge_second, |ui, app| {
        let Some(me) = app.me.clone() else { return };
        let Some(d) = app.data() else { return };
        let main_id = d.main.clone().unwrap_or_else(|| me.id.clone());
        let Ok(mut main) = app.data.load(&main_id) else { return };
        let Some(second_id) = main.second.clone() else { return };
        let Ok(mut second) = app.data.load(&second_id) else { return };
        subnet_core::multi::merge(&mut main, &mut second);
        let _ = app.data.update(&main_id, |x| {
            *x = main.clone();
            Ok(())
        });
        let _ = app.data.update(&second_id, |x| {
            *x = second.clone();
            Ok(())
        });
        if me.id != main_id {
            if let Ok(acc) = app.accounts.get(&main_id) {
                app.me = Some(acc);
                if app.session.get().is_some() {
                    let _ = app.session.set(&main_id);
                }
                app.load_read();
            }
        }
        let g = ui.global::<Ui>();
        g.set_toast(tr("Konten zusammengeführt. Alles liegt jetzt in deinem Hauptkonto.").into());
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_open_card, |ui, app, id, x, y| {
        let Some(me) = app.me.clone() else { return };
        let Some(data) = app.data() else { return };
        let item = if id.as_str() == me.id {
            let owner = data.servers.iter().find(|s| s.id == app.server).is_some_and(|s| s.owner_id == me.id);
            Some(friends::me_item(&app, &me, &data, owner, ui.global::<Ui>().get_profile_badges()))
        } else {
            data.friends.iter().find(|f| f.id == id.as_str() && f.state == "friend").map(|f| friends::item(&app, f, &data, &[]))
                .or_else(|| ui.global::<Ui>().get_members().iter().find(|m| m.state == "member" && m.id == id))
                .or_else(|| HOLDERS.with(|h| h.borrow().iter().find(|(_, f)| f.id == id.as_str()).map(|(_, f)| friends::item(&app, f, &data, &[]))))
                .or_else(|| ui.global::<Ui>().get_members().iter().find(|m| m.id == id))
        };
        let g = ui.global::<Ui>();
        let here = (g.get_view() == "server").then(|| data.servers.iter().find(|s| s.id == app.server)).flatten().filter(|s| s.owner_id == id.as_str() || s.members.iter().any(|m| m == id.as_str()));
        g.set_card_roles(model(here.map(|s| card_roles(s, &id)).unwrap_or_default()));
        g.set_friend_msg("".into());
        if let Some(it) = item {
            // a profile someone opens is fetched fresh
            if it.state == "member" {
                people::soon(&ui);
            }
            g.set_card(it);
            g.set_card_x(x);
            g.set_card_y(y);
            g.set_card_open(true);
        }
    });
    on!(ui, app, on_open_profile, |ui, app, id| {
        let Some(me) = app.me.clone() else { return };
        let Some(data) = app.data() else { return };
        let id = id.to_string();
        let g = ui.global::<Ui>();
        let (item, log, kinds) = if id == me.id {
            (friends::me_item(&app, &me, &data, false, g.get_profile_badges()), data.activity_log.clone(), data.settings.clone())
        } else {
            let other = people::other(&id);
            let other = other.or_else(|| HOLDERS.with(|h| h.borrow().iter().find(|(_, f)| f.id == id).map(|(_, f)| f.clone())));
            let Some(f) = data.friends.iter().find(|f| f.id == id && f.state == "friend").or(other.as_ref()) else { return };
            // their history only when they are on this PC and share it
            let (log, theirs) = app.data.load(&id).ok().filter(|t| t.settings.show_history).map(|t| (t.activity_log, t.settings)).unwrap_or_default();
            let known = g.get_members().iter().find(|m| m.state == "member" && m.id == id.as_str());
            (match known { Some(k) => member_item(&app, f, &data, k), None => friends::item(&app, f, &data, &[]) }, log, theirs)
        };
        g.set_pv_history(model(history_items(&log, &kinds)));
        let servers: Vec<AccItem> = if id == me.id {
            Vec::new()
        } else {
            data.servers
                .iter()
                .filter(|s| s.members.iter().any(|m| *m == id) || s.owner_id == id)
                .map(|s| {
                    let pic = app.image(&s.icon);
                    AccItem { id: s.id.clone().into(), name: s.name.clone().into(), initials: view::initials(&s.name).into(), accent: view::color(if s.color.is_empty() { "#6f63d9" } else { &s.color }), has_img: pic.is_some(), img: pic.unwrap_or_default(), username: format!("{} Mitglieder", s.members.len().max(1)).into(), ..Default::default() }
                })
                .collect()
        };
        g.set_pv_servers(model(servers));
        g.set_pv_mutual(model(Vec::new()));
        g.set_pv(item);
        g.set_pv_tab("board".into());
        g.set_card_open(false);
        g.set_pv_open(true);
        // friends you share come from the SUBNET server
        let token = net::token(&app.dir, &me.id);
        g.set_pv_mutual_busy(id != me.id && token.is_some());
        if let (Some(token), false) = (token, id == me.id) {
            let w = ui.as_weak();
            std::thread::spawn(move || {
                let r = net::mutual(&token, &id).unwrap_or_default();
                let _ = slint::invoke_from_event_loop(move || {
                    let (Some(ui), Some(a)) = (w.upgrade(), APP.with(|a| a.borrow().clone())) else { return };
                    let app = a.borrow();
                    let g = ui.global::<Ui>();
                    if g.get_pv().id.as_str() != id {
                        return;
                    }
                    let d = app.data();
                    let list: Vec<AccItem> = r
                        .into_iter()
                        .map(|(fid, name, username, accent)| {
                            let local = d.as_ref().and_then(|d| d.friends.iter().find(|f| f.id == fid).cloned());
                            let pic = local.as_ref().and_then(|f| app.image(&f.avatar));
                            let name = local.as_ref().map(|f| f.shown_name().to_string()).unwrap_or(name);
                            AccItem { id: fid.into(), initials: view::initials(&name).into(), name: name.into(), username: username.into(), accent: view::color(if accent.is_empty() { "#6f63d9" } else { &accent }), has_img: pic.is_some(), img: pic.unwrap_or_default(), ..Default::default() }
                        })
                        .collect();
                    g.set_pv_mutual(model(list));
                    g.set_pv_mutual_busy(false);
                });
            });
        }
    });
    on!(ui, app, on_clear_history, |ui, app| {
        let _ = app.update(|d, _| { d.activity_log.clear(); Ok(()) });
        ui.global::<Ui>().set_toast(tr("Verlauf gelöscht").into());
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_open_dm, |ui, app, id| {
        app.dm = id.to_string();
        let g = ui.global::<Ui>();
        g.set_dm_typing(false);
        g.set_view("dm".into());
        refresh(&ui, &mut app);
        bump_scroll(&ui);
    });
    on!(ui, app, on_add_friend, |ui, app, text| {
        let g = ui.global::<Ui>();
        let raw = text.trim().to_string();
        let say = |ok: bool, m: &str| {
            g.set_friend_ok(ok);
            g.set_friend_msg(m.into());
        };
        if raw.trim_start_matches('@').chars().count() < 3 {
            return say(false, tr("Benutzernamen haben mindestens drei Zeichen."));
        }
        let Some(me) = app.me.clone() else { return };
        let token = net::token(&app.dir, &me_id_of(&app));
        if let (None, Some(token)) = (find_account(&app, &raw), token) {
            let name = raw.trim_start_matches('@').to_lowercase();
            say(true, tr("Anfrage wird gesendet …"));
            let w = ui.as_weak();
            std::thread::spawn(move || {
                let r = net::add_friend(&token, &name);
                let _ = slint::invoke_from_event_loop(move || {
                    let Some(ui) = w.upgrade() else { return };
                    let g = ui.global::<Ui>();
                    match r {
                        Ok(state) => {
                            g.set_friend_ok(true);
                            g.set_friend_msg(if state == "friends" { crate::lang::say(format!("Ihr seid jetzt befreundet: @{name}.")) } else { crate::lang::say(format!("Anfrage an @{name} gesendet.")) }.into());
                            sync_friends(&ui);
                        }
                        Err(net::NetError::Said(_, m)) => { g.set_friend_ok(false); g.set_friend_msg(m.into()); }
                        Err(net::NetError::Offline) => { g.set_friend_ok(false); g.set_friend_msg(tr("Der SUBNET-Server ist gerade nicht erreichbar.").into()); }
                    }
                });
            });
            return;
        }
        let Some(acc) = find_account(&app, &raw) else {
            let looks_like_id = raw.len() == 19 && raw.split('-').count() == 4;
            return say(
                false,
                &if looks_like_id {
                    tr("Diese SUBNET-ID gibt es auf diesem PC nicht. Anfragen an andere Geräte kommen mit dem Netzwerk-Update.").to_string()
                } else {
                    crate::lang::say(format!("Niemand mit dem Benutzernamen „{}“ auf diesem PC. Anfragen an andere Geräte kommen mit dem Netzwerk-Update.", raw.trim_start_matches('@')))
                },
            );
        };
        if acc.id == me.id {
            return say(false, tr("Das bist du selbst."));
        }
        let current = app.data().and_then(|d| social::friend(&d, &acc.id).map(|f| f.state.clone()));
        match current.as_deref() {
            Some("friend") => return say(false, &crate::lang::say(format!("Du bist mit {} schon befreundet.", acc.display_name))),
            Some("out") => return say(false, tr("Die Anfrage ist schon unterwegs.")),
            Some("blocked") => return say(false, tr("Du hast diese Person blockiert. Heb die Blockierung zuerst auf.")),
            Some("in") => {
                let id = acc.id.clone();
                let _ = app.update(|d, _| Ok(social::set_state(d, &id, "friend")));
                let mid = me.id.clone();
                let _ = app.data.update(&acc.id, |d| Ok(social::set_state(d, &mid, "friend")));
                say(true, &crate::lang::say(format!("Ihr seid jetzt befreundet: {}.", acc.display_name)));
            }
            _ => {
                let mine = friend_of(&acc, "out");
                let _ = app.update(|d, _| {
                    social::upsert(d, mine);
                    Ok(())
                });
                let theirs = friend_of(&me, "in");
                let _ = app.data.update(&acc.id, |d| {
                    social::upsert(d, theirs);
                    Ok(())
                });
                say(true, &crate::lang::say(format!("Anfrage an {} gesendet.", acc.display_name)));
            }
        }
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_friend_action, |ui, app, id, action| {
        let Some(me) = app.me.clone() else { return };
        let id = id.to_string();
        let local = !friends::is_test(&id) && app.accounts.get(&id).is_ok();
        if let Some(token) = net::token(&app.dir, &me.id).filter(|_| !friends::is_test(&id)) {
            let uname = app.data().and_then(|d| social::friend(&d, &id).map(|f| f.username.clone())).unwrap_or_default();
            let (act, fid) = (action.to_string(), id.clone());
            std::thread::spawn(move || {
                let _ = if act == "accept" { net::add_friend(&token, &uname).map(|_| ()) } else { net::remove_friend(&token, &fid) };
            });
        }
        let (mine, theirs): (&str, &str) = match action.as_str() {
            "accept" => ("friend", "friend"),
            "block" => ("blocked", "remove"),
            _ => ("remove", "remove"),
        };
        let i2 = id.clone();
        let _ = app.update(move |d, _| {
            if mine == "remove" {
                social::remove(d, &i2);
            } else {
                social::set_state(d, &i2, mine);
            }
            Ok(())
        });
        if local {
            let mid = me.id.clone();
            let _ = app.data.update(&id, move |d| {
                if theirs == "remove" {
                    d.friends.retain(|f| f.id != mid);
                } else {
                    social::set_state(d, &mid, theirs);
                }
                Ok(())
            });
        }
        if app.dm == id && mine != "friend" {
            app.dm.clear();
        }
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_msg_action, |ui, app, id, action, arg| {
        let (id, action, arg) = (id.to_string(), action.to_string(), arg.to_string());
        let g = ui.global::<Ui>();
        let Some(m) = app.data().and_then(|d| d.dms.iter().find(|m| m.id == id).cloned().or_else(|| d.servers.iter().flat_map(|s| s.messages.iter()).find(|m| m.id == id).cloned())) else { return };
        match action.as_str() {
            "bookmark" => {
                let mut on = false;
                let _ = app.update(|d, _| {
                    if let Some(i) = d.bookmarks.iter().position(|b| *b == id) { d.bookmarks.remove(i); } else { d.bookmarks.push(id.clone()); on = true; }
                    Ok(())
                });
                g.set_toast(if on { tr("Lesezeichen gesetzt") } else { tr("Lesezeichen entfernt") }.into());
            }
            "remind" => {
                let mins = arg.parse::<u64>().unwrap_or(60);
                let at = subnet_core::account::now_secs() + mins * 60;
                let _ = app.update(|d, _| { d.reminders.push((id.clone(), m.channel_id.clone(), at)); Ok(()) });
                g.set_toast(crate::lang::say(format!("Erinnerung um {} gestellt", stamp_label(at))).into());
            }
            "unread" => {
                let key = if app.dm.is_empty() { m.channel_id.clone() } else { format!("dm:{}", app.dm) };
                app.set_read(&key, m.created_at.saturating_sub(1));
                g.set_view("home".into());
                app.dm.clear();
                g.set_toast(tr("Ab hier als ungelesen markiert").into());
            }
            "link" => {
                g.invoke_copy(format!("subnet://nachricht/{}/{}", m.channel_id, m.id).into());
                g.set_toast(tr("Nachrichtenlink kopiert").into());
            }
            "speak" => speak(&m.content),
            "forward" => {
                let peer = arg.clone();
                let sent = app.update(|d, me_id| Ok(social::push_dm(d, &peer, me_id, &m.content)));
                if let Ok(Some(x)) = sent {
                    send_event(&ui, &app, &peer, serde_json::json!({ "k": "msg", "id": x.id, "t": x.content, "ts": x.created_at }));
                    let name = app.data().and_then(|d| social::friend(&d, &peer).map(|f| f.shown_name().to_string())).unwrap_or_default();
                    g.set_toast(crate::lang::say(format!("An {name} weitergeleitet")).into());
                }
            }
            _ => {}
        }
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_dm_action, |ui, app, id, action, text| {
        let (id, action, text) = (id.to_string(), action.to_string(), text.to_string());
        let g = ui.global::<Ui>();
        if action == "read" {
            if let Some(t) = app.data().and_then(|d| d.dms.iter().filter(|m| m.channel_id == id).map(|m| m.created_at).max()) {
                app.mark_read(&format!("dm:{id}"), t);
            }
            refresh(&ui, &mut app);
            return;
        }
        let now = subnet_core::account::now_secs();
        let msg = match action.as_str() {
            "pin" => "", "close" => tr("Direktnachricht geschlossen"), "note" => tr("Notiz gespeichert"), "nick" => tr("Nickname gespeichert"),
            "ignore" => tr("Ignoriert. Du bekommst keine Hinweise mehr."), "unignore" => tr("Wird nicht mehr ignoriert"),
            "unmute" => tr("Stummschaltung aufgehoben"), _ => tr("Stummgeschaltet"),
        };
        let _ = app.update(|d, _| {
            if let Some(f) = d.friends.iter_mut().find(|f| f.id == id) {
                match action.as_str() {
                    "pin" => f.pinned = !f.pinned,
                    "close" => { f.closed_at = now; f.pinned = false; }
                    "note" => f.note = text.chars().take(256).collect(),
                    "nick" => f.nickname = text.trim().chars().take(32).collect(),
                    "ignore" => f.ignored = true,
                    "unignore" => f.ignored = false,
                    "unmute" => f.muted_until = 0,
                    // mute for so many minutes, 0 for until turned back on
                    "mute" => f.muted_until = match text.parse::<u64>().unwrap_or(0) { 0 => u64::MAX, m => now + m * 60 },
                    _ => {}
                }
            }
            Ok(())
        });
        if (action == "close" || action == "ignore") && app.dm == id {
            app.dm.clear();
            g.set_view("home".into());
        }
        if !msg.is_empty() {
            g.set_toast(msg.into());
        }
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_invite_member, |ui, app, id| {
        let (server, id) = (app.server.clone(), id.to_string());
        let _ = app.update(|d, _| {
            if let Some(s) = d.servers.iter_mut().find(|s| s.id == server) {
                if !s.members.contains(&id) {
                    s.members.push(id);
                }
            }
            Ok(())
        });
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_send_credit, |ui, app, cents| {
        let g = ui.global::<Ui>();
        let peer = app.dm.clone();
        let Some(d) = app.data() else { return };
        if let Some(why) = social::send_block(&d, &peer, g.get_id_verified()) {
            g.set_send_error(why.into());
            return;
        }
        if friends::is_test(&peer) {
            g.set_send_error(tr("Der Testfreund kann kein Guthaben annehmen.").into());
            return;
        }
        let cents = cents as i64;
        if cents <= 0 || cents > 100_000 {
            g.set_send_error(tr("Du kannst zwischen 0,01 € und 1.000 € senden.").into());
            return;
        }
        // at least 4 % fee, rounded up, paid by the sender
        let fee = ((cents * 4 + 99) / 100).max(1);
        if d.wallet.balance_cents < cents + fee {
            g.set_send_error(tr("Dein SUBNET Guthaben reicht dafür nicht, die Gebühr eingerechnet.").into());
            return;
        }
        let Some(me) = app.me.clone() else { return };
        let name = social::friend(&d, &peer).map(|f| f.display_name.clone()).unwrap_or_default();
        let _ = app.update(|d, _| {
            d.wallet.balance_cents -= cents + fee;
            d.wallet.log("send", &crate::lang::say(format!("An {name} gesendet")), -cents);
            d.wallet.log("fee", tr("Gebühr fürs Senden"), -fee);
            Ok(())
        });
        let _ = app.data.update(&peer, |d| {
            d.wallet.balance_cents += cents;
            d.wallet.log("receive", &crate::lang::say(format!("Von {} bekommen", me.display_name)), cents);
            Ok(())
        });
        g.set_send_error("".into());
        g.set_send_ok(crate::lang::say(format!("{},{:02} € an {name} gesendet.", cents / 100, cents % 100)).into());
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_set_connection, |ui, app, service, name, shown| {
        let (service, name) = (service.to_string(), name.trim().to_string());
        let remove = name.is_empty();
        let _ = app.update(|d, _| {
            if remove {
                d.connections.retain(|c| c.service != service);
            } else if let Some(c) = d.connections.iter_mut().find(|c| c.service == service) {
                c.shown = shown;
            }
            Ok(())
        });
        if let Some(token) = app.me.as_ref().and_then(|m| net::token(&app.dir, &m.id)) {
            let svc = service.clone();
            std::thread::spawn(move || {
                let _ = net::change_connection(&token, &svc, (!remove).then_some(shown), remove);
            });
        }
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_connect_service, |ui, app, service| {
        let g = ui.global::<Ui>();
        let Some(token) = app.me.as_ref().and_then(|m| net::token(&app.dir, &m.id)) else { return };
        g.set_connecting(service.clone());
        let (w, svc) = (ui.as_weak(), service.to_string());
        std::thread::spawn(move || {
            let r = net::oauth_begin(&token, &svc);
            let _ = slint::invoke_from_event_loop(move || {
                let Some(ui) = w.upgrade() else { return };
                let g = ui.global::<Ui>();
                match r {
                    Ok(url) if url.starts_with("https://") => {
                        open_url(&url);
                        g.set_toast(tr("Melde dich im Browser an, dann geht es hier von allein weiter.").into());
                        // look a few times whether the link arrived
                        let w2 = ui.as_weak();
                        let tries = std::rc::Rc::new(std::cell::Cell::new(0));
                        let t = slint::Timer::default();
                        t.start(slint::TimerMode::Repeated, std::time::Duration::from_secs(3), move || {
                            tries.set(tries.get() + 1);
                            let Some(ui) = w2.upgrade() else { return };
                            let g = ui.global::<Ui>();
                            if g.get_connecting().is_empty() || tries.get() > 60 {
                                g.set_connecting("".into());
                                CONN_TIMER.with(|c| *c.borrow_mut() = None);
                                return;
                            }
                            let tok = APP.with(|a| a.borrow().as_ref().and_then(|a| a.try_borrow().ok().and_then(|a| a.me.as_ref().and_then(|m| net::token(&a.dir, &m.id)))));
                            if let Some(tok) = tok { sync_connections(&ui, &tok); }
                        });
                        CONN_TIMER.with(|c| *c.borrow_mut() = Some(t));
                    }
                    Err(net::NetError::Said(_, m)) => {
                        g.set_connecting("".into());
                        g.set_toast(m.into());
                    }
                    _ => {
                        g.set_connecting("".into());
                        g.set_toast(tr("Der SUBNET-Server ist gerade nicht erreichbar.").into());
                    }
                }
            });
        });
    });
    on!(ui, app, on_checkout_pay, |ui, app| {
        let g = ui.global::<Ui>();
        let (plan, months, method) = (g.get_checkout_plan().to_string(), g.get_checkout_months().max(0) as u32, g.get_checkout_method().to_string());
        if method != "credit" {
            let name = match method.as_str() {
                "visa" => "Visa",
                "mastercard" => "Mastercard",
                "paypal" => "PayPal",
                "stripe" => "Stripe",
                "sofort" => tr("Sofort"),
                _ => tr("Kreditkarte"),
            };
            g.set_checkout_error(crate::lang::say(format!("Bezahlen mit {name} ist in der aktuellen Phase von SUBNET noch nicht verfügbar. Es wurde nichts abgebucht.")).into());
            return;
        }
        let r = app.update(move |d, _| Ok(wallet::buy_plan(&mut d.wallet, &plan, months)));
        match r {
            Ok(Ok(m)) => {
                g.set_checkout_error("".into());
                g.set_checkout_open(false);
                g.set_toast(m.into());
                refresh(&ui, &mut app);
            }
            Ok(Err(e)) => g.set_checkout_error(e.into()),
            Err(e) => g.set_checkout_error(e.into()),
        }
    });
    on!(ui, app, on_gift_take_back, |ui, app, id| {
        let id = id.to_string();
        let r = app.update(move |d, _| Ok(wallet::take_back(&mut d.wallet, &id)));
        let msg = match r {
            Ok(Ok(m)) => m,
            Ok(Err(e)) => e.to_string(),
            Err(e) => e,
        };
        ui.global::<Ui>().set_toast(msg.into());
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_gift_keep, |ui, app, id| {
        let id = id.to_string();
        let r = app.update(move |d, _| Ok(wallet::keep_gift(&mut d.wallet, &id)));
        let msg = match r {
            Ok(Ok(m)) => m,
            Ok(Err(e)) => e.to_string(),
            Err(e) => e,
        };
        ui.global::<Ui>().set_toast(msg.into());
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_gif_send, |ui, app, url| {
        drop(app);
        ui.global::<Ui>().invoke_send(url);
    });
    on!(ui, app, on_gif_fav, |ui, app, url, on| {
        let u = url.to_string();
        let r = app.update(move |d, _| {
            let f = &mut d.settings.gif_favorites;
            f.retain(|x| *x != u);
            if on {
                f.insert(0, u);
                f.truncate(60);
            }
            Ok(f.clone())
        });
        if let Ok(favs) = r {
            fill_gif_favs(&ui, &favs);
            let msgs = ui.global::<Ui>().get_messages();
            for i in 0..msgs.row_count() {
                if let Some(mut m) = msgs.row_data(i) {
                    if m.gif && m.gif_url == url && m.fav != on {
                        m.fav = on;
                        msgs.set_row_data(i, m);
                    }
                }
            }
        }
    });

    on!(ui, app, on_redeem_gift, |ui, app, code| {
        let g = ui.global::<Ui>();
        let Some(id) = app.me.as_ref().map(|m| m.id.clone()) else { return };
        let code = code.trim().to_string();
        if !code.to_ascii_uppercase().starts_with("SNG") {
            redeem_online(&ui, &app, &code, false);
            return;
        }
        let shown = wallet::payload(&code);
        let r = app.update(move |d, _| Ok(wallet::redeem(d, &code, &id)));
        let (ok, msg) = match r {
            Ok(Ok(m)) => (true, m),
            Ok(Err(e)) => (false, e.to_string()),
            Err(e) => (false, e),
        };
        g.set_wallet_ok(ok);
        g.set_wallet_msg(msg.into());
        refresh(&ui, &mut app);
        if let (true, Some(v)) = (ok, shown) {
            reveal(&ui, v["g"].as_str().unwrap_or(""), &v, tr("Vom SUBNET-Team"));
        }
    });
    on!(ui, app, on_wish_item, |ui, app, id| {
        let id = id.to_string();
        if wallet::item(&id).is_none() {
            return;
        }
        let _ = app.update(move |d, _| {
            let l = &mut d.wallet.wishlist;
            if let Some(i) = l.iter().position(|x| *x == id) { l.remove(i); } else { l.push(id); }
            Ok(())
        });
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_buy_item, |ui, app, id| {
        let g = ui.global::<Ui>();
        let id = id.to_string();
        let r = app.update(move |d, _| {
            let fiber = d.wallet.active("fiber").is_some();
            Ok(wallet::buy(&mut d.wallet, &id, fiber))
        });
        let (ok, msg) = match r {
            Ok(Ok(m)) => (true, m),
            Ok(Err(e)) => (false, e.to_string()),
            Err(e) => (false, e),
        };
        g.set_wallet_ok(ok);
        g.set_wallet_msg(msg.into());
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_subscribe, |ui, app, id| {
        let g = ui.global::<Ui>();
        let id = id.to_string();
        let r = app.update(move |d, _| Ok(wallet::subscribe(&mut d.wallet, &id)));
        let (ok, msg) = match r {
            Ok(Ok(m)) => (true, m),
            Ok(Err(e)) => (false, crate::lang::say(format!("{e} Lade Guthaben auf oder löse einen Code ein."))),
            Err(e) => (false, e),
        };
        g.set_wallet_ok(ok);
        g.set_wallet_msg(msg.into());
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_claim_quest, |ui, app, id| {
        let g = ui.global::<Ui>();
        let id = id.to_string();
        let r = app.update(move |d, _| Ok(wallet::claim(d, &id)));
        let (ok, msg) = match r {
            Ok(Ok(m)) => (true, m),
            Ok(Err(e)) => (false, e.to_string()),
            Err(e) => (false, e),
        };
        g.set_wallet_ok(ok);
        g.set_wallet_msg(msg.into());
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_add_method, |ui, app, kind| {
        let g = ui.global::<Ui>();
        if let Some(amount) = kind.strip_prefix("topup:") {
            // Paying needs the payment provider's checkout, which opens with the shop launch.
            let cents: i64 = amount.parse().unwrap_or(0);
            g.set_wallet_ok(false);
            g.set_wallet_msg(crate::lang::say(format!("Aufladen von {} startet mit dem offiziellen Start der Zahlungen. Bis dahin wird nichts abgebucht. Guthaben gibt es solange über Geschenkcodes.", wallet::euro(cents))).into());
            return;
        }
        let k = kind.to_string();
        let _ = app.update(move |d, _| {
            if !d.wallet.payment_methods.contains(&k) && d.wallet.payment_methods.len() < 8 {
                d.wallet.payment_methods.push(k);
            }
            Ok(())
        });
        g.set_wallet_ok(true);
        g.set_wallet_msg(tr("Hinterlegt. Bei der ersten Zahlung meldest du dich beim Anbieter an. SUBNET speichert keine Kartennummern.").into());
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_remove_method, |ui, app, kind| {
        let k = kind.to_string();
        let _ = app.update(move |d, _| {
            d.wallet.payment_methods.retain(|m| *m != k);
            Ok(())
        });
        ui.global::<Ui>().set_wallet_msg("".into());
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_equip, |ui, app, id| {
        let id = id.to_string();
        let _ = app.update(move |d, _| {
            d.wallet.equipped = if id.is_empty() || !d.wallet.inventory.contains(&id) { None } else { Some(id) };
            Ok(())
        });
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_open_legal, |ui, app, id| {
        let g = ui.global::<Ui>();
        // a link inside a text points at "nutzungsbedingungen.md"
        let id = id.rsplit('/').next().unwrap_or_default().trim_end_matches(".md").to_string();
        let (key, text) = LEGAL.iter().find(|(k, _)| *k == id.as_str()).unwrap_or(&LEGAL[0]);
        g.set_legal_id((*key).into());
        show_legal(&g, key, text);
    });
    on!(ui, app, on_film_sound, |_ui, app, on| {
        match app.data().map(|d| d.settings).filter(|s| on && s.ui_sounds) {
            Some(s) => app.sound.solo("film", s.sound_volume),
            None => app.sound.solo_stop(),
        }
        #[cfg(windows)]
        if !on {
            film::stop();
        }
    });
    on!(ui, app, on_dev_action, |ui, app, what| {
        let g = ui.global::<Ui>();
        match what.as_str() {
            "open-data" => {
                let _ = std::process::Command::new(if cfg!(windows) { "explorer" } else { "open" }).arg(&app.dir).spawn();
            }
            "copy-info" => {
                let info = dev_info(&ui, &app);
                g.invoke_copy(info.into());
            }
            // the music bubble without a player, for pictures
            "song" => {
                if let Some(f) = g.get_friends().iter().find(|f| f.act_kind == "music") {
                    g.set_act_detail(f.act_detail);
                    g.set_act_artist(f.act_artist);
                    g.set_act_song(f.act_song);
                }
                g.set_listening(true);
            }
            "intro" => {
                ui.set_intro(true);
            }
            "show-notices" => {
                NEWS.with(|n| n.borrow_mut().extend([
                    badge_notice("bughunter1"),
                    notice("fiber", tr("Fiber, 3 Monate"), tr("Dir wurde Fiber gutgeschrieben. Vom SUBNET-Team."), "", "#7c4dff"),
                    notice("uplinks", "2 Lifetime-Uplinks", tr("Dir wurde das gutgeschrieben. Es ist sofort aktiv."), "", "#2f8fff"),
                    notice("up", tr("Dein Kontostatus ist besser"), tr("Er steht jetzt bei 5 von 5. Danke, dass du fair bleibst."), "", "#2fae6a"),
                ]));
                show_news(&ui);
            }
            "show-warn" => {
                NEWS.with(|n| n.borrow_mut().extend([
                    notice("warn", tr("Verwarnung"), tr("Grund: Beleidigungen im Chat. Bitte bleib freundlich."), "", "#d9822b"),
                    notice("down", tr("Dein Kontostatus ist gesunken"), tr("Er steht jetzt bei 3 von 5."), "", "#c23a5a"),
                ]));
                show_news(&ui);
            }
            // a file dialog from inside an event, for the start test on the Mac
            "pick" => pick_file(tr("Bild wählen"), tr("Bilder"), PICTURES, |_| {}),
            // "film" and "tour:3", for pictures of them
            "film" => g.set_film_open(true),
            t if t.starts_with("tour:") => g.set_tour_step(t[5..].parse().unwrap_or(0)),
            "show-update" => g.set_update_ready("v0.4.999".into()),
            "show-scratch" => {
                g.set_scratch_from(tr("Von t3x").into());
                g.set_scratch_amount(wallet::euro(2500).into());
            }
            "show-gift" => {
                g.set_gift_detail(tr("Liegt jetzt in deinem Inventar.").into());
                g.set_gift_name(tr("Ein Geschenk aus dem Shop").into());
            }
            "show-team" => {
                g.set_team_msg("".into());
                g.set_team_offer("preview".into());
            }
            "show-ban" => {
                g.set_ban_preview(true);
                g.set_appeal_sent(false);
                g.set_appeal_msg("".into());
                g.set_banned_until(stamp_label(subnet_core::account::now_secs() + 7 * 86_400).into());
                g.set_ban_reason(tr("Spam in mehreren Servern").into());
                g.set_ban_left(time_left(7 * 86_400).into());
                g.set_banned(true);
            }
            "quit" => {
                let _ = slint::quit_event_loop();
            }
            _ => {}
        }
        g.set_dev_info(dev_info(&ui, &app).into());
    });

    {
        let w = ui.as_weak();
        ui.global::<Ui>().on_team_answer(move |accept, name, birthday, location, why| {
            let Some(ui) = w.upgrade() else { return };
            let g = ui.global::<Ui>();
            if g.get_team_offer() == "preview" {
                g.set_team_offer("".into());
                if accept {
                    NEWS.with(|n| n.borrow_mut().push(notice("team", tr("Willkommen im Team"), tr("Du bist jetzt Moderator. Deine Werkzeuge findest du unter Moderation."), "moderator", "#7c4dff")));
                    show_news(&ui);
                }
                return;
            }
            let Some(token) = my_token() else { return };
            let (w, name, birthday, location, why) = (w.clone(), name.to_string(), birthday.to_string(), location.to_string(), why.to_string());
            std::thread::spawn(move || {
                let r = net::team_answer(&token, accept, &name, &birthday, &location, &why);
                let _ = slint::invoke_from_event_loop(move || {
                    let Some(ui) = w.upgrade() else { return };
                    let g = ui.global::<Ui>();
                    match r {
                        Ok(()) => {
                            TEAM_SAID.with(|t| t.set(true));
                            if accept {
                                let rank = g.get_team_offer().to_string();
                                let admin = rank == "admin" || rank == "developer";
                                let text = crate::lang::say(format!("Du bist jetzt {}. Deine Werkzeuge findest du in den Einstellungen unter Team.", rank_word(&rank)));
                                NEWS.with(|n| n.borrow_mut().push(notice("team", tr("Willkommen im Team"), &text, &rank, "#7c4dff")));
                                g.set_is_mod(g.get_is_mod() || rank != "team-supporter");
                                g.set_is_support(true);
                                g.set_staff(true);
                                g.set_is_admin(admin || g.get_is_admin());
                            }
                            g.set_team_offer("".into());
                            show_news(&ui);
                        }
                        Err(net::NetError::Said(_, m)) => g.set_team_msg(m.into()),
                        Err(_) => g.set_team_msg(tr("Der SUBNET-Server ist gerade nicht erreichbar.").into()),
                    }
                });
            });
        });
    }
    {
        let w = ui.as_weak();
        ui.global::<Ui>().on_ban_appeal(move |text| {
            let Some(ui) = w.upgrade() else { return };
            let g = ui.global::<Ui>();
            if g.get_ban_preview() {
                g.set_appeal_sent(true);
                return;
            }
            let Some(token) = my_token() else { return };
            let (w, text) = (w.clone(), text.to_string());
            std::thread::spawn(move || {
                let r = net::appeal(&token, &text);
                let _ = slint::invoke_from_event_loop(move || {
                    let Some(ui) = w.upgrade() else { return };
                    let g = ui.global::<Ui>();
                    match r {
                        Ok(()) => { g.set_appeal_msg("".into()); g.set_appeal_sent(true); }
                        Err(net::NetError::Said(409, _)) => { g.set_appeal_msg("".into()); g.set_appeal_sent(true); }
                        Err(net::NetError::Said(_, m)) => g.set_appeal_msg(m.into()),
                        Err(_) => g.set_appeal_msg(tr("Der SUBNET-Server ist gerade nicht erreichbar.").into()),
                    }
                });
            });
        });
    }

    // ------------------------------------------------------------ moderation
    {
        let w = ui.as_weak();
        ui.global::<Ui>().on_reports_refresh(move || {
            let Some(token) = my_token() else { return };
            let w = w.clone();
            std::thread::spawn(move || {
                let r = net::reports(&token);
                let _ = slint::invoke_from_event_loop(move || {
                    let Some(ui) = w.upgrade() else { return };
                    if let Ok(list) = r {
                        ui.global::<Ui>().set_reports(model(list.into_iter().map(|r| ReportItem {
                            id: r.id.into(), reason: r.reason.into(), excerpt: r.excerpt.into(), open: r.open,
                            when: date_label(r.created_at).into(), target: r.target.into(), target_username: r.target_username.into(),
                            target_name: r.target_name.into(), reporter: r.reporter.into(), target_banned: r.target_banned,
                        }).collect()));
                    }
                });
            });
        });
    }
    {
        thread_local! { static FB_FILE: RefCell<Option<PathBuf>> = const { RefCell::new(None) }; }
        let w = ui.as_weak();
        ui.global::<Ui>().on_fb_pick_file(move || {
            let Some(ui) = w.upgrade() else { return };
            pick_file(tr("Datei anhängen"), "", &[], move |f| {
                let g = ui.global::<Ui>();
                let size = fs::metadata(&f).map(|m| m.len()).unwrap_or(0);
                if size > 100 * 1024 * 1024 {
                    g.set_fb_note(tr("Die Datei ist größer als 100 MB.").into());
                    return;
                }
                g.set_fb_note("".into());
                g.set_fb_video(f.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default().into());
                FB_FILE.with(|x| *x.borrow_mut() = Some(f));
            });
        });
        let w = ui.as_weak();
        ui.global::<Ui>().on_fb_pick_video(move || {
            let Some(ui) = w.upgrade() else { return };
            pick_file(tr("Video anhängen"), "MP4-Video", &["mp4"], move |f| {
                let g = ui.global::<Ui>();
                let size = fs::metadata(&f).map(|m| m.len()).unwrap_or(0);
                if size > 100 * 1024 * 1024 {
                    g.set_fb_note(tr("Das Video ist größer als 100 MB. Kürz es bitte etwas.").into());
                    return;
                }
                g.set_fb_note("".into());
                g.set_fb_video(f.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default().into());
                FB_FILE.with(|x| *x.borrow_mut() = Some(f));
            });
        });
        let w = ui.as_weak();
        ui.global::<Ui>().on_fb_send(move || {
            let Some(ui) = w.upgrade() else { return };
            let g = ui.global::<Ui>();
            let Some(token) = my_token() else { g.set_fb_note(tr("Dafür musst du mit dem SUBNET-Server verbunden sein.").into()); return };
            let video = if g.get_fb_video().is_empty() { None } else { FB_FILE.with(|x| x.borrow().clone()) };
            let (kind, body) = (g.get_fb_kind().to_string(), g.get_fb_body().to_string());
            g.set_fb_busy(true);
            g.set_fb_note(if video.is_some() { tr("Wird gesendet, die Datei kann etwas dauern …").into() } else { "".into() });
            let w = w.clone();
            std::thread::spawn(move || {
                let r = net::call("POST", "/v1/feedback", Some(&token), Some(serde_json::json!({ "kind": kind, "body": body, "version": env!("CARGO_PKG_VERSION") })));
                let mut video_failed = false;
                if let (Ok(v), Some(path)) = (&r, video) {
                    let id = v["id"].as_str().unwrap_or_default().to_string();
                    let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                    let ok = fs::read(&path).ok().map(|b| net::big_put(&token, &format!("/v1/feedback/{id}/file?name={}", net::url_part(&name)), &b).is_ok()).unwrap_or(false);
                    video_failed = !ok;
                }
                let _ = slint::invoke_from_event_loop(move || {
                    let Some(ui) = w.upgrade() else { return };
                    let g = ui.global::<Ui>();
                    g.set_fb_busy(false);
                    match r {
                        Ok(_) => {
                            g.set_fb_body("".into());
                            g.set_fb_video("".into());
                            g.set_fb_note(if video_failed { tr("Danke! Deine Meldung ist da, nur die Datei kam nicht an. Es gehen Dateien bis 100 MB.") } else { tr("Danke! Das SUBNET-Team schaut es sich an.") }.into());
                            g.invoke_fb_mine_refresh();
                        }
                        Err(net::NetError::Said(_, m)) => g.set_fb_note(m.into()),
                        Err(_) => g.set_fb_note(tr("Keine Verbindung zum SUBNET-Server.").into()),
                    }
                });
            });
        });
        let w = ui.as_weak();
        ui.global::<Ui>().on_fb_mine_refresh(move || {
            let Some(token) = my_token() else { return };
            let w = w.clone();
            std::thread::spawn(move || {
                let r = net::call("GET", "/v1/feedback/mine", Some(&token), None);
                let _ = slint::invoke_from_event_loop(move || {
                    let Some(ui) = w.upgrade() else { return };
                    ui.global::<Ui>().set_fb_mine_off(r.is_err());
                    let Ok(v) = r else { return };
                    let list: Vec<FeedbackItem> = v["feedback"]
                        .as_array()
                        .cloned()
                        .unwrap_or_default()
                        .iter()
                        .map(|f| FeedbackItem {
                            id: f["id"].as_str().unwrap_or_default().into(),
                            kind: f["kind"].as_str().unwrap_or("bug").into(),
                            body: f["body"].as_str().unwrap_or_default().into(),
                            state: f["state"].as_str().unwrap_or("open").into(),
                            open: f["state"].as_str().unwrap_or("open") == "open",
                            when: date_label(f["created_at"].as_u64().unwrap_or(0)).into(),
                            ..Default::default()
                        })
                        .collect();
                    ui.global::<Ui>().set_fb_mine(model(list));
                });
            });
        });
        let w = ui.as_weak();
        ui.global::<Ui>().on_fb_refresh(move || {
            let Some(token) = my_token() else { return };
            let w = w.clone();
            std::thread::spawn(move || {
                let r = net::call("GET", "/v1/mod/feedback", Some(&token), None);
                let _ = slint::invoke_from_event_loop(move || {
                    let Some(ui) = w.upgrade() else { return };
                    let Ok(v) = r else { return };
                    let list: Vec<FeedbackItem> = v["feedback"].as_array().cloned().unwrap_or_default().iter().map(|f| {
                        let size = f["video"].as_i64().unwrap_or(0);
                        if let (Some(id), Some(name)) = (f["id"].as_str(), f["file"].as_str().filter(|n| !n.is_empty())) {
                            FB_NAMES.with(|n| n.borrow_mut().insert(id.to_string(), name.to_string()));
                        }
                        FeedbackItem {
                            id: f["id"].as_str().unwrap_or_default().into(),
                            kind: f["kind"].as_str().unwrap_or("bug").into(),
                            body: f["body"].as_str().unwrap_or_default().into(),
                            user: f["username"].as_str().unwrap_or_default().into(),
                            account: f["account"].as_str().unwrap_or_default().into(),
                            when: date_label(f["created_at"].as_i64().unwrap_or(0).max(0) as u64).into(),
                            version: f["version"].as_str().unwrap_or_default().into(),
                            open: f["state"].as_str() == Some("open"),
                            state: f["state"].as_str().unwrap_or_default().into(),
                            video: size > 0,
                            size: format!("{:.1} MB", size as f64 / 1_048_576.0).replace('.', ",").into(),
                            file: f["file"].as_str().unwrap_or_default().into(),
                        }
                    }).collect();
                    ui.global::<Ui>().set_feedback_list(model(list));
                });
            });
        });
        let w = ui.as_weak();
        ui.global::<Ui>().on_fb_close(move |id| {
            let Some(token) = my_token() else { return };
            let (id, w) = (id.to_string(), w.clone());
            std::thread::spawn(move || {
                let _ = net::call("POST", &format!("/v1/mod/feedback/{id}/close"), Some(&token), Some(serde_json::json!({ "ok": false })));
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(ui) = w.upgrade() { ui.global::<Ui>().invoke_fb_refresh(); }
                });
            });
        });
        let w = ui.as_weak();
        ui.global::<Ui>().on_fb_watch(move |id| {
            let Some(ui) = w.upgrade() else { return };
            let Some(token) = my_token() else { return };
            ui.global::<Ui>().set_toast(tr("Datei wird geladen …").into());
            let (id, w) = (id.to_string(), w.clone());
            // the file keeps its name and kind, so the system opens it with the right program
            let name = FB_NAMES.with(|n| n.borrow().get(&id).cloned()).unwrap_or_default();
            let name: String = name.chars().filter(|c| c.is_alphanumeric() || "._- ".contains(*c)).collect();
            std::thread::spawn(move || {
                let b = net::big_get(&token, &format!("/v1/mod/feedback/{id}/video"));
                let path = std::env::temp_dir().join(if name.is_empty() { format!("subnet-bug-{id}.mp4") } else { format!("subnet-{id}-{name}") });
                let ok = b.map(|b| fs::write(&path, b).is_ok()).unwrap_or(false);
                let _ = slint::invoke_from_event_loop(move || {
                    let Some(ui) = w.upgrade() else { return };
                    if ok && safe_to_open(&path) {
                        open_file(&path);
                        ui.global::<Ui>().set_toast("".into());
                    } else if ok {
                        // a stranger sent it: anything that could run is only shown in its folder
                        show_in_folder(&path);
                        ui.global::<Ui>().set_toast(tr("Diese Datei könnte ein Programm sein. SUBNET zeigt sie dir nur im Ordner.").into());
                    } else {
                        ui.global::<Ui>().set_toast(tr("Die Datei konnte nicht geladen werden.").into());
                    }
                });
            });
        });
        let w = ui.as_weak();
        ui.global::<Ui>().on_fb_reward(move |report| {
            let Some(token) = my_token() else { return };
            let (report, w) = (report.to_string(), w.clone());
            std::thread::spawn(move || {
                // the server counts confirmed bugs and gives the badge at 3, 10 and 20
                let r = net::call("POST", &format!("/v1/mod/feedback/{report}/close"), Some(&token), Some(serde_json::json!({ "ok": true })));
                let _ = slint::invoke_from_event_loop(move || {
                    let Some(ui) = w.upgrade() else { return };
                    let g = ui.global::<Ui>();
                    g.set_toast(match r { Ok(v) if v["bugs"].is_u64() => crate::lang::say(format!("Angenommen. Das ist Bug Nummer {} von diesem Account.", v["bugs"])).into(), Ok(_) => tr("Angenommen.").into(), Err(net::NetError::Said(_, m)) => m.into(), Err(_) => tr("Keine Verbindung zum SUBNET-Server.").into() });
                    g.invoke_fb_refresh();
                    g.invoke_admin_refresh();
                });
            });
        });
    }
    // ---------------------------------------------------------------- applying for the team
    {
        fn load(ui: &AppWindow, everyone: bool) {
            let Some(token) = my_token() else { return };
            let w = ui.as_weak();
            std::thread::spawn(move || {
                let r = net::call("GET", if everyone { "/v1/admin/apply" } else { "/v1/me/apply" }, Some(&token), None);
                let _ = slint::invoke_from_event_loop(move || {
                    let (Some(ui), Ok(v)) = (w.upgrade(), r) else { return };
                    let list = v["applications"].as_array().into_iter().flatten().map(|a| {
                        let s = |k: &str| slint::SharedString::from(a[k].as_str().unwrap_or_default());
                        ApplyItem {
                            id: s("id"), rank: s("rank"), hours: s("hours"), skills: s("skills"), why: s("why"), state: s("state"), got: s("got"), answer: s("answer"), user: s("username"), name: s("name"), by: s("by"),
                            age: a["age"].as_i64().unwrap_or(0) as i32,
                            standing: a["standing"].as_i64().unwrap_or(5) as i32,
                            when: date_label(a["created_at"].as_u64().unwrap_or(0)).into(),
                            since: date_label(a["since"].as_u64().unwrap_or(0)).into(),
                        }
                    }).collect();
                    let g = ui.global::<Ui>();
                    if everyone { g.set_apply_list(model(list)) } else { g.set_apply_mine(model(list)) }
                });
            });
        }
        /// Sends one step of an application, says what came of it and loads the list again.
        fn step(ui: &AppWindow, everyone: bool, path: String, body: serde_json::Value, done: &'static str) {
            let g = ui.global::<Ui>();
            let Some(token) = my_token() else { g.set_apply_note(tr("Dafür musst du mit dem SUBNET-Server verbunden sein.").into()); return };
            g.set_apply_busy(true);
            g.set_apply_note("".into());
            let w = ui.as_weak();
            std::thread::spawn(move || {
                let r = net::call("POST", &path, Some(&token), Some(body));
                let _ = slint::invoke_from_event_loop(move || {
                    let Some(ui) = w.upgrade() else { return };
                    let g = ui.global::<Ui>();
                    g.set_apply_busy(false);
                    let problem = match r {
                        Ok(_) => None,
                        Err(net::NetError::Said(_, m)) => Some(m),
                        Err(_) => Some(tr("Keine Verbindung zum SUBNET-Server.").to_string()),
                    };
                    match problem {
                        None => {
                            if path == "/v1/me/apply" {
                                g.set_apply_skills("".into());
                                g.set_apply_why("".into());
                            }
                            g.set_toast(done.into());
                        }
                        Some(m) if everyone => g.set_toast(m.into()),
                        Some(m) => g.set_apply_note(m.into()),
                    }
                    load(&ui, everyone);
                });
            });
        }
        let w = ui.as_weak();
        ui.global::<Ui>().on_apply_mine_refresh(move || if let Some(ui) = w.upgrade() { load(&ui, false) });
        let w = ui.as_weak();
        ui.global::<Ui>().on_apply_refresh(move || if let Some(ui) = w.upgrade() { load(&ui, true) });
        let w = ui.as_weak();
        ui.global::<Ui>().on_apply_send(move |age| {
            let Some(ui) = w.upgrade() else { return };
            let g = ui.global::<Ui>();
            let body = serde_json::json!({ "rank": g.get_apply_rank().as_str(), "age": age, "hours": g.get_apply_hours().as_str(), "skills": g.get_apply_skills().as_str(), "why": g.get_apply_why().as_str() });
            step(&ui, false, "/v1/me/apply".into(), body, tr("Deine Bewerbung ist unterwegs."));
        });
        let w = ui.as_weak();
        ui.global::<Ui>().on_apply_withdraw(move || if let Some(ui) = w.upgrade() { step(&ui, false, "/v1/me/apply/withdraw".into(), serde_json::json!({}), tr("Bewerbung zurückgezogen.")) });
        let w = ui.as_weak();
        ui.global::<Ui>().on_apply_decide(move |id, yes, rank, answer| {
            let Some(ui) = w.upgrade() else { return };
            step(&ui, true, format!("/v1/admin/apply/{id}"), serde_json::json!({ "accept": yes, "rank": rank.as_str(), "answer": answer.as_str() }), if yes { tr("Bewerbung angenommen.") } else { tr("Bewerbung abgelehnt.") });
        });
    }
    // ---------------------------------------------------------------- payment methods
    {
        let g = ui.global::<Ui>();
        g.on_card_brand(|n| pay::card_brand(&n).into());
        g.on_format_card(|n| pay::format_card(&n).into());
        g.on_format_expiry(|n| pay::format_expiry(&n).into());
        g.on_format_iban(|n| pay::format_iban(&n).into());
        g.on_brand_guess(|t| giftbrand::guess(&t, &t).into());
        g.on_brand_name(|b| giftbrand::name(&b).into());
        g.on_gift_in(|t| giftbrand::find(&t).map(|g| g.0).unwrap_or("").into());
        g.on_gift_code(|t| giftbrand::find(&t).map(|g| g.1).unwrap_or_default().into());
        let w = ui.as_weak();
        g.on_pay_save(move |kind, holder, number, expiry, cvc| {
            let Some(ui) = w.upgrade() else { return false };
            let g = ui.global::<Ui>();
            use chrono::Datelike;
            let today = chrono::Local::now();
            let line = match pay::make(&kind, &holder, &number, &expiry, &cvc, today.year() as u32, today.month()) {
                Ok(l) => l,
                Err(e) => {
                    g.set_pay_err(e.into());
                    return false;
                }
            };
            let Some(a) = APP.with(|a| a.borrow().clone()) else { return false };
            let Ok(mut app) = a.try_borrow_mut() else { return false };
            let mut full = false;
            let _ = app.update(|d, _| {
                // the same card or account twice is one entry
                let key = |l: &str| { let m = pay::parse(l); (m.kind, m.last4, m.detail) };
                d.wallet.payment_methods.retain(|m| key(m) != key(&line));
                if d.wallet.payment_methods.len() >= 8 {
                    full = true;
                } else {
                    d.wallet.payment_methods.push(line.clone());
                }
                Ok(())
            });
            if full {
                g.set_pay_err(tr("Mehr als 8 Zahlungsarten gehen nicht. Entfern zuerst eine.").into());
                return false;
            }
            g.set_pay_err("".into());
            g.set_wallet_ok(true);
            g.set_wallet_msg(tr("Hinterlegt. Gespeichert sind nur Art, die letzten vier Ziffern und das Ablaufdatum, nie die ganze Nummer oder die Prüfnummer.").into());
            refresh(&ui, &mut app);
            true
        });
    }
    on!(ui, app, on_pay_main, |ui, app, id| {
        let id = id.to_string();
        let _ = app.update(move |d, _| {
            if let Some(i) = d.wallet.payment_methods.iter().position(|m| *m == id) {
                let m = d.wallet.payment_methods.remove(i);
                d.wallet.payment_methods.insert(0, m);
            }
            Ok(())
        });
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_pay_remove, |ui, app, id| {
        let id = id.to_string();
        let _ = app.update(move |d, _| {
            d.wallet.payment_methods.retain(|m| *m != id);
            Ok(())
        });
        ui.global::<Ui>().set_wallet_msg("".into());
        refresh(&ui, &mut app);
    });

    // ---------------------------------------------------------------- gift inventory
    {
        let w = ui.as_weak();
        ui.global::<Ui>().on_gifts_refresh(move || {
            let Some(ui) = w.upgrade() else { return };
            let Some(token) = my_token() else { return };
            ui.global::<Ui>().set_gifts_busy(true);
            let w = w.clone();
            std::thread::spawn(move || {
                let r = net::call("GET", "/v1/me/gifts", Some(&token), None);
                // pictures come along once and stay in the cache
                let mut arts: Vec<(String, Vec<u8>)> = Vec::new();
                if let Ok(v) = &r {
                    for g in v["gifts"].as_array().cloned().unwrap_or_default() {
                        let art = g["art"].as_str().unwrap_or_default().to_string();
                        if !art.is_empty() && !arts.iter().any(|(a, _)| *a == art) {
                            if let Some(b) = net::raw_get(&format!("/v1/gift-art/{art}")) {
                                arts.push((art, b));
                            }
                        }
                    }
                }
                let _ = slint::invoke_from_event_loop(move || {
                    let Some(ui) = w.upgrade() else { return };
                    let g = ui.global::<Ui>();
                    g.set_gifts_busy(false);
                    g.set_gifts_off(r.is_err());
                    let Ok(v) = r else { return };
                    for (id, bytes) in arts {
                        if let Ok(img) = image::load_from_memory(&bytes) {
                            let rgba = img.to_rgba8();
                            let buf = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(rgba.as_raw(), rgba.width(), rgba.height());
                            GIFT_ART.with(|a| a.borrow_mut().insert(id, Image::from_rgba8(buf)));
                        }
                    }
                    let list: Vec<GiftBoxItem> = v["gifts"]
                        .as_array()
                        .cloned()
                        .unwrap_or_default()
                        .iter()
                        .map(|x| {
                            let art = x["art"].as_str().unwrap_or_default().to_string();
                            let img = GIFT_ART.with(|a| a.borrow().get(&art).cloned());
                            let brand = x["brand"].as_str().unwrap_or("subnet").to_string();
                            GiftBoxItem {
                                id: x["id"].as_str().unwrap_or_default().into(),
                                subnet: brand == "subnet",
                                brand: brand.into(),
                                title: x["title"].as_str().unwrap_or_default().into(),
                                value: x["value"].as_str().unwrap_or_default().into(),
                                code: x["code"].as_str().unwrap_or_default().into(),
                                note: x["note"].as_str().unwrap_or_default().into(),
                                when: date_label(x["created_at"].as_u64().unwrap_or(0)).into(),
                                opened: x["opened"].as_bool().unwrap_or(false),
                                has_art: img.is_some(),
                                art: img.unwrap_or_default(),
                            }
                        })
                        .collect();
                    g.set_my_gifts(model(list));
                });
            });
        });
        let w = ui.as_weak();
        ui.global::<Ui>().on_gift_act(move |id, what| {
            let Some(ui) = w.upgrade() else { return };
            let Some(token) = my_token() else { return };
            let g = ui.global::<Ui>();
            if what == "redeem" {
                // a SUBNET gift: its code is redeemed right here, then it counts as opened
                if let Some(code) = g.get_my_gifts().iter().find(|x| x.id == id).map(|x| x.code.to_string()) {
                    g.invoke_redeem_gift(code.into());
                }
            }
            let (id, what, w) = (id.to_string(), if what == "hide" { "hide" } else { "open" }, w.clone());
            std::thread::spawn(move || {
                let _ = net::call("POST", &format!("/v1/me/gifts/{id}/{what}"), Some(&token), None);
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(ui) = w.upgrade() { ui.global::<Ui>().invoke_gifts_refresh(); }
                });
            });
        });
    }

    // ---------------------------------------------------------------- the team sends gifts
    {
        let w = ui.as_weak();
        ui.global::<Ui>().on_ag_pick_art(move || {
            let Some(ui) = w.upgrade() else { return };
            let Some(token) = my_token() else { return };
            let w = w.clone();
            pick_file(tr("Bild für das Geschenk"), tr("Bild"), PICTURES, move |f| {
                let Ok(bytes) = fs::read(&f) else { return };
                let g = ui.global::<Ui>();
                if bytes.len() > 4 * 1024 * 1024 {
                    g.set_ag_ok(false);
                    g.set_ag_msg(tr("Das Bild ist größer als 4 MB.").into());
                    return;
                }
                if let Ok(img) = image::load_from_memory(&bytes) {
                    let rgba = img.to_rgba8();
                    let buf = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(rgba.as_raw(), rgba.width(), rgba.height());
                    g.set_ag_art_img(Image::from_rgba8(buf));
                    g.set_ag_has_art(true);
                }
                g.set_ag_msg(tr("Bild wird hochgeladen …").into());
                let w = w.clone();
                std::thread::spawn(move || {
                    let r = net::put_json(&token, "/v1/admin/gift-art", &bytes);
                    let _ = slint::invoke_from_event_loop(move || {
                        let Some(ui) = w.upgrade() else { return };
                        let g = ui.global::<Ui>();
                        match r {
                            Ok(v) => {
                                g.set_ag_art(v["id"].as_str().unwrap_or_default().into());
                                g.set_ag_ok(true);
                                g.set_ag_msg(tr("Bild ist drin.").into());
                            }
                            Err(net::NetError::Said(_, m)) => { g.set_ag_ok(false); g.set_ag_msg(m.into()); g.set_ag_has_art(false); }
                            Err(_) => { g.set_ag_ok(false); g.set_ag_msg(tr("Der SUBNET-Server ist gerade nicht erreichbar.").into()); g.set_ag_has_art(false); }
                        }
                    });
                });
            });
        });
        let w = ui.as_weak();
        ui.global::<Ui>().on_ag_clear_art(move || {
            let Some(ui) = w.upgrade() else { return };
            let g = ui.global::<Ui>();
            g.set_ag_art("".into());
            g.set_ag_has_art(false);
        });
        let w = ui.as_weak();
        ui.global::<Ui>().on_ag_send(move |to, brand, title, value, code, note, kind, amount| {
            let Some(ui) = w.upgrade() else { return };
            let Some(token) = my_token() else { return };
            let g = ui.global::<Ui>();
            let art = g.get_ag_art().to_string();
            g.set_ag_busy(true);
            g.set_ag_msg(if to == "*" { tr("Wird an alle verschickt …").into() } else { tr("Wird verschickt …").into() });
            let body = serde_json::json!({ "to": to.as_str(), "brand": brand.as_str(), "title": title.as_str(), "value": value.as_str(), "code": code.as_str(), "note": note.as_str(), "kind": kind.as_str(), "amount": amount, "art": art, "bound": g.get_ag_bound() });
            let w = w.clone();
            std::thread::spawn(move || {
                let r = net::call("POST", "/v1/admin/gifts", Some(&token), Some(body));
                let _ = slint::invoke_from_event_loop(move || {
                    let Some(ui) = w.upgrade() else { return };
                    let g = ui.global::<Ui>();
                    g.set_ag_busy(false);
                    match r {
                        Ok(v) => {
                            let n = v["sent"].as_i64().unwrap_or(0);
                            g.set_ag_ok(true);
                            g.set_ag_msg(if n == 1 { tr("Verschickt. Es liegt jetzt im Geschenkinventar.").to_string() } else { crate::lang::say(format!("An {n} Konten verschickt. Es liegt jetzt in ihrem Geschenkinventar.")) }.into());
                        }
                        Err(net::NetError::Said(_, m)) => { g.set_ag_ok(false); g.set_ag_msg(m.into()); }
                        Err(_) => { g.set_ag_ok(false); g.set_ag_msg(tr("Der SUBNET-Server ist gerade nicht erreichbar.").into()); }
                    }
                });
            });
        });
        let w = ui.as_weak();
        ui.global::<Ui>().on_admin_log_go(move |page| {
            let Some(ui) = w.upgrade() else { return };
            let g = ui.global::<Ui>();
            g.set_admin_log_page(page.clamp(0, g.get_admin_log_pages() - 1));
            g.invoke_admin_overview();
        });
        let w = ui.as_weak();
        ui.global::<Ui>().on_fb_delete(move |id| {
            let Some(token) = my_token() else { return };
            let (id, w) = (id.to_string(), w.clone());
            std::thread::spawn(move || {
                let r = net::call("POST", &format!("/v1/mod/feedback/{id}/delete"), Some(&token), None);
                let _ = slint::invoke_from_event_loop(move || {
                    let Some(ui) = w.upgrade() else { return };
                    let g = ui.global::<Ui>();
                    g.set_toast(match r { Ok(_) => tr("Gelöscht.").into(), Err(net::NetError::Said(_, m)) => m.into(), Err(_) => tr("Keine Verbindung zum SUBNET-Server.").into() });
                    g.invoke_fb_refresh();
                });
            });
        });
    }
    {
        let w = ui.as_weak();
        ui.global::<Ui>().on_report_close(move |id| {
            let Some(token) = my_token() else { return };
            let (id, w) = (id.to_string(), w.clone());
            std::thread::spawn(move || {
                let _ = net::close_report(&token, &id);
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(ui) = w.upgrade() { ui.global::<Ui>().invoke_reports_refresh(); }
                });
            });
        });
    }
    {
        let w = ui.as_weak();
        ui.global::<Ui>().on_report_message(move |author, text| {
            let Some(ui) = w.upgrade() else { return };
            let g = ui.global::<Ui>();
            let Some(token) = my_token() else { g.set_toast(tr("Melden geht, sobald du mit dem SUBNET-Server verbunden bist.").into()); return };
            if friends::is_test(&author) {
                g.set_toast(tr("Das ist dein Testfreund, den kannst du nicht melden.").into());
                return;
            }
            let (author, text, w) = (author.to_string(), text.to_string(), w.clone());
            std::thread::spawn(move || {
                let r = net::report(&token, &author, tr("Gemeldete Nachricht"), &text);
                let _ = slint::invoke_from_event_loop(move || {
                    let Some(ui) = w.upgrade() else { return };
                    ui.global::<Ui>().set_toast(match r { Ok(()) => tr("Danke, die Nachricht ist gemeldet. Das SUBNET-Team schaut sie sich an.").into(), Err(net::NetError::Said(_, m)) => m.into(), Err(_) => tr("Der SUBNET-Server ist gerade nicht erreichbar.").into() });
                });
            });
        });
    }

    // ------------------------------------------------------------ admin
    {
        let w = ui.as_weak();
        ui.global::<Ui>().on_admin_filter(move |_| {
            if let Some(ui) = w.upgrade() { admin_filter(&ui); }
        });
    }
    {
        let w = ui.as_weak();
        let load = move |ui: &AppWindow| {
            let Some(token) = APP.with(|a| a.borrow().as_ref().and_then(|a| { let app = a.borrow(); net::token(&app.dir, &me_id_of(&app)) })) else { return };
            ui.global::<Ui>().set_admin_guilds_busy(true);
            let id = ui.global::<Ui>().get_admin_guild_query().trim().to_string();
            let path = if !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') { format!("/v1/admin/guilds?id={id}") } else { "/v1/admin/guilds".into() };
            let w = ui.as_weak();
            std::thread::spawn(move || {
                let r = net::call("GET", &path, Some(&token), None);
                let _ = slint::invoke_from_event_loop(move || {
                    let Some(ui) = w.upgrade() else { return };
                    let g = ui.global::<Ui>();
                    g.set_admin_guilds_busy(false);
                    match r {
                        Ok(v) => {
                            g.set_admin_net_all(v["mode"].as_str() == Some("all"));
                            let list: Vec<AdminGuild> = v["guilds"].as_array().cloned().unwrap_or_default().iter().filter(|x| x["id"].as_str() == Some(id.as_str()) || x["apply"].as_str().is_some_and(|a| !a.is_empty())).map(|x| AdminGuild {
                                id: x["id"].as_str().unwrap_or_default().into(),
                                name: x["name"].as_str().unwrap_or_default().into(),
                                owner: x["owner"].as_str().unwrap_or_default().into(),
                                members: x["members"].as_i64().unwrap_or(0) as i32,
                                verified: x["verified"].as_bool().unwrap_or(false),
                                partner: x["partner"].as_bool().unwrap_or(false),
                                listed: x["listed"].as_bool().unwrap_or(false),
                                apply: x["apply"].as_str().unwrap_or_default().lines().map(|l| match l.split_once(':') {
                                    Some(("partner", n)) => format!("Partner{}", if n.trim().is_empty() { String::new() } else { format!(" („{}“)", n.trim()) }),
                                    Some((_, n)) => crate::lang::say(format!("Verifizierung{}", if n.trim().is_empty() { String::new() } else { format!(" („{}“)", n.trim()) })),
                                    None => l.to_string(),
                                }).collect::<Vec<_>>().join(", ").into(),
                                created: date_label(x["at"].as_i64().unwrap_or(0).max(0) as u64).into(),
                            }).collect();
                            g.set_admin_guilds(model(list));
                        }
                        Err(net::NetError::Said(_, m)) => g.set_toast(m.into()),
                        Err(_) => g.set_toast(tr("Keine Verbindung zum SUBNET-Server.").into()),
                    }
                });
            });
        };
        let load = Rc::new(load);
        {
            let (w, load) = (w.clone(), load.clone());
            ui.global::<Ui>().on_admin_guilds_load(move || {
                if let Some(ui) = w.upgrade() { load(&ui); }
            });
        }
        let send = {
            let w = w.clone();
            Rc::new(move |path: String, body: serde_json::Value| {
                let Some(ui) = w.upgrade() else { return };
                let Some(token) = APP.with(|a| a.borrow().as_ref().and_then(|a| { let app = a.borrow(); net::token(&app.dir, &me_id_of(&app)) })) else { return };
                let w2 = w.clone();
                let _ = ui;
                std::thread::spawn(move || {
                    let r = net::call("POST", &path, Some(&token), Some(body));
                    let _ = slint::invoke_from_event_loop(move || {
                        let Some(ui) = w2.upgrade() else { return };
                        if let Err(net::NetError::Said(_, m)) = &r {
                            ui.global::<Ui>().set_toast(m.clone().into());
                        }
                        ui.global::<Ui>().invoke_admin_guilds_load();
                    });
                });
            })
        };
        {
            let send = send.clone();
            ui.global::<Ui>().on_admin_guild(move |id, what, on| send(format!("/v1/admin/guilds/{id}"), serde_json::json!({ "action": what.to_string(), "on": on })));
        }
        {
            let send = send.clone();
            ui.global::<Ui>().on_admin_guild_reject(move |id| send(format!("/v1/admin/guilds/{id}/reject"), serde_json::json!({})));
        }
        {
            let send = send.clone();
            ui.global::<Ui>().on_admin_net_mode(move |all| send("/v1/admin/guilds/network".into(), serde_json::json!({ "action": if all { "all" } else { "verified" }, "on": true })));
        }
    }
    {
        let w = ui.as_weak();
        ui.global::<Ui>().on_admin_refresh(move || {
            let Some(ui) = w.upgrade() else { return };
            let Some(token) = APP.with(|a| a.borrow().as_ref().and_then(|a| { let app = a.borrow(); net::token(&app.dir, &me_id_of(&app)) })) else { return };
            let g = ui.global::<Ui>();
            g.set_admin_busy(true);
            g.set_admin_can_codes(teamcodes::available() || g.get_is_admin());
            let w = w.clone();
            std::thread::spawn(move || {
                let r = net::admin_users(&token);
                let _ = slint::invoke_from_event_loop(move || {
                    let Some(ui) = w.upgrade() else { return };
                    let g = ui.global::<Ui>();
                    g.set_admin_busy(false);
                    match r {
                        Ok(list) => { ADMIN_VERS.with(|v| *v.borrow_mut() = list.iter().map(|u| (u.id.clone(), (u.avatar_v, u.banner_v))).collect());
                        ADMIN_ALL.with(|a| *a.borrow_mut() = list.into_iter().map(|u| AdminUser {
                            sid: view::subnet_id(&u.id).into(),
                            number: number_label(u.number).into(),
                            initial: u.display_name.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_else(|| "?".into()).into(),
                            id: u.id.into(),
                            username: u.username.into(),
                            name: u.display_name.into(),
                            email: u.email.into(),
                            created: date_label(u.created_at).into(),
                            seen: if u.last_seen == 0 { "".into() } else { date_label(u.last_seen).into() },
                            admin: u.admin,
                            moderator: u.moderator,
                            banned: u.banned,
                            balance: wallet::euro(u.balance_cents).into(),
                            fiber: if u.fiber_lifetime { "Lifetime".into() } else if u.fiber_months > 0 { crate::lang::say(format!("{} Mon. geschenkt", u.fiber_months)).into() } else { "".into() },
                            lifetime: u.fiber_lifetime,
                            uplinks: u.uplinks_lifetime as i32,
                            shards: u.shards.min(i32::MAX as i64) as i32,
                            standing: u.standing,
                            muted: if u.muted_until > wallet::now() { crate::lang::say(format!("bis {}", stamp_label(u.muted_until))).into() } else { "".into() },
                            strikes: model(u.strikes.into_iter().map(|(id, reason, weight, at, until)| StrikeItem { id: id.into(), reason: reason.into(), weight, when: if until > 0 { crate::lang::say(format!("{}, läuft ab {}", stamp_label(at), stamp_label(until))) } else { stamp_label(at) }.into() }).collect()),
                            notes: model(u.notes.into_iter().map(|(text, at, by)| NoteItem { text: text.into(), when: stamp_label(at).into(), by: by.into() }).collect()),
                            phone: u.phone.into(),
                            fb_bypass: u.fb_bypass,
                            ideas: u.ideas as i32,
                            accent: view::color(if u.accent.is_empty() { "#6f63d9" } else { &u.accent }),
                            bio: u.bio.into(),
                            has_avatar: u.avatar_v > 0,
                            has_banner: u.banner_v > 0,
                            team: rank_of(&u.badges, u.admin, u.moderator).1.into(),
                            rank: rank_of(&u.badges, u.admin, u.moderator).0.into(),
                            offer: rank_word(&u.team_offer).into(),
                            name_next: if u.username_next > wallet::now() { date_label(u.username_next).into() } else { "".into() },
                            name_locked: u.username_locked,
                            twofa: u.twofa,
                            ban_until: if u.banned && u.banned_until > 0 { stamp_label(u.banned_until).into() } else { "".into() },
                            ban_reason: u.ban_reason.into(),
                            badges: model(u.badges.into_iter().map(SharedString::from).collect()),
                            ..Default::default()
                        }).collect()); let open = g.get_admin_sel().to_string(); admin_pictures(&ui, open); }
                        Err(net::NetError::Said(_, m)) => { g.set_admin_ok(false); g.set_admin_msg(m.into()); }
                        Err(net::NetError::Offline) => { g.set_admin_ok(false); g.set_admin_msg(tr("Der SUBNET-Server ist gerade nicht erreichbar.").into()); }
                    }
                });
            });
        });
    }
    {
        let w = ui.as_weak();
        ui.global::<Ui>().on_admin_look(move |id| {
            let Some(ui) = w.upgrade() else { return };
            admin_pictures(&ui, id.to_string());
        });
        let w = ui.as_weak();
        ui.global::<Ui>().on_open_codes_load(move || {
            let (Some(ui), Some(token)) = (w.upgrade(), my_token()) else { return };
            let w = ui.as_weak();
            std::thread::spawn(move || {
                let Ok(list) = net::open_codes(&token) else { return };
                let _ = w.upgrade_in_event_loop(move |ui| {
                    let items = list.iter().map(|c| {
                        let (t, n) = (|k: &str| SharedString::from(c[k].as_str().unwrap_or_default()), |k: &str| c[k].as_i64().unwrap_or(0));
                        OpenCode { code: t("code"), title: t("title"), label: t("label"), state: t("state"), used: n("used") as i32, total: n("total") as i32, per: n("per") as i32,
                            until: if n("expires") > 0 { stamp_label(n("expires") as u64).into() } else { "".into() }, when: stamp_label(n("at").max(0) as u64).into() }
                    }).collect();
                    ui.global::<Ui>().set_open_codes(model(items));
                });
            });
        });
        let w = ui.as_weak();
        ui.global::<Ui>().on_open_code_make(move |kind, amount, uses, per, days, title| {
            let (Some(ui), Some(token)) = (w.upgrade(), my_token()) else { return };
            ui.global::<Ui>().set_open_code_busy(true);
            let (w, kind, title) = (ui.as_weak(), kind.to_string(), title.to_string());
            std::thread::spawn(move || {
                let r = net::open_code(&token, &kind, amount as i64, uses, per, days as i64, &title);
                let _ = w.upgrade_in_event_loop(move |ui| {
                    let g = ui.global::<Ui>();
                    g.set_open_code_busy(false);
                    let (ok, msg) = match r {
                        Ok(code) => {
                            let _ = arboard::Clipboard::new().and_then(|mut c| c.set_text(code.clone()));
                            g.set_open_code(code.into());
                            g.invoke_open_codes_load();
                            (true, tr("Code erstellt und kopiert.").to_string())
                        }
                        Err(net::NetError::Said(_, m)) => (false, m),
                        Err(_) => (false, tr("Der SUBNET-Server ist gerade nicht erreichbar.").to_string()),
                    };
                    g.set_open_code_ok(ok);
                    g.set_open_code_msg(msg.into());
                });
            });
        });
        let w = ui.as_weak();
        ui.global::<Ui>().on_open_code_switch(move |code, on| {
            let (Some(ui), Some(token)) = (w.upgrade(), my_token()) else { return };
            let (w, code) = (ui.as_weak(), code.to_string());
            std::thread::spawn(move || {
                let r = net::switch_code(&token, &code, on);
                let _ = w.upgrade_in_event_loop(move |ui| {
                    let g = ui.global::<Ui>();
                    if r.is_err() { g.set_toast(tr("Das hat nicht geklappt.").into()); }
                    g.invoke_open_codes_load();
                });
            });
        });
    }
    {
        let w = ui.as_weak();
        ui.global::<Ui>().on_admin_act(move |id, action, badge, months, text| {
            let Some(token) = APP.with(|a| a.borrow().as_ref().and_then(|a| { let app = a.borrow(); net::token(&app.dir, &me_id_of(&app)) })) else { return };
            let (id, action, badge, text, w) = (id.to_string(), action.to_string(), badge.to_string(), text.to_string(), w.clone());
            let (days, mins) = w.upgrade().map(|ui| {
                let g = ui.global::<Ui>();
                // only for this one action
                let got = (g.get_admin_days(), g.get_admin_mins());
                g.set_admin_mins(0);
                got
            }).unwrap_or_default();
            std::thread::spawn(move || {
                let r = net::admin_act(&token, &id, &action, &badge, months, &text, days, mins as i64);
                let _ = slint::invoke_from_event_loop(move || {
                    let Some(ui) = w.upgrade() else { return };
                    let g = ui.global::<Ui>();
                    let name = badges::BADGES.iter().find(|b| b.id == badge).map(|b| tr(b.name)).unwrap_or("");
                    match r {
                        Ok(()) => {
                            g.set_admin_ok(true);
                            g.set_admin_msg(match action.as_str() {
                                "ban" if mins > 0 => crate::lang::say(format!("Konto gesperrt für {}.", mins_label(mins))),
                                "ban" => tr("Konto dauerhaft gesperrt.").to_string(),
                                "unban" => tr("Konto entsperrt.").to_string(),
                                "badge_add" => crate::lang::say(format!("Abzeichen vergeben: {name}.")),
                                "badge_remove" => crate::lang::say(format!("Abzeichen entfernt: {name}.")),
                                "fiber_revoke" => tr("Fiber Lifetime entzogen.").to_string(),
                                "uplinks" => format!("{months} Lifetime-{} vergeben.", if months == 1 { "Uplink" } else { "Uplinks" }),
                                "shards" if months < 0 => crate::lang::say(format!("{} Shards abgezogen.", -months)),
                                "shards" => crate::lang::say(format!("{months} Shards gegeben.")),
                                "uplinks_revoke" => tr("Alle Lifetime-Uplinks entzogen.").to_string(),
                                "uplinks_remove" => crate::lang::say(format!("Bis zu {months} Lifetime-{} entfernt.", if months == 1 { "Uplink" } else { "Uplinks" })),
                                "warn" => tr("Verwarnung gespeichert. Der Kontostatus ist angepasst.").to_string(),
                                "pardon" => tr("Verwarnung aufgehoben.").to_string(),
                                "mute" => crate::lang::say(format!("Stummgeschaltet für {}.", mins_label(if mins > 0 { mins } else { months * 60 }))),
                                "name_reset" => tr("Wartezeit zurückgesetzt. Die Person kann den Benutzernamen sofort ändern.").to_string(),
                                "name_lock" if text == "on" => tr("Benutzername für immer gesperrt.").to_string(),
                                "name_lock" => tr("Die Person kann ihren Benutzernamen wieder ändern.").to_string(),
                                "twofa_off" => tr("Zwei-Faktor-Anmeldung ausgeschaltet.").to_string(),
                                "unmute" => tr("Stummschaltung aufgehoben.").to_string(),
                                "note" => tr("Notiz gespeichert.").to_string(),
                                "logout_all" => tr("Das Konto ist jetzt überall abgemeldet.").to_string(),
                                "set_password" => tr("Neues Passwort gesetzt. Das Konto ist überall abgemeldet.").to_string(),
                                "rename" => crate::lang::say(format!("Umbenannt in @{}.", text.trim().trim_start_matches('@').to_lowercase())),
                                "role" if badge == "none" => tr("Rang entzogen.").to_string(),
                                "role" if text == "ask" => crate::lang::say(format!("Anfrage verschickt: {}. Der Rang gilt, sobald die Person ihn annimmt.", rank_word(&badge))),
                                "role" => crate::lang::say(format!("Rang vergeben: {}. Er gilt sofort.", rank_word(&badge))),
                                "credit" if months < 0 => crate::lang::say(format!("{} abgezogen. Die Person sieht es beim nächsten Abgleich.", wallet::euro(-(months as i64)))),
                                "credit" => crate::lang::say(format!("{} gutgeschrieben. Die Person sieht es beim nächsten Abgleich.", wallet::euro(months as i64))),
                                "set_name" => crate::lang::say(format!("Anzeigename geändert in „{}“. Die Person bekommt eine Nachricht.", text.trim())),
                                "set_bio" => tr("„Über mich“ geändert. Die Person bekommt eine Nachricht.").to_string(),
                                "set_accent" => tr("Profilfarbe geändert. Die Person bekommt eine Nachricht.").to_string(),
                                "clear_picture" => crate::lang::say(format!("{} entfernt. Die Person bekommt eine Nachricht.", if badge == "banner" { "Banner" } else { "Profilbild" })),
                                "fb_bypass" if text == "on" => tr("Darf jetzt ohne Wartezeit Feedback schicken.").to_string(),
                                "fb_bypass" => tr("Wartet wieder 10 Minuten zwischen Meldungen.").to_string(),
                                _ if months == 0 => tr("Fiber Lifetime verschenkt. Das Konto bekommt es beim nächsten Abgleich.").to_string(),
                                _ => crate::lang::say(format!("Fiber für {months} {} verschenkt. Das Konto bekommt es beim nächsten Abgleich.", if months == 1 { "Monat" } else { "Monate" })),
                            }.into());
                            g.invoke_admin_refresh();
                            sync_friends(&ui);
                        }
                        Err(net::NetError::Said(_, m)) => { g.set_admin_ok(false); g.set_admin_msg(m.into()); }
                        Err(net::NetError::Offline) => { g.set_admin_ok(false); g.set_admin_msg(tr("Der SUBNET-Server ist gerade nicht erreichbar.").into()); }
                    }
                });
            });
        });
    }
    {
        let w = ui.as_weak();
        ui.global::<Ui>().on_admin_overview(move || {
            let Some(token) = APP.with(|a| a.borrow().as_ref().and_then(|a| { let app = a.borrow(); net::token(&app.dir, &me_id_of(&app)) })) else { return };
            let page = w.upgrade().map(|ui| ui.global::<Ui>().get_admin_log_page()).unwrap_or(0);
            let w = w.clone();
            std::thread::spawn(move || {
                let (stats, log) = (net::admin_stats(&token), net::admin_log(&token, page));
                let _ = slint::invoke_from_event_loop(move || {
                    let Some(ui) = w.upgrade() else { return };
                    let g = ui.global::<Ui>();
                    if let Ok(stats) = stats {
                        let get = |k: &str| stats.iter().find(|(n, _)| n == k).map(|(_, v)| *v).unwrap_or(0);
                        let tiles = [
                            (tr("Konten"), "accounts", "#8f7bff"), (tr("Gerade online"), "online", "#3ddc97"), (tr("Neu seit gestern"), "today", "#45b4ff"), (tr("Aktiv in 7 Tagen"), "week", "#2ec4d6"),
                            (tr("Offene Meldungen"), "reports", "#ff6b5e"), (tr("Gesperrt"), "banned", "#ff3d6e"), (tr("Stummgeschaltet"), "muted", "#ffa24d"), ("Uplinks", "uplinks", "#ffcf6b"),
                        ];
                        g.set_admin_stats(model(tiles.iter().map(|(label, k, tone)| StatItem { label: (*label).into(), value: get(k).to_string().into(), tone: view::color(tone) }).collect()));
                    }
                    if let Ok((log, at, pages)) = log {
                        g.set_admin_log_page(at);
                        g.set_admin_log_pages(pages);
                        g.set_admin_log(model(log.into_iter().map(|(action, detail, at, by, target)| {
                            let (what, tone) = log_words(&action);
                            LogItem { what: what.into(), detail: if action.starts_with("apply_") { rank_word(&detail).into() } else { detail.into() }, by: by.into(), target: target.into(), when: stamp_label(at).into(), tone: view::color(tone) }
                        }).collect()));
                    }
                });
            });
        });
    }
    {
        let w = ui.as_weak();
        ui.global::<Ui>().on_admin_make_code(move |id, kind, amount| {
            let Some(ui) = w.upgrade() else { return };
            let g = ui.global::<Ui>();
            let limit = if kind == "credit" { 100_000 } else { 12 };
            if amount < 1 || amount > limit {
                g.set_admin_ok(false);
                g.set_admin_msg(if kind == "credit" { tr("Guthaben-Codes gehen von 0,01 € bis 1000 €.") } else { tr("Codes gehen von 1 bis 12 Monaten.") }.into());
                return;
            }
            // the server makes it: 16 characters, XXXX-XXXX-XXXX-XXXX, instead of a long signed one
            let Some(token) = APP.with(|a| a.borrow().as_ref().and_then(|a| { let app = a.borrow(); net::token(&app.dir, &me_id_of(&app)) })) else { return };
            g.set_admin_msg(tr("Code wird erstellt …").into());
            let (w, id, kind) = (ui.as_weak(), id.to_string(), kind.to_string());
            std::thread::spawn(move || {
                let r = net::admin_code(&token, &id, &kind, amount as i64);
                let _ = slint::invoke_from_event_loop(move || {
                    let Some(ui) = w.upgrade() else { return };
                    let g = ui.global::<Ui>();
                    match r {
                        Ok(code) if !code.is_empty() => {
                            let _ = arboard::Clipboard::new().and_then(|mut c| c.set_text(code.clone()));
                            g.set_admin_code(code.into());
                            g.set_admin_ok(true);
                            g.set_admin_msg(tr("Code erstellt und kopiert. Er gilt nur für dieses Konto.").into());
                        }
                        Ok(_) => {
                            g.set_admin_ok(false);
                            g.set_admin_msg(tr("Der Server hat keinen Code geschickt.").into());
                        }
                        Err(net::NetError::Said(_, m)) => {
                            g.set_admin_ok(false);
                            g.set_admin_msg(m.into());
                        }
                        Err(_) => {
                            g.set_admin_ok(false);
                            g.set_admin_msg(tr("Der SUBNET-Server ist gerade nicht erreichbar.").into());
                        }
                    }
                });
            });
        });
    }

    {
        let w = ui.as_weak();
        ui.global::<Ui>().on_uplinks_refresh(move || {
            let Some(ui) = w.upgrade() else { return };
            load_uplinks(&ui);
        });
    }
    on!(ui, app, on_uplink_act, |ui, app, id, action, arg| {
        let g = ui.global::<Ui>();
        let Some(me) = app.me.as_ref().map(|m| m.id.clone()) else { return };
        let Some(token) = net::token(&app.dir, &me) else { return };
        let (mut sid, mut sname, mut user) = (String::new(), String::new(), String::new());
        if action == "link" {
            let Some(s) = app.data().and_then(|d| d.servers.iter().find(|s| s.name == arg.as_str()).map(|s| (s.id.clone(), s.name.clone()))) else {
                g.set_uplink_ok(false);
                g.set_uplink_msg(tr("Diesen Server gibt es nicht mehr.").into());
                return;
            };
            (sid, sname) = s;
        } else if action == "transfer" {
            user = arg.to_string();
        }
        drop(app);
        let (w, id, action) = (ui.as_weak(), id.to_string(), action.to_string());
        std::thread::spawn(move || {
            let r = net::uplink_act(&token, &id, &action, &sid, &sname, &user);
            let _ = slint::invoke_from_event_loop(move || {
                let Some(ui) = w.upgrade() else { return };
                let g = ui.global::<Ui>();
                match r {
                    Ok(()) => {
                        g.set_uplink_ok(true);
                        g.set_uplink_msg(match action.as_str() {
                            "link" => crate::lang::say(format!("Uplink auf {sname} gelinkt.")),
                            "unlink" => tr("Uplink gelöst.").to_string(),
                            "transfer" => crate::lang::say(format!("Uplink an @{} übertragen.", user.trim().trim_start_matches('@'))),
                            _ => tr("Uplink zurückgeholt.").to_string(),
                        }.into());
                    }
                    Err(net::NetError::Said(_, m)) => { g.set_uplink_ok(false); g.set_uplink_msg(m.into()); }
                    Err(net::NetError::Offline) => { g.set_uplink_ok(false); g.set_uplink_msg(tr("Der SUBNET-Server ist gerade nicht erreichbar.").into()); }
                }
                load_uplinks(&ui);
            });
        });
    });
    {
        // the team gives someone a new picture or banner, straight to the server
        let w = ui.as_weak();
        ui.global::<Ui>().on_admin_user_pic(move |id, kind| {
            let Some(token) = APP.with(|a| a.borrow().as_ref().and_then(|a| { let app = a.borrow(); net::token(&app.dir, &me_id_of(&app)) })) else { return };
            let title = if kind == "avatar" { tr("Neues Profilbild für die Person") } else { tr("Neuer Banner für die Person") };
            let w = w.clone();
            pick_file(title, tr("Bilder"), PICTURES, move |file| {
                let Ok(bytes) = fs::read(&file) else { return };
                let (id, kind, w) = (id.to_string(), kind.to_string(), w.clone());
                if let Some(ui) = w.upgrade() {
                    ui.global::<Ui>().set_admin_busy(true);
                }
                std::thread::spawn(move || {
                    let r = net::admin_picture(&token, &id, &kind, bytes);
                    let _ = slint::invoke_from_event_loop(move || {
                        let Some(ui) = w.upgrade() else { return };
                        let g = ui.global::<Ui>();
                        g.set_admin_busy(false);
                        match r {
                            Ok(_) => {
                                g.set_admin_ok(true);
                                g.set_admin_msg(if kind == "avatar" { tr("Neues Profilbild gesetzt. Die Person bekommt eine Nachricht.") } else { tr("Neuer Banner gesetzt. Die Person bekommt eine Nachricht.") }.into());
                                g.invoke_admin_refresh();
                                sync_friends(&ui);
                            }
                            Err(net::NetError::Said(_, m)) => { g.set_admin_ok(false); g.set_admin_msg(m.into()); }
                            Err(net::NetError::Offline) => { g.set_admin_ok(false); g.set_admin_msg(tr("Der SUBNET-Server ist gerade nicht erreichbar.").into()); }
                        }
                    });
                });
            });
        });
    }
    on!(ui, app, on_admin_pick, |ui, app, which| {
        drop(app);
        let title = if which == "avatar" { tr("Profilbild wählen") } else { tr("Banner wählen") };
        let which = which.to_string();
        pick_file(title, tr("Bilder"), PICTURES, move |file| {
            let name: String = file.file_name().map(|n| n.to_string_lossy().chars().take(24).collect()).unwrap_or_default();
            let g = ui.global::<Ui>();
            if which == "avatar" {
                NEW_PICS.with(|p| p.borrow_mut().0 = Some(file));
                g.set_na_avatar(name.into());
            } else {
                NEW_PICS.with(|p| p.borrow_mut().1 = Some(file));
                g.set_na_banner(name.into());
            }
        });
    });
    {
        let w = ui.as_weak();
        ui.global::<Ui>().on_admin_create(move |user, name, email, phone, pass, bio| {
            let Some(ui) = w.upgrade() else { return };
            let g = ui.global::<Ui>();
            let Some(token) = APP.with(|a| a.borrow().as_ref().and_then(|a| { let app = a.borrow(); net::token(&app.dir, &me_id_of(&app)) })) else { return };
            let (avatar, banner) = NEW_PICS.with(|p| p.borrow().clone());
            let read = |f: Option<std::path::PathBuf>| f.and_then(|f| fs::read(f).ok());
            let (avatar, banner) = (read(avatar), read(banner));
            if avatar.as_ref().map(|b| b.len() > 6 * 1024 * 1024).unwrap_or(false) || banner.as_ref().map(|b| b.len() > 6 * 1024 * 1024).unwrap_or(false) {
                g.set_admin_ok(false);
                g.set_admin_msg(tr("Bilder dürfen höchstens 6 MB groß sein.").into());
                return;
            }
            g.set_na_busy(true);
            let user = user.trim().to_lowercase();
            let name = if name.trim().is_empty() { user.clone() } else { name.trim().to_string() };
            let (email, phone, pass, bio, w) = (email.trim().to_string(), phone.to_string(), pass.to_string(), bio.trim().to_string(), w.clone());
            std::thread::spawn(move || {
                let r = net::admin_create(&token, &user, &name, &email, &phone, &pass, &bio).and_then(|id| {
                    if let Some(b) = avatar { net::admin_picture(&token, &id, "avatar", b)?; }
                    if let Some(b) = banner { net::admin_picture(&token, &id, "banner", b)?; }
                    Ok(id)
                });
                let _ = slint::invoke_from_event_loop(move || {
                    let Some(ui) = w.upgrade() else { return };
                    let g = ui.global::<Ui>();
                    g.set_na_busy(false);
                    match r {
                        Ok(_) => {
                            NEW_PICS.with(|p| *p.borrow_mut() = (None, None));
                            g.set_na_avatar("".into());
                            g.set_na_banner("".into());
                            g.set_admin_ok(true);
                            g.set_admin_msg(crate::lang::say(format!("Konto @{user} angelegt. Es kann sich jetzt mit seinem Passwort anmelden.")).into());
                            g.invoke_admin_refresh();
                        }
                        Err(net::NetError::Said(_, m)) => { g.set_admin_ok(false); g.set_admin_msg(m.into()); }
                        Err(net::NetError::Offline) => { g.set_admin_ok(false); g.set_admin_msg(tr("Der SUBNET-Server ist gerade nicht erreichbar.").into()); }
                    }
                });
            });
        });
    }

    on!(ui, app, on_redeem_badge, |ui, app, code| {
        let g = ui.global::<Ui>();
        let Some(id) = app.me.as_ref().map(|m| m.id.clone()) else { return };
        let code = code.trim().to_string();
        if !code.to_ascii_uppercase().starts_with("SNB") {
            redeem_online(&ui, &app, &code, true);
            return;
        }
        let got = badges::verify(&code, &id);
        if got.is_empty() {
            g.set_badge_ok(false);
            g.set_badge_msg(tr("Dieser Code ist ungültig oder gehört zu einem anderen Konto.").into());
            return;
        }
        let c = code.clone();
        let r = app.update(move |d, _| {
            let mut p = d.profile.clone();
            p.badge_codes.retain(|x| *x != c);
            p.badge_codes.push(c);
            userdata::set_profile(d, p)
        });
        match r {
            Ok(()) => {
                g.set_badge_ok(true);
                g.set_badge_msg(crate::lang::say(format!("Freigeschaltet: {}", got.iter().map(|b| badges::info(b).name).collect::<Vec<_>>().join(", "))).into());
            }
            Err(e) => {
                g.set_badge_ok(false);
                g.set_badge_msg(e.into());
            }
        }
        refresh(&ui, &mut app);
    });

    // ------------------------------------------------------------ Status-Studio
    on!(ui, app, on_studio_open, |ui, app| {
        let st = studio::Studio::from(app.data().and_then(|d| d.status_design).as_ref());
        let g = ui.global::<Ui>();
        g.set_st_palette(model(studio::PALETTE.iter().map(|c| view::color(c)).collect()));
        g.set_st_presets(model(studio::PRESETS.iter().map(|p| { let (_, f) = studio::preset(p); studio::frame_image(&f[f.len() / 3]) }).collect()));
        push_studio(&ui, &st);
        app.studio = Some(st);
    });
    on!(ui, app, on_studio_paint, |ui, app, idx, drag| {
        let Some(st) = app.studio.as_mut() else { return };
        let tool_before = st.tool.clone();
        if st.paint(idx.max(0) as usize, drag) || st.tool != tool_before || tool_before == "picker" {
            push_studio(&ui, st);
        }
    });
    on!(ui, app, on_studio_tool, |ui, app, tool| {
        let Some(st) = app.studio.as_mut() else { return };
        st.tool = tool.to_string();
        push_studio(&ui, st);
    });
    on!(ui, app, on_studio_color, |ui, app, i| {
        let Some(st) = app.studio.as_mut() else { return };
        if let Some(c) = studio::PALETTE.get(i.max(0) as usize) {
            st.color = c.to_string();
            if st.tool != "fill" {
                st.tool = "pen".into();
            }
        }
        push_studio(&ui, st);
    });
    on!(ui, app, on_studio_custom, |ui, app, c| {
        let Some(st) = app.studio.as_mut() else { return };
        st.color = hex(c);
        if st.tool != "fill" {
            st.tool = "pen".into();
        }
        push_studio(&ui, st);
    });
    on!(ui, app, on_studio_frame, |ui, app, i| {
        let Some(st) = app.studio.as_mut() else { return };
        st.current = (i.max(0) as usize).min(st.frames.len() - 1);
        st.playing = false;
        push_studio(&ui, st);
    });
    on!(ui, app, on_studio_add, |ui, app, copy| {
        let Some(st) = app.studio.as_mut() else { return };
        st.add_frame(copy);
        push_studio(&ui, st);
    });
    on!(ui, app, on_studio_remove, |ui, app| {
        let Some(st) = app.studio.as_mut() else { return };
        st.remove_frame();
        push_studio(&ui, st);
    });
    on!(ui, app, on_studio_move, |ui, app, dir| {
        let Some(st) = app.studio.as_mut() else { return };
        st.move_frame(dir);
        push_studio(&ui, st);
    });
    on!(ui, app, on_studio_onion, |ui, app| {
        let Some(st) = app.studio.as_mut() else { return };
        st.onion = !st.onion;
        push_studio(&ui, st);
    });
    on!(ui, app, on_studio_play, |ui, app| {
        let Some(st) = app.studio.as_mut() else { return };
        st.playing = !st.playing;
        push_studio(&ui, st);
    });
    on!(ui, app, on_studio_step, |ui, app, dir| {
        let Some(st) = app.studio.as_mut() else { return };
        let n = st.frames.len() as i32;
        st.current = ((st.current as i32 + dir).rem_euclid(n)) as usize;
        st.playing = false;
        push_studio(&ui, st);
    });
    on!(ui, app, on_studio_fps, |ui, app, fps| {
        let Some(st) = app.studio.as_mut() else { return };
        st.fps = fps.clamp(1, 30) as u32;
        ui.global::<Ui>().set_st_fps(st.fps as i32);
    });
    on!(ui, app, on_studio_name, |ui, app, name| {
        let Some(st) = app.studio.as_mut() else { return };
        st.name = name.chars().take(32).collect();
    });
    on!(ui, app, on_studio_bubble, |ui, app, i| {
        let Some(st) = app.studio.as_mut() else { return };
        if let Some(b) = studio::BUBBLES.get(i.max(0) as usize) {
            st.bubble = subnet_core::userdata::Bubble { bg: b.1.into(), fg: b.2.into(), accent: b.3.into() };
        }
        push_studio(&ui, st);
    });
    on!(ui, app, on_studio_preset, |ui, app, i| {
        let Some(st) = app.studio.as_mut() else { return };
        if let Some(name) = studio::PRESETS.get(i.max(0) as usize) {
            let (fps, frames) = studio::preset(name);
            st.fps = fps;
            st.frames = frames;
            st.current = 0;
            st.playing = true;
        }
        push_studio(&ui, st);
    });
    on!(ui, app, on_studio_save, |ui, app| {
        let Some(design) = app.studio.as_ref().map(|s| s.design()) else { return };
        let r = app.update(|d, _| {
            userdata::set_status_design(d, design)?;
            userdata::set_presence(d, PresenceKind::Custom, None)
        });
        if r.is_ok() {
            app.studio = None;
            ui.global::<Ui>().set_overlay("".into());
        }
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_studio_keep, |ui, app, slot| {
        let Some(design) = app.studio.as_ref().map(|s| s.design()) else { return };
        let g = ui.global::<Ui>();
        let r = app.update(|d, _| userdata::keep_design(d, slot.max(0) as usize, design));
        g.set_toast(if r.is_ok() { tr("Status gespeichert.") } else { tr("Das hat nicht geklappt.") }.into());
        if let Some(d) = app.data() { push_saved(&g, &d); }
    });
    on!(ui, app, on_studio_load, |ui, app, slot| {
        let Some(design) = app.data().and_then(|d| d.saved_designs.get(slot.max(0) as usize).cloned()) else { return };
        let st = studio::Studio::from(Some(&design));
        push_studio(&ui, &st);
        app.studio = Some(st);
    });
    on!(ui, app, on_studio_drop, |ui, app, slot| {
        let _ = app.update(|d, _| {
            if (slot as usize) < d.saved_designs.len() { d.saved_designs.remove(slot as usize); }
            Ok(())
        });
        if let Some(d) = app.data() { push_saved(&ui.global::<Ui>(), &d); }
    });
    on!(ui, app, on_studio_wear_saved, |ui, app, slot| {
        let _ = app.update(|d, _| {
            let Some(design) = d.saved_designs.get(slot.max(0) as usize).cloned() else { return Ok(()) };
            userdata::set_status_design(d, design)?;
            userdata::set_presence(d, PresenceKind::Custom, None)
        });
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_studio_wear, |ui, app| {
        let _ = app.update(|d, _| userdata::set_presence(d, PresenceKind::Custom, None));
        refresh(&ui, &mut app);
    });

    // ------------------------------------------------------------ window
    {
        let w = ui.as_weak();
        ui.on_win_resize(move |dir| {
            use slint::winit_030::{winit::window::ResizeDirection as R, WinitWindowAccessor};
            let d = match dir.as_str() {
                "n" => R::North,
                "s" => R::South,
                "e" => R::East,
                "w" => R::West,
                "ne" => R::NorthEast,
                "nw" => R::NorthWest,
                "se" => R::SouthEast,
                _ => R::SouthWest,
            };
            if let Some(ui) = w.upgrade() {
                ui.window().with_winit_window(|win| {
                    let _ = win.drag_resize_window(d);
                });
            }
        });
    }
    {
        let w = ui.as_weak();
        ui.on_win_drag(move || {
            use slint::winit_030::WinitWindowAccessor;
            if let Some(ui) = w.upgrade() {
                ui.window().with_winit_window(|win| {
                    let _ = win.drag_window();
                });
            }
        });
    }
    {
        let w = ui.as_weak();
        ui.on_win_minimize(move || {
            if let Some(ui) = w.upgrade() {
                ui.window().set_minimized(true);
            }
        });
    }
    {
        let w = ui.as_weak();
        ui.on_win_maximize(move || {
            if let Some(ui) = w.upgrade() {
                let m = !ui.window().is_maximized();
                ui.window().set_maximized(m);
                ui.set_is_maximized(m);
            }
        });
    }
    {
        let w = ui.as_weak();
        let a = app.clone();
        // the red button of a Mac and Alt+F4 do the same as our own X
        let c = ui.as_weak();
        ui.window().on_close_requested(move || {
            if let Some(ui) = c.upgrade() {
                ui.invoke_win_close();
            }
            slint::CloseRequestResponse::KeepWindowShown
        });
        ui.on_win_close(move || {
            let tray = a.borrow().data().map(|d| d.settings.minimize_to_tray).unwrap_or(true);
            if !tray {
                let _ = slint::quit_event_loop();
                return;
            }
            if let Some(ui) = w.upgrade() {
                let _ = ui.hide();
            }
        });
    }

    // Presence that runs out falls back to online; check twice a minute.
    let timer = slint::Timer::default();
    {
        let (w, a) = (ui.as_weak(), app.clone());
        timer.start(slint::TimerMode::Repeated, std::time::Duration::from_secs(30), move || {
            if let Some(ui) = w.upgrade() {
                refresh(&ui, &mut a.borrow_mut());
            }
        });
    }

    // Picks up what you play or hear; the test friend's song moves on too.
    clock();
    let clock_timer = slint::Timer::default();
    {
        let w = ui.as_weak();
        clock_timer.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(500), move || {
            if let Some(ui) = w.upgrade() {
                ui.global::<Ui>().set_clock(clock());
            }
        });
    }
    let act_timer = slint::Timer::default();
    {
        let (w, a) = (ui.as_weak(), app.clone());
        act_timer.start(slint::TimerMode::Repeated, std::time::Duration::from_secs(1), move || {
            let (Some(ui), Ok(mut app)) = (w.upgrade(), a.try_borrow_mut()) else { return };
            // nothing may hold up the startup animation
            if ui.get_intro() { return; }
            let now = app.act.lock().ok().and_then(|g| g.clone());
            let g = ui.global::<Ui>();
            let watching = g.get_view() == "dm" || (g.get_view() == "home" && g.get_home_page() == "friends") || g.get_view() == "server";
            app.act_ticks += 1;
            let changed = now != app.act_now;
            // what stopped goes into the history
            if changed {
                let key = |a: &activity::Activity| (a.kind.clone(), a.name.clone(), a.detail.clone());
                let list = |a: &Option<activity::Activity>| a.iter().flat_map(|p| std::iter::once(p.clone()).chain(p.also.iter().cloned())).collect::<Vec<_>>();
                let (old, new) = (list(&app.act_now), list(&now));
                let ended: Vec<activity::Activity> = old.into_iter().filter(|o| !new.iter().any(|n| key(n) == key(o))).collect();
                let t = subnet_core::account::now_secs();
                if !ended.is_empty() && app.data().is_some_and(|d| d.settings.keep_activity) {
                    let _ = app.update(|d, _| {
                        for e in ended.iter().filter(|e| t.saturating_sub(e.since) >= 30 && if e.kind == "music" { d.settings.history_music } else { d.settings.history_games }).collect::<Vec<_>>() {
                            let detail = if e.artist.is_empty() { e.detail.clone() } else { crate::lang::say(format!("{} von {}", e.detail, e.artist)) };
                            d.activity_log.push(userdata::ActLog { kind: e.kind.clone(), name: e.name.clone(), detail, start: e.since, end: t });
                        }
                        let n = d.activity_log.len();
                        if n > 80 { d.activity_log.drain(..n - 80); }
                        Ok(())
                    });
                }
            }
            app.act_now = now;
            // tell the others you are here and what you do
            if app.act_ticks % 3 == 0 {
            if let (Some(me), Some(d)) = (app.me.clone(), app.data()) {
                let hidden = view::presence_code(view::presence_kind(&d)) == "offline";
                let mine = if hidden { None } else { friends::mine(&app, &d) };
                // writing a file can take long when a virus scanner looks at it
                let (dir, id) = (app.dir.clone(), me.id.clone());
                std::thread::spawn(move || live::publish(&dir, &id, mine.as_ref()));
            }
            }
            if changed || (watching && app.act_ticks % 6 == 0) {
                refresh(&ui, &mut app);
            }
        });
    }

    // Animates the worn status dot and the studio preview.
    let anim = slint::Timer::default();
    {
        let (w, a) = (ui.as_weak(), app.clone());
        anim.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(33), move || {
            let (Some(ui), Ok(mut app)) = (w.upgrade(), a.try_borrow_mut()) else { return };
            let g = ui.global::<Ui>();
            let ms = app.clock.elapsed().as_millis() as u64;
            if app.worn.len() > 1 {
                let i = (ms * app.worn_fps as u64 / 1000) as usize % app.worn.len();
                if i != app.worn_shown {
                    app.worn_shown = i;
                    g.set_custom_dot(app.worn[i].clone());
                }
            }
            // drawn dots of others: 15 steps a second are enough and keep the lists light
            let step = (ms / 66) as i32;
            if g.get_dot_step() != step {
                g.set_dot_step(step);
            }
            if g.get_overlay() != "studio" {
                app.studio = None;
                return;
            }
            if let Some(st) = app.studio.as_mut() {
                if st.playing && st.frames.len() > 1 {
                    let i = (ms * st.fps as u64 / 1000) as usize % st.frames.len();
                    if i != st.tick {
                        st.tick = i;
                        g.set_st_preview(studio::frame_image(&st.frames[i]));
                    }
                }
            }
        });
    }

    // unpack the badge sheets while the startup animation runs
    {
        let w = ui.as_weak();
        std::thread::spawn(move || {
            let sheets: [(&[u8], fn(&Ui, Image)); 8] = [
                (include_bytes!("../ui/badges/founder-flow.png"), |g, i| g.set_founder_sheet(i)),
                (include_bytes!("../ui/badges/admin-flow.png"), |g, i| g.set_admin_sheet(i)),
                (include_bytes!("../ui/badges/shine.png"), |g, i| g.set_shine_sheet(i)),
                (include_bytes!("../ui/badges/stage-light.png"), |g, i| g.set_stage_light(i)),
                (include_bytes!("../ui/badges/stage-parts.png"), |g, i| g.set_stage_parts(i)),
                (include_bytes!("../ui/badges/creator-flow.png"), |g, i| g.set_creator_sheet(i)),
                (include_bytes!("../ui/badges/schwimmer-face.png"), |g, i| g.set_swimmer_sheet(i)),
                (include_bytes!("../ui/badges/fx/fiber-light.png"), |g, i| g.set_fiber_light(i)),
            ];
            for (bytes, set) in sheets {
                let Some(px) = wallet::pixels(bytes) else { continue };
                let _ = w.upgrade_in_event_loop(move |ui| set(&ui.global::<Ui>(), Image::from_rgba8(px)));
            }
        });
    }
    let g = ui.global::<Ui>();
    g.on_intro_mark(intro::mark);
    g.on_fiber_mark(fiber::frame);
    g.on_crystal(crystal::show);
    // what moves on its own rests while another window is in front
    {
        use slint::winit_030::{winit::event::WindowEvent, EventResult, WinitWindowAccessor};
        let weak = ui.as_weak();
        ui.window().on_winit_window_event(move |_, e| {
            if let (WindowEvent::Focused(on), Some(ui)) = (e, weak.upgrade()) {
                ui.global::<Theme>().set_awake(*on);
            }
            EventResult::Propagate
        });
    }
    #[cfg(windows)]
    {
        g.on_film_start(film::start);
        g.on_film_frame(film::frame);
    }
    g.on_intro_trail(intro::trail);
    g.on_crisp(|img, px| wallet::crisp(img, px));
    g.on_badge_big(|id| tier_art::big(&id).map(wallet::picture).unwrap_or_default());
    g.on_scratch_reset(scratch::reset);
    g.on_scratch_rub(|x, y, start| scratch::rub(x, y, start));
    g.on_scratch_cleared(scratch::cleared);
    g.on_badge_card(|id, rarity| tier_art::card(&id, &rarity).map(wallet::picture).unwrap_or_default());
    devshot::start(&ui);
    let _tray = tray::start(&ui);
    let hidden = _tray.is_some() && std::env::args().any(|a| a == "--minimized");
    if hidden {
        ui.set_intro(false);
    } else {
        ui.show()?;
    }
    slint::run_event_loop_until_quit()?;
    if let Ok(a) = app.try_borrow() {
        if let Some(me) = &a.me {
            live::leave(&a.dir, &me.id);
        }
    }
    quit()
}

#[cfg(test)]
mod tests {
    #[test]
    fn favourite_reactions_come_first() {
        let log = |l: &[&str]| super::quick_reacts(&l.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        assert_eq!(log(&[]), ["👍", "❤️", "😂", "🔥", "🎉"]);
        assert_eq!(log(&["A", "B", "B", "A", "B", "C", "D"]), ["B", "A", "D", "C", "👍"]);
        assert_eq!(log(&["👍"]), ["👍", "❤️", "😂", "🔥", "🎉"]);
    }
    #[test]
    fn the_history_is_short_and_smart() {
        use subnet_core::userdata::{ActLog, Settings};
        let e = |k: &str, n: &str, d: &str, start: u64| ActLog { kind: k.into(), name: n.into(), detail: d.into(), start, end: start + 60 };
        let mut log = vec![e("game", "Rust", "", 1), e("game", "Rust", "", 100)];
        log.extend((0..30).map(|i| e("music", "Spotify", &format!("Lied {i}"), 200 + i)));
        let mut s = Settings::default();
        let all = super::history_items(&log, &s);
        assert_eq!(all.len(), 10);
        assert_eq!((all[0].detail.as_str(), all[9].name.as_str(), all[9].span.as_str()), ("Lied 29", "Rust", "2 Min."));
        s.history_music = false;
        assert_eq!(super::history_items(&log, &s).len(), 1);
        s.history_games = false;
        assert!(super::history_items(&log, &s).is_empty());
    }
    #[test]
    fn the_test_friend_hears_when_you_want_a_call() {
        assert!(crate::friends::wants_call("Ruf mich an!") && crate::friends::wants_call("ruf an"));
        assert!(!crate::friends::wants_call("Hallo, wie geht es dir?"));
    }

    #[test]
    fn songs_open_with_safe_links() {
        assert_eq!(super::song_link("Für & \"x\"", "A", true), "spotify:search:F%C3%BCr%20%26%20%22x%22%20A");
        assert_eq!(super::song_link("a", "b", false), "https://open.spotify.com/search/a%20b");
    }
    #[test]
    fn strangers_files_never_run() {
        let safe = |n: &str| super::safe_to_open(std::path::Path::new(n));
        assert!(safe("a.mp4") && safe("Bild.PNG") && safe("log.txt"));
        assert!(!["a.exe", "a.png.exe", "a.bat", "a.lnk", "a.html", "a.svg", "a.png ", "a.exe.", "a"].iter().any(|n| safe(n)));
    }
    #[test]
    fn unsent_messages_survive_a_restart() {
        let dir = std::env::temp_dir().join(format!("subnet-out-{}", subnet_core::account::new_id()));
        let ev = |k: &str| ("ben".to_string(), serde_json::json!({ "k": k }));
        super::keep_unsent(&dir, "anna", vec![ev("msg"), ev("call")]);
        super::OUTBOX.with(|o| o.borrow_mut().clear());
        super::load_unsent(&dir, "other");
        assert!(super::OUTBOX.with(|o| o.borrow().is_empty()));
        super::load_unsent(&dir, "anna");
        // a call is over by then
        assert_eq!(super::OUTBOX.take(), [("anna".to_string(), "ben".to_string(), serde_json::json!({ "k": "msg" }))]);
        super::keep_unsent(&dir, "anna", vec![]);
        assert!(!super::outbox_file(&dir, "anna").exists());
        let _ = std::fs::remove_dir_all(dir);
    }
    #[test]
    fn time_left_leaves_out_zeros() {
        assert_eq!([30, 7200, 7260, 86_400, 90_000].map(super::time_left), ["noch 1 Minute", "noch 2 Stunden", "noch 2 Stunden und 1 Minute", "noch 1 Tag", "noch 1 Tag und 1 Stunde"]);
    }
    #[test]
    fn bio_emotes_split_into_words() {
        let img = |s: &str| (s == "cat").then(slint::Image::default);
        assert!(super::bio_parts("nur Text", img).is_empty());
        let p = super::bio_parts("hallo {e:cat} du {e:nix} {e:", img);
        let words: Vec<(String, bool)> = p.iter().map(|b| (b.text.to_string(), b.gg)).collect();
        assert_eq!(words, [("hallo".into(), false), ("".into(), true), ("du".into(), false), ("{e:nix}".into(), false), ("{e:".into(), false)]);
    }
    #[test]
    fn windows_start_in_the_middle() {
        assert_eq!(super::centered((3440.0, 1440.0, 1.0), 600.0, 800.0), (1420, 320, 600, 800));
        assert_eq!(super::centered((3840.0, 2160.0, 1.5), 600.0, 800.0), (1470, 480, 900, 1200));
        // too tall for the screen: ends at the taskbar
        assert_eq!(super::centered((1366.0, 768.0, 1.0), 600.0, 800.0), (383, 0, 600, 720));
    }
}
