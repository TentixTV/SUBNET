//! Find your Mate: quests for one teammate, Shard bounties in trust and the quiet
//! 1-on-1 room. The board lives on the SUBNET server; this keeps the window in step.

use crate::lang::tr;
use std::cell::RefCell;

use serde_json::Value;
use slint::{ComponentHandle, SharedString};

use crate::{model, net, view, AppWindow, MateMsg, MateQuest, MateReq, Ui, APP};

thread_local! {
    /// The quest whose room is open, if any.
    static ROOM: RefCell<String> = const { RefCell::new(String::new()) };
}

fn who() -> Option<(String, String)> {
    let a = APP.with(|a| a.borrow().clone())?;
    let app = a.borrow();
    let me = app.me.as_ref()?.id.clone();
    let token = net::token(&app.dir, &me)?;
    Some((me, token))
}

fn now() -> i64 {
    subnet_core::account::now_secs() as i64
}

fn ago(ts: i64) -> String {
    let d = (now() - ts).max(0);
    match d {
        0..=59 => tr("gerade eben").into(),
        60..=3599 => crate::lang::say(format!("vor {} Min.", d / 60)),
        3600..=86399 => crate::lang::say(format!("vor {} Std.", d / 3600)),
        _ => crate::lang::say(format!("vor {} {}", d / 86400, if d / 86400 == 1 { "Tag" } else { "Tagen" })),
    }
}

fn step(state: &str) -> i32 {
    match state {
        "open" => 0,
        "matched" => 1,
        "session" => 2,
        "pending" => 3,
        "done" => 4,
        "disputed" => -2,
        _ => -1,
    }
}

fn s(v: &Value, k: &str) -> String {
    v[k].as_str().unwrap_or_default().to_string()
}

fn person(v: &Value) -> (String, String, String, slint::Color) {
    if v.is_null() {
        return (String::new(), String::new(), String::new(), view::color("#6f63d9"));
    }
    let name = if s(v, "display_name").is_empty() { s(v, "username") } else { s(v, "display_name") };
    let accent = s(v, "accent");
    (s(v, "id"), view::initials(&name), name, view::color(if accent.is_empty() { "#2dd4bf" } else { &accent }))
}

fn item(v: &Value, me: &str) -> MateQuest {
    let mine = s(&v["owner"], "id") == me;
    let (oid, oini, oname, oacc) = person(&v["owner"]);
    let (pid, pini, pname, pacc) = if mine { person(&v["helper"]) } else { (oid.clone(), oini.clone(), oname.clone(), oacc) };
    let st = s(v, "state");
    let left = if st == "pending" {
        let rest = v["done_at"].as_i64().unwrap_or(0) + 48 * 3600 - now();
        if rest <= 0 { "gleich".to_string() } else if rest < 3600 { crate::lang::say(format!("in {} Min.", rest / 60 + 1)) } else { crate::lang::say(format!("in {} Std.", rest / 3600 + 1)) }
    } else {
        String::new()
    };
    let reqs: Vec<MateReq> = v["requests"]
        .as_array()
        .map(|l| {
            l.iter()
                .map(|r| {
                    let name = if s(r, "display_name").is_empty() { s(r, "username") } else { s(r, "display_name") };
                    let accent = s(r, "accent");
                    MateReq {
                        id: s(r, "id").into(),
                        initials: view::initials(&name).into(),
                        name: name.into(),
                        username: s(r, "username").into(),
                        note: s(r, "note").into(),
                        accent: view::color(if accent.is_empty() { "#2dd4bf" } else { &accent }),
                    }
                })
                .collect()
        })
        .unwrap_or_default();
    let tags: Vec<SharedString> = v["tags"].as_array().map(|l| l.iter().filter_map(|t| t.as_str().map(SharedString::from)).collect()).unwrap_or_default();
    MateQuest {
        id: s(v, "id").into(),
        game: s(v, "game").into(),
        tile: crate::friends::game(&s(v, "game")),
        title: s(v, "title").into(),
        body: s(v, "body").into(),
        mode: s(v, "mode").into(),
        mode_label: match s(v, "mode").as_str() { "voice" => tr("Ruhiger Voice"), "textfirst" => tr("Text zuerst"), _ => tr("Nur Text") }.into(),
        tags: model(tags),
        slot: s(v, "slot").into(),
        cur: s(v, "currency").into(),
        amount: v["amount"].as_i64().unwrap_or(0).min(i32::MAX as i64) as i32,
        step: step(&st),
        state: st.into(),
        ago: ago(v["created_at"].as_i64().unwrap_or(0)).into(),
        owner: oname.into(),
        owner_id: oid.into(),
        owner_initials: oini.into(),
        owner_accent: oacc,
        partner: pname.into(),
        partner_id: pid.into(),
        partner_initials: pini.into(),
        partner_accent: pacc,
        mine,
        asked: v["asked"].as_bool().unwrap_or(false),
        reqs: model(reqs),
        left: left.into(),
        age: s(&v["meta"], "age").into(),
        lang: crate::lang::say(s(&v["meta"], "lang")).into(),
        platform: crate::lang::say(s(&v["meta"], "platform")).into(),
        level: crate::lang::say(s(&v["meta"], "level")).into(),
        voice_wanted: v["meta"]["voice"].as_bool().unwrap_or(false),
        voice: s(v, "voice").into(),
        owner_kudos: v["owner"]["kudos"].as_i64().unwrap_or(0) as i32,
        owner_played: v["owner"]["played"].as_i64().unwrap_or(0) as i32,
        partner_kudos: (if mine { &v["helper"] } else { &v["owner"] })["kudos"].as_i64().unwrap_or(0) as i32,
        thanked: v["thanked"].as_bool().unwrap_or(false),
        asks: v["asks"].as_i64().unwrap_or(0) as i32,
    }
}

