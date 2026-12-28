//! Turns stored data into what the window shows.

use crate::lang::tr;
use chrono::{Datelike, Local, TimeZone};
use slint::Color;
use subnet_core::{
    userdata::{PresenceKind, Server, UserData},
    Account,
};

use crate::{links, Activity, Duration, MessageItem, TemplateItem};
use slint::{ModelRc, SharedString, StyledText, VecModel};

pub fn color(hex: &str) -> Color {
    let h = hex.trim_start_matches('#');
    let p = |i: usize| u8::from_str_radix(h.get(i..i + 2).unwrap_or("7c"), 16).unwrap_or(0x7c);
    if h.len() >= 6 { Color::from_rgb_u8(p(0), p(2), p(4)) } else { Color::from_rgb_u8(0x7c, 0x4d, 0xff) }
}

pub fn initials(name: &str) -> String {
    name.chars().find(|c| c.is_alphanumeric()).map(|c| c.to_uppercase().collect()).unwrap_or_else(|| "?".into())
}

/// Server initials: first letters of up to two words ("Orbit Crew" -> "OC").
pub fn server_initials(name: &str) -> String {
    name.split_whitespace().filter_map(|w| w.chars().next()).take(2).flat_map(|c| c.to_uppercase()).collect()
}

/// SUBNET-ID: the first 16 hex characters of the account id, grouped by 4.
pub fn subnet_id(id: &str) -> String {
    let up: Vec<char> = id.chars().take(16).flat_map(|c| c.to_uppercase()).collect();
    up.chunks(4).map(|c| c.iter().collect::<String>()).collect::<Vec<_>>().join("-")
}

pub fn presence_kind(data: &UserData) -> PresenceKind {
    let now = chrono::Utc::now().timestamp() as u64;
    match data.presence.until {
        Some(until) if until <= now => PresenceKind::Online,
        _ => data.presence.kind,
    }
}

pub fn presence_code(kind: PresenceKind) -> &'static str {
    match kind {
        PresenceKind::Online => "online",
        PresenceKind::Busy => "busy",
        PresenceKind::Dnd => "dnd",
        PresenceKind::Offline => "offline",
        PresenceKind::Custom => "custom",
    }
}

pub fn presence_label(kind: PresenceKind, data: &UserData) -> String {
    match kind {
        PresenceKind::Online => "Online".into(),
        PresenceKind::Busy => tr("Beschäftigt").into(),
        PresenceKind::Dnd => tr("Nicht stören").into(),
        PresenceKind::Offline => "Offline".into(),
        PresenceKind::Custom => data
            .status_design
            .as_ref()
            .map(|d| if d.name.is_empty() { tr("Eigener Status").to_string() } else { d.name.clone() })
            .unwrap_or_else(|| "Eigener Status".into()),
    }
}

const MONTHS: [&str; 12] = ["Januar", "Februar", "März", "April", "Mai", "Juni", "Juli", "August", "September", "Oktober", "November", "Dezember"];

fn day_label(ts: u64) -> String {
    let d = Local.timestamp_opt(ts as i64, 0).single().unwrap_or_else(Local::now).date_naive();
    format!("{}{} {} {}", d.day(), if crate::lang::english() { "" } else { "." }, tr(MONTHS[d.month0() as usize]), d.year())
}

/// When a message was written: "heute um 18:22 Uhr", "gestern um 18:22 Uhr", else "20.12.2026 22:16".
pub fn when(ts: u64, s: &subnet_core::userdata::Settings) -> String {
    when_from(ts, Local::now().date_naive(), s)
}

fn when_from(ts: u64, today: chrono::NaiveDate, s: &subnet_core::userdata::Settings) -> String {
    let Some(t) = Local.timestamp_opt(ts as i64, 0).single() else { return String::new() };
    let c = clock(ts, s);
    let word = if t.date_naive() == today {
        "heute"
    } else if Some(t.date_naive()) == today.pred_opt() {
        "gestern"
    } else {
        return format!("{} {c}", t.format("%d.%m.%Y"));
    };
    if tr("um") == "at" {
        return format!("{} at {c}", tr(word));
    }
    format!("{word} um {c}{}", if c.ends_with('M') { "" } else { " Uhr" })
}

