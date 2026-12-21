//! Servers on the network. The structure of a server (channels, roles, settings)
//! lives on the SUBNET server as one document; messages are locked with the
//! server's own key, which only members have, so the SUBNET server only passes
//! sealed boxes along. Everything here runs on worker threads.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use base64::Engine;
use chacha20poly1305::aead::{Aead, KeyInit};
use chacha20poly1305::{ChaCha20Poly1305, Nonce};
use rand_core::{OsRng, RngCore};
use serde_json::{json, Value};
use subnet_core::userdata::Server;

use crate::net::{self, NetError};

/// People seen in servers who are not friends: id -> (name, username, accent, picture version).
pub static PEOPLE: Mutex<Option<HashMap<String, (String, String, String, i64)>>> = Mutex::new(None);

/// Profile looks (banner gradient, font, frame, plate) of people seen in servers.
pub static LOOKS: Mutex<Option<HashMap<String, subnet_core::userdata::Look>>> = Mutex::new(None);

pub fn look_of(id: &str) -> Option<subnet_core::userdata::Look> {
    LOOKS.lock().ok()?.as_ref()?.get(id).cloned()
}

pub fn person(id: &str) -> Option<(String, String, String, i64)> {
    PEOPLE.lock().ok()?.as_ref()?.get(id).cloned()
}

// ------------------------------------------------------------------ keys

fn key_file(dir: &Path, me: &str) -> PathBuf {
    dir.join("net").join(format!("{me}.gkeys"))
}

