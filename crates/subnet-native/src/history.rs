//! Your chats belong to your account: every message, reaction, pin and picture
//! is kept on the SUBNET server, and any PC you sign in on puts them back. The
//! key to them lies with the account, so nobody is ever asked for anything.

use std::cell::Cell;
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use base64::{engine::general_purpose::STANDARD as B64, Engine};
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{ChaCha20Poly1305, Nonce};
use rand_core::{OsRng, RngCore};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use slint::ComponentHandle;
use subnet_core::account::{derive_key, new_id};
use subnet_core::history::{apply, digest, items, media_name, Local, Remote, State};
use subnet_core::userdata::UserDataStore;

use crate::lang::{say, tr};
use crate::net::{self, NetError};
use crate::{guildsync, mail, netguild, AppWindow, Ui, APP};

/// A key and its short name. The last one in the list seals new things.
type Key = (String, [u8; 32]);

fn ring_file(dir: &Path, me: &str) -> PathBuf {
    dir.join("net").join(format!("{me}.hkeys"))
}

fn state_file(dir: &Path, me: &str) -> PathBuf {
    dir.join("net").join(format!("{me}.hist"))
}

fn kid(key: &[u8; 32]) -> String {
    let mut h = Sha256::new();
    h.update(b"subnet-kid\0");
    h.update(key);
    netguild::hex(&h.finalize()[..8])
}

fn ring(dir: &Path, me: &str) -> Vec<Key> {
    let list: Vec<String> = fs::read_to_string(ring_file(dir, me)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    list.iter().filter_map(|k| netguild::unhex(k)).map(|k| (kid(&k), k)).collect()
}

/// Writes next to the file first, so a crash never leaves half of it.
pub fn write(path: &Path, text: impl AsRef<[u8]>) -> bool {
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".part");
    let _ = fs::create_dir_all(path.parent().unwrap_or(path));
    fs::write(&tmp, text).and_then(|_| fs::rename(&tmp, path)).is_ok()
}

fn seal(key: &[u8; 32], about: &str, plain: &[u8]) -> String {
    let mut out = [0u8; 12].to_vec();
    OsRng.fill_bytes(&mut out);
    let ct = ChaCha20Poly1305::new(key.into()).encrypt(Nonce::from_slice(&out), Payload { msg: plain, aad: about.as_bytes() }).unwrap_or_default();
    out.extend(ct);
    B64.encode(out)
}

fn open(key: &[u8; 32], about: &str, sealed: &str) -> Option<Vec<u8>> {
    let raw = B64.decode(sealed).ok()?;
    let (nonce, ct) = raw.split_at_checked(12)?;
    ChaCha20Poly1305::new(key.into()).decrypt(Nonce::from_slice(nonce), Payload { msg: ct, aad: about.as_bytes() }).ok()
}

/// Locks a key with the password, the way versions before 0.4.60 look for it: salt, dot, box.
fn wrap(k: &Key, me: &str, pass: &str) -> Option<String> {
    let mut salt = [0u8; 16];
    OsRng.fill_bytes(&mut salt);
    Some(format!("{}.{}", B64.encode(salt), seal(&derive_key(pass, &salt)?, &format!("{me}/{}", k.0), &k.1)))
}

fn unwrap(name: &str, wrapped: &str, me: &str, pass: &str) -> Option<Key> {
    let (salt, sealed) = wrapped.split_once('.')?;
    let key = open(&derive_key(pass, &B64.decode(salt).ok()?)?, &format!("{me}/{name}"), sealed)?;
    Some((name.to_string(), key.try_into().ok()?))
}

/// All keys locked with a new password, to go along with the change of it.
pub fn wraps(dir: &Path, me: &str, pass: &str) -> Value {
    ring(dir, me).iter().filter_map(|k| Some(json!({ "kid": k.0, "wrap": wrap(k, me, pass)? }))).collect()
}

