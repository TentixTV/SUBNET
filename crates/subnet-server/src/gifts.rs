//! The gift inventory: things the team puts into someone's inventory, or into
//! everyone's at once. A SUBNET gift brings its own fresh code for that one
//! account; a gift of another brand (Steam, PlayStation, a voucher …) carries
//! the code the team typed in, with a picture if it has one.

use axum::{
    extract::{Path, State},
    http::{header, HeaderMap, StatusCode},
    response::IntoResponse,
    Json,
};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::Row;

use super::{admin, err, me, now, random_hex, App, Res};

pub const SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS gift_box (
    id TEXT PRIMARY KEY,
    account TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    brand TEXT NOT NULL DEFAULT 'subnet',
    title TEXT NOT NULL DEFAULT '',
    value TEXT NOT NULL DEFAULT '',
    code TEXT NOT NULL DEFAULT '',
    art TEXT NOT NULL DEFAULT '',
    note TEXT NOT NULL DEFAULT '',
    by_id TEXT NOT NULL DEFAULT '',
    opened BOOLEAN NOT NULL DEFAULT FALSE,
    created_at BIGINT NOT NULL
);
CREATE INDEX IF NOT EXISTS gift_box_account ON gift_box (account, created_at DESC);
CREATE TABLE IF NOT EXISTS gift_art (
    id TEXT PRIMARY KEY,
    data BYTEA NOT NULL,
    created_at BIGINT NOT NULL
);
"#;

fn clip(s: &str, n: usize) -> String {
    s.trim().chars().filter(|c| !c.is_control()).take(n).collect()
}

/// Known kinds of SUBNET gift; each gets its own fresh code.
const SUBNET_KINDS: [&str; 6] = ["credit", "fiber", "fiber-classic", "fiber-lifetime", "uplink", "item"];

#[derive(Deserialize)]
pub struct NewGift {
    /// "*" for everyone, else a username or an account id
    to: String,
    #[serde(default)]
    brand: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    value: String,
    #[serde(default)]
    code: String,
    #[serde(default)]
    art: String,
    #[serde(default)]
    note: String,
    /// for brand "subnet": what the code holds, and how much
    #[serde(default)]
    kind: String,
    #[serde(default)]
    amount: i64,
    /// only the account that got it may redeem its code; else it can be passed on
    #[serde(default)]
    bound: bool,
}

pub async fn send(State(app): State<App>, headers: HeaderMap, Json(g): Json<NewGift>) -> Res {
    let by = admin(&app.db, &headers).await?;
    let db = &app.db;
    let brand: String = clip(&g.brand, 24).to_lowercase();
    let brand = if brand.is_empty() { "subnet".to_string() } else { brand };
    let title = clip(&g.title, 80);
    let note = clip(&g.note, 300);
    let art: String = g.art.chars().filter(|c| c.is_ascii_hexdigit()).take(32).collect();
    let subnet = brand == "subnet" && g.code.trim().is_empty();
    if subnet && !SUBNET_KINDS.contains(&g.kind.as_str()) {
        return Err(err(StatusCode::BAD_REQUEST, "Wähl aus, was im SUBNET-Geschenk steckt."));
    }
    if !subnet && g.code.trim().is_empty() {
        return Err(err(StatusCode::BAD_REQUEST, "Trag den Code ein."));
    }
    if title.is_empty() {
        return Err(err(StatusCode::BAD_REQUEST, "Gib dem Geschenk einen Namen."));
    }
    let who: Vec<String> = if g.to.trim() == "*" {
        sqlx::query("SELECT id FROM accounts WHERE NOT banned").fetch_all(db).await.unwrap_or_default().iter().map(|r| r.get::<String, _>(0)).collect()
    } else {
        let to = g.to.trim().trim_start_matches('@').to_lowercase();
        sqlx::query("SELECT id FROM accounts WHERE username = $1 OR id = $1").bind(&to).fetch_all(db).await.unwrap_or_default().iter().map(|r| r.get::<String, _>(0)).collect()
    };
    if who.is_empty() {
        return Err(err(StatusCode::NOT_FOUND, "Dieses Konto gibt es nicht."));
    }
    let value = if subnet {
        match g.kind.as_str() {
            "credit" => json!({ "c": g.amount.clamp(1, 100_000) }),
            "item" => json!({ "i": clip(&g.value, 40) }),
            "fiber-lifetime" => json!({}),
            _ => json!({ "m": g.amount.clamp(1, 12) }),
        }
    } else {
        Value::Null
    };
    // what the card says about a SUBNET gift
    let months = g.amount.clamp(1, 12);
    let label = match g.kind.as_str() {
        "credit" => { let c = g.amount.clamp(1, 100_000); format!("{},{:02} €", c / 100, c % 100) }
        "fiber-lifetime" => "Fiber Lifetime".to_string(),
        "item" => clip(&g.value, 40),
        "uplink" => if months == 1 { "1 Uplink".to_string() } else { format!("{months} Uplinks") },
        k => format!("{months} {} {}", if months == 1 { "Monat" } else { "Monate" }, if k == "fiber-classic" { "Fiber Classic" } else { "Fiber" }),
    };
    let mut sent = 0;
    for account in &who {
        let code = if subnet {
            match super::codes::make(db, &g.kind, &value, if g.bound { account } else { "" }).await {
                Some(c) => c,
                None => continue,
            }
        } else {
            clip(&g.code, 120)
        };
        let shown = if subnet { label.clone() } else { clip(&g.value, 40) };
        let ok = sqlx::query("INSERT INTO gift_box (id, account, brand, title, value, code, art, note, by_id, created_at) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)")
            .bind(random_hex(8)).bind(account).bind(&brand).bind(&title).bind(shown).bind(code).bind(&art).bind(&note).bind(&by).bind(now())
            .execute(db).await.is_ok();
        if ok {
            sent += 1;
        }
    }
    let _ = sqlx::query("INSERT INTO staff_log (id, by_id, target, action, detail, created_at) VALUES ($1, $2, $3, $4, $5, $6)")
        .bind(random_hex(8)).bind(&by).bind(if who.len() == 1 { who[0].clone() } else { String::new() }).bind("gift")
        .bind(format!("{brand} {title} an {}", if g.to.trim() == "*" { format!("alle ({sent})") } else { g.to.trim().to_string() }))
        .bind(now()).execute(db).await;
    Ok(Json(json!({ "ok": true, "sent": sent })))
}