pub fn keys(dir: &Path, me: &str) -> HashMap<String, String> {
    fs::read_to_string(key_file(dir, me)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

pub fn key(dir: &Path, me: &str, guild: &str) -> Option<[u8; 32]> {
    unhex(keys(dir, me).get(guild)?)
}

pub fn store_key(dir: &Path, me: &str, guild: &str, k: &str) -> bool {
    if unhex(k).is_none() {
        return false;
    }
    let mut all = keys(dir, me);
    if all.get(guild).map(String::as_str) == Some(k) {
        return false;
    }
    all.insert(guild.to_string(), k.to_string());
    let p = key_file(dir, me);
    let _ = fs::create_dir_all(p.parent().unwrap_or(dir));
    fs::write(p, serde_json::to_string(&all).unwrap_or_default()).is_ok()
}

pub fn new_key() -> String {
    let mut b = [0u8; 32];
    OsRng.fill_bytes(&mut b);
    hex(&b)
}

pub fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

pub fn unhex(s: &str) -> Option<[u8; 32]> {
    if s.len() != 64 {
        return None;
    }
    let mut out = [0u8; 32];
    for i in 0..32 {
        out[i] = u8::from_str_radix(s.get(i * 2..i * 2 + 2)?, 16).ok()?;
    }
    Some(out)
}

pub fn seal(k: &[u8; 32], plain: &str) -> String {
    let mut nonce = [0u8; 12];
    OsRng.fill_bytes(&mut nonce);
    let c = ChaCha20Poly1305::new_from_slice(k).expect("32 byte key");
    let ct = c.encrypt(Nonce::from_slice(&nonce), plain.as_bytes()).unwrap_or_default();
    let mut out = nonce.to_vec();
    out.extend(ct);
    base64::engine::general_purpose::STANDARD.encode(out)
}

pub fn open(k: &[u8; 32], sealed: &str) -> Option<String> {
    let raw = base64::engine::general_purpose::STANDARD.decode(sealed).ok()?;
    if raw.len() < 13 {
        return None;
    }
    let c = ChaCha20Poly1305::new_from_slice(k).ok()?;
    String::from_utf8(c.decrypt(Nonce::from_slice(&raw[..12]), &raw[12..]).ok()?).ok()
}

// ------------------------------------------------------------------ the document

/// The parts of a server everyone shares. Messages travel on their own, the member
/// list belongs to the SUBNET server, and muting is your own business.
pub fn doc_of(s: &Server) -> Value {
    let mut v = serde_json::to_value(s).unwrap_or(json!({}));
    if let Some(o) = v.as_object_mut() {
        o.remove("messages");
        o.remove("members");
        o.remove("hideMuted");
        o.remove("icon");
        o.remove("bans");
        for k in ["net", "verified", "partner", "listed", "banner"] {
            o.remove(k);
        }
        if let Some(chs) = o.get_mut("channels").and_then(|c| c.as_array_mut()) {
            for c in chs {
                if let Some(c) = c.as_object_mut() {
                    c.remove("muted");
                }
            }
        }
    }
    v
}

pub fn digest(v: &Value) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    v.to_string().hash(&mut h);
    h.finish()
}

/// Puts a document from the network into the local server, keeping what is only yours.
pub fn apply_doc(local: &mut Server, doc: &Value, me: &str) {
    let Ok(mut fresh) = serde_json::from_value::<Server>(doc.clone()) else { return };
    // your own view of the channels stays
    for c in fresh.channels.iter_mut() {
        if let Some(old) = local.channels.iter().find(|o| o.id == c.id) {
            c.muted = old.muted;
        }
    }
    fresh.messages = std::mem::take(&mut local.messages);
    fresh.hide_muted = local.hide_muted;
    fresh.icon = local.icon.clone();
    fresh.members = local.members.clone();
    fresh.bans = local.bans.clone();
    fresh.net = true;
    fresh.verified = local.verified;
    fresh.partner = local.partner;
    fresh.listed = local.listed;
    fresh.banner = local.banner.clone();
    fresh.emojis.retain(|e| e.safe());
    fresh.emojis.truncate(subnet_core::userdata::SERVER_EMOJI_MAX);
    if fresh.id.is_empty() {
        fresh.id = local.id.clone();
    }
    let _ = me;
    *local = fresh;
}

// ------------------------------------------------------------------ talking to the SUBNET server

#[derive(Clone, Debug, Default)]
pub struct Snap {
    pub id: String,
    pub ver: i64,
    pub seq: i64,
    pub verified: bool,
    pub partner: bool,
    pub listed: bool,
    pub avatar_v: i64,
    pub banner_v: i64,
    pub owner: String,
    pub has_key: bool,
    pub key_wanted: Vec<String>,
    /// members seen in the last 40 seconds
    pub online: Vec<String>,
    /// channel -> (account, microphone on)
    pub voice: HashMap<String, Vec<(String, bool)>>,
    /// how often the server is linked with an Uplink
    pub links: i64,
}

/// The Uplink stage of a server: 0 to 3.
pub fn stage(links: i64) -> i32 {
    if links >= 14 { 3 } else if links >= 7 { 2 } else if links >= 2 { 1 } else { 0 }
}

pub fn list(token: &str) -> Result<Vec<Snap>, NetError> {
    let v = net::call("GET", "/v1/guilds", Some(token), None)?;
    Ok(v["guilds"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|g| Snap {
                    id: g["id"].as_str().unwrap_or_default().into(),
                    ver: g["ver"].as_i64().unwrap_or(0),
                    seq: g["seq"].as_i64().unwrap_or(0),
                    verified: g["verified"].as_bool().unwrap_or(false),
                    partner: g["partner"].as_bool().unwrap_or(false),
                    listed: g["listed"].as_bool().unwrap_or(false),
                    avatar_v: g["avatar_v"].as_i64().unwrap_or(0),
                    banner_v: g["banner_v"].as_i64().unwrap_or(0),
                    owner: g["owner"].as_str().unwrap_or_default().into(),
                    has_key: g["has_key"].as_bool().unwrap_or(false),
                    links: g["links"].as_i64().unwrap_or(0),
                    online: g["online"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default(),
                    key_wanted: g["key_wanted"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default(),
                    voice: g["voice"]
                        .as_object()
                        .map(|o| o.iter().map(|(k, v)| (k.clone(), v.as_array().map(|a| a.iter().map(|p| (p["id"].as_str().unwrap_or_default().to_string(), p["mic"].as_bool().unwrap_or(false))).collect()).unwrap_or_default())).collect())
                        .unwrap_or_default(),
                })
                .collect()
        })
        .unwrap_or_default())
}

pub struct Full {
    pub doc: Value,
    pub ver: i64,
    pub members: Vec<String>,
    pub bans: Vec<subnet_core::guild::Ban>,
    pub open_key: String,
    pub blurb: String,
}

pub fn fetch(token: &str, id: &str) -> Result<Full, NetError> {
    let v = net::call("GET", &format!("/v1/guilds/{id}"), Some(token), None)?;
    let mut members = Vec::new();
    if let Ok(mut p) = PEOPLE.lock() {
        let map = p.get_or_insert_with(HashMap::new);
        for m in v["members"].as_array().into_iter().flatten() {
            let mid = m["id"].as_str().unwrap_or_default().to_string();
            map.insert(mid.clone(), (m["name"].as_str().unwrap_or_default().into(), m["username"].as_str().unwrap_or_default().into(), m["accent"].as_str().unwrap_or_default().into(), m["avatar_v"].as_i64().unwrap_or(0)));
            if let (Ok(l), Ok(mut looks)) = (serde_json::from_value::<subnet_core::userdata::Look>(m["look"].clone()), LOOKS.lock()) {
                looks.get_or_insert_with(HashMap::new).insert(mid.clone(), l.clean());
            }
            members.push(mid);
        }
    }
    let bans = v["bans"]
        .as_array()
        .map(|a| a.iter().map(|b| subnet_core::guild::Ban { id: b["id"].as_str().unwrap_or_default().into(), name: b["name"].as_str().unwrap_or_default().into(), reason: b["reason"].as_str().unwrap_or_default().into(), ts: b["ts"].as_u64().unwrap_or(0) }).collect())
        .unwrap_or_default();
    Ok(Full { doc: v["doc"].clone(), ver: v["ver"].as_i64().unwrap_or(0), members, bans, open_key: v["open_key"].as_str().unwrap_or_default().into(), blurb: v["blurb"].as_str().unwrap_or_default().into() })
}

pub fn push(token: &str, id: &str, doc: &Value, extra: Value) -> Result<i64, NetError> {
    let mut body = json!({ "doc": doc });
    if let (Some(b), Some(e)) = (body.as_object_mut(), extra.as_object()) {
        for (k, v) in e {
            b.insert(k.clone(), v.clone());
        }
    }
    let v = net::call("PUT", &format!("/v1/guilds/{id}"), Some(token), Some(body))?;
    Ok(v["ver"].as_i64().unwrap_or(0))
}

/// One raw entry of the message log.
#[derive(Clone, Debug)]
pub struct Entry {
    pub seq: i64,
    pub id: String,
    pub channel: String,
    pub author: String,
    pub body: String,
    pub at: u64,
    pub kind: String,
}

pub fn msgs(token: &str, id: &str, after: i64) -> Result<Vec<Entry>, NetError> {
    let v = net::call("GET", &format!("/v1/guilds/{id}/msgs?after={after}"), Some(token), None)?;
    Ok(v["msgs"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|m| Entry {
                    seq: m["seq"].as_i64().unwrap_or(0),
                    id: m["id"].as_str().unwrap_or_default().into(),
                    channel: m["channel"].as_str().unwrap_or_default().into(),
                    author: m["author"].as_str().unwrap_or_default().into(),
                    body: m["body"].as_str().unwrap_or_default().into(),
                    at: m["at"].as_u64().unwrap_or(0),
                    kind: m["kind"].as_str().unwrap_or("msg").into(),
                })
                .collect()
        })
        .unwrap_or_default())
}

