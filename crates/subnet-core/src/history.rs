//! What belongs to the chats of an account, cut into small items, and how items
//! from another PC are put back. An item is a name and its text; sealing and
//! sending them happens outside.

use std::collections::{hash_map::DefaultHasher, BTreeMap, HashMap, HashSet};
use std::hash::{Hash, Hasher};

use serde::{de::DeserializeOwned, Deserialize, Serialize};

use crate::groups::Group;
use crate::userdata::{Message, UserData};

/// What this PC and the server last agreed on.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct State {
    /// Same as `UserData::hist`. If the data on this PC was replaced or lost they
    /// differ, and nothing missing here may count as deleted.
    pub mark: String,
    /// The keys this state was made with.
    pub ring: String,
    pub seq: i64,
    pub sent: BTreeMap<String, u64>,
    /// Asked for the old password already.
    pub asked: bool,
}

/// The parts of the chats that live outside `UserData`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Local {
    pub read: BTreeMap<String, u64>,
    /// Keys of the servers you are in.
    pub gkeys: BTreeMap<String, String>,
    /// Your secret key for direct messages, as hex.
    pub e2e: String,
}

/// One thing from the server; no text means it was deleted.
#[derive(Debug, Clone)]
pub struct Remote {
    pub item: String,
    pub plain: Option<String>,
}

pub fn digest(s: &str) -> u64 {
    let mut h = DefaultHasher::new();
    s.hash(&mut h);
    h.finish()
}

fn text<T: Serialize>(v: &T) -> String {
    serde_json::to_string(v).unwrap_or_default()
}

/// The picture a message shows, if it is one the media folder named.
pub fn picture(m: &Message) -> Option<&str> {
    picture_parts(&m.content).map(|p| p.0)
}

/// "pic:file", "pic:file|s" hidden as a spoiler, "pic:file||name": file, spoiler, name.
pub fn picture_parts(content: &str) -> Option<(&str, bool, &str)> {
    let mut parts = content.strip_prefix("pic:")?.splitn(3, '|');
    let file = parts.next().filter(|n| media_name(n))?;
    Some((file, parts.next() == Some("s"), parts.next().unwrap_or_default()))
}

pub fn picture_text(file: &str, spoiler: bool, name: &str) -> String {
    let name: String = name.chars().filter(|c| !c.is_control()).take(80).collect();
    format!("pic:{file}|{}|{}", if spoiler { "s" } else { "" }, name.trim())
}

/// A file name the media folder gave out, so nothing can point anywhere else.
pub fn media_name(n: &str) -> bool {
    !n.is_empty() && n.len() <= 80 && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_') && !n.starts_with('.')
}

/// Everything there is on this PC. Pictures ("p:") carry only their name, the bytes are read when they are sent.
/// Messages keep their order, so those of the same second arrive in it too.
/// shortcut: one that is edited later moves behind the others of its second on a new PC, until messages carry milliseconds
pub fn items(d: &UserData, l: &Local) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for m in &d.dms {
        // ids come from the other side too; the server takes plain ones only
        if m.id.is_empty() || m.id.len() > 64 || !m.id.chars().all(|c| c.is_ascii_graphic()) {
            continue;
        }
        out.push((format!("m:{}", m.id), text(m)));
        if let Some(p) = picture(m) {
            out.push((format!("p:{p}"), p.to_string()));
        }
    }
    for g in &d.groups {
        out.push((format!("g:{}", g.id), text(g)));
    }
    out.push(("pins".into(), text(&d.pins)));
    out.push(("bookmarks".into(), text(&d.bookmarks)));
    out.push(("reminders".into(), text(&d.reminders)));
    out.push(("read".into(), text(&l.read)));
    out.push(("gkeys".into(), text(&l.gkeys)));
    if !l.e2e.is_empty() {
        out.push(("e2e".into(), l.e2e.clone()));
    }
    out
}

