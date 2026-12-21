//! Community servers on the network: their structure (channels, roles, settings) as
//! one document, the members, invites, the messages (sealed with the server's own key,
//! which only members hold), who sits in which voice channel, pictures, and the
//! verification and partner programme.

use std::collections::HashMap;
use std::sync::Mutex;

use axum::{extract::{Path, Query, State}, http::{HeaderMap, StatusCode}, Json};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::{PgPool, Row};

use super::{admin, err, me, now, random_hex, App, Res};

pub const SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS guilds (
    id TEXT PRIMARY KEY,
    owner TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    name TEXT NOT NULL DEFAULT '',
    doc TEXT NOT NULL,
    ver BIGINT NOT NULL DEFAULT 1,
    verified BOOLEAN NOT NULL DEFAULT FALSE,
    partner BOOLEAN NOT NULL DEFAULT FALSE,
    listed BOOLEAN NOT NULL DEFAULT FALSE,
    blurb TEXT NOT NULL DEFAULT '',
    open_key TEXT NOT NULL DEFAULT '',
    avatar BYTEA,
    avatar_v BIGINT NOT NULL DEFAULT 0,
    banner BYTEA,
    banner_v BIGINT NOT NULL DEFAULT 0,
    created_at BIGINT NOT NULL
);
CREATE TABLE IF NOT EXISTS guild_members (
    guild TEXT NOT NULL REFERENCES guilds(id) ON DELETE CASCADE,
    account TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    joined_at BIGINT NOT NULL,
    has_key BOOLEAN NOT NULL DEFAULT FALSE,
    PRIMARY KEY (guild, account)
);
CREATE INDEX IF NOT EXISTS guild_members_account ON guild_members(account);
CREATE TABLE IF NOT EXISTS guild_msgs (
    seq BIGSERIAL PRIMARY KEY,
    id TEXT NOT NULL,
    guild TEXT NOT NULL REFERENCES guilds(id) ON DELETE CASCADE,
    channel TEXT NOT NULL,
    author TEXT NOT NULL,
    body TEXT NOT NULL,
    at BIGINT NOT NULL,
    kind TEXT NOT NULL DEFAULT 'msg'
);
CREATE INDEX IF NOT EXISTS guild_msgs_guild ON guild_msgs(guild, seq);
CREATE TABLE IF NOT EXISTS guild_invites (
    code TEXT PRIMARY KEY,
    guild TEXT NOT NULL REFERENCES guilds(id) ON DELETE CASCADE,
    by_id TEXT NOT NULL,
    channel TEXT NOT NULL DEFAULT '',
    uses INT NOT NULL DEFAULT 0,
    max_uses INT NOT NULL DEFAULT 0,
    expires BIGINT NOT NULL DEFAULT 0,
    created_at BIGINT NOT NULL
);
CREATE TABLE IF NOT EXISTS guild_bans (
    guild TEXT NOT NULL REFERENCES guilds(id) ON DELETE CASCADE,
    account TEXT NOT NULL,
    reason TEXT NOT NULL DEFAULT '',
    created_at BIGINT NOT NULL,
    PRIMARY KEY (guild, account)
);
CREATE TABLE IF NOT EXISTS guild_apply (
    id TEXT PRIMARY KEY,
    guild TEXT NOT NULL REFERENCES guilds(id) ON DELETE CASCADE,
    kind TEXT NOT NULL,
    note TEXT NOT NULL DEFAULT '',
    state TEXT NOT NULL DEFAULT 'open',
    created_at BIGINT NOT NULL
);
CREATE TABLE IF NOT EXISTS net_settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
"#;

mod perm {
    pub const SEND: u64 = 1 << 1;
    pub const MANAGE_MESSAGES: u64 = 1 << 2;
    pub const MANAGE_CHANNELS: u64 = 1 << 8;
    pub const MANAGE_ROLES: u64 = 1 << 9;
    pub const KICK: u64 = 1 << 10;
    pub const BAN: u64 = 1 << 11;
    pub const MANAGE_SERVER: u64 = 1 << 12;
    pub const CREATE_INVITE: u64 = 1 << 13;
    pub const ADMIN: u64 = 1 << 15;
}

/// What a member may do in the whole server, read from the stored document.
fn rights(doc: &Value, owner: &str, who: &str) -> u64 {
    if who == owner {
        return u64::MAX;
    }
    let mine: Vec<&str> = doc["memberRoles"][who].as_array().map(|a| a.iter().filter_map(|x| x.as_str()).collect()).unwrap_or_default();
    let mut p = 0u64;
    for r in doc["roles"].as_array().into_iter().flatten() {
        let id = r["id"].as_str().unwrap_or_default();
        if id == "everyone" || mine.contains(&id) {
            p |= r["perms"].as_u64().unwrap_or(0);
        }
    }
    if p & perm::ADMIN != 0 { u64::MAX } else { p }
}

struct G {
    owner: String,
    doc: Value,
}

async fn load(db: &PgPool, id: &str) -> Option<G> {
    let r = sqlx::query("SELECT owner, doc FROM guilds WHERE id = $1").bind(id).fetch_optional(db).await.ok().flatten()?;
    Some(G { owner: r.get(0), doc: serde_json::from_str(&r.get::<String, _>(1)).unwrap_or(json!({})) })
}

