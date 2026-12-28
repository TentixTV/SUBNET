//! Keeps the servers on this PC and on the network in step: every few seconds it
//! asks what changed, pulls new structure and messages, pushes your own changes
//! and hands the server key on to members who still wait for it.

use crate::lang::tr;
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};

use serde_json::{json, Value};
use slint::ComponentHandle;
use subnet_core::userdata::{self, Message, Server};

use crate::netguild::{self as ng, Snap};
use crate::net::NetError;
use crate::{mail, net, AppWindow, Ui, APP};


#[derive(Default, Clone)]
struct State {
    ver: i64,
    seq: i64,
    /// digest of the document as last pushed or pulled
    synced: u64,
    avatar_v: i64,
    banner_v: i64,
}

thread_local! {
    static BUSY: Cell<bool> = const { Cell::new(false) };
    static STATES: RefCell<(String, HashMap<String, State>)> = RefCell::new(Default::default());
    /// what the network said last: voice, badges, keys
    pub static SNAPS: RefCell<Vec<Snap>> = const { RefCell::new(Vec::new()) };
    /// the short text each server shows in the network list
    pub static BLURBS: RefCell<HashMap<String, String>> = RefCell::new(HashMap::new());
    /// "all" or "verified": which servers the network list shows
    pub static NET_MODE: RefCell<String> = RefCell::new("verified".into());
    /// pictures of people who are not friends: account -> (version, file)
    static FACES: RefCell<HashMap<String, (i64, String)>> = RefCell::new(HashMap::new());
    /// servers this account was in before it came to this PC: all their messages are fetched, not just the last ones
    pub static FULL: RefCell<HashSet<String>> = RefCell::new(HashSet::new());
    /// keys already handed to (guild, account) in this run
    static GIVEN: RefCell<HashSet<(String, String)>> = RefCell::new(HashSet::new());
}

pub fn face(id: &str) -> Option<String> {
    FACES.with(|f| f.borrow().get(id).map(|x| x.1.clone()))
}

/// Who sits in a voice channel right now (account, microphone on).
pub fn voice(guild: &str, channel: &str) -> Vec<(String, bool)> {
    SNAPS.with(|s| s.borrow().iter().find(|g| g.id == guild).and_then(|g| g.voice.get(channel).cloned()).unwrap_or_default())
}

pub fn snap(guild: &str) -> Option<Snap> {
    SNAPS.with(|s| s.borrow().iter().find(|g| g.id == guild).cloned())
}

/// A sync right away, e.g. after joining.
pub fn soon() {
    let w = APP.with(|a| a.borrow().is_some());
    if w {
        NOW.with(|n| n.set(true));
    }
}

thread_local! {
    pub static NOW: Cell<bool> = const { Cell::new(false) };
}

enum Got {
    Created(String, u64),
    Pushed(String, u64, i64),
    Doc(String, Box<ng::Full>),
    Msgs(String, Vec<ng::Entry>, Vec<(String, String)>, i64),
    Picture(String, String, Vec<u8>, i64),
    Face(String, Vec<u8>, i64),
}

