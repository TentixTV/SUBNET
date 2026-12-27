//! Direct messages between PCs. Every message is locked on your PC with a key
//! only you and the other person have; the SUBNET server only passes the
//! sealed box along and forgets it once it is picked up.

use crate::lang::tr;
use std::collections::HashMap;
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
    pub from: String,
    pub body: Value,
}

/// Sends one event to a friend. Runs on a worker thread.
pub fn send(dir: &Path, me: &str, token: &str, to: &str, body: Value) -> Result<(), NetError> {
    let mine = secret(dir, me);
    // a call locked with an old key would never ring, so it always asks for the current one
    let theirs = their_key(token, to, body["k"] == "call").ok_or(NetError::Said(0, tr("Dein Freund hat die neue Version von SUBNET noch nicht geöffnet. Die Nachricht kommt an, sobald er online war.").into()))?;
    let payload = seal(&mine, theirs, body.to_string().as_bytes());
    net::call("POST", "/v1/mail", Some(token), Some(json!({ "to": to, "payload": payload }))).map(|_| ())
}

/// Picks up everything waiting on the server, opens it and confirms it.
pub fn fetch(dir: &Path, me: &str, token: &str) -> Result<Vec<Event>, NetError> {
    let v = net::call("GET", "/v1/mail", Some(token), None)?;
    let mine = secret(dir, me);
    let mut out = Vec::new();
    let mut done = Vec::new();
    for m in v["mail"].as_array().cloned().unwrap_or_default() {
        let (Some(id), Some(from), Some(payload)) = (m["id"].as_str(), m["from"].as_str(), m["payload"].as_str()) else { continue };
        done.push(id.to_string());
        let mut plain = their_key(token, from, false).and_then(|k| open(&mine, k, payload));
        if plain.is_none() {
            // they may have a new key since we last asked
            plain = their_key(token, from, true).and_then(|k| open(&mine, k, payload));
        }
        if let Some(body) = plain.and_then(|p| serde_json::from_slice::<Value>(&p).ok()) {
            out.push(Event { from: from.to_string(), body });
        }
    }
    if !done.is_empty() {
        let _ = net::call("POST", "/v1/mail/ack", Some(token), Some(json!({ "ids": done })));
    }
    Ok(out)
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
