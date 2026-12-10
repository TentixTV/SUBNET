use slint::ComponentHandle;
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

use crate::AppWindow;

pub struct Tray {
    _icon: TrayIcon,
    _timer: slint::Timer,
}

fn icon() -> Option<tray_icon::Icon> {
    let img = image_rgba(include_bytes!("../res/tray.png"))?;
    tray_icon::Icon::from_rgba(img.0, img.1, img.2).ok()
}

fn image_rgba(bytes: &[u8]) -> Option<(Vec<u8>, u32, u32)> {
    let decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    let mut reader = decoder.read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).ok()?;
    buf.truncate(info.buffer_size());
    if info.color_type != png::ColorType::Rgba {
        return None;
    }
    Some((buf, info.width, info.height))
}

fn bring_back(ui: &AppWindow) {
    let _ = ui.show();
    ui.window().set_minimized(false);
    use slint::winit_030::WinitWindowAccessor;
    ui.window().with_winit_window(|win| win.focus_window());
}

pub fn start(ui: &AppWindow) -> Option<Tray> {
    if std::env::var_os("SUBNET_STEPS").is_some() && std::env::var_os("SUBNET_TRAY").is_none() {
        return None;
    }
    let open = MenuItem::new("SUBNET öffnen", true, None);
    let quit = MenuItem::new("SUBNET beenden", true, None);
    let menu = Menu::new();
    menu.append_items(&[&open, &PredefinedMenuItem::separator(), &quit]).ok()?;
    let icon = TrayIconBuilder::new()
        .with_tooltip("SUBNET")
        .with_icon(icon()?)
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false)
        .build()
        .ok()?;
    let (open_id, quit_id) = (open.id().clone(), quit.id().clone());
    let w = ui.as_weak();
    let timer = slint::Timer::default();
    timer.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(120), move || {
        let Some(ui) = w.upgrade() else { return };
        while let Ok(ev) = MenuEvent::receiver().try_recv() {
            if ev.id == quit_id {
                let _ = slint::quit_event_loop();
            } else if ev.id == open_id {
                bring_back(&ui);
            }
        }
        while let Ok(ev) = TrayIconEvent::receiver().try_recv() {
            match ev {
                TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. }
                | TrayIconEvent::DoubleClick { button: MouseButton::Left, .. } => bring_back(&ui),
                _ => {}
            }
        }
    });
    Some(Tray { _icon: icon, _timer: timer })
}