async fn member(db: &PgPool, guild: &str, who: &str) -> bool {
    sqlx::query("SELECT 1 FROM guild_members WHERE guild = $1 AND account = $2").bind(guild).bind(who).fetch_optional(db).await.ok().flatten().is_some()
}

/// A member with at least one of `need`; else an error that says why.
async fn may(db: &PgPool, guild: &str, who: &str, need: u64) -> Result<G, (StatusCode, Json<Value>)> {
    let g = load(db, guild).await.ok_or_else(|| err(StatusCode::NOT_FOUND, "Diesen Server gibt es nicht mehr."))?;
    if !member(db, guild, who).await {
        return Err(err(StatusCode::FORBIDDEN, "Du bist nicht auf diesem Server."));
    }
    if need != 0 && rights(&g.doc, &g.owner, who) & need == 0 {
        return Err(err(StatusCode::FORBIDDEN, "Dafür fehlt dir das Recht auf diesem Server."));
    }
    Ok(g)
}

async fn bump(db: &PgPool, guild: &str) {
    let _ = sqlx::query("UPDATE guilds SET ver = ver + 1 WHERE id = $1").bind(guild).execute(db).await;
}

fn valid_id(s: &str) -> bool {
    (4..=64).contains(&s.len()) && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

// ------------------------------------------------------------------ voice presence

/// Who sits in which voice channel: guild -> account -> (channel, mic, last heartbeat).
static VOICE: Mutex<Option<HashMap<String, HashMap<String, (String, bool, i64)>>>> = Mutex::new(None);

/// Someone sits in a voice channel; `fresh` also takes them out of any other channel of that server.
pub fn sit(guild: &str, account: &str, channel: &str, fresh: bool) {
    let mut v = VOICE.lock().unwrap();
    let map = v.get_or_insert_with(HashMap::new);
    let g = map.entry(guild.to_string()).or_default();
    let mic = if fresh { true } else { g.get(account).map(|x| x.1).unwrap_or(true) };
    g.insert(account.to_string(), (channel.to_string(), mic, now()));
}

/// They left the channel (and are not in it from another connection).
pub fn stand(guild: &str, account: &str, channel: &str) {
    let mut v = VOICE.lock().unwrap();
    if let Some(g) = v.get_or_insert_with(HashMap::new).get_mut(guild) {
        if g.get(account).is_some_and(|x| x.0 == channel) {
            g.remove(account);
        }
    }
}

/// The voice of a server's voice channel: members only, with who sits where.
pub async fn voice_ws(State(app): State<App>, Path((gid, ch)): Path<(String, String)>, headers: HeaderMap, ws: axum::extract::ws::WebSocketUpgrade) -> axum::response::Response {
    use axum::response::IntoResponse;
    let Ok(id) = me(&app.db, &headers).await else { return StatusCode::UNAUTHORIZED.into_response() };
    if !valid_id(&gid) || !valid_id(&ch) || may(&app.db, &gid, &id, 0).await.is_err() {
        return StatusCode::FORBIDDEN.into_response();
    }
    let room = format!("v{gid}{ch}");
    let seat = super::Seat { guild: gid, channel: ch, account: id };
    ws.max_message_size(512 * 1024).on_upgrade(move |socket| super::relay(app.rooms, room, socket, Some(seat)))
}

fn voice_of(guild: &str) -> Value {
    let t = now();
    let mut v = VOICE.lock().unwrap();
    let map = v.get_or_insert_with(HashMap::new);
    let Some(g) = map.get_mut(guild) else { return json!({}) };
    g.retain(|_, (_, _, at)| t - *at < 12);
    let mut by: HashMap<String, Vec<Value>> = HashMap::new();
    for (acc, (ch, mic, _)) in g.iter() {
        by.entry(ch.clone()).or_default().push(json!({ "id": acc, "mic": mic }));
    }
    json!(by)
}

// ------------------------------------------------------------------ the network list

async fn network_mode(db: &PgPool) -> String {
    sqlx::query("SELECT value FROM net_settings WHERE key = 'network'").fetch_optional(db).await.ok().flatten().map(|r| r.get::<String, _>(0)).unwrap_or_else(|| "verified".into())
}

// ------------------------------------------------------------------ handlers

/// Your servers with what changed: structure version, newest message, voice.
pub async fn mine(State(app): State<App>, headers: HeaderMap) -> Res {
    let id = me(&app.db, &headers).await?;
    let rows = sqlx::query(
        "SELECT g.id, g.ver, g.verified, g.partner, g.listed, g.avatar_v, g.banner_v, g.owner,
            COALESCE((SELECT MAX(seq) FROM guild_msgs m WHERE m.guild = g.id), 0),
            COALESCE((SELECT array_agg(x.account) FROM guild_members x WHERE x.guild = g.id AND NOT x.has_key), '{}'),
            mm.has_key,
            COALESCE((SELECT array_agg(x.account) FROM guild_members x JOIN accounts a ON a.id = x.account WHERE x.guild = g.id AND a.last_seen > $2 - 40), '{}'),
            (SELECT COUNT(*) FROM uplinks u WHERE u.server_id = g.id)
         FROM guilds g JOIN guild_members mm ON mm.guild = g.id AND mm.account = $1",
    )
    .bind(&id)
    .bind(now())
    .fetch_all(&app.db)
    .await
    .map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "Die Server konnten nicht geladen werden."))?;
    let list: Vec<Value> = rows
        .iter()
        .map(|r| {
            let gid: String = r.get(0);
            let has_key: bool = r.get(10);
            json!({
                "id": gid, "ver": r.get::<i64, _>(1), "verified": r.get::<bool, _>(2), "partner": r.get::<bool, _>(3),
                "listed": r.get::<bool, _>(4), "avatar_v": r.get::<i64, _>(5), "banner_v": r.get::<i64, _>(6), "owner": r.get::<String, _>(7),
                "seq": r.get::<i64, _>(8),
                // members still waiting for the key; only those who hold it can hand it on
                "key_wanted": if has_key { json!(r.get::<Vec<String>, _>(9)) } else { json!([]) },
                "has_key": has_key,
                "voice": voice_of(&gid),
                "online": r.get::<Vec<String>, _>(11),
                "links": r.get::<i64, _>(12),
            })
        })
        .collect();
    Ok(Json(json!({ "guilds": list })))
}