/// Which messages of a chat are pinned: every "pin:<id>" note pins one, "unpin:<id>" takes it
/// back. Only notes of people who may pin count.
pub fn pins<'a>(list: impl Iterator<Item = &'a subnet_core::userdata::Message>, may: impl Fn(&str) -> bool) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for m in list {
        let (id, on) = match (m.content.strip_prefix("pin:"), m.content.strip_prefix("unpin:")) {
            (Some(id), _) => (id.trim(), true),
            (_, Some(id)) => (id.trim(), false),
            _ => continue,
        };
        if may(&m.author_id) {
            out.retain(|x| x != id);
            if on {
                out.push(id.to_string());
            }
        }
    }
    out
}

/// Who may pin messages in a server.
pub fn may_pin(s: &Server, who: &str) -> bool {
    who == s.owner_id || subnet_core::guild::can(s, who, subnet_core::guild::perm::MANAGE_MESSAGES)
}

/// Text without any markup in it, so it looks the same when drawn plainly.
fn is_plain(t: &str) -> bool {
    !t.contains(['*', '~', '`']) && crate::giftbrand::subnet_code(t).is_none() && links::split(t).iter().all(|p| matches!(p, links::Part::Text(_)))
}

/// Clock time in the account's format: "24", "12" or "auto" (12 h for English).
pub fn clock(ts: u64, s: &subnet_core::userdata::Settings) -> String {
    let twelve = s.time_format == "12" || (s.time_format == "auto" && s.language == "en");
    let Some(t) = Local.timestamp_opt(ts as i64, 0).single() else { return String::new() };
    if twelve {
        let h = t.format("%I").to_string();
        format!("{}:{} {}", h.trim_start_matches('0'), t.format("%M"), t.format("%p"))
    } else {
        t.format("%H:%M").to_string()
    }
}

pub fn messages(server: &Server, channel: &str, me: &Account, data: &UserData) -> Vec<MessageItem> {
    let here = || server.messages.iter().filter(|m| m.channel_id == channel);
    let pinned = pins(here(), |who| may_pin(server, who));
    let mut out = messages_from(here(), me, data, None);
    // notes of people who may not pin are not shown
    out.retain(|m| m.pin_note.is_empty() || may_pin(server, &m.author_id));
    for m in out.iter_mut() {
        m.pinned = pinned.iter().any(|p| *p == m.id.as_str());
    }
    out
}

