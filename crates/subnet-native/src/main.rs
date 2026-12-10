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
mod view;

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

fn open_url(url: &str) {
    if url.starts_with("http://") || url.starts_with("https://") {
        let _ = std::process::Command::new("rundll32").args(["url.dll,FileProtocolHandler", url]).spawn();
    }
}

fn switch_item(label: &str, sub: &str, icon: &str, server: &str, channel: &str, page: &str) -> SwitchItem {
    SwitchItem { label: label.into(), sub: sub.into(), icon: icon.into(), server: server.into(), channel: channel.into(), page: page.into() }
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
    g.set_initials(view::initials(&me.display_name).into());
    g.set_bio(data.profile.bio.clone().into());
    g.set_status_text(data.profile.status_text.clone().into());
    g.set_accent(view::color(&data.profile.accent_color));
    g.set_subnet_id(view::subnet_id(&me.id).into());
    let kind = view::presence_kind(&data);
    g.set_presence(view::presence_code(kind).into());
    g.set_presence_label(view::presence_label(kind, &data).into());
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
            let Some($u) = w.upgrade() else { return };
            #[allow(unused_mut, unused_variables)]
            let mut $a = a.borrow_mut();
            $body
        });
    }};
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
    }
    refresh(&ui, &mut app.borrow_mut());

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
        ui.on_create_account(move |user, name, pass, remember| {
            let ui = w.unwrap();
            let mut app = a.borrow_mut();
            match app.accounts.create(user.trim(), name.trim(), &pass) {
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
    ui.on_win_close(|| {
        let _ = slint::quit_event_loop();
    });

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

    devshot::start(&ui);
    ui.run()
}
