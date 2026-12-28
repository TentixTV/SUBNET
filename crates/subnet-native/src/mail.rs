//! Direct messages between PCs. Every message is locked on your PC with a key
//! only you and the other person have; the SUBNET server only passes the
//! sealed box along and forgets it once it is picked up. (What stays with the
//! account is in `history`.)

use crate::lang::tr;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use base64::Engine;
use chacha20poly1305::aead::{Aead, KeyInit};
use chacha20poly1305::{ChaCha20Poly1305, Nonce};
use rand_core::{OsRng, RngCore};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use x25519_dalek::{PublicKey, StaticSecret};

use crate::net::{self, NetError};

/// Public keys of other people, fetched once per run.
static KEYS: Mutex<Option<HashMap<String, [u8; 32]>>> = Mutex::new(None);

fn key_file(dir: &Path, me: &str) -> PathBuf {
    dir.join("net").join(format!("{me}.e2e"))
}

/// Keys this PC had before it took over the one of the account, one after the other.
fn old_file(dir: &Path, me: &str) -> PathBuf {
    dir.join("net").join(format!("{me}.e2e-old"))
}

/// The secret key on this PC as hex, empty if there is none yet.
pub fn stored(dir: &Path, me: &str) -> String {
    fs::read(key_file(dir, me)).ok().filter(|b| b.len() == 32).map(|b| hex(&b)).unwrap_or_default()
}

/// Takes the key the account has on its other PCs. The one from here still opens what was locked for it.
pub fn adopt(dir: &Path, me: &str, key: &str) {
    let Some(new) = unhex(key) else { return };
    if let Ok(b) = fs::read(key_file(dir, me)) {
        let mut all = fs::read(old_file(dir, me)).unwrap_or_default();
        all.extend(b);
        if fs::write(old_file(dir, me), all).is_err() {
            return;
        }
    }
    let _ = fs::create_dir_all(dir.join("net"));
    let _ = fs::write(key_file(dir, me), new);
    if let Ok(mut b) = SHUT.lock() {
        b.clear();
    }
}

/// Boxes in the mail this PC cannot open; they stay for the PC that can.
static SHUT: Mutex<Vec<String>> = Mutex::new(Vec::new());
/// Mail that is already in the chats here, in case confirming it did not work.
static DONE: Mutex<Option<HashSet<String>>> = Mutex::new(None);

/// Your own secret key. Made the first time and kept on this PC.
pub fn secret(dir: &Path, me: &str) -> StaticSecret {
    let p = key_file(dir, me);
    if let Ok(b) = fs::read(&p) {
        if let Ok(a) = <[u8; 32]>::try_from(b.as_slice()) {
            return StaticSecret::from(a);
        }
    }
    let s = StaticSecret::random_from_rng(OsRng);
    let _ = fs::create_dir_all(p.parent().unwrap_or(dir));
    let _ = fs::write(&p, s.to_bytes());
    s
}

/// Tells the server your public key, so friends can lock messages for you.
pub fn publish(dir: &Path, me: &str, token: &str) {
    let public = PublicKey::from(&secret(dir, me));
    let _ = net::call("POST", "/v1/me/key", Some(token), Some(json!({ "key": hex(public.as_bytes()) })));
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn unhex(s: &str) -> Option<[u8; 32]> {
    if s.len() != 64 {
        return None;
    }
    let mut out = [0u8; 32];
    for i in 0..32 {
        out[i] = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).ok()?;
    }
    Some(out)
}

fn their_key(token: &str, id: &str, fresh: bool) -> Option<[u8; 32]> {
    if !fresh {
        if let Some(k) = KEYS.lock().ok()?.as_ref().and_then(|m| m.get(id).copied()) {
            return Some(k);
        }
    }
    let v = net::call("GET", &format!("/v1/keys/{id}"), Some(token), None).ok()?;
    let k = unhex(v["key"].as_str()?)?;
    KEYS.lock().ok()?.get_or_insert_with(HashMap::new).insert(id.to_string(), k);
    Some(k)
}

fn cipher(mine: &StaticSecret, theirs: [u8; 32]) -> ChaCha20Poly1305 {
    let shared = mine.diffie_hellman(&PublicKey::from(theirs));
    let mut h = Sha256::new();
    h.update(b"subnet-dm\0");
    h.update(shared.as_bytes());
    ChaCha20Poly1305::new_from_slice(&h.finalize()).expect("32 byte key")
}

fn seal(mine: &StaticSecret, theirs: [u8; 32], plain: &[u8]) -> String {
    let mut nonce = [0u8; 12];
    OsRng.fill_bytes(&mut nonce);
    let ct = cipher(mine, theirs).encrypt(Nonce::from_slice(&nonce), plain).unwrap_or_default();
    let mut out = nonce.to_vec();
    out.extend(ct);
    base64::engine::general_purpose::STANDARD.encode(out)
}

