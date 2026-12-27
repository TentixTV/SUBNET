//! Server settings: roles, members, bans, audit log and channel settings.

use crate::lang::tr;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use slint::{Image, ModelRc, SharedString};
use subnet_core::{
    guild::{self, perm, EVERYONE},
    userdata::{ChannelKind, Server, UserData},
    Account,
};

use crate::{model, view, App, AppWindow, AuditItem, BanItem, ModMember, PermRow, RoleItem, Ui};
use slint::ComponentHandle;

thread_local! {
    /// What the right-click menu asks about while it is open.
    pub static SNAP: RefCell<(HashMap<String, Vec<String>>, HashSet<String>, HashSet<String>)> = RefCell::new(Default::default());
    /// Decoded GIF server pictures, by file name.
    static ICONS: RefCell<HashMap<String, (Vec<Image>, i32)>> = RefCell::new(HashMap::new());
}

/// Frames of a GIF server picture (empty for still pictures).
pub fn icon_frames(app: &App, file: &Option<String>) -> (ModelRc<Image>, i32) {
    let Some(name) = file.as_ref().filter(|n| n.to_lowercase().ends_with(".gif")) else { return (ModelRc::default(), 100) };
    let hit = ICONS.with(|c| c.borrow().get(name).cloned());
    let (frames, ms) = match hit {
        Some(x) => x,
        None => {
            let decoded = std::fs::read(app.media.dir().join(name)).ok().and_then(|b| crate::gifs::decode(&b));
            let x = decoded.map(|d| (d.frames.into_iter().map(Image::from_rgba8).collect::<Vec<_>>(), d.frame_ms as i32)).unwrap_or((vec![], 100));
            ICONS.with(|c| c.borrow_mut().insert(name.clone(), x.clone()));
            x
        }
    };
    (model(frames), ms)
}

pub fn name_of(s: &Server, d: &UserData, me: &Account, id: &str) -> String {
    if id == me.id {
        return me.display_name.clone();
    }
    if let Some(f) = d.friends.iter().find(|f| f.id == id) {
        return f.display_name.clone();
    }
    if let Some(b) = s.bans.iter().find(|b| b.id == id) {
        return b.name.clone();
    }
    if let Some((name, _, _, _)) = crate::netguild::person(id) {
        return name;
    }
    tr("Unbekannt").into()
}

fn date(ts: u64) -> String {
    use chrono::TimeZone;
    chrono::Local.timestamp_opt(ts as i64, 0).single().map(|d| d.format("%d.%m.%Y, %H:%M").to_string()).unwrap_or_default()
}

fn audit_text(action: &str, t: &str) -> (String, &'static str) {
    match action {
        "kick" => (crate::lang::say(format!("hat {t} gekickt")), "kick"),
        "ban" => (crate::lang::say(format!("hat {t} gebannt")), "ban"),
        "unban" => (crate::lang::say(format!("hat den Bann von {t} aufgehoben")), "role"),
        "role-create" => (crate::lang::say(format!("hat die Rolle {t} erstellt")), "role"),
        "role-edit" => (crate::lang::say(format!("hat die Rolle {t} geändert")), "role"),
        "role-delete" => (crate::lang::say(format!("hat die Rolle {t} gelöscht")), "role"),
        "role-give" => (crate::lang::say(format!("hat eine Rolle vergeben: {t}")), "role"),
        "role-take" => (crate::lang::say(format!("hat eine Rolle entzogen: {t}")), "role"),
        "channel-edit" => (format!("hat #{t} bearbeitet"), "channel"),
        "channel-create" => (format!("hat #{t} erstellt"), "channel"),
        "channel-perms" => (crate::lang::say(format!("hat die Rechte von #{t} geändert")), "channel"),
        "owner" => (crate::lang::say(format!("hat den Server an {t} übergeben")), "owner"),
        _ => (format!("{action} {t}"), "role"),
    }
}

fn hex_of(c: &str) -> String {
    if c.starts_with('#') && c.len() == 7 { c.to_string() } else { "#99aab5".into() }
}