pub fn poll(ui: &AppWindow) {
    if BUSY.with(|b| b.get()) {
        return;
    }
    let Some(a) = APP.with(|a| a.borrow().clone()) else { return };
    let (dir, me, servers) = {
        let app = a.borrow();
        let Some(me) = app.me.clone() else { return };
        let Some(d) = app.data() else { return };
        // a local picture to send along when a server first goes online
        let servers: Vec<(Server, Option<Vec<u8>>)> = d.servers.iter().map(|s| (s.clone(), s.icon.as_ref().filter(|_| !s.net).and_then(|f| std::fs::read(app.media.dir().join(f)).ok()))).collect();
        (app.dir.clone(), me.id, servers)
    };
    let Some(token) = net::token(&dir, &me) else { return };
    let states = STATES.with(|s| {
        let mut s = s.borrow_mut();
        if s.0 != me {
            *s = (me.clone(), HashMap::new());
        }
        s.1.clone()
    });
    let given = GIVEN.with(|g| g.borrow().clone());
    let full: HashSet<String> = FULL.with(|f| f.borrow().clone());
    let faces: HashMap<String, i64> = FACES.with(|f| f.borrow().iter().map(|(k, v)| (k.clone(), v.0)).collect());
    BUSY.with(|b| b.set(true));
    let w = ui.as_weak();
    std::thread::spawn(move || {
        let mut got = Vec::new();
        let snaps = ng::list(&token);
        let mut handed = Vec::new();
        if let Ok(snaps) = &snaps {
            let remote: HashSet<&str> = snaps.iter().map(|s| s.id.as_str()).collect();
            // your servers that are not on the network yet go up, with a fresh key
            for (s, icon) in servers.iter().filter(|(s, _)| !s.net && s.owner_id == me && !remote.contains(s.id.as_str())) {
                let key = ng::key(&dir, &me, &s.id).map(|k| ng::hex(&k)).unwrap_or_else(|| {
                    let k = ng::new_key();
                    ng::store_key(&dir, &me, &s.id, &k);
                    k
                });
                let _ = key;
                let doc = ng::doc_of(s);
                if ng::push(&token, &s.id, &doc, json!({})).is_ok() {
                    if let Some(b) = icon {
                        let _ = ng::put_picture(&token, &s.id, "avatar", b.clone());
                    }
                    // the messages written so far come along
                    if let Some(k) = ng::key(&dir, &me, &s.id) {
                        for m in s.messages.iter().rev().take(300).rev() {
                            let _ = ng::post(&token, &s.id, &k, "msg", &m.id, &m.channel_id, &json!({ "t": m.content, "r": m.reply_to, "ts": m.created_at }).to_string(), "");
                        }
                    }
                    got.push(Got::Created(s.id.clone(), ng::digest(&doc)));
                }
            }
            for snap in snaps {
                let st = states.get(&snap.id).cloned().unwrap_or_default();
                // your own changes go up; if that is not allowed, the network version wins
                let mut force = false;
                if let Some((s, _)) = servers.iter().find(|(s, _)| s.id == snap.id && s.net) {
                    let doc = ng::doc_of(s);
                    let dg = ng::digest(&doc);
                    if st.synced != 0 && dg != st.synced && st.ver == snap.ver {
                        match ng::push(&token, &snap.id, &doc, json!({})) {
                            Ok(v) => got.push(Got::Pushed(snap.id.clone(), dg, v)),
                            Err(NetError::Said(..)) => force = true,
                            Err(_) => {}
                        }
                    }
                }
                if snap.ver != st.ver || force {
                    if let Ok(full) = ng::fetch(&token, &snap.id) {
                        if !full.open_key.is_empty() && ng::key(&dir, &me, &snap.id).is_none() {
                            ng::store_key(&dir, &me, &snap.id, &full.open_key);
                        }
                        for id in full.members.iter().filter(|m| **m != me) {
                            let v = ng::person(id).map(|p| p.3).unwrap_or(0);
                            if v > 0 && faces.get(id) != Some(&v) {
                                if let Some(b) = net::picture(id, "avatar") {
                                    got.push(Got::Face(id.clone(), b, v));
                                }
                            }
                        }
                        got.push(Got::Doc(snap.id.clone(), Box::new(full)));
                    }
                }
                let key = ng::key(&dir, &me, &snap.id);
                if key.is_some() && !snap.has_key {
                    let _ = ng::act(&token, &snap.id, json!({ "action": "has-key" }));
                }
                if snap.seq > st.seq {
                    let from = if st.seq == 0 && full.contains(&snap.id) { 1 } else { st.seq };
                    if let (Ok(list), Some(k)) = (ng::msgs(&token, &snap.id, from), key) {
                        let top = list.last().map(|e| e.seq).unwrap_or(snap.seq);
                        let mut opened = Vec::new();
                        for e in &list {
                            let sealed = if e.kind == "msg" { e.body.clone() } else { serde_json::from_str::<Value>(&e.body).ok().and_then(|v| v["b"].as_str().map(String::from)).unwrap_or_default() };
                            opened.push((e.id.clone(), ng::open(&k, &sealed).unwrap_or_default()));
                        }
                        got.push(Got::Msgs(snap.id.clone(), list, opened, top));
                    }
                }
                for (kind, v, old) in [("avatar", snap.avatar_v, st.avatar_v), ("banner", snap.banner_v, st.banner_v)] {
                    if v != old {
                        let bytes = if v > 0 { ng::picture(&snap.id, kind).unwrap_or_default() } else { Vec::new() };
                        got.push(Got::Picture(snap.id.clone(), kind.into(), bytes, v));
                    }
                }
                // the key goes on to members who still wait, sealed for each of them
                if let Some(k) = key {
                    for acc in snap.key_wanted.iter().filter(|a| **a != me) {
                        if given.contains(&(snap.id.clone(), acc.clone())) {
                            continue;
                        }
                        if mail::send(&dir, &me, &token, acc, json!({ "k": "gkey", "g": snap.id, "key": ng::hex(&k) })).is_ok() {
                            handed.push((snap.id.clone(), acc.clone()));
                        }
                    }
                }
            }
        }
        let _ = slint::invoke_from_event_loop(move || {
            BUSY.with(|b| b.set(false));
            GIVEN.with(|g| g.borrow_mut().extend(handed));
            let Ok(snaps) = snaps else { return };
            let (Some(ui), Some(a)) = (w.upgrade(), APP.with(|a| a.borrow().clone())) else { return };
            let Ok(mut app) = a.try_borrow_mut() else { return };
            if app.me.as_ref().map(|m| m.id != me).unwrap_or(true) {
                return;
            }
            let remote: HashSet<String> = snaps.iter().map(|s| s.id.clone()).collect();
            let mut changed = false;
            let mut pictures: Vec<(String, String, Option<String>)> = Vec::new();
            let mut fresh_msgs = 0usize;
            for g in &got {
                if let Got::Picture(id, kind, bytes, _) = g {
                    let file = if bytes.is_empty() { None } else { app.media.save(bytes).ok() };
                    pictures.push((id.clone(), kind.clone(), file));
                }
                if let Got::Face(id, bytes, v) = g {
                    if let Ok(file) = app.media.save(bytes) {
                        FACES.with(|f| f.borrow_mut().insert(id.clone(), (*v, file)));
                    }
                }
            }
            let mut new_states: Vec<(String, State)> = Vec::new();
            let _ = app.update(|d, me_id| {
                // gone from the network: deleted, or you were removed
                let before = d.servers.len();
                d.servers.retain(|s| !s.net || remote.contains(&s.id));
                changed |= d.servers.len() != before;
                // checked, partner and listed come from the SUBNET team and the owner
                for sn in snaps.iter() {
                    if let Some(s) = d.servers.iter_mut().find(|s| s.id == sn.id) {
                        if (s.verified, s.partner, s.listed) != (sn.verified, sn.partner, sn.listed) {
                            (s.verified, s.partner, s.listed) = (sn.verified, sn.partner, sn.listed);
                            changed = true;
                        }
                    }
                }
                for g in &got {
                    match g {
                        Got::Created(id, dg) => {
                            if let Some(s) = d.servers.iter_mut().find(|s| s.id == *id) {
                                s.net = true;
                            }
                            new_states.push((id.clone(), State { synced: *dg, ..Default::default() }));
                            changed = true;
                        }
                        Got::Pushed(id, dg, ver) => new_states.push((id.clone(), State { synced: *dg, ver: *ver, ..Default::default() })),
                        Got::Doc(id, full) => {
                            BLURBS.with(|b| b.borrow_mut().insert(id.clone(), full.blurb.clone()));
                            if d.servers.iter().all(|s| s.id != *id) {
                                d.servers.push(Server { id: id.clone(), ..Default::default() });
                            }
                            if let Some(s) = d.servers.iter_mut().find(|s| s.id == *id) {
                                ng::apply_doc(s, &full.doc, me_id);
                                s.members = full.members.iter().filter(|m| **m != s.owner_id).cloned().collect();
                                s.bans = full.bans.clone();
                                if let Some(sn) = snaps.iter().find(|x| x.id == *id) {
                                    s.verified = sn.verified;
                                    s.partner = sn.partner;
                                    s.listed = sn.listed;
                                }
                                new_states.push((id.clone(), State { ver: full.ver, synced: ng::digest(&ng::doc_of(s)), ..Default::default() }));
                            }
                            changed = true;
                        }
                        Got::Msgs(id, list, opened, top) => {
                            let Some(s) = d.servers.iter_mut().find(|s| s.id == *id) else { continue };
                            for (e, (_, plain)) in list.iter().zip(opened.iter()) {
                                let v: Value = serde_json::from_str(plain).unwrap_or(json!({}));
                                match e.kind.as_str() {
                                    "msg" => {
                                        if s.messages.iter().any(|m| m.id == e.id) {
                                            continue;
                                        }
                                        let text: String = if plain.is_empty() { tr("Diese Nachricht ist verschlüsselt. Sie wird lesbar, sobald ein Mitglied dir den Schlüssel gibt.").into() } else { v["t"].as_str().unwrap_or_default().chars().take(userdata::MESSAGE_MAX).collect() };
                                        if text.trim().is_empty() {
                                            continue;
                                        }
                                        let at = v["ts"].as_u64().filter(|t| *t <= e.at + 5 && *t + 86_400 * 3650 > e.at).unwrap_or(e.at);
                                        s.messages.push(Message { id: e.id.clone(), channel_id: e.channel.clone(), author_id: e.author.clone(), content: text, created_at: at, edited_at: None, reactions: Vec::new(), reply_to: v["r"].as_str().unwrap_or_default().chars().take(64).collect() });
                                        if e.author != me_id {
                                            fresh_msgs += 1;
                                        }
                                    }
                                    "edit" | "del" | "react" => {
                                        let target = serde_json::from_str::<Value>(&e.body).ok().and_then(|x| x["t"].as_str().map(String::from)).unwrap_or_default();
                                        if e.kind == "del" {
                                            s.messages.retain(|m| m.id != target);
                                        } else if let Some(m) = s.messages.iter_mut().find(|m| m.id == target) {
                                            if e.kind == "edit" && m.author_id == e.author {
                                                m.content = v["t"].as_str().unwrap_or_default().chars().take(userdata::MESSAGE_MAX).collect();
                                                m.edited_at = Some(e.at);
                                            } else if e.kind == "react" {
                                                let emoji: String = v["e"].as_str().unwrap_or_default().chars().take(64).collect();
                                                let on = v["on"].as_bool().unwrap_or(true);
                                                let has = m.reactions.iter().any(|r| r.emoji == emoji && r.users.contains(&e.author));
                                                if !emoji.is_empty() && has != on {
                                                    userdata::toggle_reaction(m, &emoji, &e.author);
                                                }
                                            }
                                        }
                                    }
                                    _ => {}
                                }
                            }
                            s.messages.sort_by_key(|m| m.created_at);
                            if s.messages.len() > 5000 {
                                let cut = s.messages.len() - 5000;
                                s.messages.drain(..cut);
                            }
                            new_states.push((id.clone(), State { seq: *top, ..Default::default() }));
                            changed = true;
                        }
                        Got::Face(..) => {}
                        Got::Picture(id, kind, _, v) => {
                            if let Some(s) = d.servers.iter_mut().find(|s| s.id == *id) {
                                let file = pictures.iter().find(|p| p.0 == *id && p.1 == *kind).and_then(|p| p.2.clone());
                                if kind == "avatar" { s.icon = file; } else { s.banner = file; }
                            }
                            let mut st = State::default();
                            if kind == "avatar" { st.avatar_v = *v; } else { st.banner_v = *v; }
                            new_states.push((id.clone(), st));
                            changed = true;
                        }
                    }
                }
                Ok(())
            });
            STATES.with(|s| {
                let mut s = s.borrow_mut();
                for (id, n) in new_states {
                    let e = s.1.entry(id).or_default();
                    if n.ver != 0 { e.ver = n.ver; }
                    if n.seq != 0 { e.seq = n.seq; }
                    if n.synced != 0 { e.synced = n.synced; }
                    if n.avatar_v != 0 || n.banner_v != 0 {
                        if n.avatar_v != 0 { e.avatar_v = n.avatar_v; }
                        if n.banner_v != 0 { e.banner_v = n.banner_v; }
                    }
                }
                // a picture taken away comes back as version 0
                for g in &got {
                    if let Got::Picture(id, kind, _, 0) = g {
                        let e = s.1.entry(id.clone()).or_default();
                        if kind == "avatar" { e.avatar_v = 0; } else { e.banner_v = 0; }
                    }
                }
            });
            let voice_moved = SNAPS.with(|s| {
                let old = s.borrow();
                old.len() != snaps.len() || old.iter().zip(snaps.iter()).any(|(a, b)| a.voice != b.voice || a.verified != b.verified || a.partner != b.partner)
            });
            SNAPS.with(|s| *s.borrow_mut() = snaps);
            if fresh_msgs > 0 {
                if let Some(st) = app.data().map(|d| d.settings) {
                    let open = ui.global::<Ui>().get_view() == "server";
                    if st.ui_sounds && !open {
                        app.sound.play("message", st.sound_volume);
                    }
                }
            }
            let joined = crate::JOINED.with(|j| j.borrow().clone());
            if !joined.is_empty() && app.data().is_some_and(|d| d.servers.iter().any(|s| s.id == joined && !s.channels.is_empty())) {
                crate::JOINED.with(|j| j.borrow_mut().clear());
                app.server = joined.clone();
                app.channel = app.data().and_then(|d| d.servers.iter().find(|s| s.id == joined).and_then(|s| s.channels.iter().find(|c| c.kind == userdata::ChannelKind::Text).map(|c| c.id.clone()))).unwrap_or_default();
                ui.global::<Ui>().set_view("server".into());
                changed = true;
            }
            if changed || voice_moved {
                crate::refresh(&ui, &mut app);
            }
        });
    });
}