/// Both PCs changed the same message: the later text, and every reaction.
fn join(mine: &mut Message, theirs: Message) {
    for r in &theirs.reactions {
        match mine.reactions.iter_mut().find(|x| x.emoji == r.emoji) {
            Some(x) => {
                for u in &r.users {
                    if !x.users.contains(u) { x.users.push(u.clone()); }
                }
            }
            None => mine.reactions.push(r.clone()),
        }
    }
    // the greeting of the test friend is made on every PC: the first one counts
    mine.created_at = mine.created_at.min(theirs.created_at);
    if theirs.edited_at > mine.edited_at {
        mine.content = theirs.content;
        mine.edited_at = theirs.edited_at;
    }
}

/// Takes over a list: as it is when nothing changed here, else both together.
fn list<T: Serialize + DeserializeOwned + PartialEq>(mine: &mut Vec<T>, plain: &str, sent: Option<&u64>) {
    let Ok(theirs) = serde_json::from_str::<Vec<T>>(plain) else { return };
    if sent == Some(&digest(&text(mine))) {
        *mine = theirs;
    } else {
        for t in theirs {
            if !mine.contains(&t) { mine.push(t); }
        }
    }
}

/// Puts a page from the server into the data of this PC.
pub fn apply(d: &mut UserData, l: &mut Local, page: &[Remote], sent: &BTreeMap<String, u64>) {
    let mut at: HashMap<String, usize> = d.dms.iter().enumerate().map(|(i, m)| (m.id.clone(), i)).collect();
    let mut gone: HashSet<&str> = HashSet::new();
    for r in page {
        let known = sent.get(&r.item);
        // our own words coming back
        if r.plain.as_deref().is_some_and(|p| known == Some(&digest(p))) {
            continue;
        }
        if let Some(id) = r.item.strip_prefix("m:") {
            let Some(p) = &r.plain else {
                gone.insert(id);
                continue;
            };
            let Ok(m) = serde_json::from_str::<Message>(p) else { continue };
            if m.id != id {
                continue;
            }
            gone.remove(id);
            match at.get(id) {
                Some(&i) if known == Some(&digest(&text(&d.dms[i]))) => d.dms[i] = m,
                Some(&i) => join(&mut d.dms[i], m),
                None => {
                    at.insert(m.id.clone(), d.dms.len());
                    d.dms.push(m);
                }
            }
        } else if let Some(id) = r.item.strip_prefix("g:") {
            match r.plain.as_deref().map(serde_json::from_str::<Group>) {
                None => d.groups.retain(|g| g.id != id),
                Some(Ok(g)) if g.id == id => crate::groups::store(d, &g),
                _ => {}
            }
        } else if let Some(p) = &r.plain {
            match r.item.as_str() {
                "pins" => list(&mut d.pins, p, known),
                "bookmarks" => list(&mut d.bookmarks, p, known),
                "reminders" => list(&mut d.reminders, p, known),
                "read" => {
                    let same = known == Some(&digest(&text(&l.read)));
                    for (k, v) in serde_json::from_str::<BTreeMap<String, u64>>(p).unwrap_or_default() {
                        let x = l.read.entry(k).or_insert(0);
                        *x = if same { v } else { v.max(*x) };
                    }
                }
                "gkeys" => l.gkeys.extend(serde_json::from_str::<BTreeMap<String, String>>(p).unwrap_or_default()),
                "e2e" => l.e2e = p.clone(),
                _ => {}
            }
        }
    }
    if !gone.is_empty() {
        d.dms.retain(|m| !gone.contains(m.id.as_str()));
    }
    d.dms.sort_by_key(|m| m.created_at);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A PC with its own data, and a server that only knows item names and texts.
    #[derive(Default)]
    struct Pc { d: UserData, l: Local, s: State }
    #[derive(Default)]
    struct Server { all: BTreeMap<String, (i64, Option<String>)>, seq: i64 }

    impl Pc {
        fn sync(&mut self, sv: &mut Server) {
            let mut page: Vec<_> = sv.all.iter().filter(|(_, v)| v.0 > self.s.seq).map(|(k, v)| (v.0, Remote { item: k.clone(), plain: v.1.clone() })).collect();
            page.sort_by_key(|p| p.0);
            let page: Vec<Remote> = page.into_iter().map(|p| p.1).collect();
            apply(&mut self.d, &mut self.l, &page, &self.s.sent);
            for r in &page {
                match &r.plain {
                    Some(p) => { self.s.sent.insert(r.item.clone(), digest(p)); }
                    None => { self.s.sent.remove(&r.item); }
                }
            }
            let now = items(&self.d, &self.l);
            for (k, v) in &now {
                if k.starts_with("m:") { assert_eq!(serde_json::from_str::<Message>(v).unwrap().id, k[2..]); }
                if self.s.sent.get(k) != Some(&digest(v)) {
                    sv.seq += 1;
                    sv.all.insert(k.clone(), (sv.seq, Some(v.clone())));
                    self.s.sent.insert(k.clone(), digest(v));
                }
            }
            for k in self.s.sent.keys().filter(|k| !now.iter().any(|n| n.0 == **k)).cloned().collect::<Vec<_>>() {
                sv.seq += 1;
                sv.all.insert(k.clone(), (sv.seq, None));
                self.s.sent.remove(&k);
            }
            self.s.seq = sv.seq;
        }
    }

    fn msg(id: &str, at: u64) -> Message {
        Message { id: id.into(), channel_id: "luna".into(), author_id: "me".into(), content: format!("text {id}"), created_at: at, edited_at: None, reactions: Vec::new(), reply_to: String::new() }
    }

    #[test]
    fn chats_follow_the_account() {
        let (mut a, mut b, mut sv) = (Pc::default(), Pc::default(), Server::default());
        a.d.dms = (0..300).map(|i| msg(&format!("a{}", 299 - i), i / 3)).collect();
        a.d.dms[8].content = "pic:abc.jpg".into();
        a.d.pins = vec!["a1".into()];
        a.l.read.insert("luna".into(), 200);
        a.l.e2e = "key".into();
        // the other PC wrote something of its own before
        b.d.dms = vec![msg("b1", 1000)];
        b.l.e2e = "other".into();
        a.sync(&mut sv);
        assert!(sv.all.contains_key("p:abc.jpg"));
        b.sync(&mut sv);
        a.sync(&mut sv);
        assert_eq!(a.d.dms, b.d.dms);
        assert_eq!((a.d.dms.len(), b.d.pins.len(), b.l.read["luna"], b.l.e2e.as_str()), (301, 1, 200, "key"));
        // a brand new PC gets all of it and deletes nothing
        let mut c = Pc::default();
        c.sync(&mut sv);
        a.sync(&mut sv);
        assert_eq!((c.d.dms.len(), a.d.dms.len()), (301, 301));
        assert_eq!(c.d.dms, a.d.dms);
        // edits, deletes, reactions and taken back reactions travel
        b.d.dms.retain(|m| m.id != "a3");
        crate::userdata::toggle_reaction(&mut b.d.dms[0], "x", "me");
        b.d.pins.clear();
        b.sync(&mut sv);
        a.sync(&mut sv);
        assert_eq!((a.d.dms.len(), a.d.dms[0].reactions.len(), a.d.pins.len()), (300, 1, 0));
        crate::userdata::toggle_reaction(&mut a.d.dms[0], "x", "me");
        a.sync(&mut sv);
        b.sync(&mut sv);
        assert!(b.d.dms[0].reactions.is_empty());
    }

    #[test]
    fn pictures_with_name_and_spoiler() {
        assert_eq!(picture_parts("pic:a.jpg"), Some(("a.jpg", false, "")));
        assert_eq!(picture_parts(&picture_text("a.jpg", true, " Urlaub|1\n ")), Some(("a.jpg", true, "Urlaub|1")));
        assert_eq!(picture_parts("pic:../a.jpg|s"), None);
    }

    #[test]
    fn both_changed_the_same_message() {
        let (mut a, mut b, mut sv) = (Pc::default(), Pc::default(), Server::default());
        a.d.dms = vec![msg("x", 1)];
        a.sync(&mut sv);
        b.sync(&mut sv);
        a.d.dms[0].content = "new".into();
        a.d.dms[0].edited_at = Some(9);
        crate::userdata::toggle_reaction(&mut b.d.dms[0], "x", "luna");
        a.sync(&mut sv);
        b.sync(&mut sv);
        a.sync(&mut sv);
        assert_eq!(a.d.dms, b.d.dms);
        assert_eq!((a.d.dms[0].content.as_str(), a.d.dms[0].reactions.len()), ("new", 1));
    }
}
