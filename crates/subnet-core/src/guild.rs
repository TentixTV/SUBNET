//! Roles, permissions, channel settings and moderation for a server.

use serde::{Deserialize, Serialize};

use crate::account::{new_id, now_secs};
use crate::userdata::{Channel, Server};

/// The role everyone has. It can't be deleted and always ranks last.
pub const EVERYONE: &str = "everyone";

pub mod perm {
    pub const VIEW: u64 = 1 << 0;
    pub const SEND: u64 = 1 << 1;
    pub const MANAGE_MESSAGES: u64 = 1 << 2;
    pub const MENTION_EVERYONE: u64 = 1 << 3;
    pub const ATTACH: u64 = 1 << 4;
    pub const CONNECT: u64 = 1 << 5;
    pub const SPEAK: u64 = 1 << 6;
    pub const VIDEO: u64 = 1 << 7;
    pub const MANAGE_CHANNELS: u64 = 1 << 8;
    pub const MANAGE_ROLES: u64 = 1 << 9;
    pub const KICK: u64 = 1 << 10;
    pub const BAN: u64 = 1 << 11;
    pub const MANAGE_SERVER: u64 = 1 << 12;
    pub const CREATE_INVITE: u64 = 1 << 13;
    pub const AUDIT: u64 = 1 << 14;
    pub const ADMIN: u64 = 1 << 15;

    /// Everything a new @everyone may do.
    pub const DEFAULT: u64 = VIEW | SEND | ATTACH | CONNECT | SPEAK | VIDEO | CREATE_INVITE;

    /// Bit, name and explanation, in the order the settings show them.
    pub const ALL: [(u64, &str, &str); 16] = [
        (VIEW, "Kanäle ansehen", "Sieht die Kanäle und kann die Nachrichten darin lesen. Ohne dieses Recht ist ein Kanal für die Rolle unsichtbar."),
        (MANAGE_CHANNELS, "Kanäle verwalten", "Darf Kanäle erstellen, umbenennen, einstellen (Thema, Slow-Modus, Sichtbarkeit, Rechte) und löschen."),
        (MANAGE_ROLES, "Rollen verwalten", "Darf Rollen erstellen, bearbeiten, sortieren und vergeben, aber nur Rollen, die unter der eigenen höchsten Rolle stehen."),
        (MANAGE_SERVER, "Server verwalten", "Darf Name und Serverbild ändern. Löschen kann den Server nur der Inhaber."),
        (AUDIT, "Audit-Log ansehen", "Sieht im Audit-Log, wer wann was geändert hat, mit Begründung bei Kicks und Bans."),
        (CREATE_INVITE, "Einladungen erstellen", "Darf Freunde über \"Leute einladen\" in den Server holen."),
        (KICK, "Mitglieder kicken", "Darf Mitglieder mit niedrigerer Rolle aus dem Server werfen. Eine Begründung ist Pflicht und landet im Audit-Log. Gekickte können neu eingeladen werden."),
        (BAN, "Mitglieder bannen", "Darf Mitglieder mit niedrigerer Rolle dauerhaft sperren. Eine Begründung ist Pflicht. Gebannte kommen erst zurück, wenn der Bann aufgehoben wird."),
        (SEND, "Nachrichten senden", "Darf in Textkanälen schreiben. Ohne dieses Recht ist das Eingabefeld gesperrt, lesen geht aber weiter."),
        (ATTACH, "Dateien anhängen", "Darf Bilder, GIFs, Sticker und Dateien schicken. Ohne dieses Recht geht nur Text."),
        (MENTION_EVERYONE, "@everyone erwähnen", "Darf mit @everyone alle Mitglieder auf einmal anpingen. Ohne dieses Recht wird so eine Nachricht nicht gesendet."),
        (MANAGE_MESSAGES, "Nachrichten verwalten", "Darf Nachrichten anderer löschen und ist vom Slow-Modus ausgenommen."),
        (CONNECT, "Sprachkanälen beitreten", "Darf Sprachkanäle betreten. Ohne dieses Recht sieht man den Kanal, kommt aber nicht hinein."),
        (SPEAK, "Sprechen", "Darf im Sprachkanal reden. Ohne dieses Recht ist das Mikrofon dort stumm geschaltet."),
        (VIDEO, "Kamera und Bildschirm", "Darf im Sprachkanal die Kamera einschalten und den Bildschirm teilen."),
        (ADMIN, "Administrator", "Hat jedes Recht und umgeht alle Kanal-Einschränkungen, auch private Kanäle. Nur an Leute vergeben, denen du voll vertraust."),
    ];

