//! The chats of an account, so they are there again after signing in on any PC.
//! The key to them belongs to the account and goes to every PC that is signed in.

use argon2::{password_hash::{PasswordHash, PasswordVerifier}, Argon2};
use axum::{extract::{Query, State}, http::{HeaderMap, StatusCode}, Json};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::{PgPool, Row};

use sha2::{Digest, Sha256};

use super::{db_fail, err, me, now, App, Res};

pub const SCHEMA: &str = r#"
ALTER TABLE accounts ADD COLUMN IF NOT EXISTS history_seq BIGINT NOT NULL DEFAULT 0;
CREATE TABLE IF NOT EXISTS history_keys (
    account TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    kid TEXT NOT NULL,
    wrap TEXT NOT NULL,
    nr INT NOT NULL,
    created_at BIGINT NOT NULL,
    PRIMARY KEY (account, kid)
);
ALTER TABLE history_keys ADD COLUMN IF NOT EXISTS key TEXT NOT NULL DEFAULT '';
CREATE TABLE IF NOT EXISTS history (
    account TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    item TEXT NOT NULL,
    kid TEXT NOT NULL,
    body TEXT NOT NULL,
    size BIGINT NOT NULL,
    seq BIGINT NOT NULL,
    PRIMARY KEY (account, item)
);
CREATE INDEX IF NOT EXISTS history_seq ON history (account, seq);
"#;

/// Room for the chats of one account, pictures included.
const ROOM: i64 = 1024 * 1024 * 1024;
/// Kept free for texts, so pictures never push them out.
const TEXT_ROOM: i64 = 128 * 1024 * 1024;
/// About this much goes out in one answer.
const PAGE: i64 = 3_000_000;

#[derive(Deserialize)]
pub struct Wrap {
    kid: String,
    wrap: String,
}

impl Wrap {
    pub fn ok(&self) -> bool {
        self.kid.len() == 16 && self.kid.chars().all(|c| c.is_ascii_hexdigit()) && !self.wrap.is_empty() && self.wrap.len() <= 400 && self.wrap.is_ascii()
    }
}

pub async fn keys(State(app): State<App>, headers: HeaderMap) -> Res {
    let id = me(&app.db, &headers).await?;
    let rows = sqlx::query("SELECT kid, wrap, key FROM history_keys WHERE account = $1 ORDER BY nr").bind(&id).fetch_all(&app.db).await.map_err(db_fail)?;
    let list: Vec<Value> = rows.iter().map(|r| json!({ "kid": r.get::<String, _>(0), "wrap": r.get::<String, _>(1), "key": r.get::<String, _>(2) })).collect();
    Ok(Json(json!({ "keys": list })))
}

#[derive(Deserialize)]
pub struct NewKey {
    #[serde(flatten)]
    key: Wrap,
    password: String,
    /// How many keys the app saw, so two PCs signing in at once do not make one each.
    seen: i64,
}

#[derive(Deserialize)]
pub struct OpenKey {
    kid: String,
    key: String,
    seen: i64,
}

impl OpenKey {
    /// The name of a key is made from the key, so a wrong one never takes its place.
    fn ok(&self) -> bool {
        let mut raw = [0u8; 32];
        hex::decode_to_slice(&self.key, &mut raw).is_ok() && hex::encode(&Sha256::digest([b"subnet-kid\0".as_slice(), &raw].concat())[..8]) == self.kid
    }
}

/// Keeps a key with the account, so every PC signed in to it opens the chats without asking for anything.
pub async fn share_key(State(app): State<App>, headers: HeaderMap, Json(k): Json<OpenKey>) -> Res {
    let id = me(&app.db, &headers).await?;
    if !k.ok() {
        return Err(err(StatusCode::BAD_REQUEST, "Ungültiger Schlüssel."));
    }
    let mut tx = app.db.begin().await.map_err(db_fail)?;
    sqlx::query("SELECT id FROM accounts WHERE id = $1 FOR UPDATE").bind(&id).fetch_one(&mut *tx).await.map_err(db_fail)?;
    let done = sqlx::query("UPDATE history_keys SET key = $3 WHERE account = $1 AND kid = $2").bind(&id).bind(&k.kid).bind(&k.key).execute(&mut *tx).await.map_err(db_fail)?;
    if done.rows_affected() == 0 {
        let count: i64 = sqlx::query("SELECT COUNT(*) FROM history_keys WHERE account = $1").bind(&id).fetch_one(&mut *tx).await.map_err(db_fail)?.get(0);
        if count != k.seen || count >= 50 {
            return Err(err(StatusCode::CONFLICT, "Ein anderer PC war schneller. Versuch es noch einmal."));
        }
        sqlx::query("INSERT INTO history_keys (account, kid, wrap, key, nr, created_at) VALUES ($1, $2, '', $3, $4, $5)")
            .bind(&id).bind(&k.kid).bind(&k.key).bind(count as i32).bind(now())
            .execute(&mut *tx).await.map_err(db_fail)?;
    }
    tx.commit().await.map_err(db_fail)?;
    Ok(Json(json!({ "ok": true })))
}