/// A picture for a gift, uploaded once and shown to everyone who got it.
pub async fn put_art(State(app): State<App>, headers: HeaderMap, body: axum::body::Bytes) -> Res {
    admin(&app.db, &headers).await?;
    let known = body.starts_with(b"\x89PNG") || body.starts_with(&[0xff, 0xd8, 0xff]) || body.starts_with(b"GIF8") || (body.len() > 12 && &body[8..12] == b"WEBP");
    if !known || body.len() > 4 * 1024 * 1024 {
        return Err(err(StatusCode::BAD_REQUEST, "Nur PNG, JPG, GIF oder WebP bis 4 MB."));
    }
    let id = random_hex(8);
    sqlx::query("INSERT INTO gift_art (id, data, created_at) VALUES ($1, $2, $3)").bind(&id).bind(body.to_vec()).bind(now())
        .execute(&app.db).await.map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "Speichern fehlgeschlagen."))?;
    Ok(Json(json!({ "id": id })))
}

pub async fn get_art(State(app): State<App>, Path(id): Path<String>) -> axum::response::Response {
    let row = sqlx::query("SELECT data FROM gift_art WHERE id = $1").bind(&id).fetch_optional(&app.db).await.ok().flatten();
    match row {
        Some(r) => {
            let data: Vec<u8> = r.get(0);
            let mime = if data.starts_with(b"\x89PNG") { "image/png" } else if data.starts_with(b"GIF8") { "image/gif" } else if data.len() > 12 && &data[8..12] == b"WEBP" { "image/webp" } else { "image/jpeg" };
            ([(header::CONTENT_TYPE, mime), (header::CACHE_CONTROL, "public, max-age=31536000")], data).into_response()
        }
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

pub async fn mine(State(app): State<App>, headers: HeaderMap) -> Res {
    let id = me(&app.db, &headers).await?;
    let rows = sqlx::query("SELECT id, brand, title, value, code, art, note, opened, created_at FROM gift_box WHERE account = $1 ORDER BY created_at DESC LIMIT 200")
        .bind(&id).fetch_all(&app.db).await.unwrap_or_default();
    let list: Vec<Value> = rows.iter().map(|r| json!({
        "id": r.get::<String, _>(0), "brand": r.get::<String, _>(1), "title": r.get::<String, _>(2), "value": r.get::<String, _>(3),
        "code": r.get::<String, _>(4), "art": r.get::<String, _>(5), "note": r.get::<String, _>(6), "opened": r.get::<bool, _>(7), "created_at": r.get::<i64, _>(8),
    })).collect();
    Ok(Json(json!({ "gifts": list })))
}

/// "open": the code was shown, "hide": it goes out of the inventory.
pub async fn act(State(app): State<App>, headers: HeaderMap, Path((gid, what)): Path<(String, String)>) -> Res {
    let id = me(&app.db, &headers).await?;
    let q = match what.as_str() {
        "open" => "UPDATE gift_box SET opened = TRUE WHERE id = $1 AND account = $2",
        "hide" => "DELETE FROM gift_box WHERE id = $1 AND account = $2",
        _ => return Err(err(StatusCode::BAD_REQUEST, "Unbekannte Aktion.")),
    };
    sqlx::query(q).bind(&gid).bind(&id).execute(&app.db).await.map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "Das hat nicht geklappt."))?;
    Ok(Json(json!({ "ok": true })))
}
