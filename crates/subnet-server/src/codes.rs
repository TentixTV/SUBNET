//! Redeem codes in one shape, XXXX-XXXX-XXXX-XXXX, for gifts and badges.
//! The dashes are only for reading: a code typed without them is the same code.

use axum::{extract::State, http::{HeaderMap, StatusCode}, Json};
use rand::RngCore;
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::Row;

use super::{err, me, now, profile, token_hash, App, Res};

pub const SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS codes (
    code TEXT PRIMARY KEY,
    kind TEXT NOT NULL,
    value TEXT NOT NULL,
    for_account TEXT NOT NULL DEFAULT '',
    uses_left INT NOT NULL DEFAULT 1,
    expires_at BIGINT NOT NULL DEFAULT 0,
    created_at BIGINT NOT NULL
);
CREATE TABLE IF NOT EXISTS code_uses (
    code TEXT NOT NULL REFERENCES codes(code) ON DELETE CASCADE,
    account TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    used_at BIGINT NOT NULL,
    PRIMARY KEY (code, account)
);
"#;

/// No 0/O or 1/I, so nobody has to guess what they read.
const ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";

/// Letters and digits only, upper case: "abcd-efgh ijkl mnop" and "ABCDEFGHIJKLMNOP" are one code.
pub fn clean(raw: &str) -> String {
    raw.chars().filter(|c| c.is_ascii_alphanumeric()).map(|c| c.to_ascii_uppercase()).collect()
}

pub fn pretty(code: &str) -> String {
    code.as_bytes().chunks(4).map(|c| String::from_utf8_lossy(c).into_owned()).collect::<Vec<_>>().join("-")
}

fn fresh() -> String {
    let mut b = [0u8; 16];
    rand::rngs::OsRng.fill_bytes(&mut b);
    b.iter().map(|x| ALPHABET[(*x as usize) % ALPHABET.len()] as char).collect()
}

/// Admins (signed in, or with the admin token) only.
async fn is_admin(app: &App, headers: &HeaderMap) -> bool {
    let token = std::env::var("ADMIN_TOKEN").unwrap_or_default();
    let given = headers.get("authorization").and_then(|v| v.to_str().ok()).and_then(|v| v.strip_prefix("Bearer ")).unwrap_or("");
    if token.len() >= 24 && token_hash(given) == token_hash(&token) {
        return true;
    }
    let Ok(id) = me(&app.db, headers).await else { return false };
    // developers stand level with admins
    sqlx::query("SELECT admin OR 'developer' = ANY(badges) FROM accounts WHERE id = $1").bind(&id).fetch_optional(&app.db).await.ok().flatten().map(|r| r.get::<bool, _>(0)).unwrap_or(false)
}

#[derive(Deserialize)]
pub struct NewCode {
    kind: String,
    #[serde(default)]
    value: Value,
    /// SUBNET-ID or account id; empty: anyone may redeem it.
    #[serde(default)]
    account: String,
    #[serde(default)]
    uses: Option<i32>,
    #[serde(default)]
    days: Option<i64>,
}

pub async fn create(State(app): State<App>, headers: HeaderMap, Json(b): Json<NewCode>) -> Res {
    if !is_admin(&app, &headers).await {
        return Err(err(StatusCode::FORBIDDEN, "Nur für Admins."));
    }
    if !["credit", "fiber", "fiber-classic", "fiber-lifetime", "uplink", "item", "badge"].contains(&b.kind.as_str()) {
        return Err(err(StatusCode::BAD_REQUEST, "Diese Art Code gibt es nicht."));
    }
    let account: String = b.account.chars().filter(|c| c.is_ascii_hexdigit()).take(16).collect::<String>().to_lowercase();
    let uses = b.uses.unwrap_or(1).clamp(1, 100_000);
    let expires = b.days.filter(|d| *d > 0).map(|d| now() + d * 86_400).unwrap_or(0);
    for _ in 0..5 {
        let code = fresh();
        let r = sqlx::query("INSERT INTO codes (code, kind, value, for_account, uses_left, expires_at, created_at) VALUES ($1, $2, $3, $4, $5, $6, $7) ON CONFLICT DO NOTHING")
            .bind(&code).bind(&b.kind).bind(b.value.to_string()).bind(&account).bind(uses).bind(expires).bind(now())
            .execute(&app.db).await.map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "Datenbankfehler."))?;
        if r.rows_affected() == 1 {
            return Ok(Json(json!({ "code": pretty(&code) })));
        }
    }
    Err(err(StatusCode::INTERNAL_SERVER_ERROR, "Bitte nochmal versuchen."))
}