/// The whole document, with the members as the server knows them.
pub async fn get(State(app): State<App>, headers: HeaderMap, Path(gid): Path<String>) -> Res {
    let id = me(&app.db, &headers).await?;
    let g = may(&app.db, &gid, &id, 0).await?;
    let r = sqlx::query("SELECT ver, verified, partner, listed, blurb, avatar_v, banner_v, open_key FROM guilds WHERE id = $1").bind(&gid).fetch_one(&app.db).await.map_err(|_| err(StatusCode::NOT_FOUND, "Fehlt."))?;
    let members = sqlx::query("SELECT m.account, a.username, a.display_name, a.avatar_v, a.accent, m.joined_at, a.look FROM guild_members m JOIN accounts a ON a.id = m.account WHERE m.guild = $1 ORDER BY m.joined_at")
        .bind(&gid)
        .fetch_all(&app.db)
        .await
        .unwrap_or_default();
    let people: Vec<Value> = members
        .iter()
        .map(|m| json!({ "id": m.get::<String, _>(0), "username": m.get::<String, _>(1), "name": m.get::<String, _>(2), "avatar_v": m.get::<i64, _>(3), "accent": m.get::<String, _>(4), "joined": m.get::<i64, _>(5), "look": serde_json::from_str::<Value>(&m.get::<String, _>(6)).unwrap_or(Value::Null) }))
        .collect();
    let bans = sqlx::query("SELECT b.account, COALESCE(a.display_name, ''), b.reason, b.created_at FROM guild_bans b LEFT JOIN accounts a ON a.id = b.account WHERE b.guild = $1")
        .bind(&gid)
        .fetch_all(&app.db)
        .await
        .unwrap_or_default();
    let bans: Vec<Value> = bans.iter().map(|b| json!({ "id": b.get::<String, _>(0), "name": b.get::<String, _>(1), "reason": b.get::<String, _>(2), "ts": b.get::<i64, _>(3) })).collect();
    let open_key: String = r.get(7);
    Ok(Json(json!({
        "doc": g.doc, "owner": g.owner, "ver": r.get::<i64, _>(0), "verified": r.get::<bool, _>(1), "partner": r.get::<bool, _>(2),
        "listed": r.get::<bool, _>(3), "blurb": r.get::<String, _>(4), "avatar_v": r.get::<i64, _>(5), "banner_v": r.get::<i64, _>(6),
        "members": people, "bans": bans,
        // a listed server can be joined from the network list, so its key is open
        "open_key": open_key,
    })))
}

#[derive(Deserialize)]
pub struct Put {
    doc: Value,
    #[serde(default)]
    listed: Option<bool>,
    #[serde(default)]
    blurb: Option<String>,
    #[serde(default)]
    open_key: Option<String>,
}