    /// The groups the rights are shown in, with what each group is about.
    pub const CATS: [(&str, &str, &[u64]); 5] = [
        ("Allgemein", "Was die Rolle am Server selbst darf.", &[VIEW, MANAGE_CHANNELS, MANAGE_ROLES, MANAGE_SERVER, AUDIT, CREATE_INVITE]),
        ("Mitglieder", "Wie die Rolle mit anderen Mitgliedern umgehen darf.", &[KICK, BAN]),
        ("Textkanäle", "Was die Rolle beim Schreiben darf.", &[SEND, ATTACH, MENTION_EVERYONE, MANAGE_MESSAGES]),
        ("Sprachkanäle", "Was die Rolle in Sprachkanälen darf.", &[CONNECT, SPEAK, VIDEO]),
        ("Erweitert", "Ein Recht, das alle anderen einschließt.", &[ADMIN]),
    ];

    pub fn info(bit: u64) -> (&'static str, &'static str) {
        ALL.iter().find(|(b, _, _)| *b == bit).map(|(_, n, d)| (*n, *d)).unwrap_or(("", ""))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Role {
    pub id: String,
    pub name: String,
    pub color: String,
    pub perms: u64,
    /// Shown as its own group in the member list.
    pub hoist: bool,
    pub mentionable: bool,
}

/// A role's or member's change to the base rights in one channel.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Override {
    /// A role id or a member id.
    pub target: String,
    pub allow: u64,
    pub deny: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct AuditEntry {
    pub ts: u64,
    pub actor: String,
    /// "kick", "ban", "unban", "role-create", "role-edit", "role-delete", "channel-edit", "owner", ...
    pub action: String,
    pub target: String,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Ban {
    pub id: String,
    pub name: String,
    pub reason: String,
    pub ts: u64,
}

/// Roles top to bottom; @everyone is always there and last.
pub fn roles(s: &mut Server) -> &mut Vec<Role> {
    if !s.roles.iter().any(|r| r.id == EVERYONE) {
        s.roles.push(Role { id: EVERYONE.into(), name: "@everyone".into(), color: "#99aab5".into(), perms: perm::DEFAULT, hoist: false, mentionable: true });
    }
    if let Some(i) = s.roles.iter().position(|r| r.id == EVERYONE) {
        if i != s.roles.len() - 1 {
            let r = s.roles.remove(i);
            s.roles.push(r);
        }
    }
    &mut s.roles
}

fn log(s: &mut Server, actor: &str, action: &str, target: &str, reason: &str) {
    s.audit.push(AuditEntry { ts: now_secs(), actor: actor.into(), action: action.into(), target: target.into(), reason: reason.into() });
    if s.audit.len() > 500 {
        s.audit.remove(0);
    }
}

/// Rank of a member: index of their highest role (0 = top). The owner ranks above all.
pub fn rank(s: &Server, member: &str) -> usize {
    if member == s.owner_id {
        return 0;
    }
    let mine = s.member_roles.get(member).cloned().unwrap_or_default();
    s.roles.iter().position(|r| mine.contains(&r.id)).map(|i| i + 1).unwrap_or(usize::MAX)
}

/// Base rights of a member in the server.
pub fn base(s: &Server, member: &str) -> u64 {
    if member == s.owner_id {
        return u64::MAX;
    }
    let mine = s.member_roles.get(member).cloned().unwrap_or_default();
    let p = s.roles.iter().filter(|r| r.id == EVERYONE || mine.contains(&r.id)).fold(0, |a, r| a | r.perms);
    if p & perm::ADMIN != 0 { u64::MAX } else { p }
}

/// Rights of a member in one channel, after @everyone, role and member overrides.
pub fn in_channel(s: &Server, member: &str, ch: &Channel) -> u64 {
    let mut p = base(s, member);
    if p == u64::MAX {
        return p;
    }
    let cat_private = !ch.category.is_empty() && s.categories.iter().any(|c| c.id == ch.category && c.private);
    if ch.private || cat_private {
        p &= !perm::VIEW;
    }
    let mine = s.member_roles.get(member).cloned().unwrap_or_default();
    if let Some(o) = ch.overrides.iter().find(|o| o.target == EVERYONE) {
        p = (p & !o.deny) | o.allow;
    }
    let (mut allow, mut deny) = (0, 0);
    for o in ch.overrides.iter().filter(|o| mine.contains(&o.target)) {
        allow |= o.allow;
        deny |= o.deny;
    }
    p = (p & !deny) | allow;
    if let Some(o) = ch.overrides.iter().find(|o| o.target == member) {
        p = (p & !o.deny) | o.allow;
    }
    p
}

pub fn can(s: &Server, member: &str, bit: u64) -> bool {
    base(s, member) & bit != 0
}

pub fn create_role(s: &mut Server, actor: &str, name: &str) -> String {
    let id = new_id();
    let n = if name.trim().is_empty() { "Neue Rolle".to_string() } else { name.trim().chars().take(32).collect() };
    let at = roles(s).len() - 1;
    s.roles.insert(at, Role { id: id.clone(), name: n.clone(), color: "#8a7dff".into(), perms: perm::DEFAULT, hoist: false, mentionable: false });
    log(s, actor, "role-create", &n, "");
    id
}

pub fn update_role(s: &mut Server, actor: &str, role: Role) {
    roles(s);
    let Some(r) = s.roles.iter_mut().find(|r| r.id == role.id) else { return };
    let name = if role.id == EVERYONE { "@everyone".to_string() } else { role.name.trim().chars().take(32).collect() };
    *r = Role { name: if name.is_empty() { r.name.clone() } else { name }, ..role };
    let n = r.name.clone();
    log(s, actor, "role-edit", &n, "");
}

pub fn delete_role(s: &mut Server, actor: &str, id: &str) -> bool {
    if id == EVERYONE {
        return false;
    }
    let Some(i) = s.roles.iter().position(|r| r.id == id) else { return false };
    let r = s.roles.remove(i);
    for list in s.member_roles.values_mut() {
        list.retain(|x| x != id);
    }
    for ch in &mut s.channels {
        ch.overrides.retain(|o| o.target != id);
    }
    log(s, actor, "role-delete", &r.name, "");
    true
}

/// Moves a role one step up (-1) or down (+1). @everyone stays last.
pub fn move_role(s: &mut Server, id: &str, dir: i32) {
    let len = roles(s).len();
    let Some(i) = s.roles.iter().position(|r| r.id == id) else { return };
    if id == EVERYONE {
        return;
    }
    let j = i as i32 + dir;
    if j < 0 || j as usize >= len - 1 {
        return;
    }
    s.roles.swap(i, j as usize);
}

pub fn toggle_member_role(s: &mut Server, actor: &str, member: &str, role: &str, name: &str) {
    if role == EVERYONE {
        return;
    }
    let list = s.member_roles.entry(member.to_string()).or_default();
    let had = list.iter().any(|r| r == role);
    if had {
        list.retain(|r| r != role);
    } else {
        list.push(role.to_string());
    }
    let rn = s.roles.iter().find(|r| r.id == role).map(|r| r.name.clone()).unwrap_or_default();
    log(s, actor, if had { "role-take" } else { "role-give" }, &format!("{name}: {rn}"), "");
}

/// Why `actor` can't kick or ban `target`, or None.
pub fn mod_block(s: &Server, actor: &str, target: &str, bit: u64) -> Option<&'static str> {
    if target == s.owner_id {
        return Some("Den Inhaber kann niemand kicken oder bannen.");
    }
    if target == actor {
        return Some("Das geht nicht mit dir selbst.");
    }
    if !can(s, actor, bit) {
        return Some("Dafür fehlt dir das Recht.");
    }
    if rank(s, actor) >= rank(s, target) && actor != s.owner_id {
        return Some("Die Person hat eine gleich hohe oder höhere Rolle als du.");
    }
    None
}

pub fn kick(s: &mut Server, actor: &str, target: &str, name: &str, reason: &str) -> Result<(), &'static str> {
    if reason.trim().len() < 3 {
        return Err("Bitte schreib eine Begründung.");
    }
    if let Some(e) = mod_block(s, actor, target, perm::KICK) {
        return Err(e);
    }
    s.members.retain(|m| m != target);
    s.member_roles.remove(target);
    log(s, actor, "kick", name, reason.trim());
    Ok(())
}

pub fn ban(s: &mut Server, actor: &str, target: &str, name: &str, reason: &str) -> Result<(), &'static str> {
    if reason.trim().len() < 3 {
        return Err("Bitte schreib eine Begründung.");
    }
    if let Some(e) = mod_block(s, actor, target, perm::BAN) {
        return Err(e);
    }
    s.members.retain(|m| m != target);
    s.member_roles.remove(target);
    s.bans.retain(|b| b.id != target);
    s.bans.push(Ban { id: target.into(), name: name.into(), reason: reason.trim().into(), ts: now_secs() });
    log(s, actor, "ban", name, reason.trim());
    Ok(())
}