/// A fresh code for one account, made for a gift in its inventory.
pub async fn make(db: &sqlx::PgPool, kind: &str, value: &Value, account: &str) -> Option<String> {
    let owner: String = account.chars().filter(|c| c.is_ascii_hexdigit()).take(16).collect::<String>().to_lowercase();
    for _ in 0..5 {
        let code = fresh();
        let r = sqlx::query("INSERT INTO codes (code, kind, value, for_account, uses_left, expires_at, created_at) VALUES ($1, $2, $3, $4, 1, 0, $5) ON CONFLICT DO NOTHING")
            .bind(&code).bind(kind).bind(value.to_string()).bind(&owner).bind(now())
            .execute(db).await.ok()?;
        if r.rows_affected() == 1 {
            return Some(pretty(&code));
        }
    }
    None
}

#[derive(Deserialize)]
pub struct Redeem {
    code: String,
}

pub async fn redeem(State(app): State<App>, headers: HeaderMap, Json(b): Json<Redeem>) -> Res {
    let id = me(&app.db, &headers).await?;
    let code = clean(&b.code);
    if code.len() != 16 {
        return Err(err(StatusCode::BAD_REQUEST, "Codes haben 16 Zeichen: XXXX-XXXX-XXXX-XXXX."));
    }
    let fail = |_| err(StatusCode::INTERNAL_SERVER_ERROR, "Datenbankfehler.");
    let mut tx = app.db.begin().await.map_err(fail)?;
    let row = sqlx::query("SELECT kind, value, for_account, uses_left, expires_at FROM codes WHERE code = $1 FOR UPDATE")
        .bind(&code).fetch_optional(&mut *tx).await.map_err(fail)?
        .ok_or_else(|| err(StatusCode::NOT_FOUND, "Diesen Code gibt es nicht."))?;
    let (kind, value, owner, left, expires) = (row.get::<String, _>(0), row.get::<String, _>(1), row.get::<String, _>(2), row.get::<i32, _>(3), row.get::<i64, _>(4));
    if !owner.is_empty() && !id.to_lowercase().starts_with(&owner) {
        return Err(err(StatusCode::FORBIDDEN, "Dieser Code gehört zu einem anderen Konto."));
    }
    if expires > 0 && expires < now() {
        return Err(err(StatusCode::GONE, "Dieser Code ist abgelaufen."));
    }
    let used = sqlx::query("INSERT INTO code_uses (code, account, used_at) VALUES ($1, $2, $3) ON CONFLICT DO NOTHING")
        .bind(&code).bind(&id).bind(now()).execute(&mut *tx).await.map_err(fail)?;
    if used.rows_affected() == 0 {
        return Err(err(StatusCode::CONFLICT, "Diesen Code hast du schon eingelöst."));
    }
    if left <= 0 {
        return Err(err(StatusCode::GONE, "Dieser Code wurde schon eingelöst."));
    }
    sqlx::query("UPDATE codes SET uses_left = uses_left - 1 WHERE code = $1").bind(&code).execute(&mut *tx).await.map_err(fail)?;
    let value: Value = serde_json::from_str(&value).unwrap_or(Value::Null);
    if kind == "badge" {
        let badge = value["b"].as_str().unwrap_or_default().to_string();
        sqlx::query("UPDATE accounts SET badges = CASE WHEN $2 = ANY(badges) THEN badges ELSE array_append(badges, $2) END WHERE id = $1")
            .bind(&id).bind(&badge).execute(&mut *tx).await.map_err(fail)?;
    }
    if kind == "fiber-lifetime" {
        let had = sqlx::query("SELECT 'fiber-lifetime' = ANY(badges) FROM accounts WHERE id = $1").bind(&id).fetch_one(&mut *tx).await.map(|r| r.get::<bool, _>(0)).unwrap_or(true);
        if !had {
            sqlx::query("UPDATE accounts SET badges = array_append(badges, 'fiber-lifetime') WHERE id = $1").bind(&id).execute(&mut *tx).await.map_err(fail)?;
            for _ in 0..4 {
                sqlx::query("INSERT INTO uplinks (id, owner, holder, created_at) VALUES ($1, $2, $2, $3)")
                    .bind(super::random_hex(8)).bind(&id).bind(now()).execute(&mut *tx).await.map_err(fail)?;
            }
        }
    }
    tx.commit().await.map_err(fail)?;
    Ok(Json(json!({ "kind": kind, "value": value, "mark": format!("code:{code}") })))
}