/// Creates a server, or stores a new version of its structure.
pub async fn put(State(app): State<App>, headers: HeaderMap, Path(gid): Path<String>, Json(b): Json<Put>) -> Res {
    let id = me(&app.db, &headers).await?;
    if !valid_id(&gid) {
        return Err(err(StatusCode::BAD_REQUEST, "Ungültige Server-ID."));
    }
    let text = b.doc.to_string();
    if text.len() > 900_000 {
        return Err(err(StatusCode::PAYLOAD_TOO_LARGE, "Der Server ist zu groß zum Speichern."));
    }
    let name: String = b.doc["name"].as_str().unwrap_or("Server").chars().take(100).collect();
    match load(&app.db, &gid).await {
        None => {
            let n: i64 = sqlx::query("SELECT COUNT(*) FROM guilds WHERE owner = $1").bind(&id).fetch_one(&app.db).await.map(|r| r.get(0)).unwrap_or(0);
            if n >= 100 {
                return Err(err(StatusCode::FORBIDDEN, "Du hast schon 100 Server."));
            }
            sqlx::query("INSERT INTO guilds (id, owner, name, doc, created_at) VALUES ($1, $2, $3, $4, $5)")
                .bind(&gid)
                .bind(&id)
                .bind(&name)
                .bind(&text)
                .bind(now())
                .execute(&app.db)
                .await
                .map_err(|_| err(StatusCode::CONFLICT, "Der Server konnte nicht angelegt werden."))?;
            let _ = sqlx::query("INSERT INTO guild_members (guild, account, joined_at, has_key) VALUES ($1, $2, $3, TRUE) ON CONFLICT DO NOTHING").bind(&gid).bind(&id).bind(now()).execute(&app.db).await;
        }
        Some(g) => {
            if !member(&app.db, &gid, &id).await || rights(&g.doc, &g.owner, &id) & (perm::MANAGE_SERVER | perm::MANAGE_ROLES | perm::MANAGE_CHANNELS) == 0 {
                return Err(err(StatusCode::FORBIDDEN, "Dafür fehlt dir das Recht auf diesem Server."));
            }
            // only the owner hands the server on
            let mut doc = b.doc.clone();
            if id != g.owner {
                doc["ownerId"] = json!(g.owner);
            }
            let new_owner = doc["ownerId"].as_str().unwrap_or(&g.owner).to_string();
            let owner = if new_owner != g.owner && member(&app.db, &gid, &new_owner).await { new_owner } else { g.owner.clone() };
            doc["ownerId"] = json!(owner);
            sqlx::query("UPDATE guilds SET doc = $2, name = $3, owner = $4, ver = ver + 1 WHERE id = $1")
                .bind(&gid)
                .bind(doc.to_string())
                .bind(&name)
                .bind(&owner)
                .execute(&app.db)
                .await
                .map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "Speichern hat nicht geklappt."))?;
        }
    }
    if let Some(l) = b.listed {
        let _ = sqlx::query("UPDATE guilds SET listed = $2 WHERE id = $1 AND owner = $3").bind(&gid).bind(l).bind(&id).execute(&app.db).await;
    }
    if let Some(t) = b.blurb {
        let t: String = t.chars().take(300).collect();
        let _ = sqlx::query("UPDATE guilds SET blurb = $2 WHERE id = $1").bind(&gid).bind(t).execute(&app.db).await;
    }
    if let Some(k) = b.open_key {
        let _ = sqlx::query("UPDATE guilds SET open_key = $2 WHERE id = $1 AND owner = $3").bind(&gid).bind(k.chars().take(64).collect::<String>()).bind(&id).execute(&app.db).await;
    }
    let ver: i64 = sqlx::query("SELECT ver FROM guilds WHERE id = $1").bind(&gid).fetch_one(&app.db).await.map(|r| r.get(0)).unwrap_or(1);
    Ok(Json(json!({ "ok": true, "ver": ver })))
}

#[derive(Deserialize)]
pub struct After {
    #[serde(default)]
    after: i64,
}

pub async fn msgs(State(app): State<App>, headers: HeaderMap, Path(gid): Path<String>, Query(q): Query<After>) -> Res {
    let id = me(&app.db, &headers).await?;
    may(&app.db, &gid, &id, 0).await?;
    // a new member starts with the last few hundred
    let rows = if q.after <= 0 {
        sqlx::query("SELECT seq, id, channel, author, body, at, kind FROM (SELECT * FROM guild_msgs WHERE guild = $1 ORDER BY seq DESC LIMIT 400) x ORDER BY seq")
            .bind(&gid)
            .fetch_all(&app.db)
            .await
    } else {
        sqlx::query("SELECT seq, id, channel, author, body, at, kind FROM guild_msgs WHERE guild = $1 AND seq > $2 ORDER BY seq LIMIT 400").bind(&gid).bind(q.after).fetch_all(&app.db).await
    }
    .unwrap_or_default();
    let list: Vec<Value> = rows
        .iter()
        .map(|r| json!({ "seq": r.get::<i64, _>(0), "id": r.get::<String, _>(1), "channel": r.get::<String, _>(2), "author": r.get::<String, _>(3), "body": r.get::<String, _>(4), "at": r.get::<i64, _>(5), "kind": r.get::<String, _>(6) }))
        .collect();
    Ok(Json(json!({ "msgs": list })))
}

#[derive(Deserialize)]
pub struct Post {
    id: String,
    channel: String,
    body: String,
    #[serde(default)]
    kind: String,
    /// for "edit", "del" and "react": the message it is about (also its author is checked)
    #[serde(default)]
    target: String,
}

/// A new message, or an edit, delete or reaction (all sealed like messages).
pub async fn post(State(app): State<App>, headers: HeaderMap, Path(gid): Path<String>, Json(b): Json<Post>) -> Res {
    let id = me(&app.db, &headers).await?;
    let g = may(&app.db, &gid, &id, 0).await?;
    if b.body.len() > 200_000 || !valid_id(&b.id) || b.channel.len() > 64 {
        return Err(err(StatusCode::BAD_REQUEST, "Die Nachricht ist zu groß."));
    }
    let kind = match b.kind.as_str() { "" | "msg" => "msg", "edit" => "edit", "del" => "del", "react" => "react", "pin" => "pin", _ => return Err(err(StatusCode::BAD_REQUEST, "Unbekannt.")) };
    let p = rights(&g.doc, &g.owner, &id);
    if kind == "msg" && p & perm::SEND == 0 {
        return Err(err(StatusCode::FORBIDDEN, "In diesem Server darfst du nicht schreiben."));
    }
    if kind == "edit" || kind == "del" {
        let author = sqlx::query("SELECT author FROM guild_msgs WHERE guild = $1 AND id = $2 AND kind = 'msg'").bind(&gid).bind(&b.target).fetch_optional(&app.db).await.ok().flatten().map(|r| r.get::<String, _>(0));
        let ok = author.as_deref() == Some(id.as_str()) || (kind == "del" && p & perm::MANAGE_MESSAGES != 0);
        if !ok {
            return Err(err(StatusCode::FORBIDDEN, "Das ist nicht deine Nachricht."));
        }
    }
    let body = if b.target.is_empty() { b.body.clone() } else { json!({ "t": b.target, "b": b.body }).to_string() };
    sqlx::query("INSERT INTO guild_msgs (id, guild, channel, author, body, at, kind) VALUES ($1, $2, $3, $4, $5, $6, $7)")
        .bind(&b.id)
        .bind(&gid)
        .bind(&b.channel)
        .bind(&id)
        .bind(body)
        .bind(now())
        .bind(kind)
        .execute(&app.db)
        .await
        .map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "Senden hat nicht geklappt."))?;
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
pub struct InviteReq {
    #[serde(default)]
    max_uses: i32,
    /// seconds, 0 = never
    #[serde(default)]
    expires_in: i64,
    #[serde(default)]
    channel: String,
}