/// Loads the board, your quests and, when a room is open, its messages.
pub fn refresh(ui: &AppWindow) {
    let Some((me, token)) = who() else { return };
    let w = ui.as_weak();
    std::thread::spawn(move || {
        let r = net::quests(&token);
        let room = ROOM.with(|r| r.borrow().clone());
        let _ = slint::invoke_from_event_loop(move || {
            let Some(ui) = w.upgrade() else { return };
            let g = ui.global::<Ui>();
            let (feed, mine, shards, held) = match r {
                Ok(x) => x,
                Err(net::NetError::Said(_, m)) => { g.set_mate_error(m.into()); return; }
                Err(net::NetError::Offline) => { g.set_mate_loaded(true); g.set_mate_error(tr("Gerade keine Verbindung zum SUBNET-Server. Das Board lädt, sobald sie wieder da ist.").into()); return; }
            };
            if g.get_mate_error().starts_with("Gerade keine Verbindung") { g.set_mate_error("".into()); }
            g.set_mate_loaded(true);
            g.set_shards(shards.min(i32::MAX as i64) as i32);
            g.set_mate_held(held.min(i32::MAX as i64) as i32);
            let feed: Vec<MateQuest> = feed.as_array().map(|l| l.iter().map(|v| item(v, &me)).collect()).unwrap_or_default();
            let mine: Vec<MateQuest> = mine.as_array().map(|l| l.iter().map(|v| item(v, &me)).collect()).unwrap_or_default();
            // the room: the one you opened, else the newest that is running
            let live = |q: &MateQuest| (1..=3).contains(&q.step) || q.step == -2;
            let pick = mine.iter().find(|q| q.id.as_str() == room && q.step != 0).or_else(|| mine.iter().find(|q| live(q))).cloned();
            match &pick {
                Some(q) => {
                    ROOM.with(|r| *r.borrow_mut() = q.id.to_string());
                    g.set_mate_room(q.clone());
                    g.set_mate_room_on(true);
                }
                None => {
                    ROOM.with(|r| r.borrow_mut().clear());
                    g.set_mate_room_on(false);
                }
            }
            // people you played with, for the thank-yous
            let mut partners: Vec<MateReq> = Vec::new();
            for q in mine.iter().filter(|q| q.step >= 1 && !q.partner_id.is_empty()) {
                if !partners.iter().any(|p| p.id == q.partner_id) {
                    partners.push(MateReq { id: q.partner_id.clone(), name: q.partner.clone(), initials: q.partner_initials.clone(), accent: q.partner_accent, ..Default::default() });
                }
            }
            g.set_mate_partners(model(partners));
            g.set_mate_feed(model(feed));
            g.set_mate_mine(model(mine));
            if let Some(q) = pick {
                load_msgs(&ui, q.id.to_string(), q.partner.to_string());
            } else {
                g.set_mate_msgs(model(Vec::new()));
            }
        });
    });
}

fn load_msgs(ui: &AppWindow, id: String, partner: String) {
    let Some((me, token)) = who() else { return };
    let w = ui.as_weak();
    std::thread::spawn(move || {
        let Ok(list) = net::quest_msgs(&token, &id) else { return };
        let _ = slint::invoke_from_event_loop(move || {
            let Some(ui) = w.upgrade() else { return };
            let msgs: Vec<MateMsg> = list
                .into_iter()
                .map(|(from, text, at)| {
                    let sys = text.starts_with("Ruhe-Status:");
                    MateMsg {
                        mine: from == me,
                        sys,
                        name: if from == me { "Du".into() } else { partner.clone().into() },
                        text: if sys && from != me { format!("{partner}: {text}").into() } else { text.into() },
                        time: { use chrono::TimeZone; chrono::Local.timestamp_opt(at as i64, 0).single().map(|d| d.format("%H:%M").to_string()).unwrap_or_default().into() },
                    }
                })
                .collect();
            ui.global::<Ui>().set_mate_msgs(model(msgs));
        });
    });
}

