//! SUBNET server: accounts, sign-in, friends and the update folder.
//! Messages stay end-to-end encrypted on the clients; the server only
//! keeps what it needs to find people and connect them.

use std::{net::SocketAddr, time::{SystemTime, UNIX_EPOCH}};

use argon2::{password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString}, Argon2};
use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    routing::{get, post},
    Json, Router,
};
use rand::{rngs::OsRng, RngCore};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use sqlx::{postgres::PgPoolOptions, PgPool, Row};
use tower_http::{limit::RequestBodyLimitLayer, services::ServeDir};

type Res = Result<Json<Value>, (StatusCode, Json<Value>)>;

fn err(code: StatusCode, msg: &str) -> (StatusCode, Json<Value>) {
    (code, Json(json!({ "error": msg })))
}

fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

fn random_hex(n: usize) -> String {
    let mut b = vec![0u8; n];
    OsRng.fill_bytes(&mut b);
    hex::encode(b)
}

fn token_hash(t: &str) -> String {
    hex::encode(Sha256::digest(t.as_bytes()))
}

const SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS accounts (
    id TEXT PRIMARY KEY,
    username TEXT NOT NULL UNIQUE,
    display_name TEXT NOT NULL,
    email TEXT NOT NULL DEFAULT '',
    password TEXT NOT NULL,
    created_at BIGINT NOT NULL
);
CREATE TABLE IF NOT EXISTS sessions (
    token TEXT PRIMARY KEY,
    account TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    created_at BIGINT NOT NULL
);
CREATE TABLE IF NOT EXISTS friends (
    a TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    b TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    state TEXT NOT NULL,
    created_at BIGINT NOT NULL,
    PRIMARY KEY (a, b)
);
"#;

#[derive(Clone)]
struct App {
    db: PgPool,
}

fn valid_username(u: &str) -> bool {
    (3..=24).contains(&u.len()) && u.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '.' || c == '-')
}

#[derive(Deserialize)]
struct Register {
    /// The id the app already uses for this account, so its local data stays attached.
    #[serde(default)]
    id: String,
    username: String,
    display_name: String,
    #[serde(default)]
    email: String,
    password: String,
}

#[derive(Deserialize)]
struct Login {
    username: String,
    password: String,
}

#[derive(Serialize)]
struct Profile {
    id: String,
    username: String,
    display_name: String,
    created_at: i64,
}

async fn new_session(db: &PgPool, account: &str) -> Result<String, (StatusCode, Json<Value>)> {
    let token = random_hex(32);
    sqlx::query("INSERT INTO sessions (token, account, created_at) VALUES ($1, $2, $3)")
        .bind(token_hash(&token))
        .bind(account)
        .bind(now())
        .execute(db)
        .await
        .map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "Die Anmeldung konnte nicht gespeichert werden."))?;
    Ok(token)
}

async fn me(db: &PgPool, headers: &HeaderMap) -> Result<String, (StatusCode, Json<Value>)> {
    let t = headers.get("authorization").and_then(|v| v.to_str().ok()).and_then(|v| v.strip_prefix("Bearer ")).unwrap_or("");
    let row = sqlx::query("SELECT account FROM sessions WHERE token = $1").bind(token_hash(t)).fetch_optional(db).await.ok().flatten();
    row.map(|r| r.get::<String, _>(0)).ok_or_else(|| err(StatusCode::UNAUTHORIZED, "Bitte melde dich neu an."))
}

async fn profile(db: &PgPool, id: &str) -> Option<Profile> {
    let r = sqlx::query("SELECT id, username, display_name, created_at FROM accounts WHERE id = $1").bind(id).fetch_optional(db).await.ok()??;
    Some(Profile { id: r.get(0), username: r.get(1), display_name: r.get(2), created_at: r.get(3) })
}