/// Badges only one person has, and who that is.
pub async fn holders(State(app): State<App>, headers: HeaderMap) -> Res {
    me(&app.db, &headers).await?;
    let mut out = Vec::new();
    for badge in ["founder", "schwimmer"] {
        let ids: Vec<String> = sqlx::query("SELECT id FROM accounts WHERE $1 = ANY(badges) ORDER BY created_at LIMIT 3")
            .bind(badge).fetch_all(&app.db).await.map(|r| r.iter().map(|r| r.get::<String, _>(0)).collect()).unwrap_or_default();
        for id in ids {
            if let Some(p) = profile(&app.db, &id).await {
                out.push(json!({ "badge": badge, "account": p }));
            }
        }
    }
    // how many people have each badge
    let count = |q: &'static str, badge: &'static str| {
        let db = app.db.clone();
        async move { sqlx::query(q).bind(badge).fetch_one(&db).await.map(|r| r.get::<i64, _>(0)).unwrap_or(0) }
    };
    let mut counts = serde_json::Map::new();
    for badge in ["founder", "moderator", "supporter", "bughunter1", "bughunter2", "bughunter3", "verified", "partner", "schwimmer"] {
        counts.insert(badge.into(), json!(count("SELECT COUNT(*) FROM accounts WHERE $1 = ANY(badges)", badge).await));
    }
    counts.insert("alpha".into(), json!(count("SELECT COUNT(*) FROM accounts WHERE $1 <> ''", "alpha").await));
    counts.insert("beta".into(), json!(0));
    counts.insert(
        "fiber-lifetime".into(),
        json!(count("SELECT COUNT(*) FROM accounts a WHERE $1 = ANY(a.badges) OR EXISTS (SELECT 1 FROM grants g WHERE g.account = a.id AND g.kind = $1)", "fiber-lifetime").await),
    );
    counts.insert(
        "founder-friend".into(),
        json!(count(
            "SELECT COUNT(*) FROM accounts a WHERE $1 = ANY(a.badges) OR (NOT ('founder' = ANY(a.badges)) AND EXISTS (
                SELECT 1 FROM friends f JOIN accounts x ON x.id = CASE WHEN f.a = a.id THEN f.b ELSE f.a END
                WHERE (f.a = a.id OR f.b = a.id) AND f.state = 'friends' AND 'founder' = ANY(x.badges)))",
            "founder-friend"
        )
        .await),
    );
    Ok(Json(json!({ "holders": out, "counts": counts })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dashes_do_not_matter() {
        assert_eq!(clean("abcd-efgh-jkmn-pqrs"), clean("ABCDEFGHJKMNPQRS"));
        assert_eq!(pretty("ABCDEFGHJKMNPQRS"), "ABCD-EFGH-JKMN-PQRS");
        let c = fresh();
        assert_eq!(c.len(), 16);
        assert!(c.bytes().all(|b| ALPHABET.contains(&b)));
    }
}
