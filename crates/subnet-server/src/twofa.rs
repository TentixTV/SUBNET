//! Two-factor sign-in with an authenticator app (TOTP, RFC 6238: SHA-1, 30 seconds,
//! 6 digits). It is off until someone links an app: "begin" hands out a secret,
//! "confirm" switches it on once a code from the app fits, "off" needs the password.

use argon2::{password_hash::{PasswordHash, PasswordVerifier}, Argon2};
use axum::{extract::State, http::{HeaderMap, StatusCode}, Json};
use hmac::{Hmac, Mac};
use rand::RngCore;
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::{PgPool, Row};

use super::{db_fail, err, me, now, random_hex, token_hash, App, Res};

pub const SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS twofa (
    account TEXT PRIMARY KEY REFERENCES accounts(id) ON DELETE CASCADE,
    secret TEXT NOT NULL,
    active BOOLEAN NOT NULL DEFAULT FALSE,
    last_step BIGINT NOT NULL DEFAULT 0,
    backup TEXT[] NOT NULL DEFAULT '{}',
    tries INT NOT NULL DEFAULT 0,
    wait_until BIGINT NOT NULL DEFAULT 0
);
"#;

const B32: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";

fn b32(data: &[u8]) -> String {
    let (mut out, mut acc, mut bits) = (String::new(), 0u32, 0);
    for b in data {
        acc = acc << 8 | *b as u32;
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            out.push(B32[(acc >> bits & 31) as usize] as char);
        }
    }
    if bits > 0 {
        out.push(B32[(acc << (5 - bits) & 31) as usize] as char);
    }
    out
}

fn unb32(s: &str) -> Vec<u8> {
    let (mut out, mut acc, mut bits) = (Vec::new(), 0u32, 0);
    for c in s.bytes() {
        let Some(v) = B32.iter().position(|x| *x == c) else { continue };
        acc = acc << 5 | v as u32;
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
        }
    }
    out
}

fn totp(key: &[u8], step: i64) -> u32 {
    let mut m = <Hmac<sha1::Sha1> as Mac>::new_from_slice(key).expect("any key length");
    m.update(&(step as u64).to_be_bytes());
    let h = m.finalize().into_bytes();
    let o = (h[19] & 15) as usize;
    (u32::from_be_bytes([h[o], h[o + 1], h[o + 2], h[o + 3]]) & 0x7fff_ffff) % 1_000_000
}

/// The step a code belongs to: now, or one step off for clocks that drift.
/// Steps up to `last` were used already and never count twice.
fn fits(secret: &str, code: &str, at: i64, last: i64) -> Option<i64> {
    let digits: String = code.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.len() != 6 {
        return None;
    }
    let want: u32 = digits.parse().ok()?;
    let key = unb32(secret);
    [0, -1, 1].into_iter().map(|d| at / 30 + d).find(|s| *s > last && totp(&key, *s) == want)
}

pub async fn is_on(db: &PgPool, id: &str) -> bool {
    sqlx::query("SELECT active FROM twofa WHERE account = $1").bind(id).fetch_optional(db).await.ok().flatten().is_some_and(|r| r.get::<bool, _>(0))
}

/// Checks the second step of a sign-in: a code from the app, or a backup code (used up).
/// Five wrong ones in a row lock it for five minutes. The app tells a missing or wrong
/// code from a wrong password by the status 428.
pub async fn check(db: &PgPool, id: &str, code: &str) -> Result<(), (StatusCode, Json<Value>)> {
    let row = sqlx::query("SELECT secret, last_step, backup, tries, wait_until FROM twofa WHERE account = $1 AND active").bind(id).fetch_optional(db).await.map_err(db_fail)?;
    let Some(r) = row else { return Ok(()) };
    if code.trim().is_empty() {
        return Err((StatusCode::PRECONDITION_REQUIRED, Json(json!({ "error": "Gib den 6-stelligen Code aus deiner Authenticator-App ein." }))));
    }
    if r.get::<i64, _>(4) > now() {
        return Err((StatusCode::PRECONDITION_REQUIRED, Json(json!({ "error": "Zu viele falsche Codes. Warte 5 Minuten und versuch es nochmal." }))));
    }
    if let Some(step) = fits(&r.get::<String, _>(0), code, now(), r.get(1)) {
        let done = sqlx::query("UPDATE twofa SET last_step = $2, tries = 0 WHERE account = $1 AND last_step < $2").bind(id).bind(step).execute(db).await.map_err(db_fail)?;
        if done.rows_affected() == 1 {
            return Ok(());
        }
    }
    let plain: String = code.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>().to_lowercase();
    if plain.len() == 10 {
        let h = token_hash(&plain);
        let used = sqlx::query("UPDATE twofa SET backup = array_remove(backup, $2), tries = 0 WHERE account = $1 AND $2 = ANY(backup)").bind(id).bind(h).execute(db).await.map_err(db_fail)?;
        if used.rows_affected() == 1 {
            return Ok(());
        }
    }
    let _ = sqlx::query("UPDATE twofa SET wait_until = CASE WHEN tries >= 4 THEN $2 ELSE wait_until END, tries = CASE WHEN tries >= 4 THEN 0 ELSE tries + 1 END WHERE account = $1").bind(id).bind(now() + 300).execute(db).await;
    Err((StatusCode::PRECONDITION_REQUIRED, Json(json!({ "error": "Der Code stimmt nicht." }))))
}

