//! Developer tool: drives the window with synthetic input and saves snapshots
//! straight from the renderer, so screenshots work even when the window is
//! covered. Only active when SUBNET_STEPS is set; normal users never see it.
//!
//! Steps, separated by `;`:
//!   c:x,y  click     h:x,y  hover     t:text  type     k:enter|esc|tab  key
//!   w:ms   wait      s:path snapshot  q       quit
//!   f:name  print how long the frames since the last f took (needs SUBNET_FRAMES)
//!   m:x,y,dy wheel   g:section open a settings page   d:x1,y1,x2,y2 drag

use std::{cell::RefCell, collections::VecDeque, rc::Rc, time::Duration};

use slint::{
    platform::{Key, PointerEventButton, WindowEvent},
    ComponentHandle, LogicalPosition, SharedString,
};

use crate::AppWindow;

thread_local! {
    /// The picture the next paste gets, so tests leave the clipboard alone.
    pub static PASTE: std::cell::Cell<Option<Vec<u8>>> = const { std::cell::Cell::new(None) };
    /// Milliseconds between frames, and the time of the last one.
    static FRAMES: RefCell<(Vec<f32>, Option<std::time::Instant>)> = const { RefCell::new((Vec::new(), None)) };
}

/// Prints how long something on the UI thread took, when frames are being measured.
pub fn took(what: &str, since: std::time::Instant) {
    if std::env::var_os("SUBNET_FRAMES").is_some() {
        eprintln!("took {what} {:.1} ms", since.elapsed().as_secs_f32() * 1000.0);
    }
}

fn frame_report(name: &str) {
    FRAMES.with(|f| {
        let mut v = std::mem::take(&mut f.borrow_mut().0);
        v.sort_by(f32::total_cmp);
        let at = |p: f32| v.get(((v.len() as f32 - 1.0) * p) as usize).copied().unwrap_or(0.0);
        eprintln!("frames {name}: {} median {:.1} p99 {:.1} max {:.1} ms, over 17 ms: {}, over 33 ms: {}", v.len(), at(0.5), at(0.99), at(1.0), v.iter().filter(|x| **x > 17.0).count(), v.iter().filter(|x| **x > 33.0).count());
    });
}

pub fn start(ui: &AppWindow) {
    if std::env::var_os("SUBNET_FRAMES").is_some() {
        let _ = ui.window().set_rendering_notifier(|state, _| {
            if matches!(state, slint::RenderingState::AfterRendering) {
                FRAMES.with(|f| {
                    let (list, last) = &mut *f.borrow_mut();
                    let now = std::time::Instant::now();
                    if let Some(l) = last.replace(now) { list.push((now - l).as_secs_f32() * 1000.0); }
                });
            }
        });
    }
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
            "f" => {
                frame_report(arg);
                wait = 0;
            }
            // person:id,username - someone in a server who is not a friend
            "person" => {
                if let (Some((id, name)), Ok(mut p)) = (arg.split_once(','), crate::netguild::PEOPLE.lock()) {
                    p.get_or_insert_default().insert(id.into(), (name.into(), name.into(), String::new(), 0));
                }
            }
            // shows the eyes on the badge page
            "admin" => ui.global::<crate::Ui>().set_is_admin(true),
            "dev" => {
                ui.global::<crate::Ui>().invoke_dev_action(arg.into());
                wait = 600;
            }
            "hist" => ui.global::<crate::Ui>().set_hist_ask(true),
            "paste" => {
                PASTE.set(std::fs::read(arg).ok());
                ui.global::<crate::Ui>().invoke_paste_pic();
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