fn code() -> String {
    const A: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let r = random_hex(8);
    r.as_bytes().chunks(2).map(|c| A[u8::from_str_radix(std::str::from_utf8(c).unwrap_or("00"), 16).unwrap_or(0) as usize % A.len()] as char).collect()
}

pub async fn invite(State(app): State<App>, headers: HeaderMap, Path(gid): Path<String>, Json(b): Json<InviteReq>) -> Res {
    let id = me(&app.db, &headers).await?;
    may(&app.db, &gid, &id, perm::CREATE_INVITE).await?;
    let c = code();
    let exp = if b.expires_in > 0 { now() + b.expires_in.min(365 * 86_400) } else { 0 };
    sqlx::query("INSERT INTO guild_invites (code, guild, by_id, channel, max_uses, expires, created_at) VALUES ($1, $2, $3, $4, $5, $6, $7)")
        .bind(&c)
        .bind(&gid)
        .bind(&id)
        .bind(&b.channel)
        .bind(b.max_uses.clamp(0, 1000))
        .bind(exp)
        .bind(now())
        .execute(&app.db)
        .await
        .map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "Der Link konnte nicht erstellt werden."))?;
    Ok(Json(json!({ "code": c, "expires": exp })))
}

pub async fn invites(State(app): State<App>, headers: HeaderMap, Path(gid): Path<String>) -> Res {
    let id = me(&app.db, &headers).await?;
    may(&app.db, &gid, &id, perm::MANAGE_SERVER).await?;
    let rows = sqlx::query("SELECT i.code, i.uses, i.max_uses, i.expires, COALESCE(a.display_name, ''), i.created_at FROM guild_invites i LEFT JOIN accounts a ON a.id = i.by_id WHERE i.guild = $1 ORDER BY i.created_at DESC")
        .bind(&gid)
        .fetch_all(&app.db)
        .await
        .unwrap_or_default();
    let list: Vec<Value> = rows.iter().map(|r| json!({ "code": r.get::<String, _>(0), "uses": r.get::<i32, _>(1), "max": r.get::<i32, _>(2), "expires": r.get::<i64, _>(3), "by": r.get::<String, _>(4), "at": r.get::<i64, _>(5) })).collect();
    Ok(Json(json!({ "invites": list })))
}

async fn resolve(db: &PgPool, c: &str) -> Option<(String, String)> {
    let c = c.trim().to_uppercase().replace('-', "");
    let r = sqlx::query("SELECT guild, uses, max_uses, expires, channel FROM guild_invites WHERE code = $1").bind(&c).fetch_optional(db).await.ok().flatten()?;
    let (uses, max, exp): (i32, i32, i64) = (r.get(1), r.get(2), r.get(3));
    if (max > 0 && uses >= max) || (exp > 0 && exp < now()) {
        return None;
    }
    Some((r.get(0), r.get(4)))
}

async fn card(db: &PgPool, gid: &str) -> Value {
    let r = sqlx::query("SELECT name, verified, partner, avatar_v, banner_v, blurb, (SELECT COUNT(*) FROM guild_members m WHERE m.guild = g.id), doc, (SELECT COUNT(*) FROM uplinks u WHERE u.server_id = g.id) FROM guilds g WHERE id = $1").bind(gid).fetch_optional(db).await.ok().flatten();
    let Some(r) = r else { return json!(null) };
    let doc: Value = serde_json::from_str(&r.get::<String, _>(7)).unwrap_or(json!({}));
    let voice = voice_of(gid);
    let online = voice.as_object().map(|o| o.values().map(|v| v.as_array().map(|a| a.len()).unwrap_or(0)).sum::<usize>()).unwrap_or(0);
    json!({
        "id": gid, "name": r.get::<String, _>(0), "verified": r.get::<bool, _>(1), "partner": r.get::<bool, _>(2),
        "avatar_v": r.get::<i64, _>(3), "banner_v": r.get::<i64, _>(4), "blurb": r.get::<String, _>(5), "members": r.get::<i64, _>(6),
        "color": doc["color"], "in_voice": online, "links": r.get::<i64, _>(8),
    })
}

/// What an invite leads to, for the preview card.
pub async fn peek(State(app): State<App>, headers: HeaderMap, Path(c): Path<String>) -> Res {
    me(&app.db, &headers).await?;
    let (gid, _) = resolve(&app.db, &c).await.ok_or_else(|| err(StatusCode::NOT_FOUND, "Diese Einladung ist abgelaufen oder ungültig."))?;
    Ok(Json(card(&app.db, &gid).await))
}