/// Keeps a locked key, for versions before 0.4.60. It asks for the password, so a stolen session cannot replace one.
pub async fn put_key(State(app): State<App>, headers: HeaderMap, Json(k): Json<NewKey>) -> Res {
    let id = me(&app.db, &headers).await?;
    if !k.key.ok() {
        return Err(err(StatusCode::BAD_REQUEST, "Ungültiger Schlüssel."));
    }
    let mut tx = app.db.begin().await.map_err(db_fail)?;
    let stored: String = sqlx::query("SELECT password FROM accounts WHERE id = $1 FOR UPDATE").bind(&id).fetch_one(&mut *tx).await.map_err(db_fail)?.get(0);
    let parsed = PasswordHash::new(&stored).map_err(db_fail)?;
    Argon2::default().verify_password(k.password.as_bytes(), &parsed).map_err(|_| err(StatusCode::UNAUTHORIZED, "Das Passwort stimmt nicht."))?;
    let done = sqlx::query("UPDATE history_keys SET wrap = $3 WHERE account = $1 AND kid = $2").bind(&id).bind(&k.key.kid).bind(&k.key.wrap).execute(&mut *tx).await.map_err(db_fail)?;
    if done.rows_affected() == 0 {
        let count: i64 = sqlx::query("SELECT COUNT(*) FROM history_keys WHERE account = $1").bind(&id).fetch_one(&mut *tx).await.map_err(db_fail)?.get(0);
        if count != k.seen || count >= 50 {
            return Err(err(StatusCode::CONFLICT, "Ein anderer PC war schneller. Versuch es noch einmal."));
        }
        sqlx::query("INSERT INTO history_keys (account, kid, wrap, nr, created_at) VALUES ($1, $2, $3, $4, $5)")
            .bind(&id).bind(&k.key.kid).bind(&k.key.wrap).bind(count as i32).bind(now())
            .execute(&mut *tx).await.map_err(db_fail)?;
    }
    tx.commit().await.map_err(db_fail)?;
    Ok(Json(json!({ "ok": true })))
}

/// The keys locked with the new password, together with the change of the password.
pub async fn rewrap(tx: &mut sqlx::Transaction<'_, sqlx::Postgres>, id: &str, wraps: &[Wrap]) -> Result<(), sqlx::Error> {
    for w in wraps.iter().filter(|w| w.ok()).take(50) {
        sqlx::query("UPDATE history_keys SET wrap = $3 WHERE account = $1 AND kid = $2").bind(id).bind(&w.kid).bind(&w.wrap).execute(&mut **tx).await?;
    }
    Ok(())
}

#[derive(Deserialize)]
pub struct After {
    #[serde(default)]
    after: i64,
}

async fn page(db: &PgPool, id: &str, after: i64) -> Result<Vec<sqlx::postgres::PgRow>, sqlx::Error> {
    sqlx::query(
        "SELECT h.item, h.kid, h.body, h.seq FROM history h JOIN (
            SELECT item, SUM(size) OVER (ORDER BY seq) - size AS before FROM history WHERE account = $1 AND seq > $2 ORDER BY seq LIMIT 500
         ) p ON p.item = h.item WHERE h.account = $1 AND p.before < $3 ORDER BY h.seq",
    )
    .bind(id).bind(after).bind(PAGE).fetch_all(db).await
}

/// What changed since `after`, oldest first. An empty body means deleted.
pub async fn pull(State(app): State<App>, headers: HeaderMap, Query(q): Query<After>) -> Res {
    let id = me(&app.db, &headers).await?;
    let rows = page(&app.db, &id, q.after).await.map_err(db_fail)?;
    let list: Vec<Value> = rows.iter().map(|r| json!({ "item": r.get::<String, _>(0), "kid": r.get::<String, _>(1), "body": r.get::<String, _>(2), "seq": r.get::<i64, _>(3) })).collect();
    Ok(Json(json!({ "items": list })))
}

