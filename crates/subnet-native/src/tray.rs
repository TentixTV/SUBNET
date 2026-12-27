use crate::lang::tr;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc;

use slint::ComponentHandle;
use slint::winit_030::WinitWindowAccessor;
use tray_icon::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

use crate::{AppWindow, TrayMenu, Ui};

pub struct Tray {
    _icon: TrayIcon,
    _timer: slint::Timer,
    _menu: TrayMenu,
}

const RELEASES: &str = "https://api.github.com/repos/TentixTV/SUBNET/releases";

fn icon() -> Option<tray_icon::Icon> {
    let decoder = png::Decoder::new(std::io::Cursor::new(include_bytes!("../res/tray.png").as_slice()));
    let mut reader = decoder.read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).ok()?;
    buf.truncate(info.buffer_size());
    if info.color_type != png::ColorType::Rgba {
        return None;
    }
    tray_icon::Icon::from_rgba(buf, info.width, info.height).ok()
}

fn bring_back(ui: &AppWindow) {
    let _ = ui.show();
    ui.window().set_minimized(false);
    // started in the background: the window opens for the first time now
    if ui.get_signed_in() && ui.get_compact() && !ui.get_intro() {
        ui.invoke_morph(true);
    }
    ui.window().with_winit_window(|win| win.focus_window());
}

/// Someone calls: a window in the tray or the taskbar comes up, an open one blinks.
pub fn ring(ui: &AppWindow) {
    if !ui.window().is_visible() || ui.window().is_minimized() {
        bring_back(ui);
    }
    ui.window().with_winit_window(|win| win.request_user_attention(Some(slint::winit_030::winit::window::UserAttentionType::Critical)));
}

fn semver(tag: &str) -> Option<(u32, u32, u32)> {
    let t = tag.trim_start_matches(['v', 'V']);
    let mut p = t.split(['.', '-', '+']).map(|x| x.parse::<u32>().ok());
    Some((p.next()??, p.next()??, p.next()??))
}

pub enum Update {
    Current,
    Newer(String, String),
    Failed,
}

fn check_updates() -> Update {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(std::time::Duration::from_secs(8)))
        .http_status_as_error(false)
        .build()
        .into();
    let Ok(mut res) = agent.get(RELEASES).header("User-Agent", "SUBNET").header("Accept", "application/vnd.github+json").call() else {
        return Update::Failed;
    };
    if res.status() == 404 {
        return Update::Current;
    }
    if !res.status().is_success() {
        return Update::Failed;
    }
    let Ok(body) = res.body_mut().read_to_string() else { return Update::Failed };
    let Ok(list) = serde_json::from_str::<serde_json::Value>(&body) else { return Update::Failed };
    let mine = semver(env!("CARGO_PKG_VERSION")).unwrap_or((0, 0, 0));
    let best = list
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|r| {
            let tag = r["tag_name"].as_str()?;
            Some((semver(tag)?, tag.to_string(), r["html_url"].as_str().unwrap_or("").to_string()))
        })
        .max_by_key(|r| r.0);
    match best {
        Some((v, tag, url)) if v > mine => Update::Newer(tag, url),
        _ => Update::Current,
    }
}

fn place_menu(menu: &TrayMenu, x: f64, y: f64) {
    menu.window().with_winit_window(|win| {
        let sf = win.scale_factor();
        let size = win.outer_size();
        let (w, h) = (size.width as f64, size.height as f64);
        let (mut px, mut py) = (x - w + 8.0 * sf, y - h - 8.0 * sf);
        if let Some(m) = win.current_monitor().or_else(|| win.primary_monitor()) {
            let mp = m.position();
            let ms = m.size();
            px = px.clamp(mp.x as f64, mp.x as f64 + ms.width as f64 - w);
            py = py.clamp(mp.y as f64, mp.y as f64 + ms.height as f64 - h);
        }
        win.set_outer_position(slint::winit_030::winit::dpi::PhysicalPosition::new(px, py));
        win.focus_window();
    });
}

fn sync(menu: &TrayMenu, ui: &AppWindow) {
    let g = ui.global::<Ui>();
    menu.set_signed_in(ui.get_signed_in());
    menu.set_name(g.get_display_name());
    menu.set_presence(g.get_presence());
    menu.set_status_text(g.get_presence_label());
    menu.set_mic_muted(g.get_mic_muted());
    menu.set_deafened(g.get_deafened());
}