async fn join_guild(db: &PgPool, gid: &str, id: &str) -> Res {
    if sqlx::query("SELECT 1 FROM guild_bans WHERE guild = $1 AND account = $2").bind(gid).bind(id).fetch_optional(db).await.ok().flatten().is_some() {
        return Err(err(StatusCode::FORBIDDEN, "Du wurdest von diesem Server gebannt."));
    }
    let n: i64 = sqlx::query("SELECT COUNT(*) FROM guild_members WHERE account = $1").bind(id).fetch_one(db).await.map(|r| r.get(0)).unwrap_or(0);
    if n >= 200 {
        return Err(err(StatusCode::FORBIDDEN, "Du bist schon auf 200 Servern."));
    }
    let fresh = sqlx::query("INSERT INTO guild_members (guild, account, joined_at) VALUES ($1, $2, $3) ON CONFLICT DO NOTHING").bind(gid).bind(id).bind(now()).execute(db).await.map(|r| r.rows_affected() > 0).unwrap_or(false);
    if fresh {
        bump(db, gid).await;
    }
    Ok(Json(json!({ "ok": true, "guild": gid, "fresh": fresh })))
}

pub async fn join(State(app): State<App>, headers: HeaderMap, Path(c): Path<String>) -> Res {
    let id = me(&app.db, &headers).await?;
    let (gid, _) = resolve(&app.db, &c).await.ok_or_else(|| err(StatusCode::NOT_FOUND, "Diese Einladung ist abgelaufen oder ungültig."))?;
    let r = join_guild(&app.db, &gid, &id).await?;
    if r.0["fresh"].as_bool() == Some(true) {
        let _ = sqlx::query("UPDATE guild_invites SET uses = uses + 1 WHERE code = $1").bind(c.trim().to_uppercase().replace('-', "")).execute(&app.db).await;
    }
    Ok(r)
}

/// Joining a listed server straight from the network list.
pub async fn join_open(State(app): State<App>, headers: HeaderMap, Path(gid): Path<String>) -> Res {
    let id = me(&app.db, &headers).await?;
    let listed = sqlx::query("SELECT listed FROM guilds WHERE id = $1").bind(&gid).fetch_optional(&app.db).await.ok().flatten().map(|r| r.get::<bool, _>(0)).unwrap_or(false);
    if !listed {
        return Err(err(StatusCode::FORBIDDEN, "Diesem Server kann man nur mit Einladung beitreten."));
    }
    join_guild(&app.db, &gid, &id).await
}

#[derive(Deserialize)]
pub struct Act {
    action: String,
    #[serde(default)]
    target: String,
    #[serde(default)]
    reason: String,
    #[serde(default)]
    channel: String,
    #[serde(default)]
    mic: bool,
    #[serde(default)]
    note: String,
}

/// Leave, kick, ban, unban, hand on the key, voice heartbeat, apply for verification, delete.
pub async fn act(State(app): State<App>, headers: HeaderMap, Path(gid): Path<String>, Json(b): Json<Act>) -> Res {
    let id = me(&app.db, &headers).await?;
    let db = &app.db;
    match b.action.as_str() {
        "leave" => {
            let g = may(db, &gid, &id, 0).await?;
            if g.owner == id {
                return Err(err(StatusCode::FORBIDDEN, "Als Inhaber kannst du den Server nicht verlassen. Übergib ihn vorher oder lösche ihn."));
            }
            let _ = sqlx::query("DELETE FROM guild_members WHERE guild = $1 AND account = $2").bind(&gid).bind(&id).execute(db).await;
            bump(db, &gid).await;
        }
        "kick" | "ban" => {
            let need = if b.action == "kick" { perm::KICK } else { perm::BAN };
            let g = may(db, &gid, &id, need).await?;
            if b.target == g.owner || b.target == id {
                return Err(err(StatusCode::FORBIDDEN, "Das geht bei dieser Person nicht."));
            }
            let _ = sqlx::query("DELETE FROM guild_members WHERE guild = $1 AND account = $2").bind(&gid).bind(&b.target).execute(db).await;
            if b.action == "ban" {
                let _ = sqlx::query("INSERT INTO guild_bans (guild, account, reason, created_at) VALUES ($1, $2, $3, $4) ON CONFLICT DO NOTHING").bind(&gid).bind(&b.target).bind(b.reason.chars().take(300).collect::<String>()).bind(now()).execute(db).await;
            }
            bump(db, &gid).await;
        }
        "unban" => {
            may(db, &gid, &id, perm::BAN).await?;
            let _ = sqlx::query("DELETE FROM guild_bans WHERE guild = $1 AND account = $2").bind(&gid).bind(&b.target).execute(db).await;
            bump(db, &gid).await;
        }
        // "I hold the key now" (after it came by sealed mail or with the invite)
        "has-key" => {
            may(db, &gid, &id, 0).await?;
            let _ = sqlx::query("UPDATE guild_members SET has_key = TRUE WHERE guild = $1 AND account = $2").bind(&gid).bind(&id).execute(db).await;
        }
        "voice" => {
            may(db, &gid, &id, 0).await?;
            let mut v = VOICE.lock().unwrap();
            let map = v.get_or_insert_with(HashMap::new);
            let g = map.entry(gid.clone()).or_default();
            if b.channel.is_empty() {
                g.remove(&id);
            } else {
                g.insert(id.clone(), (b.channel.chars().take(64).collect(), b.mic, now()));
            }
        }
        "apply" => {
            let g = may(db, &gid, &id, perm::MANAGE_SERVER).await?;
            if g.owner != id {
                return Err(err(StatusCode::FORBIDDEN, "Nur der Inhaber kann sich bewerben."));
            }
            let kind = if b.target == "partner" { "partner" } else { "verified" };
            let open = sqlx::query("SELECT 1 FROM guild_apply WHERE guild = $1 AND kind = $2 AND state = 'open'").bind(&gid).bind(kind).fetch_optional(db).await.ok().flatten().is_some();
            if open {
                return Err(err(StatusCode::CONFLICT, "Deine Bewerbung liegt schon beim SUBNET-Team."));
            }
            let _ = sqlx::query("INSERT INTO guild_apply (id, guild, kind, note, created_at) VALUES ($1, $2, $3, $4, $5)").bind(random_hex(8)).bind(&gid).bind(kind).bind(b.note.chars().take(1000).collect::<String>()).bind(now()).execute(db).await;
        }
        "owner" => {
            let g = load(db, &gid).await.ok_or_else(|| err(StatusCode::NOT_FOUND, "Fehlt."))?;
            if g.owner != id {
                return Err(err(StatusCode::FORBIDDEN, "Nur der Inhaber kann den Server übergeben."));
            }
            let member = sqlx::query("SELECT 1 FROM guild_members WHERE guild = $1 AND account = $2").bind(&gid).bind(&b.target).fetch_optional(db).await.ok().flatten().is_some();
            if !member {
                return Err(err(StatusCode::BAD_REQUEST, "Die Person ist nicht im Server."));
            }
            let _ = sqlx::query("UPDATE guilds SET owner = $2 WHERE id = $1").bind(&gid).bind(&b.target).execute(db).await;
            bump(db, &gid).await;
        }
        "delete" => {
            let g = load(db, &gid).await.ok_or_else(|| err(StatusCode::NOT_FOUND, "Fehlt."))?;
            if g.owner != id {
                return Err(err(StatusCode::FORBIDDEN, "Nur der Inhaber kann den Server löschen."));
            }
            let _ = sqlx::query("DELETE FROM guilds WHERE id = $1").bind(&gid).execute(db).await;
        }
        _ => return Err(err(StatusCode::BAD_REQUEST, "Unbekannte Aktion.")),
    }
    Ok(Json(json!({ "ok": true })))
}

