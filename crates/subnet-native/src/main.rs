//! SUBNET native desktop app.
//!
//! The whole interface is drawn by Slint directly on the GPU (OpenGL, with a
//! software fallback). There is no browser engine and no web view: the EXE is
//! the app. Data lives in the same place as before (%APPDATA%\net.subnet.desktop),
//! so existing accounts, servers and messages carry over.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod devshot;
mod links;
mod sound;
mod audio;
mod studio;
mod badges;
mod view;
mod tray;

use std::{cell::RefCell, collections::HashMap, fs, path::PathBuf, rc::Rc};

use slint::{Color, ComponentHandle, Image, ModelRc, SharedString, VecModel};
use subnet_core::{
    media::MediaStore,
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
    studio: Option<studio::Studio>,
    /// Frames of the status you wear, ready to draw, and their speed.
    worn: Vec<Image>,
    worn_fps: u32,
    worn_shown: usize,
    clock: std::time::Instant,
}

impl App {
    fn data(&self) -> Option<UserData> {
        let me = self.me.as_ref()?;
        self.data.load(&me.id).ok()
    }

    fn update<T>(&self, change: impl FnOnce(&mut UserData, &str) -> Result<T, userdata::DataError>) -> Result<T, String> {
        let me = self.me.as_ref().ok_or("account")?;
        self.data.update(&me.id, |d| change(d, &me.id)).map_err(|e| data_error(&e.code()).to_string())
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
        self.read.insert(channel.to_string(), at);
        if let Some(path) = self.read_path() {
            let body: String = self.read.iter().map(|(k, v)| format!("{k}={v}\n")).collect();
            let _ = fs::write(path, body);
        }
    }

    fn image(&self, file: &Option<String>) -> Option<Image> {
        let name = file.as_ref()?;
        Image::load_from_path(&self.media.dir().join(name)).ok()
    }
}

fn app_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("SUBNET_DATA_DIR") {
        return PathBuf::from(dir);
    }
    let base = std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
    base.join("net.subnet.desktop")
}

fn auth_error(code: &str) -> &'static str {
    match code {
        "username_invalid" => "Der Benutzername braucht 3 bis 24 Zeichen: Buchstaben, Zahlen, Punkt, Strich oder Unterstrich.",
        "username_taken" => "Diesen Benutzernamen gibt es auf diesem PC schon.",
        "display_name_invalid" => "Der Anzeigename darf höchstens 32 Zeichen haben.",
        "password_too_short" => "Das Passwort braucht mindestens 8 Zeichen.",
        "invalid_credentials" => "Benutzername oder Passwort stimmen nicht.",
        "email_invalid" => "Das sieht nicht nach einer E-Mail-Adresse aus, z. B. du@beispiel.de.",
        "email_taken" => "Diese E-Mail-Adresse gehört auf diesem PC schon zu einem Konto.",
        _ => "Das hat nicht geklappt. Versuch es noch einmal.",
    }
}

fn data_error(code: &str) -> &'static str {
    match code {
        "invalid_name" => "Der Name braucht 1 bis 48 Zeichen.",
        "invalid_bio" => "Die Bio darf höchstens 190 Zeichen haben.",
        "invalid_status_text" => "Der Statustext darf höchstens 64 Zeichen haben.",
        "invalid_content" => "Nachrichten dürfen höchstens 4000 Zeichen haben.",
        "not_found" => "Das gibt es nicht mehr.",
        _ => "Das hat nicht geklappt. Versuch es noch einmal.",
    }
}

fn hex(c: Color) -> String {
    format!("#{:02x}{:02x}{:02x}", c.red(), c.green(), c.blue())
}

fn model<T: Clone + 'static>(v: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(v))
}

pub fn open_url(url: &str) {
    if url.starts_with("http://") || url.starts_with("https://") {
        let _ = std::process::Command::new("rundll32").args(["url.dll,FileProtocolHandler", url]).spawn();
    }
}

fn switch_item(label: &str, sub: &str, icon: &str, server: &str, channel: &str, page: &str) -> SwitchItem {
    SwitchItem { label: label.into(), sub: sub.into(), icon: icon.into(), server: server.into(), channel: channel.into(), page: page.into() }
}