/// A fresh secret to put into the authenticator app; nothing changes until "confirm".
pub async fn begin(State(app): State<App>, headers: HeaderMap) -> Res {
    let id = me(&app.db, &headers).await?;
    if is_on(&app.db, &id).await {
        return Err(err(StatusCode::CONFLICT, "Zwei-Faktor ist schon an."));
    }
    let mut b = [0u8; 20];
    rand::rngs::OsRng.fill_bytes(&mut b);
    let secret = b32(&b);
    sqlx::query("INSERT INTO twofa (account, secret) VALUES ($1, $2) ON CONFLICT (account) DO UPDATE SET secret = $2, active = FALSE, last_step = 0, tries = 0, wait_until = 0")
        .bind(&id).bind(&secret).execute(&app.db).await.map_err(db_fail)?;
    let name: String = sqlx::query("SELECT username FROM accounts WHERE id = $1").bind(&id).fetch_one(&app.db).await.map(|r| r.get(0)).map_err(db_fail)?;
    Ok(Json(json!({ "secret": secret, "url": format!("otpauth://totp/SUBNET:{name}?secret={secret}&issuer=SUBNET") })))
}

#[derive(Deserialize)]
pub struct Confirm {
    code: String,
}

pub async fn confirm(State(app): State<App>, headers: HeaderMap, Json(c): Json<Confirm>) -> Res {
    let id = me(&app.db, &headers).await?;
    let row = sqlx::query("SELECT secret FROM twofa WHERE account = $1 AND NOT active").bind(&id).fetch_optional(&app.db).await.map_err(db_fail)?;
    let secret: String = row.map(|r| r.get(0)).ok_or_else(|| err(StatusCode::BAD_REQUEST, "Fang die Einrichtung neu an."))?;
    let step = fits(&secret, &c.code, now(), 0).ok_or_else(|| err(StatusCode::BAD_REQUEST, "Der Code stimmt nicht. Prüf, ob die Uhr auf deinem Handy richtig geht."))?;
    let codes: Vec<String> = (0..8).map(|_| random_hex(5)).collect();
    let hashes: Vec<String> = codes.iter().map(|c| token_hash(c)).collect();
    sqlx::query("UPDATE twofa SET active = TRUE, last_step = $2, backup = $3 WHERE account = $1").bind(&id).bind(step).bind(hashes).execute(&app.db).await.map_err(db_fail)?;
    let shown: Vec<String> = codes.iter().map(|c| format!("{}-{}", &c[..5], &c[5..])).collect();
    Ok(Json(json!({ "ok": true, "backup": shown })))
}

#[derive(Deserialize)]
pub struct Off {
    password: String,
    #[serde(default)]
    code: String,
}

pub async fn off(State(app): State<App>, headers: HeaderMap, Json(o): Json<Off>) -> Res {
    let id = me(&app.db, &headers).await?;
    let stored: String = sqlx::query("SELECT password FROM accounts WHERE id = $1").bind(&id).fetch_one(&app.db).await.map(|r| r.get(0)).map_err(db_fail)?;
    let parsed = PasswordHash::new(&stored).map_err(db_fail)?;
    Argon2::default().verify_password(o.password.as_bytes(), &parsed).map_err(|_| err(StatusCode::UNAUTHORIZED, "Das Passwort stimmt nicht."))?;
    check(&app.db, &id, &o.code).await?;
    sqlx::query("DELETE FROM twofa WHERE account = $1").bind(&id).execute(&app.db).await.map_err(db_fail)?;
    Ok(Json(json!({ "ok": true })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_match_the_standard() {
        // RFC 6238, appendix B, SHA-1, last six digits
        let key = b"12345678901234567890";
        assert_eq!(totp(key, 59 / 30), 287082);
        assert_eq!(totp(key, 1111111109 / 30), 81804);
        assert_eq!(totp(key, 20000000000 / 30), 353130);
        assert_eq!(unb32(&b32(key)), key);
        assert_eq!(b32(key), "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ");
    }

    #[test]
    fn a_code_counts_once() {
        let s = b32(b"12345678901234567890");
        assert_eq!(fits(&s, "287 082", 59, 0), Some(1));
        assert_eq!(fits(&s, "287082", 59, 1), None);
        assert_eq!(fits(&s, "287082", 59 + 30, 0), Some(1));
        assert_eq!(fits(&s, "287082", 59 + 90, 0), None);
    }
}