/// Message rows for any list of messages; `peer` names the other side of a direct chat.
pub fn messages_from<'a>(list: impl Iterator<Item = &'a subnet_core::userdata::Message>, me: &Account, data: &UserData, peer: Option<&subnet_core::social::Friend>) -> Vec<MessageItem> {
    let mut out = Vec::new();
    let mut last_author = String::new();
    let mut last_day = String::new();
    let mut last_ts = 0u64;
    for m in list {
        if m.content.starts_with("unpin:") {
            continue;
        }
        let pin_note = m.content.strip_prefix("pin:").map(str::trim).unwrap_or_default();
        let day = day_label(m.created_at);
        let new_day = day != last_day;
        let head = new_day || m.author_id != last_author || m.created_at.saturating_sub(last_ts) > 7 * 60;
        let mine = m.author_id == me.id;
        // in a group the author is looked up among your friends
        let who = peer.filter(|p| p.id == m.author_id).or_else(|| data.friends.iter().find(|f| f.id == m.author_id));
        // in a server also people who are not your friends
        let other = if mine || who.is_some() { None } else { stranger(&m.author_id) };
        let name = if mine { me.display_name.clone() } else { who.map(|p| p.display_name.clone()).or_else(|| other.as_ref().map(|o| o.0.clone())).unwrap_or_else(|| "Unbekannt".into()) };
        out.push(MessageItem {
            id: m.id.clone().into(),
            author_id: m.author_id.clone().into(),
            author: name.clone().into(),
            initials: initials(&name).into(),
            accent: color(if mine { &data.profile.accent_color } else { who.map(|p| p.accent.as_str()).or(other.as_ref().map(|o| o.1.as_str())).filter(|a| !a.is_empty()).unwrap_or("#8a849e") }),
            time: when(m.created_at, &data.settings).into(),
            clock: clock(m.created_at, &data.settings).into(),
            plain: is_plain(&m.content),
            edited: m.edited_at.is_some(),
            pin_note: pin_note.into(),
            content: render(&m.content, m.edited_at.is_some(), data.settings.link_protection),
            raw: m.content.clone().into(),
            head,
            day: if new_day { day.clone() } else { String::new() }.into(),
            mine,
            gif: crate::gifs::is_gif_message(&m.content),
            gif_url: m.content.trim().into(),
            frames: Default::default(),
            ms: 100,
            fav: data.settings.gif_favorites.iter().any(|f| f == m.content.trim()),
            jumbo: crate::emoji::only_emoji(&m.content),
            reactions: slint::ModelRc::new(slint::VecModel::from(
                m.reactions
                    .iter()
                    .map(|r| crate::ReactItem { emoji: r.emoji.clone().into(), count: r.users.len() as i32, mine: r.users.iter().any(|u| *u == me.id), ..Default::default() })
                    .collect::<Vec<_>>(),
            )),
            pinned: data.pins.iter().any(|p| *p == m.id),
            bookmarked: data.bookmarks.iter().any(|b| *b == m.id),
            call_kind: call_note(&m.content, mine).0.into(),
            call_text: call_note(&m.content, mine).1.into(),
            reply_author: reply_of(m, me, data).0.into(),
            reply_text: reply_of(m, me, data).1.into(),
            sticker: m.content.trim().strip_prefix("sticker:").and_then(|id| crate::STICKERS.iter().position(|s| *s == id)).map(|i| i as i32).unwrap_or(-1),
            ..gift_fields(&m.content, data)
        });
        // after a note the next message starts with its head again
        last_author = if pin_note.is_empty() { m.author_id.clone() } else { String::new() };
        last_day = day;
        last_ts = m.created_at;
    }
    out
}

/// Name and colour of someone in a shared server who is not a friend.
fn stranger(id: &str) -> Option<(String, String)> {
    if let Some(f) = crate::people::other(id) {
        return Some((f.display_name, f.accent));
    }
    crate::netguild::person(id).map(|p| (p.0, p.2))
}

/// Gift card fields for a "gift:<id>" message, empty for any other.
fn gift_fields(content: &str, data: &UserData) -> MessageItem {
    let Some(id) = content.trim().strip_prefix("gift:") else { return MessageItem::default() };
    let g = data.wallet.sent_gifts.iter().find(|g| g.id == id);
    let plan = g.map(|g| g.plan.as_str()).unwrap_or("fiber");
    let name = if plan == "fiber-classic" { "Fiber Classic" } else { "Fiber" };
    let span = match g.map(|g| g.months) {
        Some(12) => tr("1 Jahr"),
        _ => tr("1 Monat"),
    };
    MessageItem {
        gift: true,
        gift_id: id.into(),
        gift_title: crate::lang::say(format!("{name} für {span}")).into(),
        gift_note: g.map(|g| g.note.clone()).unwrap_or_default().into(),
        gift_plan: plan.into(),
        gift_state: g.map(|g| g.state.clone()).unwrap_or_default().into(),
        gift_effect: g.map(|g| g.effect.clone()).unwrap_or_default().into(),
        sticker: -1,
        ..Default::default()
    }
}

fn link(l: &links::LinkCheck, label: &str, protect: bool) -> String {
    let label = links::escape(label);
    let target = l.url.replace('>', "%3E").replace(' ', "%20");
    match (protect, l.risk) {
        (true, links::Risk::Danger) => format!("<font color=\"#ff7a90\">~~[{label}](<{target}>)~~</font>"),
        (true, links::Risk::Caution) => format!("<font color=\"#ffc24d\">[{label}](<{target}>)</font>"),
        _ => format!("[{label}](<{target}>)"),
    }
}