fn member_since(ts: u64) -> String {
    use chrono::{Datelike, TimeZone};
    const MONTHS: [&str; 12] = ["Januar", "Februar", "März", "April", "Mai", "Juni", "Juli", "August", "September", "Oktober", "November", "Dezember"];
    match chrono::Local.timestamp_opt(ts as i64, 0).single() {
        Some(d) => format!("{}. {} {}", d.day(), MONTHS[d.month0() as usize], d.year()),
        None => String::new(),
    }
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
    g.set_s_reduce_motion(s.reduce_motion);
    g.set_s_spam(s.spam_filter.clone().into());
    g.set_s_volume(s.sound_volume);
    g.set_s_input(s.input_device.clone().unwrap_or_default().into());
    g.set_s_output(s.output_device.clone().unwrap_or_default().into());
}

/// Copies the saved profile into the editor's draft.
fn reset_draft(ui: &AppWindow, app: &mut App) {
    let (Some(me), Some(d)) = (app.me.clone(), app.data()) else { return };
    let g = ui.global::<Ui>();
    g.set_d_name(me.display_name.into());
    g.set_d_bio(d.profile.bio.clone().into());
    g.set_d_status(d.profile.status_text.clone().into());
    g.set_d_accent(view::color(&d.profile.accent_color));
    app.draft_avatar = d.profile.avatar.clone();
    app.draft_banner = d.profile.banner.clone();
    let av = app.image(&app.draft_avatar);
    g.set_d_has_avatar(av.is_some());
    g.set_d_avatar(av.unwrap_or_default());
    let bn = app.image(&app.draft_banner);
    g.set_d_has_banner(bn.is_some());
    g.set_d_banner(bn.unwrap_or_default());
    g.set_d_media_dirty(false);
    g.set_d_error("".into());
}