/// Brings the keys here and the ones at the account together, or makes the first one. With the password of the
/// account it also opens keys that only older versions have left there. Blocks; runs on a worker thread.
pub fn unlock(dir: &Path, me: &str, token: &str, pass: Option<&str>) -> Result<(), NetError> {
    let mut tries = 0;
    'again: loop {
        let v = net::call("GET", "/v1/me/history/keys", Some(token), None)?;
        let there = v["keys"].as_array().cloned().unwrap_or_default();
        let mine = ring(dir, me);
        let (mut keys, mut lock, mut share): (Vec<Key>, Vec<Key>, Vec<Key>) = (Vec::new(), Vec::new(), Vec::new());
        for k in &there {
            let (name, w) = (k["kid"].as_str().unwrap_or_default(), k["wrap"].as_str().unwrap_or_default());
            let open = k["key"].as_str().and_then(netguild::unhex).filter(|x| kid(x) == name).map(|x| (name.to_string(), x));
            let by_pass = pass.and_then(|p| unwrap(name, w, me, p));
            let Some(key) = open.clone().or_else(|| by_pass.clone()).or_else(|| mine.iter().find(|m| m.0 == name).cloned()) else { continue };
            if open.is_none() { share.push(key.clone()); }
            if by_pass.is_none() { lock.push(key.clone()); }
            keys.push(key);
        }
        let mut new: Vec<Key> = mine.into_iter().filter(|m| there.iter().all(|t| t["kid"] != m.0.as_str())).collect();
        if keys.is_empty() && new.is_empty() {
            let mut k = [0u8; 32];
            OsRng.fill_bytes(&mut k);
            new.push((kid(&k), k));
        }
        for list in [&mut keys, &mut lock, &mut share] {
            list.extend(new.iter().cloned());
        }
        let mut seen = there.len();
        for k in &share {
            match net::call("POST", "/v1/me/history/keys/open", Some(token), Some(json!({ "kid": k.0, "key": netguild::hex(&k.1), "seen": seen }))) {
                Ok(_) => seen += new.contains(k) as usize,
                Err(NetError::Said(409, _)) if tries < 3 => {
                    tries += 1;
                    continue 'again;
                }
                Err(e) => return Err(e),
            }
        }
        // a PC with an older version still finds them with the password
        if let Some(p) = pass {
            for k in &lock {
                let Some(w) = wrap(k, me, p) else { continue };
                let _ = net::call("POST", "/v1/me/history/keys", Some(token), Some(json!({ "kid": k.0, "wrap": w, "password": p, "seen": seen })));
            }
        }
        write(&ring_file(dir, me), &json!(keys.iter().map(|k| netguild::hex(&k.1)).collect::<Vec<_>>()).to_string());
        return Ok(());
    }
}

/// Reads the parts of the chats that live in files of their own.
fn local(dir: &Path, me: &str) -> Local {
    let read = fs::read_to_string(dir.join(format!("read-{me}.txt"))).unwrap_or_default();
    Local {
        read: read.lines().filter_map(|l| l.split_once('=')).filter_map(|(k, v)| Some((k.to_string(), v.parse().ok()?))).collect(),
        gkeys: netguild::keys(dir, me).into_iter().collect(),
        e2e: mail::stored(dir, me),
    }
}

/// Hands a page to whoever holds the data. The text ties the data to the state.
type Put<'a> = dyn Fn(Vec<Remote>, BTreeMap<String, u64>, String) -> bool + 'a;

/// The data could not be changed right now, e.g. because someone just signed out. The next round does it.
const NOT_NOW: u16 = 1;

fn not_now() -> NetError {
    NetError::Said(NOT_NOW, String::new())
}

/// Whose account has no room for more pictures, since when, and what the server said. Asked again after ten minutes.
static FULL: Mutex<Option<(String, std::time::Instant, String)>> = Mutex::new(None);