async fn register(State(app): State<App>, Json(r): Json<Register>) -> Res {
    let username = r.username.trim().to_lowercase();
    if !valid_username(&username) {
        return Err(err(StatusCode::BAD_REQUEST, "Der Benutzername braucht 3 bis 24 Zeichen: Kleinbuchstaben, Zahlen, Punkt oder Unterstrich."));
    }
    let display = r.display_name.trim();
    if display.is_empty() || display.chars().count() > 32 {
        return Err(err(StatusCode::BAD_REQUEST, "Der Anzeigename braucht 1 bis 32 Zeichen."));
    }
    if r.password.chars().count() < 8 {
        return Err(err(StatusCode::BAD_REQUEST, "Das Passwort braucht mindestens 8 Zeichen."));
    }
    let hash = Argon2::default()
        .hash_password(r.password.as_bytes(), &SaltString::generate(&mut OsRng))
        .map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "Das Passwort konnte nicht gesichert werden."))?
        .to_string();
    let id = if r.id.len() == 32 && r.id.chars().all(|c| c.is_ascii_hexdigit()) { r.id.to_lowercase() } else { random_hex(16) };
    let res = sqlx::query("INSERT INTO accounts (id, username, display_name, email, password, created_at) VALUES ($1, $2, $3, $4, $5, $6)")
        .bind(&id)
        .bind(&username)
        .bind(display)
        .bind(r.email.trim().to_lowercase())
        .bind(hash)
        .bind(now())
        .execute(&app.db)
        .await;
    if res.is_err() {
        return Err(err(StatusCode::CONFLICT, "Diesen Benutzernamen gibt es schon."));
    }
    let token = new_session(&app.db, &id).await?;
    Ok(Json(json!({ "token": token, "account": profile(&app.db, &id).await })))
}

async fn login(State(app): State<App>, Json(l): Json<Login>) -> Res {
    let username = l.username.trim().to_lowercase();
    let row = sqlx::query("SELECT id, password FROM accounts WHERE username = $1").bind(&username).fetch_optional(&app.db).await.ok().flatten();
    let wrong = || err(StatusCode::UNAUTHORIZED, "Benutzername oder Passwort stimmt nicht.");
    let row = row.ok_or_else(wrong)?;
    let (id, stored): (String, String) = (row.get(0), row.get(1));
    let parsed = PasswordHash::new(&stored).map_err(|_| wrong())?;
    Argon2::default().verify_password(l.password.as_bytes(), &parsed).map_err(|_| wrong())?;
    let token = new_session(&app.db, &id).await?;
    Ok(Json(json!({ "token": token, "account": profile(&app.db, &id).await })))
}

async fn logout(State(app): State<App>, headers: HeaderMap) -> Res {
    let t = headers.get("authorization").and_then(|v| v.to_str().ok()).and_then(|v| v.strip_prefix("Bearer ")).unwrap_or("");
    let _ = sqlx::query("DELETE FROM sessions WHERE token = $1").bind(token_hash(t)).execute(&app.db).await;
    Ok(Json(json!({ "ok": true })))
}

async fn whoami(State(app): State<App>, headers: HeaderMap) -> Res {
    let id = me(&app.db, &headers).await?;
    Ok(Json(json!({ "account": profile(&app.db, &id).await })))
}

async fn user(State(app): State<App>, Path(username): Path<String>) -> Res {
    let row = sqlx::query("SELECT id FROM accounts WHERE username = $1").bind(username.trim().to_lowercase()).fetch_optional(&app.db).await.ok().flatten();
    let id: String = row.map(|r| r.get(0)).ok_or_else(|| err(StatusCode::NOT_FOUND, "Diesen Namen gibt es nicht."))?;
    Ok(Json(json!({ "account": profile(&app.db, &id).await })))
}

#[derive(Deserialize)]
struct FriendReq {
    username: String,
}

/// Sends a request, or accepts one that the other person already sent.
async fn friend_request(State(app): State<App>, headers: HeaderMap, Json(f): Json<FriendReq>) -> Res {
    let me_id = me(&app.db, &headers).await?;
    let row = sqlx::query("SELECT id FROM accounts WHERE username = $1").bind(f.username.trim().to_lowercase()).fetch_optional(&app.db).await.ok().flatten();
    let other: String = row.map(|r| r.get(0)).ok_or_else(|| err(StatusCode::NOT_FOUND, "Diesen Namen gibt es nicht."))?;
    if other == me_id {
        return Err(err(StatusCode::BAD_REQUEST, "Du kannst dich nicht selbst hinzufügen."));
    }
    let theirs = sqlx::query("SELECT state FROM friends WHERE a = $1 AND b = $2").bind(&other).bind(&me_id).fetch_optional(&app.db).await.ok().flatten();
    if theirs.is_some() {
        sqlx::query("UPDATE friends SET state = 'friends' WHERE a = $1 AND b = $2").bind(&other).bind(&me_id).execute(&app.db).await.ok();
        return Ok(Json(json!({ "state": "friends" })));
    }
    sqlx::query("INSERT INTO friends (a, b, state, created_at) VALUES ($1, $2, 'pending', $3) ON CONFLICT DO NOTHING")
        .bind(&me_id)
        .bind(&other)
        .bind(now())
        .execute(&app.db)
        .await
        .map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "Die Anfrage konnte nicht gespeichert werden."))?;
    Ok(Json(json!({ "state": "pending" })))
}