#[derive(Deserialize)]
pub struct Item {
    item: String,
    kid: String,
    body: String,
}

impl Item {
    fn ok(&self) -> bool {
        !self.item.is_empty() && self.item.len() <= 100 && self.item.chars().all(|c| c.is_ascii_graphic()) && self.kid.len() == 16 && self.kid.chars().all(|c| c.is_ascii_hexdigit()) && self.body.len() <= 2_000_000 && self.body.is_ascii() && !self.body.contains('\0')
    }
}

#[derive(Deserialize)]
pub struct Items {
    items: Vec<Item>,
}

/// How full the account may be after taking these.
fn room(items: &[Item]) -> i64 {
    if items.iter().all(|x| x.body.is_empty()) {
        i64::MAX
    } else if items.iter().any(|x| x.item.starts_with("p:") && !x.body.is_empty()) {
        ROOM
    } else {
        ROOM + TEXT_ROOM
    }
}

/// Takes new, changed and deleted things. `from` and `to` tell the app whether it missed something in between.
pub async fn push(State(app): State<App>, headers: HeaderMap, Json(l): Json<Items>) -> Res {
    let id = me(&app.db, &headers).await?;
    if l.items.len() > 500 || l.items.iter().any(|i| !i.ok()) {
        return Err(err(StatusCode::BAD_REQUEST, "Das kann nicht gesichert werden."));
    }
    let n = l.items.len() as i64;
    let mut tx = app.db.begin().await.map_err(db_fail)?;
    // the row stays locked until the end, so the numbers of one account never overtake each other
    let to: i64 = sqlx::query("UPDATE accounts SET history_seq = history_seq + $2 WHERE id = $1 RETURNING history_seq").bind(&id).bind(n).fetch_one(&mut *tx).await.map_err(db_fail)?.get(0);
    let from = to - n;
    for (i, x) in l.items.iter().enumerate() {
        sqlx::query("INSERT INTO history (account, item, kid, body, size, seq) VALUES ($1, $2, $3, $4, $5, $6) ON CONFLICT (account, item) DO UPDATE SET kid = EXCLUDED.kid, body = EXCLUDED.body, size = EXCLUDED.size, seq = EXCLUDED.seq")
            .bind(&id).bind(&x.item).bind(&x.kid).bind(&x.body).bind(x.body.len() as i64).bind(from + 1 + i as i64)
            .execute(&mut *tx).await.map_err(db_fail)?;
    }
    let used: i64 = sqlx::query("SELECT COALESCE(SUM(size), 0)::BIGINT FROM history WHERE account = $1").bind(&id).fetch_one(&mut *tx).await.map_err(db_fail)?.get(0);
    if used > room(&l.items) {
        return Err(err(StatusCode::PAYLOAD_TOO_LARGE, "Der Platz für deine Chats auf dem Server ist voll."));
    }
    tx.commit().await.map_err(db_fail)?;
    Ok(Json(json!({ "from": from, "to": to })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texts_fit_when_pictures_no_longer_do() {
        let item = |i: &str, b: &str| Item { item: i.into(), kid: String::new(), body: b.into() };
        assert_eq!(room(&[item("m:a", "x"), item("p:a.jpg", "x")]), ROOM);
        assert!(room(&[item("m:a", "x"), item("p:a.jpg", "")]) > ROOM);
        assert_eq!(room(&[item("p:a.jpg", "")]), i64::MAX);
    }

    #[test]
    fn only_clean_items_and_keys() {
        let item = |i: &str, k: &str, b: &str| Item { item: i.into(), kid: k.into(), body: b.into() }.ok();
        assert!(item("m:ab12", "0123456789abcdef", "abc="));
        assert!(item("m:ab12", "0123456789abcdef", ""));
        assert!(!item("m:a\0", "0123456789abcdef", ""));
        assert!(!item("m:ä", "0123456789abcdef", ""));
        assert!(!item("m:a", "xyz", ""));
        assert!(!item("m:a", "0123456789abcdef", "a\0"));
        assert!(!Wrap { kid: "0123456789abcdef".into(), wrap: String::new() }.ok());
        let open = |kid: &str, key: &str| OpenKey { kid: kid.into(), key: key.into(), seen: 0 }.ok();
        let name = hex::encode(&Sha256::digest([b"subnet-kid\0".as_slice(), &[7u8; 32]].concat())[..8]);
        assert!(open(&name, &"07".repeat(32)));
        assert!(!open(&name, &"08".repeat(32)));
        assert!(!open(&name, "07"));
    }
}