/// One round: takes what is new, then sends what changed here. Returns whether some chats could not be opened.
fn round(dir: &Path, me: &str, token: &str, put: &Put) -> Result<bool, NetError> {
    let keys = ring(dir, me);
    let Some(top) = keys.last().cloned() else { return Ok(false) };
    let store = UserDataStore::open(dir);
    // unreadable data must never look like deleted chats
    let Ok(d) = store.load(me) else { return Err(not_now()) };
    let path = state_file(dir, me);
    let mut st: State = fs::read_to_string(&path).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    let names: String = keys.iter().map(|k| k.0.as_str()).collect::<Vec<_>>().join(",");
    if st.mark.is_empty() || st.mark != d.hist || st.ring != names {
        st = State { mark: new_id(), ring: names, ..Default::default() };
    }
    let save = |st: &State| write(&path, &serde_json::to_string(st).unwrap_or_default());
    let media = dir.join("media");
    let mut locked = false;
    loop {
        let v = net::call_within(60, "GET", &format!("/v1/me/history?after={}", st.seq), Some(token), None)?;
        let list = v["items"].as_array().cloned().unwrap_or_default();
        let (mut page, mut sent, mut last) = (Vec::new(), Vec::new(), st.seq);
        for i in &list {
            let (item, k, body) = (i["item"].as_str().unwrap_or_default(), i["kid"].as_str().unwrap_or_default(), i["body"].as_str().unwrap_or_default());
            last = last.max(i["seq"].as_i64().unwrap_or(0));
            if body.is_empty() {
                page.push(Remote { item: item.into(), plain: None });
                sent.push((item.to_string(), None));
                continue;
            }
            let Some(key) = keys.iter().find(|x| x.0 == k) else {
                locked = true;
                continue;
            };
            let Some(plain) = open(&key.1, &format!("{me}/{item}"), body) else { continue };
            let plain = if let Some(name) = item.strip_prefix("p:") {
                if !media_name(name) {
                    continue;
                }
                let file = media.join(name);
                let _ = fs::create_dir_all(&media);
                if !file.exists() && !write(&file, plain) {
                    return Err(not_now());
                }
                name.to_string()
            } else {
                String::from_utf8(plain).unwrap_or_default()
            };
            // sealed with an older key: it goes up again with the one of today
            sent.push((item.to_string(), (key.0 == top.0).then(|| digest(&plain))));
            page.push(Remote { item: item.into(), plain: Some(plain) });
        }
        if !(page.is_empty() && st.mark == d.hist) && !put(page, st.sent.clone(), st.mark.clone()) {
            return Err(not_now());
        }
        for (item, d) in sent {
            match d {
                Some(d) => st.sent.insert(item, d),
                None => st.sent.remove(&item),
            };
        }
        let more = last > st.seq;
        st.seq = last;
        save(&st);
        if !more {
            break;
        }
    }
    let Ok(d) = store.load(me) else { return Err(not_now()) };
    if d.hist != st.mark {
        return Err(not_now());
    }
    let now = items(&d, &local(dir, me));
    let names: HashSet<&str> = now.iter().map(|n| n.0.as_str()).collect();
    let gone: Vec<String> = st.sent.keys().filter(|k| !names.contains(k.as_str())).cloned().collect();
    let mut todo: Vec<(String, Option<String>)> = now.iter().filter(|(k, v)| st.sent.get(k) != Some(&digest(v))).map(|(k, v)| (k.clone(), Some(v.clone()))).collect();
    todo.extend(gone.into_iter().map(|k| (k, None)));
    // pictures last and on their own: they take longer, and a full account only refuses them
    let picture = |t: &(String, Option<String>)| t.1.is_some() && t.0.starts_with("p:");
    todo.sort_by_key(picture);
    let mut todo = todo.into_iter().peekable();
    while let Some(pictures) = todo.peek().map(picture) {
        if let Some(f) = FULL.lock().ok().and_then(|f| f.clone()).filter(|f| pictures && f.0 == me && f.1.elapsed().as_secs() < 600) {
            return Err(NetError::Said(413, f.2));
        }
        let (mut batch, mut done, mut size) = (Vec::new(), Vec::new(), 0);
        while batch.len() < 200 && size < 1_500_000 {
            let Some((item, plain)) = todo.next_if(|t| picture(t) == pictures) else { break };
            let body = match &plain {
                None => String::new(),
                Some(p) => {
                    let bytes = match item.strip_prefix("p:") {
                        // a picture that is no longer here stays as the server has it
                        Some(name) => match fs::read(media.join(name)) {
                            Ok(b) => b,
                            Err(_) => continue,
                        },
                        None => p.clone().into_bytes(),
                    };
                    seal(&top.1, &format!("{me}/{item}"), &bytes)
                }
            };
            size += body.len();
            batch.push(json!({ "item": item, "kid": top.0, "body": body }));
            done.push((item, plain.map(|p| digest(&p))));
        }
        if batch.is_empty() {
            continue;
        }
        let v = net::call_within(60, "POST", "/v1/me/history", Some(token), Some(json!({ "items": batch })));
        if let (Err(NetError::Said(413, m)), true, Ok(mut f)) = (&v, pictures, FULL.lock()) {
            *f = Some((me.to_string(), std::time::Instant::now(), m.clone()));
        }
        let v = v?;
        for (item, d) in done {
            match d {
                Some(d) => st.sent.insert(item, d),
                None => st.sent.remove(&item),
            };
        }
        // nothing from another PC in between: no need to fetch our own words again
        if v["from"].as_i64() == Some(st.seq) {
            st.seq = v["to"].as_i64().unwrap_or(st.seq);
        }
        save(&st);
    }
    Ok(locked)
}

