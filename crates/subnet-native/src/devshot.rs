//! Developer tool: drives the window with synthetic input and saves snapshots
//! straight from the renderer, so screenshots work even when the window is
//! covered. Only active when SUBNET_STEPS is set; normal users never see it.
//!
//! Steps, separated by `;`:
//!   c:x,y  click     h:x,y  hover     t:text  type     k:enter|esc|tab  key
//!   w:ms   wait      s:path snapshot  q       quit
//!   m:x,y,dy wheel   g:section open a settings page   d:x1,y1,x2,y2 drag

use std::{cell::RefCell, collections::VecDeque, rc::Rc, time::Duration};

use slint::{
    platform::{Key, PointerEventButton, WindowEvent},
    ComponentHandle, LogicalPosition, SharedString,
};

use crate::AppWindow;

pub fn start(ui: &AppWindow) {
    let Ok(steps) = std::env::var("SUBNET_STEPS") else { return };
    let queue: VecDeque<String> = steps.split(';').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
    let queue = Rc::new(RefCell::new(queue));
    next(ui.as_weak(), queue, 1200);
}

fn next(w: slint::Weak<AppWindow>, queue: Rc<RefCell<VecDeque<String>>>, delay: u64) {
    slint::Timer::single_shot(Duration::from_millis(delay), move || {
        let Some(ui) = w.upgrade() else { return };
        let Some(step) = queue.borrow_mut().pop_front() else { return };
        let win = ui.window();
        let (kind, arg) = step.split_once(':').unwrap_or((step.as_str(), ""));
        let pos = || {
            let mut it = arg.split(',').map(|v| v.trim().parse::<f32>().unwrap_or(0.0));
            LogicalPosition::new(it.next().unwrap_or(0.0), it.next().unwrap_or(0.0))
        };
        let mut wait = 250;
        match kind {
            "c" => {
                let p = pos();
                win.dispatch_event(WindowEvent::PointerMoved { position: p });
                win.dispatch_event(WindowEvent::PointerPressed { position: p, button: PointerEventButton::Left });
                win.dispatch_event(WindowEvent::PointerReleased { position: p, button: PointerEventButton::Left });
                wait = 450;
            }
            "r" => {
                let p = pos();
                win.dispatch_event(WindowEvent::PointerMoved { position: p });
                win.dispatch_event(WindowEvent::PointerPressed { position: p, button: PointerEventButton::Right });
                win.dispatch_event(WindowEvent::PointerReleased { position: p, button: PointerEventButton::Right });
                wait = 450;
            }
            "ctrl" => {
                let ctrl: SharedString = Key::Control.into();
                let k: SharedString = arg.into();
                win.dispatch_event(WindowEvent::KeyPressed { text: ctrl.clone() });
                win.dispatch_event(WindowEvent::KeyPressed { text: k.clone() });
                win.dispatch_event(WindowEvent::KeyReleased { text: k });
                win.dispatch_event(WindowEvent::KeyReleased { text: ctrl });
                wait = 400;
            }
            "m" => {
                let v: Vec<f32> = arg.split(',').map(|v| v.trim().parse().unwrap_or(0.0)).collect();
                let p = LogicalPosition::new(v[0], v[1]);
                win.dispatch_event(WindowEvent::PointerMoved { position: p });
                win.dispatch_event(WindowEvent::PointerScrolled { position: p, delta_x: 0.0, delta_y: -v[2] });
                wait = 400;
            }
            "intro" => {
                ui.set_intro(true);
                wait = 100;
            }
            "h" => {
                win.dispatch_event(WindowEvent::PointerMoved { position: pos() });
                wait = 500;
            }
            "t" => {
                for ch in arg.chars() {
                    let text: SharedString = ch.to_string().into();
                    win.dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
                    win.dispatch_event(WindowEvent::KeyReleased { text });
                }
            }
            "k" => {
                let key: SharedString = match arg {
                    "enter" => Key::Return.into(),
                    "esc" => Key::Escape.into(),
                    "tab" => Key::Tab.into(),
                    "up" => Key::UpArrow.into(),
                    "down" => Key::DownArrow.into(),
                    _ => arg.into(),
                };
                win.dispatch_event(WindowEvent::KeyPressed { text: key.clone() });
                win.dispatch_event(WindowEvent::KeyReleased { text: key });
                wait = 400;
            }
            "d" => {
                let v: Vec<f32> = arg.split(',').map(|v| v.trim().parse().unwrap_or(0.0)).collect();
                let (a, b) = (LogicalPosition::new(v[0], v[1]), LogicalPosition::new(v[2], v[3]));
                win.dispatch_event(WindowEvent::PointerMoved { position: a });
                win.dispatch_event(WindowEvent::PointerPressed { position: a, button: PointerEventButton::Left });
                for i in 1..=12 {
                    let k = i as f32 / 12.0;
                    win.dispatch_event(WindowEvent::PointerMoved { position: LogicalPosition::new(a.x + (b.x - a.x) * k, a.y + (b.y - a.y) * k) });
                }
                win.dispatch_event(WindowEvent::PointerReleased { position: b, button: PointerEventButton::Left });
                wait = 450;
            }
            "g" => {
                let g = ui.global::<crate::Ui>();
                g.set_overlay("settings".into());
                g.set_settings_section(arg.into());
                wait = 700;
            }
            "dm" => {
                let g = ui.global::<crate::Ui>();
                g.set_overlay("".into());
                g.invoke_open_dm(arg.into());
                wait = 700;
            }
            "w" => wait = arg.parse().unwrap_or(500),
            "s" => {
                if let Ok(buf) = win.take_snapshot() {
                    save_png(arg, buf.width(), buf.height(), buf.as_bytes());
                }
            }
            "q" => {
                let _ = slint::quit_event_loop();
                return;
            }
            _ => {}
        }
        next(w, queue, wait);
    });
}

fn save_png(path: &str, width: u32, height: u32, rgba: &[u8]) {
    let Ok(file) = std::fs::File::create(path) else { return };
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), width, height);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    if let Ok(mut writer) = enc.write_header() {
        let _ = writer.write_image_data(rgba);
    }
}