async fn friend_remove(State(app): State<App>, headers: HeaderMap, Path(id): Path<String>) -> Res {
    let me_id = me(&app.db, &headers).await?;
    sqlx::query("DELETE FROM friends WHERE (a = $1 AND b = $2) OR (a = $2 AND b = $1)").bind(&me_id).bind(&id).execute(&app.db).await.ok();
    Ok(Json(json!({ "ok": true })))
}

async fn friends(State(app): State<App>, headers: HeaderMap) -> Res {
    let me_id = me(&app.db, &headers).await?;
    let rows = sqlx::query("SELECT a, b, state FROM friends WHERE a = $1 OR b = $1").bind(&me_id).fetch_all(&app.db).await.unwrap_or_default();
    let mut list = Vec::new();
    for r in rows {
        let (a, b, state): (String, String, String) = (r.get(0), r.get(1), r.get(2));
        let other = if a == me_id { &b } else { &a };
        let state = match state.as_str() {
            "friends" => "friends",
            _ if a == me_id => "outgoing",
            _ => "incoming",
        };
        if let Some(p) = profile(&app.db, other).await {
            list.push(json!({ "account": p, "state": state }));
        }
    }
    Ok(Json(json!({ "friends": list })))
}

/// Puts a new SUBNET.exe or latest.json into the update folder. Needs the
/// ADMIN_TOKEN that only the team has.
async fn upload_update(Path(file): Path<String>, headers: HeaderMap, body: axum::body::Bytes) -> Res {
    let admin = std::env::var("ADMIN_TOKEN").unwrap_or_default();
    let given = headers.get("authorization").and_then(|v| v.to_str().ok()).and_then(|v| v.strip_prefix("Bearer ")).unwrap_or("");
    if admin.len() < 24 || token_hash(given) != token_hash(&admin) {
        return Err(err(StatusCode::UNAUTHORIZED, "Kein Zugriff."));
    }
    if file != "SUBNET.exe" && file != "latest.json" {
        return Err(err(StatusCode::BAD_REQUEST, "Nur SUBNET.exe und latest.json."));
    }
    let dir = std::env::var("UPDATES_DIR").unwrap_or_else(|_| "/data/updates".into());
    let tmp = format!("{dir}/.{file}.part");
    tokio::fs::write(&tmp, &body).await.map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "Speichern fehlgeschlagen."))?;
    tokio::fs::rename(&tmp, format!("{dir}/{file}")).await.map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "Speichern fehlgeschlagen."))?;
    Ok(Json(json!({ "ok": true, "size": body.len() })))
}

async fn health() -> &'static str {
    "ok"
}

#[tokio::main]
async fn main() {
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL fehlt");
    let db = PgPoolOptions::new().max_connections(10).connect(&url).await.expect("Datenbank nicht erreichbar");
    sqlx::raw_sql(SCHEMA).execute(&db).await.expect("Tabellen konnten nicht angelegt werden");
    let updates = std::env::var("UPDATES_DIR").unwrap_or_else(|_| "/data/updates".into());
    let _ = std::fs::create_dir_all(&updates);

    let app = Router::new()
        .route("/health", get(health))
        .route("/v1/register", post(register))
        .route("/v1/login", post(login))
        .route("/v1/logout", post(logout))
        .route("/v1/me", get(whoami))
        .route("/v1/users/{username}", get(user))
        .route("/v1/friends", get(friends).post(friend_request))
        .route("/v1/friends/{id}/remove", post(friend_remove))
        .layer(RequestBodyLimitLayer::new(64 * 1024))
        .with_state(App { db })
        .route("/v1/admin/updates/{file}", axum::routing::put(upload_update).layer(axum::extract::DefaultBodyLimit::max(300 * 1024 * 1024)))
        .nest_service("/updates", ServeDir::new(updates));

    let port: u16 = std::env::var("PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(8080);
    let listener = tokio::net::TcpListener::bind(SocketAddr::from(([0, 0, 0, 0], port))).await.expect("Port belegt");
    println!("SUBNET-Server läuft auf Port {port}");
    axum::serve(listener, app).with_graceful_shutdown(async { let _ = tokio::signal::ctrl_c().await; }).await.unwrap();
}