/// Sends a message, edit, delete or reaction of a network server, in the background.
pub fn send(app: &crate::App, guild: &str, kind: &str, id: &str, channel: &str, plain: Value, target: &str) {
    let Some(me) = app.me.as_ref().map(|m| m.id.clone()) else { return };
    if !app.data().is_some_and(|d| d.servers.iter().any(|s| s.id == guild && s.net)) {
        return;
    }
    let Some(token) = net::token(&app.dir, &me) else { return };
    let Some(k) = ng::key(&app.dir, &me, guild) else { return };
    let (g, kind, id, channel, target) = (guild.to_string(), kind.to_string(), id.to_string(), channel.to_string(), target.to_string());
    std::thread::spawn(move || {
        let mid = if kind == "msg" { id.clone() } else { crate::netguild::hex(&rand_id()) };
        let _ = ng::post(&token, &g, &k, &kind, &mid, &channel, &plain.to_string(), &target);
    });
}

fn rand_id() -> [u8; 16] {
    use rand_core::RngCore;
    let mut b = [0u8; 16];
    rand_core::OsRng.fill_bytes(&mut b);
    b
}

/// Stores the server's shared settings (listed, short text) together with its structure.
pub fn put(ui: &AppWindow, app: &crate::App, guild: &str, extra: Value, ok: &'static str) {
    let Some(me) = app.me.as_ref().map(|m| m.id.clone()) else { return };
    let Some(token) = net::token(&app.dir, &me) else { return };
    let Some(s) = app.data().and_then(|d| d.servers.iter().find(|s| s.id == guild).cloned()) else { return };
    let doc = ng::doc_of(&s);
    let (g, w) = (guild.to_string(), ui.as_weak());
    std::thread::spawn(move || {
        let r = ng::push(&token, &g, &doc, extra);
        let _ = slint::invoke_from_event_loop(move || {
            let Some(ui) = w.upgrade() else { return };
            let gl = ui.global::<Ui>();
            match r {
                Ok(_) => {
                    if !ok.is_empty() {
                        gl.set_toast(ok.into());
                    }
                    soon();
                }
                Err(NetError::Said(_, m)) => gl.set_toast(m.into()),
                Err(_) => gl.set_toast(tr("Keine Verbindung zum SUBNET-Server.").into()),
            }
        });
    });
}