/// Accounts whose chats were looked at once in this run.
static LOOKED: Mutex<Vec<String>> = Mutex::new(Vec::new());

fn looked(me: &str) {
    if let Ok(mut l) = LOOKED.lock() {
        if !l.iter().any(|x| x == me) { l.push(me.to_string()); }
    }
}

/// Whether direct messages may start: a new PC first waits for the key the account already has.
pub fn ready(dir: &Path, me: &str) -> bool {
    !mail::stored(dir, me).is_empty() || LOOKED.lock().is_ok_and(|l| l.iter().any(|x| x == me))
}

/// The account whose keys were brought together in this run, with nothing left closed.
static SHARED: Mutex<String> = Mutex::new(String::new());

thread_local! {
    static BUSY: Cell<bool> = const { Cell::new(false) };
}

pub fn tick(ui: &AppWindow) {
    let Some((dir, me)) = APP.with(|a| a.borrow().as_ref().and_then(|a| a.try_borrow().ok().and_then(|a| Some((a.dir.clone(), a.me.as_ref()?.id.clone()))))) else { return };
    start(ui, &dir, &me);
}

/// A round in the background, also right before someone signs out.
pub fn start(ui: &AppWindow, dir: &Path, me: &str) {
    let Some(token) = net::token(dir, me) else { return };
    if BUSY.with(|b| b.replace(true)) {
        return;
    }
    let (dir, me, w) = (dir.to_path_buf(), me.to_string(), ui.as_weak());
    std::thread::spawn(move || {
        let shared = SHARED.lock().is_ok_and(|s| *s == me) && !ring(&dir, &me).is_empty();
        let r = if shared { Ok(()) } else { unlock(&dir, &me, &token, None) }.and_then(|_| {
            let (w, id) = (w.clone(), me.clone());
            round(&dir, &me, &token, &move |page, sent, mark| {
                let (tx, rx) = std::sync::mpsc::channel();
                let (w, id) = (w.clone(), id.clone());
                let _ = slint::invoke_from_event_loop(move || {
                    let _ = tx.send(put(&w, &id, page, &sent, mark));
                });
                rx.recv().unwrap_or(false)
            })
        });
        if let (Ok(closed), Ok(mut s)) = (&r, SHARED.lock()) {
            // another PC may still bring the key to the rest
            *s = if *closed { String::new() } else { me.clone() };
        }
        // until then a new PC keeps waiting; an older server knows nothing of this and has nothing to wait for
        if r.is_ok() || matches!(r, Err(NetError::Said(404 | 413, _))) {
            looked(&me);
        }
        let count = UserDataStore::open(&dir).load(&me).map(|d| d.dms.len()).unwrap_or(0);
        let _ = slint::invoke_from_event_loop(move || {
            BUSY.with(|b| b.set(false));
            let Some(ui) = w.upgrade() else { return };
            if APP.with(|a| a.borrow().as_ref().and_then(|a| a.try_borrow().ok().and_then(|a| Some(a.me.as_ref()?.id != me)))).unwrap_or(true) {
                return;
            }
            if matches!(r, Err(NetError::Said(NOT_NOW, _))) {
                return;
            }
            let g = ui.global::<Ui>();
            g.set_hist_text(match &r {
                Ok(true) => tr("Ein Teil älterer Chats fehlt noch. Er kommt von selbst, sobald du SUBNET auf dem PC öffnest, auf dem du sie geschrieben hast.").into(),
                Ok(false) => say(format!("{count} Nachrichten sind bei deinem Konto gesichert und auf jedem PC da.")).into(),
                Err(NetError::Offline) => tr("Der SUBNET-Server ist gerade nicht erreichbar. Neue Nachrichten werden später gesichert.").into(),
                Err(NetError::Said(404, _)) => tr("Der SUBNET-Server kann das noch nicht. Deine Chats bleiben so lange auf diesem PC.").into(),
                Err(NetError::Said(_, m)) => m.as_str().into(),
            });
        });
    });
}