/// Runs one call in the background, then shows the result and reloads.
fn run(ui: &AppWindow, ok: &'static str, job: impl FnOnce(&str) -> Result<(), net::NetError> + Send + 'static, after: impl FnOnce(&AppWindow) + Send + 'static) {
    let Some((_, token)) = who() else { return };
    let g = ui.global::<Ui>();
    g.set_mate_busy(true);
    g.set_mate_error("".into());
    let w = ui.as_weak();
    std::thread::spawn(move || {
        let r = job(&token);
        let _ = slint::invoke_from_event_loop(move || {
            let Some(ui) = w.upgrade() else { return };
            let g = ui.global::<Ui>();
            g.set_mate_busy(false);
            match r {
                Ok(()) => {
                    if !ok.is_empty() { g.set_mate_note(ok.into()); }
                    after(&ui);
                }
                Err(net::NetError::Said(_, m)) => g.set_mate_error(m.into()),
                Err(net::NetError::Offline) => g.set_mate_error(tr("Der SUBNET-Server ist gerade nicht erreichbar.").into()),
            }
            refresh(&ui);
        });
    });
}

pub fn install(ui: &AppWindow) {
    let g = ui.global::<Ui>();
    let w = ui.as_weak();
    g.on_mate_refresh(move || { if let Some(ui) = w.upgrade() { refresh(&ui); } });
    let w = ui.as_weak();
    g.on_mate_create(move |game, title, body, mode, tags, slot, cur, amount, age, lang, platform, level, voice| {
        let Some(ui) = w.upgrade() else { return };
        let tags: Vec<String> = tags.split(',').map(|t| t.trim().to_string()).filter(|t| !t.is_empty()).collect();
        let meta = serde_json::json!({ "age": age.as_str(), "lang": lang.as_str(), "platform": platform.as_str(), "level": level.as_str(), "voice": voice });
        let body = serde_json::json!({ "game": game.as_str(), "title": title.as_str(), "body": body.as_str(), "mode": mode.as_str(), "tags": tags, "slot": slot.as_str(), "currency": cur.as_str(), "amount": amount, "meta": meta });
        run(&ui, "", move |t| net::quest_create(t, body), |ui| {
            let g = ui.global::<Ui>();
            g.set_mate_creating(false);
            g.set_mate_tab("mine".into());
        });
    });
    let w = ui.as_weak();
    g.on_mate_ask(move |id, note| {
        let Some(ui) = w.upgrade() else { return };
        run(&ui, "", move |t| net::quest_ask(t, &id, &note), |_| {});
    });
    let w = ui.as_weak();
    g.on_mate_act(move |id, action, account| {
        let Some(ui) = w.upgrade() else { return };
        let opens = matches!(action.as_str(), "accept" | "start");
        let qid = id.to_string();
        run(&ui, "", move |t| net::quest_act(t, &id, &action, &account), move |ui| {
            if opens {
                ROOM.with(|r| *r.borrow_mut() = qid);
                ui.global::<Ui>().set_mate_tab("room".into());
            }
        });
    });
    let w = ui.as_weak();
    g.on_mate_open_room(move |id| {
        let Some(ui) = w.upgrade() else { return };
        ROOM.with(|r| *r.borrow_mut() = id.to_string());
        ui.global::<Ui>().set_mate_tab("room".into());
        refresh(&ui);
    });
    let w = ui.as_weak();
    g.on_mate_say(move |text| {
        let Some(ui) = w.upgrade() else { return };
        say(&ui, text.to_string());
    });
    let w = ui.as_weak();
    g.on_mate_tip(move |to, amount| {
        let Some(ui) = w.upgrade() else { return };
        ui.global::<Ui>().set_mate_note("".into());
        run(&ui, tr("Dankeschön geschickt. Dein Mate sieht nur, dass ein Teampartner sich bedankt hat."), move |t| net::shard_tip(t, &to, amount as i64), |_| {});
    });
    let w = ui.as_weak();
    g.on_mate_calm(move |key| {
        let Some(ui) = w.upgrade() else { return };
        let g = ui.global::<Ui>();
        let (on, what) = match key.as_str() {
            "text" => { g.set_calm_text(!g.get_calm_text()); (g.get_calm_text(), tr("Nur Text, kein Voice-Zwang")) }
            "nosmall" => { g.set_calm_nosmall(!g.get_calm_nosmall()); (g.get_calm_nosmall(), tr("Kein Smalltalk nötig")) }
            _ => { g.set_calm_pause(!g.get_calm_pause()); (g.get_calm_pause(), tr("Kurze Pause")) }
        };
        // your mate sees it in the room
        if g.get_mate_room_on() && (1..=2).contains(&g.get_mate_room().step) {
            say(&ui, crate::lang::say(format!("Ruhe-Status: {what} {}", if on { "an" } else { "aus" })));
        }
    });
}

fn say(ui: &AppWindow, text: String) {
    let id = ROOM.with(|r| r.borrow().clone());
    if id.is_empty() || text.trim().is_empty() {
        return;
    }
    run(ui, "", move |t| net::quest_say(t, &id, &text), |_| {});
}