/// "Über mich" as markdown. On top of what messages can do, `[Text](https://…)` hides the
/// address behind a word, unless the address is risky or the word itself looks like one.
fn bio_md(text: &str) -> String {
    let mut md = String::new();
    let mut word: Option<&str> = None;
    let mut parts = links::split(text).into_iter().peekable();
    while let Some(part) = parts.next() {
        match part {
            links::Part::Text(t) => {
                // the closing bracket of the link before
                let t = if word.take().is_some() { t.strip_prefix(')').unwrap_or(t) } else { t };
                let open = t.strip_suffix("](").and_then(|s| s.rfind('[')).filter(|_| matches!(parts.peek(), Some(links::Part::Link(_))));
                word = open.map(|i| &t[i + 1..t.len() - 2]);
                md.push_str(&links::escape_inline(&t[..open.unwrap_or(t.len())]));
            }
            links::Part::Link(l) => {
                let label = word.filter(|w| l.risk == links::Risk::Ok && !w.trim().is_empty() && !w.contains(['.', '/'])).unwrap_or(&l.url);
                md.push_str(&link(&l, label, true));
            }
        }
    }
    md
}

pub fn bio(text: &str) -> StyledText {
    StyledText::from_markdown(&bio_md(text)).unwrap_or_else(|_| StyledText::from_plain_text(text))
}

#[cfg(test)]
mod bio_tests {
    use super::bio_md;

    #[test]
    fn links_in_a_bio() {
        let plain = bio_md("hi https://tentix.space !");
        assert!(plain.contains("](<https://tentix.space>)") && plain.starts_with("hi [https"), "{plain}");
        assert_eq!(bio_md("[Seite](https://tentix.space) da"), "[Seite](<https://tentix.space>) da");
        assert!(bio_md("[paypal.com](https://tentix.space)").starts_with("[https"));
        assert!(!bio_md("[kein](link)").contains("[kein]("));
    }
}

/// Plain text with SUBNET gift codes drawn blue and bold, so they stand out like a link.
fn gift_codes(t: &str) -> String {
    let mut out = String::new();
    let mut rest = t;
    while let Some(code) = crate::giftbrand::subnet_code(rest) {
        let Some(i) = rest.to_ascii_uppercase().find(&code) else { break };
        out.push_str(&links::escape_inline(&rest[..i]));
        out.push_str(&format!("<font color=\"#5aa9ff\">**{}**</font>", code.replace('-', "\\-")));
        rest = &rest[i + code.len()..];
    }
    out.push_str(&links::escape_inline(rest));
    out
}

/// Message text as styled text: links become clickable, risky ones are drawn
/// red (danger) or amber (caution) and struck through, like the old link pills.
pub fn render(text: &str, edited: bool, protect: bool) -> StyledText {
    let mut md = String::new();
    for part in links::split(text) {
        match part {
            links::Part::Text(t) => md.push_str(&gift_codes(t)),
            links::Part::Link(l) => md.push_str(&link(&l, &l.url, protect)),
        }
    }
    if edited {
        md.push_str(tr(" <font color=\"#6b6585\">(bearbeitet)</font>"));
    }
    StyledText::from_markdown(&md).unwrap_or_else(|_| StyledText::from_plain_text(text))
}

/// The sample cards under "Gerade aktiv".
pub fn sample_activity() -> Vec<Activity> {
    let faces = |f: &[&str]| ModelRc::new(VecModel::from(f.iter().map(|s| SharedString::from(*s)).collect::<Vec<_>>()));
    vec![
        Activity { kind: "game".into(), who: "Nova und Kai".into(), line: "Rocket-Liga · spielt seit 54 Minuten".into(), initials: faces(&["N", "K"]), progress: -1.0 },
        Activity { kind: "voice".into(), who: "Mila, Jonas und 1 weitere Person".into(), line: "Im Sprachkanal Lounge · Orbit Crew".into(), initials: faces(&["M", "J", "A"]), progress: -1.0 },
        Activity { kind: "music".into(), who: "Lea".into(), line: "Neon Nights · Lofi Ecke".into(), initials: faces(&["L"]), progress: 0.42 },
    ]
}

/// A text channel name the way the old app typed it: lower case, dashes.
pub fn slug(s: &str) -> String {
    s.to_lowercase().replace(char::is_whitespace, "-")
}

/// Server templates: id, colour, text channels and voice channels on top of
/// #allgemein and Lounge.
pub fn template(id: &str) -> (&'static str, &'static str, &'static [&'static str], &'static [&'static str]) {
    TEMPLATES.iter().find(|t| t.0 == id).map(|t| (t.0, t.2, t.4, t.5)).unwrap_or(("self", "#7c4dff", &[], &[]))
}