fn open(mine: &StaticSecret, theirs: [u8; 32], sealed: &str) -> Option<Vec<u8>> {
    let raw = base64::engine::general_purpose::STANDARD.decode(sealed).ok()?;
    if raw.len() < 13 {
        return None;
    }
    cipher(mine, theirs).decrypt(Nonce::from_slice(&raw[..12]), &raw[12..]).ok()
}

/// One thing that happened in a chat: a new message, an edit, a delete or a reaction.
#[derive(Clone, Debug)]
pub struct Event {
    /// Its number in the mail, to confirm it once it is stored.
    pub id: String,
    pub from: String,
    pub body: Value,
}

/// Sends one event to a friend. Runs on a worker thread.
pub fn send(dir: &Path, me: &str, token: &str, to: &str, body: Value) -> Result<(), NetError> {
    if !crate::history::ready(dir, me) {
        return Err(NetError::Offline);
    }
    let mine = secret(dir, me);
    // a call locked with an old key would never ring, so it always asks for the current one
    let theirs = their_key(token, to, body["k"] == "call").ok_or(NetError::Said(0, tr("Dein Freund hat die neue Version von SUBNET noch nicht geöffnet. Die Nachricht kommt an, sobald er online war.").into()))?;
    let payload = seal(&mine, theirs, body.to_string().as_bytes());
    net::call("POST", "/v1/mail", Some(token), Some(json!({ "to": to, "payload": payload }))).map(|_| ())
}

/// Picks up everything waiting on the server and opens it. It stays there until `ack`.
pub fn fetch(dir: &Path, me: &str, token: &str) -> Result<Vec<Event>, NetError> {
    if !crate::history::ready(dir, me) {
        return Ok(Vec::new());
    }
    let skip = SHUT.lock().map(|s| s.iter().rev().take(200).cloned().collect::<Vec<_>>().join(",")).unwrap_or_default();
    let v = net::call_within(30, "GET", &format!("/v1/mail?skip={skip}"), Some(token), None)?;
    let mut mine = vec![secret(dir, me)];
    mine.extend(fs::read(old_file(dir, me)).unwrap_or_default().chunks_exact(32).filter_map(|c| <[u8; 32]>::try_from(c).ok()).map(StaticSecret::from));
    let mut out = Vec::new();
    let mut done = Vec::new();
    for m in v["mail"].as_array().cloned().unwrap_or_default() {
        let (Some(id), Some(from), Some(payload)) = (m["id"].as_str(), m["from"].as_str(), m["payload"].as_str()) else { continue };
        if DONE.lock().is_ok_and(|d| d.as_ref().is_some_and(|d| d.contains(id))) {
            done.push(id.to_string());
            continue;
        }
        let try_open = |k: Option<[u8; 32]>| k.and_then(|k| mine.iter().find_map(|s| open(s, k, payload)));
        // the key they had when they wrote it, then the one we know, then the one of today
        let plain = try_open(m["key"].as_str().and_then(unhex)).or_else(|| try_open(their_key(token, from, false))).or_else(|| try_open(their_key(token, from, true)));
        match plain {
            Some(p) => out.push(Event { id: id.to_string(), from: from.to_string(), body: serde_json::from_slice(&p).unwrap_or_default() }),
            // after two weeks nobody will open it any more
            None if m["at"].as_u64().unwrap_or(0) + 14 * 86_400 < subnet_core::account::now_secs() => done.push(id.to_string()),
            None => {
                if let Ok(mut s) = SHUT.lock() {
                    s.push(id.to_string());
                }
            }
        }
    }
    if !done.is_empty() {
        ack(token, done);
    }
    Ok(out)
}

/// Confirms mail that is stored here, so the server forgets it.
pub fn ack(token: &str, ids: Vec<String>) {
    if let Ok(mut d) = DONE.lock() {
        d.get_or_insert_with(HashSet::new).extend(ids.iter().cloned());
    }
    let _ = net::call("POST", "/v1/mail/ack", Some(token), Some(json!({ "ids": ids })));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sealed_box_opens_for_the_other_side_only() {
        let a = StaticSecret::random_from_rng(OsRng);
        let b = StaticSecret::random_from_rng(OsRng);
        let c = StaticSecret::random_from_rng(OsRng);
        let sealed = seal(&a, *PublicKey::from(&b).as_bytes(), b"hallo");
        assert_eq!(open(&b, *PublicKey::from(&a).as_bytes(), &sealed).as_deref(), Some(&b"hallo"[..]));
        assert!(open(&c, *PublicKey::from(&a).as_bytes(), &sealed).is_none());
    }
}