pub fn fill(ui: &AppWindow, app: &App, me: &Account, d: &UserData) {
    let g = ui.global::<Ui>();
    let Some(src) = d.servers.iter().find(|s| s.id == app.server) else { return };
    let mut s = src.clone();
    guild::roles(&mut s);
    g.set_server_color(view::color(&s.color));
    g.set_server_initials(view::server_initials(&s.name).into());
    let icon = app.image(&s.icon);
    g.set_server_has_icon(icon.is_some());
    g.set_server_icon(icon.unwrap_or_default());
    let (frames, ms) = icon_frames(app, &s.icon);
    g.set_server_frames(frames);
    g.set_server_ms(ms);

    let count = |rid: &str| s.member_roles.values().filter(|l| l.iter().any(|r| r == rid)).count() as i32;
    let roles: Vec<RoleItem> = s
        .roles
        .iter()
        .map(|r| {
            // @everyone is a light grey everywhere
            let hex = if r.id == EVERYONE { "#c4c9ce".to_string() } else { hex_of(&r.color) };
            RoleItem { id: r.id.clone().into(), name: r.name.clone().into(), color: view::color(&hex), hex: hex.into(), count: count(&r.id), everyone: r.id == EVERYONE, admin: r.perms & perm::ADMIN != 0, hoist: r.hoist, mentionable: r.mentionable }
        })
        .collect();
    let mut sel = g.get_role_sel().to_string();
    if !s.roles.iter().any(|r| r.id == sel) {
        sel = s.roles.first().map(|r| r.id.clone()).unwrap_or_default();
        g.set_role_sel(sel.clone().into());
    }
    if let Some(r) = roles.iter().find(|r| r.id.as_str() == sel) {
        g.set_role(r.clone());
    }
    let rp = s.roles.iter().find(|r| r.id == sel).map(|r| r.perms).unwrap_or(0);
    g.set_role_perms(model(grouped(|_| true, |bit| (rp & bit != 0) as i32, |bits| {
        let on = bits.iter().filter(|b| rp & **b != 0).count();
        crate::lang::say(format!("{on} von {}", bits.len()))
    })));
    g.set_roles(model(roles));
    g.set_can_manage_roles(guild::can(&s, &me.id, perm::MANAGE_ROLES));
    g.set_can_audit(guild::can(&s, &me.id, perm::AUDIT));

    // members
    let mut ids = vec![s.owner_id.clone()];
    if s.owner_id != me.id {
        ids.push(me.id.clone());
    }
    ids.extend(s.members.iter().filter(|m| **m != s.owner_id && **m != me.id).cloned());
    let (mut kick, mut ban) = (HashSet::new(), HashSet::new());
    let members: Vec<ModMember> = ids
        .iter()
        .map(|id| {
            let name = name_of(&s, d, me, id);
            let mine = s.member_roles.get(id).cloned().unwrap_or_default();
            let rn: Vec<String> = s.roles.iter().filter(|r| mine.contains(&r.id)).map(|r| r.name.clone()).collect();
            let ck = guild::mod_block(&s, &me.id, id, perm::KICK).is_none();
            let cb = guild::mod_block(&s, &me.id, id, perm::BAN).is_none();
            if ck {
                kick.insert(id.clone());
            }
            if cb {
                ban.insert(id.clone());
            }
            let accent = if *id == me.id { d.profile.accent_color.clone() } else { d.friends.iter().find(|f| f.id == *id).map(|f| f.accent.clone()).or_else(|| crate::netguild::person(id).map(|p| p.2).filter(|a| !a.is_empty())).unwrap_or_else(|| "#8a849e".into()) };
            ModMember {
                id: id.clone().into(),
                initials: view::initials(&name).into(),
                name: name.into(),
                accent: view::color(&accent),
                owner: *id == s.owner_id,
                me: *id == me.id,
                roles: rn.join(", ").into(),
                can_kick: ck,
                can_ban: cb,
                role_ids: model(mine.iter().map(|r| SharedString::from(r.as_str())).collect()),
            }
        })
        .collect();
    SNAP.with(|c| *c.borrow_mut() = (s.member_roles.clone(), kick, ban));
    g.set_mod_members(model(members));
    g.set_bans(model(s.bans.iter().rev().map(|b| BanItem { id: b.id.clone().into(), name: b.name.clone().into(), reason: b.reason.clone().into(), date: date(b.ts).into() }).collect()));
    g.set_audit(model(
        s.audit
            .iter()
            .rev()
            .map(|e| {
                let (what, kind) = audit_text(&e.action, &e.target);
                AuditItem { who: name_of(&s, d, me, &e.actor).into(), what: what.into(), reason: e.reason.clone().into(), date: date(e.ts).into(), kind: kind.into() }
            })
            .collect(),
    ));

    // channel settings rights for the picked role
    if g.get_cs_open() {
        if let Some(ch) = s.channels.iter().find(|c| c.id == g.get_cs_id().as_str()) {
            let target = g.get_cs_target().to_string();
            let o = ch.overrides.iter().find(|o| o.target == target);
            let voice = ch.kind == ChannelKind::Voice;
            let keep = |b: u64| {
                b == perm::VIEW || b == perm::MANAGE_CHANNELS || b == perm::CREATE_INVITE
                    || (!voice && (b == perm::SEND || b == perm::ATTACH || b == perm::MENTION_EVERYONE || b == perm::MANAGE_MESSAGES))
                    || (voice && (b == perm::CONNECT || b == perm::SPEAK || b == perm::VIDEO))
            };
            let state = |bit: u64| match o {
                Some(o) if o.allow & bit != 0 => 1,
                Some(o) if o.deny & bit != 0 => -1,
                _ => 0,
            };
            let rows = grouped(keep, state, |bits| {
                let set = bits.iter().filter(|b| state(**b) != 0).count();
                if set == 0 { tr("nichts geändert").into() } else { crate::lang::say(format!("{set} geändert")) }
            });
            g.set_cs_perms(model(rows));
            g.set_cs_private(ch.private);
        }
    }
}