pub fn start(ui: &AppWindow) -> Option<Tray> {
    if std::env::var_os("SUBNET_STEPS").is_some() && std::env::var_os("SUBNET_TRAY").is_none() {
        return None;
    }
    let tray = TrayIconBuilder::new().with_tooltip("SUBNET").with_icon(icon()?).build().ok()?;
    let menu = TrayMenu::new().ok()?;
    menu.set_version(ui.get_version());
    #[cfg(windows)]
    menu.window().with_winit_window(|win| {
        use slint::winit_030::winit::platform::windows::WindowExtWindows;
        win.set_skip_taskbar(true);
    });

    let found_url: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
    let (tx, rx) = mpsc::channel::<Update>();
    {
        let (w, m, found) = (ui.as_weak(), menu.as_weak(), found_url.clone());
        menu.on_act(move |what| {
            let (Some(ui), Some(menu)) = (w.upgrade(), m.upgrade()) else { return };
            match what.as_str() {
                "open" => {
                    let _ = menu.hide();
                    bring_back(&ui);
                }
                "mic" => {
                    ui.global::<Ui>().invoke_toggle_mic();
                    sync(&menu, &ui);
                }
                "deafen" => {
                    ui.global::<Ui>().invoke_toggle_deafen();
                    sync(&menu, &ui);
                }
                "settings" => {
                    let _ = menu.hide();
                    bring_back(&ui);
                    if ui.get_signed_in() {
                        let g = ui.global::<Ui>();
                        g.set_settings_section("account".into());
                        g.set_overlay("settings".into());
                    }
                }
                "update" => {
                    if let Some(url) = found.borrow().clone() {
                        crate::open_url(&url);
                        return;
                    }
                    if menu.get_update_busy() {
                        return;
                    }
                    menu.set_update_busy(true);
                    menu.set_update_text("".into());
                    let tx = tx.clone();
                    std::thread::spawn(move || {
                        let _ = tx.send(check_updates());
                    });
                }
                "quit" => {
                    let _ = slint::quit_event_loop();
                }
                _ => {}
            }
        });
    }

    let (w, m) = (ui.as_weak(), menu.as_weak());
    let shown_at = Rc::new(std::cell::Cell::new(None::<std::time::Instant>));
    let timer = slint::Timer::default();
    timer.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(80), move || {
        let (Some(ui), Some(menu)) = (w.upgrade(), m.upgrade()) else { return };
        while let Ok(ev) = TrayIconEvent::receiver().try_recv() {
            match ev {
                TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } => {
                    let _ = menu.hide();
                    shown_at.set(None);
                    bring_back(&ui);
                }
                TrayIconEvent::Click { button: MouseButton::Right, button_state: MouseButtonState::Up, position, .. } => {
                    sync(&menu, &ui);
                    let _ = menu.show();
                    place_menu(&menu, position.x, position.y);
                    shown_at.set(Some(std::time::Instant::now()));
                }
                _ => {}
            }
        }
        if let Ok(result) = rx.try_recv() {
            menu.set_update_busy(false);
            match result {
                Update::Current => {
                    menu.set_update_found(false);
                    menu.set_update_text(crate::lang::say(format!("Du hast die neueste Version ({}).", ui.get_version())).into());
                }
                Update::Newer(tag, url) => {
                    menu.set_update_found(true);
                    menu.set_update_text(crate::lang::say(format!("{} ist da. Klick oben, um sie zu laden.", tag)).into());
                    *found_url.borrow_mut() = Some(url);
                }
                Update::Failed => {
                    menu.set_update_found(false);
                    menu.set_update_text(tr("Keine Verbindung. Versuch es gleich nochmal.").into());
                }
            }
        }
        if let Some(t) = shown_at.get() {
            let focused = menu.window().with_winit_window(|win| win.has_focus()).unwrap_or(true);
            if !focused && t.elapsed().as_millis() > 400 {
                let _ = menu.hide();
                shown_at.set(None);
            }
        }
    });
    Some(Tray { _icon: tray, _timer: timer, _menu: menu })
}