/// Uploads the server's picture or banner; empty bytes take it away.
pub fn upload(ui: &AppWindow, app: &crate::App, guild: &str, kind: &'static str, bytes: Vec<u8>, ok: &'static str) {
    let Some(me) = app.me.as_ref().map(|m| m.id.clone()) else { return };
    let Some(token) = net::token(&app.dir, &me) else { return };
    let (g, w) = (guild.to_string(), ui.as_weak());
    std::thread::spawn(move || {
        let r = ng::put_picture(&token, &g, kind, bytes);
        let _ = slint::invoke_from_event_loop(move || {
            let Some(ui) = w.upgrade() else { return };
            let gl = ui.global::<Ui>();
            match r {
                Ok(_) => {
                    if !ok.is_empty() {
                        gl.set_toast(ok.into());
                    }
                    soon();
                }
                Err(NetError::Said(_, m)) => gl.set_toast(m.into()),
                Err(_) => gl.set_toast(tr("Keine Verbindung zum SUBNET-Server.").into()),
            }
        });
    });
}

/// Runs one network action for a server off the window thread and reports back.
pub fn act(ui: &AppWindow, app: &crate::App, guild: &str, body: Value, ok: &'static str) {
    let Some(me) = app.me.as_ref().map(|m| m.id.clone()) else { return };
    let Some(token) = net::token(&app.dir, &me) else { return };
    let (g, w) = (guild.to_string(), ui.as_weak());
    std::thread::spawn(move || {
        let r = ng::act(&token, &g, body);
        let _ = slint::invoke_from_event_loop(move || {
            let Some(ui) = w.upgrade() else { return };
            let gl = ui.global::<Ui>();
            match r {
                Ok(_) => {
                    if !ok.is_empty() {
                        gl.set_toast(ok.into());
                    }
                    soon();
                }
                Err(net::NetError::Said(_, m)) => gl.set_toast(m.into()),
                Err(_) => gl.set_toast(tr("Keine Verbindung zum SUBNET-Server.").into()),
            }
        });
    });
}