pub async fn put_picture(State(app): State<App>, headers: HeaderMap, Path((gid, kind)): Path<(String, String)>, body: axum::body::Bytes) -> Res {
    let id = me(&app.db, &headers).await?;
    may(&app.db, &gid, &id, perm::MANAGE_SERVER).await?;
    if kind != "avatar" && kind != "banner" {
        return Err(err(StatusCode::NOT_FOUND, "Gibt es nicht."));
    }
    if body.len() > 10 * 1024 * 1024 {
        return Err(err(StatusCode::PAYLOAD_TOO_LARGE, "Das Bild ist größer als 10 MB."));
    }
    let png = body.starts_with(&[0x89, b'P', b'N', b'G']);
    let gif = body.starts_with(b"GIF8");
    let jpg = body.starts_with(&[0xFF, 0xD8]);
    if kind == "banner" && !(png || gif) {
        return Err(err(StatusCode::BAD_REQUEST, "Ein Banner muss ein PNG oder GIF sein."));
    }
    if !(png || gif || jpg || body.is_empty()) {
        return Err(err(StatusCode::BAD_REQUEST, "Nur PNG, GIF oder JPG."));
    }
    let q = if kind == "avatar" { "UPDATE guilds SET avatar = $2, avatar_v = $3 WHERE id = $1" } else { "UPDATE guilds SET banner = $2, banner_v = $3 WHERE id = $1" };
    let data: Option<Vec<u8>> = if body.is_empty() { None } else { Some(body.to_vec()) };
    let v = if body.is_empty() { 0 } else { now() };
    sqlx::query(q).bind(&gid).bind(data).bind(v).execute(&app.db).await.map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "Speichern hat nicht geklappt."))?;
    bump(&app.db, &gid).await;
    Ok(Json(json!({ "ok": true, "v": v })))
}