type Template = (&'static str, &'static str, &'static str, &'static str, &'static [&'static str], &'static [&'static str]);

const TEMPLATES: &[Template] = &[
    ("self", "Selbst erstellen", "#7c4dff",
     "M5 19l6.5-6.5M7 21l6.5-6.5M11.5 12.5l2 2M5 19l2 2M14.6 3.4a4.2 4.2 0 0 0-1.3 5l-1.8 1.8 2.3 2.3 1.8-1.8a4.2 4.2 0 0 0 5-1.3l-2.6-.4-.6-2.2 1.6-1.9a4.2 4.2 0 0 0-4.4-1.5z", &[], &[]),
    ("gaming", "Gaming", "#5b8cff",
     "M7.2 7.5h9.6a4.4 4.4 0 0 1 4.3 3.6l.8 4.6a2.6 2.6 0 0 1-4.6 2.1L15.6 16H8.4l-1.7 1.8a2.6 2.6 0 0 1-4.6-2.1l.8-4.6a4.4 4.4 0 0 1 4.3-3.6zM7.5 10.2v3M6 11.7h3M15.6 10.8h.01M17.4 12.6h.01",
     &["clips", "mitspieler-suche"], &["Squad 1", "Squad 2"]),
    ("friends", "Freunde", "#ff5fa2",
     "M12 20s-7.5-4.3-7.5-10A4.2 4.2 0 0 1 12 7.6 4.2 4.2 0 0 1 19.5 10c0 5.7-7.5 10-7.5 10zM18.6 2.8v2.8M17.2 4.2H20",
     &["memes", "pläne"], &["Abhängen"]),
    ("study", "Lerngruppe", "#3ddc97",
     "M4 5.5c2.6-.8 5.3-.5 8 1.2 2.7-1.7 5.4-2 8-1.2v12.6c-2.6-.8-5.3-.5-8 1.2-2.7-1.7-5.4-2-8-1.2zM12 6.7v12.6M14.6 10.2c1.2-.4 2.3-.4 3.4 0M14.6 13.2c1.2-.4 2.3-.4 3.4 0",
     &["aufgaben", "ressourcen", "fragen"], &["Lernraum"]),
    ("school", "Schulklub", "#2ec4d6",
     "M2.5 9.5 12 5l9.5 4.5L12 14zM6.5 11.4v4.4c3.3 2.3 7.7 2.3 11 0v-4.4M21.5 9.5v5",
     &["ankündigungen", "termine"], &["Treffen"]),
    ("creator", "Creator & Community", "#ff8a5c",
     "M3 9h18v8.8a2.2 2.2 0 0 1-2.2 2.2H5.2A2.2 2.2 0 0 1 3 17.8zM3.4 9 6 3.8l15 2-1 3.2M8.6 4.4 7.4 8.6M13.4 5.1l-1.1 3.9M10.6 12.2v4.6l3.8-2.3z",
     &["ankündigungen", "fan-art", "vorschläge"], &["Bühne"]),
    ("music", "Musik", "#b44cf2",
     "M10 17V5.6l10-2.2V15M10 9.2l10-2.2M7 14a3 3 0 1 1 0 6a3 3 0 1 1 0-6M17 12a3 3 0 1 1 0 6a3 3 0 1 1 0-6",
     &["empfehlungen", "eigene-tracks"], &["Listening Party"]),
];

pub fn templates() -> Vec<TemplateItem> {
    TEMPLATES
        .iter()
        .map(|t| TemplateItem {
            id: t.0.into(),
            label: tr(t.1).into(),
            color: color(t.2),
            glyph: t.3.into(),
            channels: if t.4.is_empty() { String::new() } else { std::iter::once("allgemein").chain(t.4.iter().copied()).map(|c| format!("#{c}")).collect::<Vec<_>>().join("  ") }.into(),
        })
        .collect()
}

pub fn durations() -> Vec<Duration> {
    [(tr("Für 15 Minuten"), 15 * 60), (tr("Für 1 Stunde"), 3600), (tr("Für 8 Stunden"), 8 * 3600), (tr("Für 24 Stunden"), 24 * 3600), (tr("Für 3 Tage"), 3 * 86400), (tr("Für immer"), -1)]
        .iter()
        .map(|(l, s)| Duration { label: (*l).into(), secs: *s })
        .collect()
}