/// Sends a sealed message, edit ("edit"), delete ("del") or reaction ("react").
pub fn post(token: &str, guild: &str, key: &[u8; 32], kind: &str, id: &str, channel: &str, plain: &str, target: &str) -> Result<(), NetError> {
    let body = seal(key, plain);
    net::call("POST", &format!("/v1/guilds/{guild}/msgs"), Some(token), Some(json!({ "id": id, "channel": channel, "body": body, "kind": kind, "target": target }))).map(|_| ())
}

pub fn act(token: &str, guild: &str, body: Value) -> Result<Value, NetError> {
    net::call("POST", &format!("/v1/guilds/{guild}/act"), Some(token), Some(body))
}

pub fn invite(token: &str, guild: &str, max_uses: i32, expires_in: i64) -> Result<String, NetError> {
    let v = net::call("POST", &format!("/v1/guilds/{guild}/invites"), Some(token), Some(json!({ "max_uses": max_uses, "expires_in": expires_in })))?;
    Ok(v["code"].as_str().unwrap_or_default().to_string())
}

/// An invite link as people share it. The key rides after the '#', which never goes to the SUBNET server.
pub fn link(code: &str, key: &str) -> String {
    format!("{}/i/{code}#{key}", net::base().replace("https://", ""))
}

/// Reads "subnet.tentix.space/i/CODE#KEY", "CODE#KEY" or just "CODE".
pub fn parse_link(s: &str) -> Option<(String, String)> {
    let s = s.trim();
    let (head, key) = match s.split_once('#') {
        Some((h, k)) => (h, k.trim().to_string()),
        None => (s, String::new()),
    };
    let code = head.rsplit('/').next()?.trim().to_uppercase().replace('-', "");
    if code.len() < 6 || code.len() > 16 || !code.chars().all(|c| c.is_ascii_alphanumeric()) {
        return None;
    }
    Some((code, key))
}

pub fn peek(token: &str, code: &str) -> Result<Value, NetError> {
    net::call("GET", &format!("/v1/invites/{code}"), Some(token), None)
}

pub fn join(token: &str, code: &str) -> Result<String, NetError> {
    let v = net::call("POST", &format!("/v1/invites/{code}/join"), Some(token), Some(json!({})))?;
    Ok(v["guild"].as_str().unwrap_or_default().to_string())
}

pub fn join_open(token: &str, guild: &str) -> Result<(), NetError> {
    net::call("POST", &format!("/v1/guilds/{guild}/join"), Some(token), Some(json!({}))).map(|_| ())
}

pub fn network(token: &str) -> Result<Value, NetError> {
    net::call("GET", "/v1/network", Some(token), None)
}

pub fn picture(guild: &str, kind: &str) -> Option<Vec<u8>> {
    net::raw_get(&format!("/v1/guilds/{guild}/picture/{kind}"))
}

pub fn put_picture(token: &str, guild: &str, kind: &str, bytes: Vec<u8>) -> Result<i64, NetError> {
    net::upload_to(token, &format!("/v1/guilds/{guild}/picture/{kind}"), bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sealed_message_opens_with_the_key_only() {
        let k = unhex(&new_key()).unwrap();
        let other = unhex(&new_key()).unwrap();
        let s = seal(&k, "hallo server");
        assert_eq!(open(&k, &s).as_deref(), Some("hallo server"));
        assert!(open(&other, &s).is_none());
    }

    #[test]
    fn reads_invite_links() {
        let key = new_key();
        assert_eq!(parse_link(&format!("subnet.tentix.space/i/ABCD2345#{key}")), Some(("ABCD2345".into(), key.clone())));
        assert_eq!(parse_link("abcd-2345"), Some(("ABCD2345".into(), String::new())));
        assert_eq!(parse_link("x"), None);
    }
}
