//! Keeps other people fresh: members of the open server and people in your group chats
//! who are not your friends, with their pictures, and the status dots everyone drew.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};

use slint::{ComponentHandle, Image, ModelRc};
use subnet_core::{social, userdata::StatusDesign};

use crate::{net, studio, AppWindow, Ui, APP};

/// A drawn status dot, ready to show: its version, frames and time per frame.
type Dot = (i64, ModelRc<Image>, i32);

thread_local! {
    /// Profiles of people who are not friends.
    static OTHERS: RefCell<HashMap<String, social::Friend>> = RefCell::new(HashMap::new());
    /// The dot each of them shows; missing or "offline": not here.
    static SEEN: RefCell<HashMap<String, String>> = RefCell::new(HashMap::new());
    static DOTS: RefCell<HashMap<String, Dot>> = RefCell::new(HashMap::new());
    /// Dots on their way, so none is fetched twice at once.
    static ASKED: RefCell<HashSet<(String, i64)>> = RefCell::new(HashSet::new());
    static BUSY: Cell<bool> = const { Cell::new(false) };
}

/// Someone who is not a friend, with the pictures this PC has of them.
pub fn other(id: &str) -> Option<social::Friend> {
    OTHERS.with(|o| o.borrow().get(id).cloned())
}

pub fn seen(id: &str) -> Option<String> {
    SEEN.with(|s| s.borrow().get(id).cloned())
}

/// The frames of the dot someone drew.
pub fn dot(id: &str) -> Option<(ModelRc<Image>, i32)> {
    DOTS.with(|d| d.borrow().get(id).map(|(_, m, ms)| (m.clone(), *ms)))
}

/// All frames below each other in one PNG, 16 pixels wide.
pub fn strip(d: &StatusDesign) -> Vec<u8> {
    let n = studio::N;
    let mut raw = Vec::with_capacity(d.frames.len() * studio::CELLS * 4);
    for f in &d.frames {
        for i in 0..studio::CELLS {
            raw.extend((if studio::in_circle(i) { f.get(i).copied().unwrap_or(0) } else { 0 }).to_be_bytes());
        }
    }
    let mut out = Vec::new();
    let mut e = png::Encoder::new(&mut out, n as u32, (n * d.frames.len()) as u32);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    if let Ok(mut w) = e.write_header() {
        let _ = w.write_image_data(&raw);
    }
    out
}

/// The frames of such a strip as plain pixels; None for anything that is not one.
fn frames(bytes: &[u8]) -> Option<Vec<Vec<u8>>> {
    let n = studio::N;
    let img = image::load_from_memory_with_format(bytes, image::ImageFormat::Png).ok()?.to_rgba8();
    let (w, h) = (img.width() as usize, img.height() as usize);
    if w != n || h == 0 || h % n != 0 || h / n > studio::FRAMES_MAX {
        return None;
    }
    Some(img.as_raw().chunks(n * n * 4).map(|c| c.to_vec()).collect())
}

/// Fetches the dots that are new or changed: (account, version, frames per second).
pub fn want_dots(ui: &AppWindow, list: Vec<(String, i64, u32)>) {
    let mut gone = false;
    let jobs: Vec<(String, i64, u32)> = list
        .into_iter()
        .filter(|(id, v, _)| {
            let have = DOTS.with(|d| d.borrow().get(id).map(|x| x.0)).unwrap_or(0);
            if *v == 0 {
                gone |= DOTS.with(|d| d.borrow_mut().remove(id)).is_some();
                return false;
            }
            have != *v && ASKED.with(|a| a.borrow_mut().insert((id.clone(), *v)))
        })
        .collect();
    if jobs.is_empty() {
        if gone {
            again(ui);
        }
        return;
    }
    let w = ui.as_weak();
    std::thread::spawn(move || {
        let got: Vec<_> = jobs.iter().map(|(id, v, fps)| (id.clone(), *v, *fps, net::picture(id, "dot").and_then(|b| frames(&b)))).collect();
        let _ = w.upgrade_in_event_loop(move |ui| {
            for (id, v, fps, f) in got {
                let Some(f) = f else {
                    ASKED.with(|a| a.borrow_mut().remove(&(id, v)));
                    continue;
                };
                let imgs: Vec<Image> = f
                    .iter()
                    .map(|px| Image::from_rgba8(slint::SharedPixelBuffer::clone_from_slice(px, studio::N as u32, studio::N as u32)))
                    .collect();
                DOTS.with(|d| d.borrow_mut().insert(id, (v, crate::model(imgs), 1000 / fps.clamp(1, 30) as i32)));
            }
            again(&ui);
        });
    });
}

/// Draws everything anew once the app is free.
pub fn again_soon() {
    slint::Timer::single_shot(std::time::Duration::from_millis(1), || {
        if let Some(ui) = crate::window() {
            again(&ui);
        }
    });
}

fn again(ui: &AppWindow) {
    let Some(a) = APP.with(|a| a.borrow().clone()) else { return };
    let Ok(mut app) = a.try_borrow_mut() else { return };
    crate::refresh(ui, &mut app);
    fresh_card(ui);
}

/// The small profile card may be open while its person changes.
fn fresh_card(ui: &AppWindow) {
    let g = ui.global::<Ui>();
    if !g.get_card_open() {
        return;
    }
    use slint::Model;
    let id = g.get_card().id;
    if let Some(m) = g.get_members().iter().chain(g.get_friends().iter()).find(|m| m.id == id) {
        g.set_card(m);
    }
}