/// Puts a page into the account that is signed in.
fn put(w: &slint::Weak<AppWindow>, me: &str, page: Vec<Remote>, sent: &BTreeMap<String, u64>, mark: String) -> bool {
    let (Some(ui), Some(a)) = (w.upgrade(), APP.with(|a| a.borrow().clone())) else { return false };
    let Ok(mut app) = a.try_borrow_mut() else { return false };
    if app.me.as_ref().map(|m| m.id != me).unwrap_or(true) {
        return false;
    }
    let old = local(&app.dir, me);
    let mut l = old.clone();
    let ok = app.update(|d, _| {
        apply(d, &mut l, &page, sent);
        d.hist = mark;
        Ok(())
    });
    if ok.is_err() {
        return false;
    }
    for (k, v) in l.read.iter().filter(|(k, v)| old.read.get(*k) != Some(v)) {
        app.set_read(k, *v);
    }
    for (g, k) in l.gkeys.iter().filter(|(g, k)| old.gkeys.get(*g) != Some(k)) {
        netguild::store_key(&app.dir, me, g, k);
        guildsync::FULL.with(|f| f.borrow_mut().insert(g.clone()));
    }
    if l.e2e != old.e2e {
        mail::adopt(&app.dir, me, &l.e2e);
        crate::KEY_SENT.with(|k| k.borrow_mut().clear());
    }
    if !page.is_empty() {
        crate::refresh(&ui, &mut app);
    }
    true
}