/// Who wrote the message this one answers, and its first words.
fn reply_of(m: &subnet_core::userdata::Message, me: &Account, data: &UserData) -> (String, String) {
    if m.reply_to.is_empty() {
        return (String::new(), String::new());
    }
    let found = data.dms.iter().find(|x| x.id == m.reply_to).or_else(|| data.servers.iter().flat_map(|s| s.messages.iter()).find(|x| x.id == m.reply_to));
    match found {
        Some(x) => {
            let who = if x.author_id == me.id { me.display_name.clone() } else { data.friends.iter().find(|f| f.id == x.author_id).map(|f| f.shown_name().to_string()).unwrap_or_else(|| "Unbekannt".into()) };
            let text: String = x.content.lines().next().unwrap_or_default().chars().take(90).collect();
            (who, if crate::gifs::is_gif_message(&x.content) { "GIF".into() } else if x.content.starts_with("pic:") { tr("Bild").into() } else { text })
        }
        None => ("".into(), tr("Die Nachricht gibt es nicht mehr.").into()),
    }
}

#[cfg(test)]
mod note_tests {
    use super::*;
    use subnet_core::userdata::{Message, Settings};

    #[test]
    fn pins_follow_the_notes() {
        let m = |who: &str, t: &str| Message { id: String::new(), channel_id: String::new(), author_id: who.into(), content: t.into(), created_at: 0, edited_at: None, reactions: Vec::new(), reply_to: String::new() };
        let l = [m("a", "hallo"), m("a", "pin:1"), m("b", "pin:2"), m("a", "pin:3"), m("a", "unpin:1")];
        assert_eq!(pins(l.iter(), |_| true), ["2", "3"]);
        assert_eq!(pins(l.iter(), |w| w == "a"), ["3"]);
    }

    #[test]
    fn dates_read_like_people_say_them() {
        let s = Settings { time_format: "24".into(), ..Default::default() };
        let t = Local.with_ymd_and_hms(2026, 12, 20, 22, 16, 0).unwrap();
        let (ts, d) = (t.timestamp() as u64, t.date_naive());
        assert_eq!(when_from(ts, d, &s), "heute um 22:16 Uhr");
        assert_eq!(when_from(ts, d.succ_opt().unwrap(), &s), "gestern um 22:16 Uhr");
        assert_eq!(when_from(ts, d + chrono::Days::new(2), &s), "20.12.2026 22:16");
        let en = Settings { time_format: "12".into(), ..Default::default() };
        assert_eq!(when_from(ts, d, &en), "heute um 10:16 PM");
    }

    #[test]
    fn only_bare_text_can_be_selected_in_place() {
        assert!(is_plain("Hi, was geht? 5_000 #1"));
        assert!(!is_plain("**fett**") && !is_plain("schau https://tentix.space"));
    }
}

/// A call note in a chat: "call:missed:video" or "call:done:voice:125".
pub fn call_note(content: &str, mine: bool) -> (String, String) {
    let mut p = content.trim().split(':');
    match p.next() {
        Some("call") => {}
        Some("pin") => return ("pin".into(), tr("Hat eine Nachricht angepinnt").into()),
        _ => return (String::new(), String::new()),
    }
    let kind = p.next().unwrap_or_default();
    let video = p.next() == Some("video");
    let what = if video { tr("Videoanruf") } else { tr("Anruf") };
    match kind {
        "missed" if mine => ("missed".into(), crate::lang::say(format!("{what} nicht angenommen"))),
        "missed" => ("missed".into(), crate::lang::say(format!("Verpasster {what}"))),
        "done" => {
            let secs: u64 = p.next().and_then(|s| s.parse().ok()).unwrap_or(0);
            let span = if secs >= 3600 { crate::lang::say(format!("{} Std. {} Min.", secs / 3600, secs % 3600 / 60)) } else if secs >= 60 { format!("{} Min.", secs / 60) } else { format!("{secs} Sek.") };
            ("done".into(), format!("{what}, {span}"))
        }
        _ => (String::new(), String::new()),
    }
}