pub fn unban(s: &mut Server, actor: &str, target: &str) {
    let name = s.bans.iter().find(|b| b.id == target).map(|b| b.name.clone()).unwrap_or_default();
    s.bans.retain(|b| b.id != target);
    log(s, actor, "unban", &name, "");
}

/// Hands the server to another member. Only the owner can.
pub fn transfer(s: &mut Server, actor: &str, to: &str, name: &str) -> Result<(), &'static str> {
    if actor != s.owner_id {
        return Err("Nur der Inhaber kann den Server übergeben.");
    }
    if !s.members.iter().any(|m| m == to) {
        return Err("Die Person ist kein Mitglied.");
    }
    let old = s.owner_id.clone();
    s.owner_id = to.into();
    s.members.retain(|m| m != to);
    if !s.members.contains(&old) {
        s.members.push(old);
    }
    log(s, actor, "owner", name, "");
    Ok(())
}

pub fn set_override(s: &mut Server, actor: &str, channel: &str, target: &str, bit: u64, state: i32) {
    let Some(ch) = s.channels.iter_mut().find(|c| c.id == channel) else { return };
    if !ch.overrides.iter().any(|o| o.target == target) {
        ch.overrides.push(Override { target: target.into(), allow: 0, deny: 0 });
    }
    let o = ch.overrides.iter_mut().find(|o| o.target == target).unwrap();
    o.allow &= !bit;
    o.deny &= !bit;
    match state {
        1 => o.allow |= bit,
        -1 => o.deny |= bit,
        _ => {}
    }
    let name = ch.name.clone();
    ch.overrides.retain(|o| o.allow != 0 || o.deny != 0 || o.target == EVERYONE);
    log(s, actor, "channel-perms", &name, "");
}