/// Takes the keys and the state off this PC, together with the account.
pub fn forget(dir: &Path, me: &str) {
    let _ = fs::remove_file(ring_file(dir, me));
    let _ = fs::remove_file(state_file(dir, me));
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Read, Write};
    use subnet_core::userdata::{Message, UserData};

    #[derive(Default)]
    struct Server {
        password: String,
        /// name, locked for older versions, open
        keys: Vec<(String, String, String)>,
        items: Vec<(String, String, String, i64)>,
        seq: i64,
        /// everything that ever came in, to look for readable words
        heard: String,
        full: bool,
    }

    /// Answers like the SUBNET server does (history.rs there), pages of three items.
    fn answer(s: &mut Server, line: &str, body: &str) -> (u16, Value) {
        s.heard += body;
        let v: Value = serde_json::from_str(body).unwrap_or_default();
        let t = |v: &Value, k: &str| v[k].as_str().unwrap_or_default().to_string();
        if line.starts_with("GET /v1/me/history/keys") {
            (200, json!({ "keys": s.keys.iter().map(|k| json!({ "kid": k.0, "wrap": k.1, "key": k.2 })).collect::<Vec<_>>() }))
        } else if line.starts_with("POST /v1/me/history/keys/open") {
            let count = s.keys.len();
            match s.keys.iter_mut().find(|k| k.0 == t(&v, "kid")) {
                Some(k) => k.2 = t(&v, "key"),
                None if v["seen"] != count => return (409, json!({ "error": "late" })),
                None => s.keys.push((t(&v, "kid"), String::new(), t(&v, "key"))),
            }
            (200, json!({}))
        } else if line.starts_with("POST /v1/me/history/keys") {
            if t(&v, "password") != s.password {
                return (401, json!({ "error": "wrong" }));
            }
            let count = s.keys.len();
            match s.keys.iter_mut().find(|k| k.0 == t(&v, "kid")) {
                Some(k) => k.1 = t(&v, "wrap"),
                None if v["seen"] != count => return (409, json!({ "error": "late" })),
                None => s.keys.push((t(&v, "kid"), t(&v, "wrap"), String::new())),
            }
            (200, json!({}))
        } else if let Some(after) = line.strip_prefix("GET /v1/me/history?after=") {
            let after: i64 = after.split(' ').next().unwrap().parse().unwrap();
            s.items.sort_by_key(|i| i.3);
            (200, json!({ "items": s.items.iter().filter(|i| i.3 > after).take(3).map(|i| json!({ "item": i.0, "kid": i.1, "body": i.2, "seq": i.3 })).collect::<Vec<_>>() }))
        } else if s.full && v["items"].as_array().unwrap().iter().any(|i| t(i, "item").starts_with("p:") && !t(i, "body").is_empty()) {
            (413, json!({ "error": "full" }))
        } else {
            let from = s.seq;
            for i in v["items"].as_array().unwrap() {
                s.seq += 1;
                s.items.retain(|x| x.0 != t(i, "item"));
                s.items.push((t(i, "item"), t(i, "kid"), t(i, "body"), s.seq));
            }
            (200, json!({ "from": from, "to": s.seq }))
        }
    }

    fn serve() -> &'static Mutex<Server> {
        let s: &'static Mutex<Server> = Box::leak(Box::default());
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        std::env::set_var("SUBNET_SERVER", format!("http://{}", l.local_addr().unwrap()));
        std::thread::spawn(move || {
            for c in l.incoming().flatten() {
                std::thread::spawn(move || {
                    let mut r = BufReader::new(c);
                    loop {
                        let (mut line, mut len) = (String::new(), 0);
                        if r.read_line(&mut line).unwrap_or(0) == 0 { return }
                        loop {
                            let mut h = String::new();
                            r.read_line(&mut h).unwrap();
                            if let Some(n) = h.to_lowercase().strip_prefix("content-length:") { len = n.trim().parse().unwrap(); }
                            if h.trim().is_empty() { break }
                        }
                        let mut body = vec![0; len];
                        r.read_exact(&mut body).unwrap();
                        let (code, v) = super::tests::answer(&mut s.lock().unwrap(), &line, &String::from_utf8(body).unwrap());
                        let v = v.to_string();
                        write!(r.get_mut(), "HTTP/1.1 {code} X\r\nContent-Length: {}\r\n\r\n{v}", v.len()).unwrap();
                    }
                });
            }
        });
        s
    }

    const ME: &str = "ab12";

    /// The same as `put`, without a window.
    fn sync(dir: &Path) -> bool {
        one(dir).ok().expect("round")
    }

    fn one(dir: &Path) -> Result<bool, NetError> {
        round(dir, ME, "t", &|page, sent, mark| {
            let mut l = local(dir, ME);
            UserDataStore::open(dir).update(ME, |d| { apply(d, &mut l, &page, &sent); d.hist = mark; Ok(()) }).unwrap();
            let read: String = l.read.iter().map(|(k, v)| format!("{k}={v}\n")).collect();
            fs::write(dir.join(format!("read-{ME}.txt")), read).unwrap();
            for (g, k) in &l.gkeys { netguild::store_key(dir, ME, g, k); }
            if l.e2e != mail::stored(dir, ME) { mail::adopt(dir, ME, &l.e2e); }
            true
        })
    }

    fn change(dir: &Path, f: impl FnOnce(&mut UserData)) {
        UserDataStore::open(dir).update(ME, |d| { f(d); Ok(()) }).unwrap();
    }

    fn msg(id: &str, text: &str) -> Message {
        Message { id: id.into(), channel_id: "cd34".into(), author_id: ME.into(), content: text.into(), created_at: 5, edited_at: None, reactions: Vec::new(), reply_to: String::new() }
    }

    #[test]
    fn every_pc_gets_everything_without_being_asked() {
        let s = serve();
        s.lock().unwrap().password = "first password".into();
        let root = std::env::temp_dir().join(format!("subnet-hist-{}", new_id()));
        let pc = |n: &str| { let d = root.join(n); fs::create_dir_all(d.join("media")).unwrap(); d };
        let (a, b, c) = (pc("a"), pc("b"), pc("c"));
        let all = |d: &Path| UserDataStore::open(d).load(ME).unwrap();

        // chats from before, a picture, a read mark, a server key
        change(&a, |d| d.dms = (0..450).map(|i| msg(&format!("m{:03}", 449 - i), &format!("geheimer Text {i}"))).chain([msg("pic", "pic:bild.jpg")]).collect());
        fs::write(a.join("media/bild.jpg"), vec![7u8; 5000]).unwrap();
        fs::write(a.join(format!("read-{ME}.txt")), "cd34=5\n").unwrap();
        netguild::store_key(&a, ME, "guild", &"ab".repeat(32));
        mail::secret(&a, ME);
        assert!(unlock(&a, ME, "t", Some("first password")).is_ok());
        assert!(!sync(&a));
        assert!(!s.lock().unwrap().heard.contains("geheim"));

        // a new PC
        assert!(unlock(&b, ME, "t", None).is_ok());
        assert_eq!(s.lock().unwrap().keys.len(), 1);
        sync(&b);
        assert_eq!(all(&a).dms, all(&b).dms);
        assert_eq!(fs::read(b.join("media/bild.jpg")).unwrap(), vec![7u8; 5000]);
        assert_eq!(local(&a, ME), local(&b, ME));

        // nothing changed: nothing is sent
        let seq = s.lock().unwrap().seq;
        sync(&a);
        sync(&b);
        sync(&a);
        assert_eq!(s.lock().unwrap().seq, seq);

        // the data on a PC is lost: nothing is deleted, everything comes back
        fs::remove_file(b.join("users").join(format!("{ME}.json"))).unwrap();
        sync(&b);
        sync(&a);
        assert_eq!((all(&a).dms.len(), all(&b).dms.len()), (451, 451));

        // only an older version was here so far, and the password is a new one: nothing is lost
        s.lock().unwrap().password = "second password".into();
        s.lock().unwrap().keys[0].2.clear();
        assert!(unlock(&c, ME, "t", Some("second password")).is_ok());
        change(&c, |d| d.dms.push(msg("later", "neu")));
        assert!(sync(&c));
        assert_eq!(all(&c).dms.len(), 1);
        // the first PC is opened and brings the old chats along, all by itself
        assert!(unlock(&a, ME, "t", None).is_ok());
        sync(&a);
        assert!(unlock(&c, ME, "t", None).is_ok());
        assert!(!sync(&c));
        sync(&a);
        assert_eq!((all(&a).dms.len(), all(&c).dms.len()), (452, 452));

        // a deleted message is gone everywhere
        change(&c, |d| d.dms.retain(|m| m.id != "later"));
        sync(&c);
        sync(&a);
        assert_eq!(all(&a).dms.len(), 451);

        // no room for more pictures: texts still arrive
        s.lock().unwrap().full = true;
        fs::write(a.join("media/voll.jpg"), [7u8; 50]).unwrap();
        change(&a, |d| d.dms.extend([msg("pic2", "pic:voll.jpg"), msg("text", "kommt an")]));
        for _ in 0..2 {
            assert!(matches!(one(&a), Err(NetError::Said(413, _))));
        }
        // the note about the full account is shared by all PCs of this test, so the round ends with it here too
        let _ = one(&c);
        assert!(all(&c).dms.iter().any(|m| m.id == "text"));
        let _ = fs::remove_dir_all(root);
    }
}
