//! SUBNET native desktop app.
//!
//! The whole interface is drawn by Slint directly on the GPU (OpenGL, with a
//! software fallback). There is no browser engine and no web view: the EXE is
//! the app. Data lives in the same place as before (%APPDATA%\net.subnet.desktop),
//! so existing accounts, servers and messages carry over.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod devshot;
mod sound;
mod view;

use std::{cell::RefCell, path::PathBuf, rc::Rc};

use slint::{ComponentHandle, ModelRc, SharedString, VecModel};
use subnet_core::{
    userdata::{self, ChannelKind, PresenceKind, UserData},
    Account, AccountStore,
};

slint::include_modules!();

pub struct App {
    accounts: AccountStore,
    data: userdata::UserDataStore,
    session: subnet_core::session::SessionStore,
    me: Option<Account>,
    server: String,
    channel: String,
    sound: sound::Sounds,
}

impl App {
    fn data(&self) -> Option<UserData> {
        let me = self.me.as_ref()?;
        self.data.load(&me.id).ok()
    }

    fn update(&self, change: impl FnOnce(&mut UserData, &str) -> Result<(), userdata::DataError>) {
        if let Some(me) = &self.me {
            if let Err(e) = self.data.update(&me.id, |d| change(d, &me.id)) {
                eprintln!("update failed: {}", e.code());
            }
        }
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

/// Pushes the current state of the signed-in account into the window.
fn refresh(ui: &AppWindow, app: &App) {
    let Some(me) = app.me.clone() else {
        ui.set_signed_in(false);
        return;
    };
    let Some(data) = app.data() else { return };
    ui.set_signed_in(true);
    ui.set_display_name(me.display_name.clone().into());
    ui.set_username(me.username.clone().into());
    ui.set_initials(view::initials(&me.display_name).into());
    ui.set_accent(view::color(&data.profile.accent_color));
    ui.set_subnet_id(view::subnet_id(&me.id).into());
    let kind = view::presence_kind(&data);
    ui.set_presence(view::presence_code(kind).into());
    ui.set_presence_label(view::presence_label(kind, &data).into());
    ui.set_status_line(
        if data.profile.status_text.is_empty() { view::presence_label(kind, &data) } else { data.profile.status_text.clone() }.into(),
    );
    ui.set_mic_muted(data.settings.mic_muted);
    ui.set_deafened(data.settings.deafened);

    let servers: Vec<ServerItem> = data
        .servers
        .iter()
        .map(|s| ServerItem { id: s.id.clone().into(), name: s.name.clone().into(), initials: view::server_initials(&s.name).into(), color: view::color(&s.color) })
        .collect();
    ui.set_servers(ModelRc::new(VecModel::from(servers)));

    let server = data.servers.iter().find(|s| s.id == app.server);
    ui.set_active_server(server.map(|s| s.id.clone()).unwrap_or_default().into());
    if let Some(server) = server {
        ui.set_server_name(server.name.clone().into());
        let channels: Vec<ChannelItem> = server
            .channels
            .iter()
            .map(|c| ChannelItem { id: c.id.clone().into(), name: c.name.clone().into(), voice: c.kind == ChannelKind::Voice })
            .collect();
        ui.set_channels(ModelRc::new(VecModel::from(channels)));
        let channel = server.channels.iter().find(|c| c.id == app.channel).or_else(|| server.channels.iter().find(|c| c.kind == ChannelKind::Text));
        if let Some(channel) = channel {
            ui.set_active_channel(channel.id.clone().into());
            ui.set_channel_name(channel.name.clone().into());
            ui.set_channel_voice(channel.kind == ChannelKind::Voice);
            let msgs = view::messages(server, &channel.id, &me, &data);
            ui.set_messages(ModelRc::new(VecModel::from(msgs)));
        }
    }
}

fn main() -> Result<(), slint::PlatformError> {
    let dir = app_dir();
    let accounts = AccountStore::open(&dir);
    let session = subnet_core::session::SessionStore::open(&dir);
    let me = session.get().and_then(|id| accounts.get(&id).ok());
    let app = Rc::new(RefCell::new(App {
        accounts,
        data: userdata::UserDataStore::open(&dir),
        session,
        me,
        server: String::new(),
        channel: String::new(),
        sound: sound::Sounds::new(),
    }));

    let ui = AppWindow::new()?;
    ui.set_version(subnet_core::version::display_version(env!("CARGO_PKG_VERSION")).into());
    ui.set_templates(ModelRc::new(VecModel::from(view::templates())));
    ui.set_durations(ModelRc::new(VecModel::from(view::durations())));
    refresh(&ui, &app.borrow());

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
                    ui.set_auth_error("".into());
                    refresh(&ui, &app);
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
                    ui.set_auth_error("".into());
                    refresh(&ui, &app);
                }
                Err(e) => ui.set_auth_error(auth_error(e.code()).into()),
            }
        });
    }
    {
        let (w, a) = (ui.as_weak(), app.clone());
        ui.on_sign_out(move || {
            let ui = w.unwrap();
            let mut app = a.borrow_mut();
            app.session.clear();
            app.me = None;
            app.server.clear();
            refresh(&ui, &app);
        });
    }

    // ------------------------------------------------------------ navigation
    {
        let (w, a) = (ui.as_weak(), app.clone());
        ui.on_select_server(move |id| {
            let ui = w.unwrap();
            let mut app = a.borrow_mut();
            app.server = id.to_string();
            app.channel.clear();
            refresh(&ui, &app);
        });
    }
    {
        let (w, a) = (ui.as_weak(), app.clone());
        ui.on_select_channel(move |id| {
            let ui = w.unwrap();
            let mut app = a.borrow_mut();
            app.channel = id.to_string();
            refresh(&ui, &app);
        });
    }
    {
        let (w, a) = (ui.as_weak(), app.clone());
        ui.on_send(move |text: SharedString| {
            let ui = w.unwrap();
            let app = a.borrow();
            let (server, channel) = (ui.get_active_server().to_string(), ui.get_active_channel().to_string());
            app.update(|d, me| userdata::send_message(d, &server, &channel, me, text.trim()).map(|_| ()));
            refresh(&ui, &app);
        });
    }
    {
        let (w, a) = (ui.as_weak(), app.clone());
        ui.on_create_server(move |name, template| {
            let ui = w.unwrap();
            let mut app = a.borrow_mut();
            let Some(me) = app.me.clone() else { return };
            let t = view::template(&template);
            let created = app.data.update(&me.id, |d| {
                let s = userdata::create_server(d, &me.id, &name, None, t.1)?;
                for c in t.2 {
                    userdata::create_channel(d, &s.id, c, ChannelKind::Text)?;
                }
                for c in t.3 {
                    userdata::create_channel(d, &s.id, c, ChannelKind::Voice)?;
                }
                Ok(s.id)
            });
            if let Ok(id) = created {
                app.server = id;
                app.channel.clear();
            }
            refresh(&ui, &app);
        });
    }

    // ------------------------------------------------------------ voice + status
    {
        let (w, a) = (ui.as_weak(), app.clone());
        ui.on_toggle_mic(move || {
            let ui = w.unwrap();
            let app = a.borrow();
            let Some(d) = app.data() else { return };
            let s = d.settings.clone();
            let (muted, deaf, snd) = if s.deafened { (false, false, "undeafen") } else if s.mic_muted { (false, false, "unmute") } else { (true, false, "mute") };
            app.update(|d, _| {
                d.settings.mic_muted = muted;
                d.settings.deafened = deaf;
                Ok(())
            });
            if s.ui_sounds { app.sound.play(snd, s.sound_volume); }
            refresh(&ui, &app);
        });
    }
    {
        let (w, a) = (ui.as_weak(), app.clone());
        ui.on_toggle_deafen(move || {
            let ui = w.unwrap();
            let app = a.borrow();
            let Some(d) = app.data() else { return };
            let s = d.settings.clone();
            let deaf = !s.deafened;
            app.update(|d, _| {
                d.settings.deafened = deaf;
                Ok(())
            });
            if s.ui_sounds { app.sound.play(if deaf { "deafen" } else { "undeafen" }, s.sound_volume); }
            refresh(&ui, &app);
        });
    }
    {
        let (w, a) = (ui.as_weak(), app.clone());
        ui.on_set_presence(move |kind, secs| {
            let ui = w.unwrap();
            let app = a.borrow();
            let kind = match kind.as_str() {
                "busy" => PresenceKind::Busy,
                "dnd" => PresenceKind::Dnd,
                "offline" => PresenceKind::Offline,
                "custom" => PresenceKind::Custom,
                _ => PresenceKind::Online,
            };
            let dur = if secs > 0 { Some(secs as u64) } else { None };
            app.update(|d, _| userdata::set_presence(d, kind, dur));
            refresh(&ui, &app);
        });
    }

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

    // Presence that runs out falls back to online; check once a minute.
    let timer = slint::Timer::default();
    {
        let (w, a) = (ui.as_weak(), app.clone());
        timer.start(slint::TimerMode::Repeated, std::time::Duration::from_secs(30), move || {
            if let Some(ui) = w.upgrade() {
                refresh(&ui, &a.borrow());
            }
        });
    }

    devshot::start(&ui);
    ui.run()
}