/// Puts a channel's saved settings into the form.
pub fn load_channel(ui: &AppWindow, d: &UserData, server: &str, id: &str) -> bool {
    let g = ui.global::<Ui>();
    let Some(ch) = d.servers.iter().find(|s| s.id == server).and_then(|s| s.channels.iter().find(|c| c.id == id)) else { return false };
    g.set_cs_id(ch.id.clone().into());
    g.set_cs_voice(ch.kind == ChannelKind::Voice);
    g.set_cs_name(ch.name.clone().into());
    g.set_cs_topic(ch.topic.clone().into());
    g.set_cs_slow(ch.slowmode as i32);
    g.set_cs_vis(if ch.visibility.is_empty() { "standard".into() } else { ch.visibility.clone().into() });
    g.set_cs_bitrate(if ch.bitrate == 0 { 64 } else { ch.bitrate as i32 });
    g.set_cs_video(if ch.video.is_empty() { "auto".into() } else { ch.video.clone().into() });
    g.set_cs_limit(ch.user_limit as i32);
    g.set_cs_region(if ch.region.is_empty() { "auto".into() } else { ch.region.clone().into() });
    g.set_cs_private(ch.private);
    true
}

/// Rights in their groups; the first row of each group carries the heading.
fn grouped(keep: impl Fn(u64) -> bool, state: impl Fn(u64) -> i32, summary: impl Fn(&[u64]) -> String) -> Vec<PermRow> {
    let mut rows = Vec::new();
    for (cat, desc, bits) in perm::CATS.iter() {
        let bits: Vec<u64> = bits.iter().copied().filter(|b| keep(*b)).collect();
        let sum = summary(&bits);
        for (i, bit) in bits.iter().enumerate() {
            let (name, d) = perm::info(*bit);
            rows.push(PermRow {
                bit: *bit as i32,
                name: name.into(),
                desc: d.into(),
                state: state(*bit),
                cat: (*cat).into(),
                cat_desc: (*desc).into(),
                head: i == 0,
                last: i == bits.len() - 1,
                cat_on: sum.clone().into(),
            });
        }
    }
    rows
}