/// The same as `sync`, once the app is free, and not more than every three seconds.
pub fn soon(ui: &AppWindow) {
    thread_local!(static LAST: Cell<Option<std::time::Instant>> = const { Cell::new(None) });
    if LAST.with(|l| l.get()).is_some_and(|t| t.elapsed().as_secs() < 3) {
        return;
    }
    LAST.with(|l| l.set(Some(std::time::Instant::now())));
    let w = ui.as_weak();
    slint::Timer::single_shot(std::time::Duration::from_millis(1), move || {
        if let Some(ui) = w.upgrade() {
            sync(&ui);
        }
    });
}

/// Asks the server about everyone in sight who is not a friend, all at once.
pub fn sync(ui: &AppWindow) {
    if BUSY.with(|b| b.get()) {
        return;
    }
    let Some(a) = APP.with(|a| a.borrow().clone()) else { return };
    let (token, ids, have) = {
        let Ok(app) = a.try_borrow() else { return };
        let (Some(me), Some(d)) = (app.me.as_ref(), app.data()) else { return };
        let Some(token) = net::token(&app.dir, &me.id) else { return };
        let mut ids: Vec<String> = Vec::new();
        if let Some(s) = d.servers.iter().find(|s| s.id == app.server) {
            ids.push(s.owner_id.clone());
            ids.extend(s.members.iter().cloned());
        }
        ids.extend(d.groups.iter().flat_map(|g| g.members.iter().cloned()));
        ids.sort();
        ids.dedup();
        ids.retain(|i| !i.is_empty() && *i != me.id && !d.friends.iter().any(|f| f.id == *i && f.from_server && f.state != "blocked"));
        // shortcut: the first 200, go through them in turns when servers get bigger
        ids.truncate(200);
        let have: HashMap<String, (i64, i64)> = OTHERS.with(|o| o.borrow().iter().map(|(k, f)| (k.clone(), (f.avatar_v, f.banner_v))).collect());
        (token, ids, have)
    };
    if ids.is_empty() {
        return;
    }
    BUSY.with(|b| b.set(true));
    let w = ui.as_weak();
    std::thread::spawn(move || {
        let got = net::people(&token, &ids).map(|l| {
            l.into_iter()
                .map(|(acc, looks)| {
                    let old = have.get(&acc.id).copied().unwrap_or_default();
                    let load = |kind: &str, v: i64, old: i64| if v > 0 && v != old { net::picture(&acc.id, kind) } else { None };
                    let (a, b) = (load("avatar", looks.avatar_v, old.0), load("banner", looks.banner_v, old.1));
                    (acc, looks, a, b)
                })
                .collect::<Vec<_>>()
        });
        let _ = w.upgrade_in_event_loop(move |ui| {
            BUSY.with(|b| b.set(false));
            let Ok(got) = got else { return };
            let Some(a) = APP.with(|a| a.borrow().clone()) else { return };
            let Ok(mut app) = a.try_borrow_mut() else { return };
            let mut changed = false;
            let mut dots = Vec::new();
            for (acc, l, avatar, banner) in got {
                let id = acc.id.clone();
                dots.push((id.clone(), l.dot_v, l.look.dfps));
                changed |= SEEN.with(|s| s.borrow_mut().insert(id.clone(), l.presence.clone())).as_deref() != Some(l.presence.as_str());
                let (av, bv) = (l.avatar_v, l.banner_v);
                let old = other(&id).unwrap_or_default();
                let mut f = crate::stranger(acc, l);
                // a picture that could not be loaded keeps the old one and is asked for again
                (f.avatar, f.avatar_v) = pick(av, old.avatar.clone(), old.avatar_v, avatar.and_then(|b| app.media.save(&b).ok()));
                (f.banner, f.banner_v) = pick(bv, old.banner.clone(), old.banner_v, banner.and_then(|b| app.media.save(&b).ok()));
                if f != old {
                    changed = true;
                    OTHERS.with(|o| o.borrow_mut().insert(id, f));
                }
            }
            if changed {
                crate::refresh(&ui, &mut app);
                fresh_card(&ui);
            }
            drop(app);
            want_dots(&ui, dots);
        });
    });
}

fn pick(v: i64, old: Option<String>, old_v: i64, new: Option<String>) -> (Option<String>, i64) {
    match new {
        _ if v == 0 => (None, 0),
        Some(n) => (Some(n), v),
        None => (old, old_v),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dot_survives_the_trip() {
        let mut a = studio::blank();
        a[8 * 16 + 8] = studio::pack(255, 80, 10, 128);
        let mut b = studio::blank();
        b[8 * 16 + 4] = studio::pack(1, 2, 3, 255);
        let s = strip(&StatusDesign { fps: 12, frames: vec![a, b], ..Default::default() });
        let f = frames(&s).unwrap();
        assert_eq!(f.len(), 2);
        assert_eq!(&f[0][(8 * 16 + 8) * 4..][..4], &[255, 80, 10, 128]);
        assert_eq!(&f[1][(8 * 16 + 4) * 4..][..4], &[1, 2, 3, 255]);
        assert!(frames(b"nope").is_none());
    }

    #[test]
    fn the_newest_picture_wins() {
        assert_eq!(pick(0, Some("a".into()), 5, None), (None, 0));
        assert_eq!(pick(7, Some("a".into()), 5, Some("b".into())), (Some("b".into()), 7));
        assert_eq!(pick(7, Some("a".into()), 5, None), (Some("a".into()), 5));
    }
}