/// Copies a channel with all its settings right below it; messages stay behind.
pub fn duplicate_channel(s: &mut Server, actor: &str, id: &str) -> Option<String> {
    let at = s.channels.iter().position(|c| c.id == id)?;
    let c = s.channels[at].clone();
    let name: String = format!("{}-kopie", c.name).chars().take(40).collect();
    let copy = Channel { id: crate::account::new_id(), name: name.clone(), favorite: false, pinned: false, ..c };
    let new = copy.id.clone();
    s.channels.insert(at + 1, copy);
    log(s, actor, "channel-create", &name, "");
    Some(new)
}

pub fn edit_channel(s: &mut Server, actor: &str, ch: Channel) {
    let Some(c) = s.channels.iter_mut().find(|c| c.id == ch.id) else { return };
    let name = ch.name.trim().chars().take(40).collect::<String>();
    *c = Channel { name: if name.is_empty() { c.name.clone() } else { name }, overrides: c.overrides.clone(), category: c.category.clone(), muted: c.muted, muted_until: c.muted_until, favorite: c.favorite, pinned: c.pinned, notify: c.notify.clone(), ..ch };
    let n = c.name.clone();
    log(s, actor, "channel-edit", &n, "");
}

#[cfg(test)]
mod category_tests {
    use super::*;
    use crate::userdata::{self, ChannelKind, UserData};