pub async fn get_picture(State(app): State<App>, Path((gid, kind)): Path<(String, String)>) -> axum::response::Response {
    use axum::response::IntoResponse;
    let q = match kind.as_str() { "avatar" => "SELECT avatar FROM guilds WHERE id = $1", "banner" => "SELECT banner FROM guilds WHERE id = $1", _ => return StatusCode::NOT_FOUND.into_response() };
    let bytes: Option<Vec<u8>> = sqlx::query(q).bind(&gid).fetch_optional(&app.db).await.ok().flatten().and_then(|r| r.get::<Option<Vec<u8>>, _>(0));
    match bytes {
        Some(b) => {
            let ct = if b.starts_with(&[0x89, b'P']) { "image/png" } else if b.starts_with(b"GIF8") { "image/gif" } else { "image/jpeg" };
            ([(axum::http::header::CONTENT_TYPE, ct), (axum::http::header::CACHE_CONTROL, "public, max-age=31536000")], b).into_response()
        }
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

/// The SUBNET network: servers anyone can find and join.
pub async fn network(State(app): State<App>, headers: HeaderMap) -> Res {
    me(&app.db, &headers).await?;
    let mode = network_mode(&app.db).await;
    let q = if mode == "all" {
        "SELECT id FROM guilds WHERE listed ORDER BY partner DESC, verified DESC, (SELECT COUNT(*) FROM guild_members m WHERE m.guild = guilds.id) DESC LIMIT 60"
    } else {
        "SELECT id FROM guilds WHERE listed AND (verified OR partner) ORDER BY partner DESC, (SELECT COUNT(*) FROM guild_members m WHERE m.guild = guilds.id) DESC LIMIT 60"
    };
    let ids: Vec<String> = sqlx::query(q).fetch_all(&app.db).await.unwrap_or_default().iter().map(|r| r.get(0)).collect();
    let mut list = Vec::new();
    for g in ids {
        list.push(card(&app.db, &g).await);
    }
    Ok(Json(json!({ "mode": mode, "servers": list })))
}

// ------------------------------------------------------------------ the SUBNET team

/// Servers with an open application on top. With `?id=` only the server with exactly that ID.
pub async fn admin_list(State(app): State<App>, headers: HeaderMap, Query(q): Query<HashMap<String, String>>) -> Res {
    admin(&app.db, &headers).await?;
    let rows = sqlx::query(
        "SELECT g.id, g.name, g.verified, g.partner, g.listed, a.username, (SELECT COUNT(*) FROM guild_members m WHERE m.guild = g.id), g.created_at,
            COALESCE((SELECT string_agg(p.kind || ':' || p.note, '\n') FROM guild_apply p WHERE p.guild = g.id AND p.state = 'open'), '')
         FROM guilds g JOIN accounts a ON a.id = g.owner WHERE ($1 = '' OR g.id = $1) ORDER BY (SELECT COUNT(*) FROM guild_apply p WHERE p.guild = g.id AND p.state = 'open') DESC, g.created_at DESC LIMIT 300",
    )
    .bind(q.get("id").map(String::as_str).unwrap_or_default())
    .fetch_all(&app.db)
    .await
    .unwrap_or_default();
    let list: Vec<Value> = rows
        .iter()
        .map(|r| json!({ "id": r.get::<String, _>(0), "name": r.get::<String, _>(1), "verified": r.get::<bool, _>(2), "partner": r.get::<bool, _>(3), "listed": r.get::<bool, _>(4), "owner": r.get::<String, _>(5), "members": r.get::<i64, _>(6), "at": r.get::<i64, _>(7), "apply": r.get::<String, _>(8) }))
        .collect();
    Ok(Json(json!({ "guilds": list, "mode": network_mode(&app.db).await })))
}

#[derive(Deserialize)]
pub struct AdminAct {
    action: String,
    #[serde(default)]
    on: bool,
}

/// Verify, make partner, list or hide a server; the owner gets the matching badge.
pub async fn admin_act(State(app): State<App>, headers: HeaderMap, Path(gid): Path<String>, Json(b): Json<AdminAct>) -> Res {
    admin(&app.db, &headers).await?;
    let db = &app.db;
    if gid == "network" {
        let mode = if b.action == "all" { "all" } else { "verified" };
        let _ = sqlx::query("INSERT INTO net_settings (key, value) VALUES ('network', $1) ON CONFLICT (key) DO UPDATE SET value = $1").bind(mode).execute(db).await;
        return Ok(Json(json!({ "ok": true })));
    }
    let g = load(db, &gid).await.ok_or_else(|| err(StatusCode::NOT_FOUND, "Fehlt."))?;
    let (col, badge) = match b.action.as_str() { "verified" => ("verified", "verified"), "partner" => ("partner", "partner"), "listed" => ("listed", ""), _ => return Err(err(StatusCode::BAD_REQUEST, "Unbekannt.")) };
    sqlx::query(&format!("UPDATE guilds SET {col} = $2, ver = ver + 1 WHERE id = $1")).bind(&gid).bind(b.on).execute(db).await.map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "Fehler."))?;
    if !badge.is_empty() {
        let _ = sqlx::query("UPDATE guild_apply SET state = $3 WHERE guild = $1 AND kind = $2 AND state = 'open'").bind(&gid).bind(badge).bind(if b.on { "yes" } else { "no" }).execute(db).await;
        if b.on {
            let _ = sqlx::query("UPDATE accounts SET badges = CASE WHEN $2 = ANY(badges) THEN badges ELSE array_append(badges, $2) END WHERE id = $1").bind(&g.owner).bind(badge).execute(db).await;
        } else {
            // the badge stays while the owner has another such server
            let other = sqlx::query(&format!("SELECT 1 FROM guilds WHERE owner = $1 AND {col} AND id <> $2")).bind(&g.owner).bind(&gid).fetch_optional(db).await.ok().flatten().is_some();
            if !other {
                let _ = sqlx::query("UPDATE accounts SET badges = array_remove(badges, $2) WHERE id = $1").bind(&g.owner).bind(badge).execute(db).await;
            }
        }
    }
    Ok(Json(json!({ "ok": true })))
}

/// Turns down an application without changing the server.
pub async fn admin_reject(State(app): State<App>, headers: HeaderMap, Path(gid): Path<String>) -> Res {
    admin(&app.db, &headers).await?;
    let _ = sqlx::query("UPDATE guild_apply SET state = 'no' WHERE guild = $1 AND state = 'open'").bind(&gid).execute(&app.db).await;
    Ok(Json(json!({ "ok": true })))
}