fn media_error(code: &str) -> &'static str {
    match code {
        "too_large" => "Das Bild ist größer als 10 MB.",
        "unsupported_type" => "Das Format geht nicht. Nimm PNG, JPG, WEBP oder GIF.",
        _ => "Das Bild konnte nicht gespeichert werden.",
    }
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
    let g = ui.global::<Ui>();
    let Some(me) = app.me.clone() else {
        ui.set_signed_in(false);
        return;
    };
    let Some(data) = app.data() else { return };
    ui.set_signed_in(true);
    g.set_display_name(me.display_name.clone().into());
    g.set_username(me.username.clone().into());
    g.set_email(me.email.clone().into());
    g.set_initials(view::initials(&me.display_name).into());
    g.set_bio(data.profile.bio.clone().into());
    g.set_status_text(data.profile.status_text.clone().into());
    g.set_accent(view::color(&data.profile.accent_color));
    g.set_subnet_id(view::subnet_id(&me.id).into());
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
    let mine = badges::resolve(&data.profile.badge_codes, &me.id);
    g.set_badges(model(
        badges::BADGES
            .iter()
            .map(|b| BadgeItem { id: b.id.into(), name: b.name.into(), desc: b.desc.into(), how: b.how.into(), rarity: b.rarity.into(), owned: mine.contains(&b.id) })
            .collect(),
    ));
    g.set_staff(mine.contains(&"founder") || mine.contains(&"moderator"));
    g.set_founder(mine.contains(&"founder"));
    g.set_my_badges(model(mine.iter().map(|b| SharedString::from(*b)).collect()));
    match &data.status_design {
        Some(d) if !d.frames.is_empty() => {
            app.worn = d.frames.iter().map(|f| studio::frame_image(f)).collect();
            app.worn_fps = d.fps.clamp(1, 30);
            app.worn_shown = usize::MAX;
            g.set_has_design(true);
            g.set_custom_dot(app.worn[0].clone());
            g.set_st_name_worn(if d.name.is_empty() { "Eigener Status".into() } else { d.name.clone().into() });
        }
        _ => {
            app.worn.clear();
            g.set_has_design(false);
        }
    }
    g.set_mic_muted(data.settings.mic_muted);
    g.set_deafened(data.settings.deafened);
    g.set_link_protection(data.settings.link_protection);
    g.set_spam_filter_label(
        match data.settings.spam_filter.as_str() {
            "all" => "alle Nachrichten",
            "off" => "aus",
            _ => "Nachrichten von Fremden",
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
    let unread = |server: &userdata::Server, channel: &str| -> i32 {
        let mark = read.get(channel).copied().unwrap_or(0);
        server.messages.iter().filter(|m| m.channel_id == channel && m.author_id != me.id && m.created_at > mark).count() as i32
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
                has_icon: icon.is_some(),
                icon: icon.unwrap_or_default(),
            }
        })
        .collect();
    g.set_servers(model(servers));

    let server = data.servers.iter().find(|s| s.id == app.server);
    g.set_active_server(server.map(|s| s.id.clone()).unwrap_or_default().into());
    g.set_active_channel("".into());
    if let Some(server) = server {
        g.set_server_name(server.name.clone().into());
        g.set_server_owner(server.owner_id == me.id);
        let channels: Vec<ChannelItem> = server
            .channels
            .iter()
            .map(|c| ChannelItem { id: c.id.clone().into(), name: c.name.clone().into(), voice: c.kind == ChannelKind::Voice, unread: unread(server, &c.id) })
            .collect();
        g.set_channels(model(channels));
        if let Some(channel) = server.channels.iter().find(|c| c.id == app.channel) {
            g.set_active_channel(channel.id.clone().into());
            g.set_channel_name(channel.name.clone().into());
            g.set_channel_voice(channel.kind == ChannelKind::Voice);
            g.set_messages(model(view::messages(server, &channel.id, &me, &data)));
            let own = server.messages.iter().rev().find(|m| m.channel_id == channel.id && m.author_id == me.id);
            g.set_last_own_id(own.map(|m| m.id.clone()).unwrap_or_default().into());
            g.set_last_own_text(own.map(|m| m.content.clone()).unwrap_or_default().into());
        } else {
            g.set_messages(model(vec![]));
        }
    }

    // Ctrl+K targets.
    let mut items = vec![
        switch_item("Freunde", "Startseite", "friends", "", "", "friends"),
        switch_item("Nachrichtenanfragen", "Startseite", "inbox", "", "", "requests"),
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

fn bump_scroll(ui: &AppWindow) {
    let g = ui.global::<Ui>();
    g.set_scroll_token(g.get_scroll_token() + 1);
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

fn screen(ui: &AppWindow) -> Option<(f32, f32, f32, f32)> {
    use slint::winit_030::WinitWindowAccessor;
    ui.window()
        .with_winit_window(|win| {
            win.current_monitor().map(|m| {
                let sf = m.scale_factor();
                let s = m.size().to_logical::<f32>(sf);
                let p = m.position().to_logical::<f32>(sf);
                (p.x, p.y, s.width, s.height - 48.0)
            })
        })
        .flatten()
}

fn fit_screen(ui: &AppWindow, w: f32, h: f32) -> (f32, f32) {
    match screen(ui) {
        Some((_, _, sw, sh)) => (w.min(sw), h.min(sh)),
        None => (w, h),
    }
}

fn clamp_screen(ui: &AppWindow, x: f32, y: f32, w: f32, h: f32) -> (f32, f32) {
    match screen(ui) {
        Some((sx, sy, sw, sh)) => (x.clamp(sx, (sx + sw - w).max(sx)), y.clamp(sy, (sy + sh - h).max(sy))),
        None => (x, y),
    }
}

fn center_window(ui: &AppWindow, w: f32, h: f32) {
    if let Some((sx, sy, sw, sh)) = screen(ui) {
        let (w, h) = (w.min(sw), h.min(sh));
        ui.window().set_size(slint::LogicalSize::new(w, h));
        ui.window().set_position(slint::LogicalPosition::new(sx + (sw - w) / 2.0, sy + (sh - h) / 2.0));
    }
}

fn main() -> Result<(), slint::PlatformError> {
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
    }));
    app.borrow_mut().load_read();

    let ui = AppWindow::new()?;
    let version: SharedString = subnet_core::version::display_version(env!("CARGO_PKG_VERSION")).into();
    ui.set_version(version.clone());
    {
        let g = ui.global::<Ui>();
        g.set_version(version);
        g.set_templates(model(view::templates()));
        g.set_durations(model(view::durations()));
        g.set_sample_activity(model(view::sample_activity()));
        g.on_initials_of(|n| view::server_initials(&n).into());
        g.on_slug(|n| view::slug(&n).into());
        g.on_user_initials(|n| view::initials(&n).into());
        g.on_matches(|hay, q| hay.to_lowercase().contains(q.trim().to_lowercase().as_str()));
    }
    refresh(&ui, &mut app.borrow_mut());
    {
        let a = app.borrow();
        let settings = a.data().map(|d| d.settings);
        let calm = settings.as_ref().map(|s| s.reduce_motion).unwrap_or(false);
        let sound_on = settings.as_ref().map(|s| s.startup_sound).unwrap_or(true);
        let volume = settings.as_ref().map(|s| s.sound_volume).unwrap_or(0.6);
        if calm || std::env::var_os("SUBNET_NO_INTRO").is_some() {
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
        let (w0, h0) = if compact { AUTH_SIZE } else { APP_SIZE };
        ui.window().set_size(slint::LogicalSize::new(w0, h0));
        let w = ui.as_weak();
        slint::Timer::single_shot(std::time::Duration::from_millis(1), move || {
            if let Some(ui) = w.upgrade() {
                center_window(&ui, w0, h0);
            }
        });
    }
    {
        let w = ui.as_weak();
        let timer = Rc::new(slint::Timer::default());
        let target = Rc::new(std::cell::Cell::new(None::<bool>));
        ui.on_morph(move |to_app| {
            let Some(ui) = w.upgrade() else { return };
            if target.get() == Some(to_app) && timer.running() {
                return;
            }
            if !to_app && ui.window().is_maximized() {
                ui.window().set_maximized(false);
            }
            if !to_app && !ui.get_compact() && !timer.running() && target.get().is_none() && ui.window().size().width as f32 / ui.window().scale_factor() < 700.0 {
                return;
            }
            target.set(Some(to_app));
            if !to_app {
                ui.set_compact(true);
            }
            let (tw, th) = if to_app { APP_SIZE } else { AUTH_SIZE };
            let (tw, th) = fit_screen(&ui, tw, th);
            let sf = ui.window().scale_factor();
            let size = ui.window().size().to_logical(sf);
            let pos = ui.window().position().to_logical(sf);
            let (cx, cy) = (pos.x + size.width / 2.0, pos.y + size.height / 2.0);
            let (tx, ty) = clamp_screen(&ui, cx - tw / 2.0, cy - th / 2.0, tw, th);
            let start = std::time::Instant::now();
            let (w2, t2) = (ui.as_weak(), timer.clone());
            timer.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(12), move || {
                let Some(ui) = w2.upgrade() else { return };
                let k = (start.elapsed().as_secs_f32() / 0.42).min(1.0);
                let e = 1.0 - (1.0 - k).powi(3);
                ui.window().set_size(slint::LogicalSize::new(size.width + (tw - size.width) * e, size.height + (th - size.height) * e));
                ui.window().set_position(slint::LogicalPosition::new(pos.x + (tx - pos.x) * e, pos.y + (ty - pos.y) * e));
                if k >= 1.0 {
                    if to_app {
                        ui.set_compact(false);
                    }
                    t2.stop();
                }
            });
        });
    }

    // ------------------------------------------------------------ accounts
    {
        let (w, a) = (ui.as_weak(), app.clone());
        ui.on_login(move |user, pass, remember| {
            let ui = w.unwrap();
            let mut app = a.borrow_mut();
            match app.accounts.login(user.trim(), &pass) {
                Ok(acc) => {
                    if remember { let _ = app.session.set(&acc.id); } else { app.session.clear(); }
                    app.me = Some(acc);
                    app.load_read();
                    ui.set_auth_error("".into());
                    ui.global::<Ui>().set_view("home".into());
                    refresh(&ui, &mut app);
                }
                Err(e) => ui.set_auth_error(auth_error(e.code()).into()),
            }
        });
    }
    {
        let (w, a) = (ui.as_weak(), app.clone());
        ui.on_create_account(move |user, name, email, pass, remember| {
            let ui = w.unwrap();
            let mut app = a.borrow_mut();
            match app.accounts.create_with_email(user.trim(), name.trim(), email.trim(), &pass) {
                Ok(acc) => {
                    if remember { let _ = app.session.set(&acc.id); } else { app.session.clear(); }
                    app.me = Some(acc);
                    app.load_read();
                    ui.set_auth_error("".into());
                    ui.global::<Ui>().set_view("home".into());
                    refresh(&ui, &mut app);
                }
                Err(e) => ui.set_auth_error(auth_error(e.code()).into()),
            }
        });
    }
    on!(ui, app, on_sign_out, |ui, app| {
        app.session.clear();
        app.me = None;
        app.server.clear();
        app.channel.clear();
        ui.global::<Ui>().set_overlay("".into());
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
        refresh(&ui, &mut app);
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
    on!(ui, app, on_send, |ui, app, text| {
        let (server, channel) = (app.server.clone(), app.channel.clone());
        let text = text.trim().to_string();
        if text.is_empty() {
            return;
        }
        if let Err(e) = app.update(|d, me| userdata::send_message(d, &server, &channel, me, &text).map(|_| ())) {
            ui.global::<Ui>().set_toast(e.into());
        }
        refresh(&ui, &mut app);
        bump_scroll(&ui);
    });
    on!(ui, app, on_edit_message, |ui, app, id, text| {
        let server = app.server.clone();
        let _ = app.update(|d, me| userdata::edit_message(d, &server, &id, me, text.trim()).map(|_| ()));
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_delete_message, |ui, app, id| {
        let server = app.server.clone();
        let _ = app.update(|d, me| userdata::delete_message(d, &server, &id, me));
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
    ui.global::<Ui>().on_copy(|text| {
        if let Ok(mut c) = arboard::Clipboard::new() {
            let _ = c.set_text(text.to_string());
        }
    });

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
        let file = rfd::FileDialog::new().set_title("Serverbild wählen").add_filter("Bilder", &["png", "jpg", "jpeg", "webp", "gif"]).pick_file();
        let Some(file) = file else { return };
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
                    "too_large" => "Das Bild ist größer als 10 MB.",
                    "unsupported_type" => "Das Format geht nicht. Nimm PNG, JPG, WEBP oder GIF.",
                    _ => "Das Bild konnte nicht gespeichert werden.",
                }
                .into(),
            ),
        }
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
        match app.update(|d, _| userdata::update_server(d, &id, &name, icon, &color).map(|_| ())) {
            Ok(()) => g.set_overlay("".into()),
            Err(e) => g.set_form_error(e.into()),
        }
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_delete_server, |ui, app, id| {
        let _ = app.update(|d, _| userdata::delete_server(d, &id));
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_create_channel, |ui, app, server, kind, name| {
        let kind = if kind == "voice" { ChannelKind::Voice } else { ChannelKind::Text };
        let g = ui.global::<Ui>();
        match app.update(|d, _| userdata::create_channel(d, &server, &name, kind).map(|c| c.id)) {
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
            let v = value.trim();
            let code = v.strip_prefix("subnet://join/").unwrap_or(v);
            let ok = (6..=12).contains(&code.len()) && code.chars().all(|c| c.is_ascii_alphanumeric());
            g.set_invite_ok(ok);
            g.set_invite_msg(
                if ok {
                    format!("Einladung {code} erkannt. Beitreten über Einladungen geht live, sobald SUBNET Geräte miteinander verbindet.")
                } else {
                    "Das ist keine gültige Einladung. Sie sieht aus wie in den Beispielen unten.".to_string()
                }
                .into(),
            );
        }
    });

    // ------------------------------------------------------------ profile, voice + status
    on!(ui, app, on_set_status_text, |ui, app, text| {
        let text: String = text.trim().chars().take(64).collect();
        let _ = app.update(|d, _| {
            let mut p = d.profile.clone();
            p.status_text = text;
            userdata::set_profile(d, p)
        });
        refresh(&ui, &mut app);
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
                _ => {}
            }
            Ok(())
        });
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
        app.sound.play(&name, vol);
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
            g.set_mic_testing(false);
            if !on {
                return;
            }
            let device = app.data().and_then(|d| d.settings.input_device);
            match audio::MicTest::start(device.as_deref()) {
                Ok(test) => {
                    app.mic = Some(test);
                    g.set_mic_testing(true);
                    g.set_mic_error("".into());
                    let (w2, a2) = (w.clone(), a.clone());
                    t.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(50), move || {
                        let (Some(ui), Ok(app)) = (w2.upgrade(), a2.try_borrow()) else { return };
                        if let Some(m) = &app.mic {
                            ui.global::<Ui>().set_mic_level(m.level());
                        }
                    });
                }
                Err(_) => g.set_mic_error(
                    "Kein Zugriff aufs Mikrofon. Prüfe in Windows unter Einstellungen > Datenschutz und Sicherheit > Mikrofon, ob Desktop-Apps es nutzen dürfen.".into(),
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
    on!(ui, app, on_change_email, |ui, app, email| {
        let g = ui.global::<Ui>();
        let Some(id) = app.me.as_ref().map(|m| m.id.clone()) else { return };
        match app.accounts.set_email(&id, &email) {
            Ok(acc) => {
                app.me = Some(acc);
                g.set_account_dialog("".into());
            }
            Err(e) => g.set_account_error(auth_error(e.code()).into()),
        }
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_change_password, |ui, app, current, next, confirm| {
        let g = ui.global::<Ui>();
        if next != confirm {
            g.set_account_error("Die neuen Passwörter stimmen nicht überein.".into());
            return;
        }
        let Some(id) = app.me.as_ref().map(|m| m.id.clone()) else { return };
        match app.accounts.change_password(&id, &current, &next) {
            Ok(()) => {
                g.set_account_dialog("".into());
                g.set_toast("Passwort geändert".into());
            }
            Err(e) => g.set_account_error(
                match e.code() {
                    "invalid_credentials" => "Das aktuelle Passwort stimmt nicht.",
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
                if let Some(p) = app.read_path() {
                    let _ = fs::remove_file(p);
                }
                app.session.clear();
                app.me = None;
                app.server.clear();
                app.channel.clear();
                g.set_account_dialog("".into());
                g.set_overlay("".into());
            }
            Err(e) => g.set_account_error(
                match e.code() {
                    "invalid_credentials" => "Das Passwort stimmt nicht.",
                    c => auth_error(c),
                }
                .into(),
            ),
        }
        refresh(&ui, &mut app);
    });
    on!(ui, app, on_draft_pick, |ui, app, which| {
        let title = if which == "avatar" { "Profilbild wählen" } else { "Banner wählen" };
        let Some(file) = rfd::FileDialog::new().set_title(title).add_filter("Bilder", &["png", "jpg", "jpeg", "webp", "gif"]).pick_file() else { return };
        let g = ui.global::<Ui>();
        let saved = fs::read(&file).map_err(|_| "storage".to_string()).and_then(|b| app.media.save(&b).map_err(|e| e.code().to_string()));
        match saved {
            Ok(name) => {
                let img = app.image(&Some(name.clone())).unwrap_or_default();
                if which == "avatar" {
                    app.draft_avatar = Some(name);
                    g.set_d_has_avatar(true);
                    g.set_d_avatar(img);
                } else {
                    app.draft_banner = Some(name);
                    g.set_d_has_banner(true);
                    g.set_d_banner(img);
                }
                g.set_d_media_dirty(true);
                g.set_d_error("".into());
            }
            Err(code) => g.set_d_error(media_error(&code).into()),
        }
    });
    on!(ui, app, on_draft_clear, |ui, app, which| {
        let g = ui.global::<Ui>();
        if which == "avatar" {
            app.draft_avatar = None;
            g.set_d_has_avatar(false);
        } else {
            app.draft_banner = None;
            g.set_d_has_banner(false);
        }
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
        let (avatar, banner) = (app.draft_avatar.clone(), app.draft_banner.clone());
        let (bio, status, accent) = (g.get_d_bio().trim().to_string(), g.get_d_status().trim().to_string(), hex(g.get_d_accent()));
        let r = app.update(|d, _| {
            let mut p = d.profile.clone();
            p.bio = bio;
            p.status_text = status;
            p.accent_color = accent;
            p.avatar = avatar;
            p.banner = banner;
            userdata::set_profile(d, p)
        });
        refresh(&ui, &mut app);
        match r {
            Ok(()) => reset_draft(&ui, &mut app),
            Err(e) => g.set_d_error(e.into()),
        }
    });

    on!(ui, app, on_redeem_badge, |ui, app, code| {
        let g = ui.global::<Ui>();
        let Some(id) = app.me.as_ref().map(|m| m.id.clone()) else { return };
        let code = code.trim().to_string();
        let got = badges::verify(&code, &id);
        if got.is_empty() {
            g.set_badge_ok(false);
            g.set_badge_msg("Dieser Code ist ungültig oder gehört zu einem anderen Konto.".into());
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
                g.set_badge_msg(format!("Freigeschaltet: {}", got.iter().map(|b| badges::info(b).name).collect::<Vec<_>>().join(", ")).into());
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
    on!(ui, app, on_studio_wear, |ui, app| {
        let _ = app.update(|d, _| userdata::set_presence(d, PresenceKind::Custom, None));
        refresh(&ui, &mut app);
    });

    // ------------------------------------------------------------ window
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
        ui.on_win_close(move || {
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

    devshot::start(&ui);
    let _tray = tray::start(&ui);
    ui.show()?;
    slint::run_event_loop_until_quit()?;
    std::process::exit(0)
}