    #[test]
    fn private_category_hides_its_channels() {
        let mut d = UserData::default();
        let srv = userdata::create_server(&mut d, "owner", "Test", None, "#7c4dff").unwrap();
        userdata::ensure_categories(&mut d);
        assert_eq!(d.servers[0].categories.len(), 2);
        assert!(d.servers[0].channels.iter().all(|c| !c.category.is_empty()));
        let cat = userdata::create_category(&mut d, &srv.id, "Team", true).unwrap();
        let ch = userdata::create_channel_in(&mut d, &srv.id, "intern", ChannelKind::Text, &cat.id, false).unwrap();
        let s = &d.servers[0];
        let c = s.channels.iter().find(|c| c.id == ch.id).unwrap();
        assert_eq!(in_channel(s, "someone", c) & perm::VIEW, 0);
        assert_ne!(in_channel(s, "owner", c) & perm::VIEW, 0);
        userdata::delete_category(&mut d, &srv.id, &cat.id).unwrap();
        assert!(d.servers[0].channels.iter().find(|c| c.id == ch.id).unwrap().category.is_empty());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::userdata::ChannelKind;

    fn server() -> Server {
        Server {
            id: "s".into(),
            name: "S".into(),
            icon: None,
            color: "#fff".into(),
            owner_id: "own".into(),
            created_at: 0,
            channels: vec![Channel { id: "c".into(), name: "c".into(), kind: ChannelKind::Text, ..Default::default() }],
            messages: vec![],
            members: vec!["a".into(), "b".into()],
            ..Default::default()
        }
    }

    #[test]
    fn roles_rank_and_everyone_stays() {
        let mut s = server();
        let mods = create_role(&mut s, "own", "Mods");
        assert_eq!(s.roles.last().unwrap().id, EVERYONE);
        assert!(!delete_role(&mut s, "own", EVERYONE));
        let mut r = s.roles.iter().find(|r| r.id == mods).unwrap().clone();
        r.perms |= perm::KICK;
        update_role(&mut s, "own", r);
        toggle_member_role(&mut s, "own", "a", &mods, "A");
        assert!(kick(&mut s, "a", "own", "Owner", "weil").is_err());
        assert!(kick(&mut s, "b", "a", "A", "weil").is_err());
        assert!(kick(&mut s, "a", "b", "B", "").is_err());
        kick(&mut s, "a", "b", "B", "Spam").unwrap();
        assert!(!s.members.contains(&"b".to_string()));
        assert!(s.audit.iter().any(|e| e.action == "kick" && e.reason == "Spam"));
    }

    #[test]
    fn channel_overrides_and_admin() {
        let mut s = server();
        roles(&mut s);
        set_override(&mut s, "own", "c", EVERYONE, perm::SEND, -1);
        let ch = s.channels[0].clone();
        assert_eq!(in_channel(&s, "a", &ch) & perm::SEND, 0);
        let admin = create_role(&mut s, "own", "Admin");
        let mut r = s.roles.iter().find(|r| r.id == admin).unwrap().clone();
        r.perms = perm::ADMIN;
        update_role(&mut s, "own", r);
        toggle_member_role(&mut s, "own", "a", &admin, "A");
        assert_eq!(in_channel(&s, "a", &ch), u64::MAX);
        transfer(&mut s, "own", "a", "A").unwrap();
        assert_eq!(s.owner_id, "a");
    }

    #[test]
    fn channel_rules_decide_what_a_member_can_do() {
        let mut s = Server { owner_id: "boss".into(), members: vec!["kim".into()], ..Default::default() };
        roles(&mut s);
        let mut ch = Channel::default();
        // by default a member may read and write
        assert!(in_channel(&s, "kim", &ch) & perm::SEND != 0);
        // @everyone denied writing in this channel
        ch.overrides.push(Override { target: EVERYONE.into(), allow: 0, deny: perm::SEND });
        assert!(in_channel(&s, "kim", &ch) & perm::SEND == 0);
        assert!(in_channel(&s, "kim", &ch) & perm::VIEW != 0);
        // private: hidden unless allowed
        ch.private = true;
        assert!(in_channel(&s, "kim", &ch) & perm::VIEW == 0);
        // the owner always passes
        assert!(in_channel(&s, "boss", &ch) & perm::SEND != 0);
    }
}

/// The automatic moderation of a server: why a message may not be sent, if it may not.
pub fn automod(s: &crate::userdata::Server, member: &str, text: &str, account_age_secs: u64, now: u64) -> Option<String> {
    if member == s.owner_id || can(s, member, perm::MANAGE_MESSAGES) {
        return None;
    }
    let a = &s.automod;
    let lower = text.to_lowercase();
    if a.min_age_days > 0 && account_age_secs < a.min_age_days as u64 * 86_400 {
        return Some(format!("Neue Konten können hier erst nach {} Tagen schreiben.", a.min_age_days));
    }
    if let Some(w) = a.words.iter().map(|w| w.trim()).find(|w| !w.is_empty() && lower.contains(*w)) {
        let _ = w;
        return Some("Deine Nachricht enthält ein Wort, das auf diesem Server gesperrt ist.".into());
    }
    let is_gif = lower.starts_with("https://") && (lower.contains("giphy") || lower.contains("tenor") || lower.contains("klipy")) && !lower.contains(' ');
    if a.block_invites && (lower.contains("/i/") && (lower.contains("subnet") || lower.contains("tentix")) || lower.contains("discord.gg/") || lower.contains("discord.com/invite")) {
        return Some("Einladungen zu anderen Servern sind hier nicht erlaubt.".into());
    }
    if a.block_links && !is_gif && (lower.contains("http://") || lower.contains("https://") || lower.contains("www.")) {
        return Some("Links sind auf diesem Server nicht erlaubt.".into());
    }
    if a.max_mentions > 0 && text.matches('@').count() as u32 > a.max_mentions {
        return Some(format!("Höchstens {} Erwähnungen pro Nachricht.", a.max_mentions));
    }
    let letters: Vec<char> = text.chars().filter(|c| c.is_alphabetic()).collect();
    if a.block_caps && letters.len() >= 12 && letters.iter().filter(|c| c.is_uppercase()).count() * 10 >= letters.len() * 8 {
        return Some("Bitte nicht alles in Großbuchstaben.".into());
    }
    if a.block_repeat {
        if let Some(last) = s.messages.iter().rev().find(|m| m.author_id == member) {
            if last.content.trim() == text.trim() && now.saturating_sub(last.created_at) < 60 {
                return Some("Dieselbe Nachricht gerade schon geschickt.".into());
            }
        }
    }
    None
}
