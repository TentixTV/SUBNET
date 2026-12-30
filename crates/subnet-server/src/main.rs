//! SUBNET server: accounts, sign-in, friends and the update folder.
//! Direct messages travel sealed between the clients; the server only
//! keeps what it needs to find people and connect them.

mod apply;
mod codes;
mod gifts;
mod twofa;
mod guilds;
mod history;
mod quests;
mod oauth;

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
ALTER TABLE accounts ADD COLUMN IF NOT EXISTS admin BOOLEAN NOT NULL DEFAULT FALSE;
ALTER TABLE accounts ADD COLUMN IF NOT EXISTS banned BOOLEAN NOT NULL DEFAULT FALSE;
ALTER TABLE accounts ADD COLUMN IF NOT EXISTS badges TEXT[] NOT NULL DEFAULT '{}';
ALTER TABLE accounts ADD COLUMN IF NOT EXISTS balance_cents BIGINT NOT NULL DEFAULT 0;
ALTER TABLE accounts ADD COLUMN IF NOT EXISTS shards BIGINT NOT NULL DEFAULT 0;
ALTER TABLE accounts ADD COLUMN IF NOT EXISTS shards_earned BIGINT NOT NULL DEFAULT 0;
ALTER TABLE accounts ADD COLUMN IF NOT EXISTS shards_spent BIGINT NOT NULL DEFAULT 0;
ALTER TABLE accounts ADD COLUMN IF NOT EXISTS shards_first_at BIGINT NOT NULL DEFAULT 0;
ALTER TABLE accounts ADD COLUMN IF NOT EXISTS last_seen BIGINT NOT NULL DEFAULT 0;
ALTER TABLE accounts ADD COLUMN IF NOT EXISTS presence TEXT NOT NULL DEFAULT 'online';
ALTER TABLE accounts ADD COLUMN IF NOT EXISTS moderator BOOLEAN NOT NULL DEFAULT FALSE;
ALTER TABLE accounts ADD COLUMN IF NOT EXISTS e2e_key TEXT NOT NULL DEFAULT '';
ALTER TABLE accounts ADD COLUMN IF NOT EXISTS fb_bypass BOOLEAN NOT NULL DEFAULT FALSE;
CREATE TABLE IF NOT EXISTS mail (
    id TEXT PRIMARY KEY,
    sender TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    recipient TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    payload TEXT NOT NULL,
    created_at BIGINT NOT NULL
);
CREATE INDEX IF NOT EXISTS mail_recipient ON mail (recipient, created_at);
ALTER TABLE mail ADD COLUMN IF NOT EXISTS skey TEXT NOT NULL DEFAULT '';
ALTER TABLE accounts ADD COLUMN IF NOT EXISTS phone TEXT NOT NULL DEFAULT '';
ALTER TABLE accounts ADD COLUMN IF NOT EXISTS username_changed_at BIGINT NOT NULL DEFAULT 0;
ALTER TABLE accounts ADD COLUMN IF NOT EXISTS standing INT NOT NULL DEFAULT 5;
ALTER TABLE accounts ADD COLUMN IF NOT EXISTS muted_until BIGINT NOT NULL DEFAULT 0;
CREATE TABLE IF NOT EXISTS strikes (
    id TEXT PRIMARY KEY,
    account TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    by_id TEXT NOT NULL,
    reason TEXT NOT NULL,
    weight INT NOT NULL,
    created_at BIGINT NOT NULL
);
CREATE INDEX IF NOT EXISTS strikes_account ON strikes (account);
CREATE TABLE IF NOT EXISTS staff_notes (
    id TEXT PRIMARY KEY,
    account TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    by_id TEXT NOT NULL,
    text TEXT NOT NULL,
    created_at BIGINT NOT NULL
);
CREATE TABLE IF NOT EXISTS staff_log (
    id TEXT PRIMARY KEY,
    by_id TEXT NOT NULL,
    target TEXT NOT NULL,
    action TEXT NOT NULL,
    detail TEXT NOT NULL,
    created_at BIGINT NOT NULL
);
CREATE INDEX IF NOT EXISTS staff_log_time ON staff_log (created_at DESC);
ALTER TABLE accounts ADD COLUMN IF NOT EXISTS avatar BYTEA;
ALTER TABLE accounts ADD COLUMN IF NOT EXISTS avatar_v BIGINT NOT NULL DEFAULT 0;
ALTER TABLE accounts ADD COLUMN IF NOT EXISTS banner BYTEA;
ALTER TABLE accounts ADD COLUMN IF NOT EXISTS banner_v BIGINT NOT NULL DEFAULT 0;
ALTER TABLE accounts ADD COLUMN IF NOT EXISTS accent TEXT NOT NULL DEFAULT '';
ALTER TABLE accounts ADD COLUMN IF NOT EXISTS bio TEXT NOT NULL DEFAULT '';
ALTER TABLE accounts ADD COLUMN IF NOT EXISTS board TEXT NOT NULL DEFAULT '';
ALTER TABLE accounts ADD COLUMN IF NOT EXISTS shown TEXT NOT NULL DEFAULT '';
ALTER TABLE accounts ADD COLUMN IF NOT EXISTS look TEXT NOT NULL DEFAULT '';
ALTER TABLE accounts ADD COLUMN IF NOT EXISTS banned_until BIGINT NOT NULL DEFAULT 0;
ALTER TABLE accounts ADD COLUMN IF NOT EXISTS ban_reason TEXT NOT NULL DEFAULT '';
ALTER TABLE accounts ADD COLUMN IF NOT EXISTS team_offer TEXT NOT NULL DEFAULT '';
ALTER TABLE accounts ADD COLUMN IF NOT EXISTS team_info TEXT NOT NULL DEFAULT '';
ALTER TABLE accounts ADD COLUMN IF NOT EXISTS username_locked BOOLEAN NOT NULL DEFAULT FALSE;
ALTER TABLE accounts ADD COLUMN IF NOT EXISTS dot BYTEA;
ALTER TABLE accounts ADD COLUMN IF NOT EXISTS dot_v BIGINT NOT NULL DEFAULT 0;
ALTER TABLE strikes ADD COLUMN IF NOT EXISTS until BIGINT NOT NULL DEFAULT 0;
CREATE TABLE IF NOT EXISTS reports (
    id TEXT PRIMARY KEY,
    reporter TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    target TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    reason TEXT NOT NULL,
    excerpt TEXT NOT NULL DEFAULT '',
    state TEXT NOT NULL DEFAULT 'open',
    created_at BIGINT NOT NULL,
    closed_by TEXT NOT NULL DEFAULT ''
);
CREATE TABLE IF NOT EXISTS feedback (
    id TEXT PRIMARY KEY,
    account TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    kind TEXT NOT NULL DEFAULT 'bug',
    body TEXT NOT NULL,
    video BIGINT NOT NULL DEFAULT 0,
    version TEXT NOT NULL DEFAULT '',
    state TEXT NOT NULL DEFAULT 'open',
    created_at BIGINT NOT NULL,
    closed_by TEXT NOT NULL DEFAULT ''
);
CREATE TABLE IF NOT EXISTS grants (
    id TEXT PRIMARY KEY,
    account TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    kind TEXT NOT NULL,
    months INT NOT NULL,
    created_at BIGINT NOT NULL
);
ALTER TABLE grants ADD COLUMN IF NOT EXISTS note TEXT NOT NULL DEFAULT '';
ALTER TABLE feedback ADD COLUMN IF NOT EXISTS file_name TEXT NOT NULL DEFAULT '';
CREATE TABLE IF NOT EXISTS uplinks (
    id TEXT PRIMARY KEY,
    owner TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    holder TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    server_id TEXT NOT NULL DEFAULT '',
    server_name TEXT NOT NULL DEFAULT '',
    linked_at BIGINT NOT NULL DEFAULT 0,
    created_at BIGINT NOT NULL
);
CREATE INDEX IF NOT EXISTS uplinks_holder ON uplinks (holder);
CREATE INDEX IF NOT EXISTS uplinks_server ON uplinks (server_id);
CREATE TABLE IF NOT EXISTS sessions (
    token TEXT PRIMARY KEY,
    account TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    created_at BIGINT NOT NULL
);
CREATE TABLE IF NOT EXISTS known_places (
    account TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    place TEXT NOT NULL,
    PRIMARY KEY (account, place)
);
-- accounts the founder made; the older ones are told by missing contact data and no session from the sign-up
DO $$ BEGIN
    IF NOT EXISTS (SELECT 1 FROM information_schema.columns WHERE table_schema = current_schema() AND table_name = 'accounts' AND column_name = 'made_for') THEN
        ALTER TABLE accounts ADD COLUMN made_for BOOLEAN NOT NULL DEFAULT FALSE;
        UPDATE accounts a SET made_for = TRUE WHERE (email = '' OR phone = '') AND NOT ('founder' = ANY(badges))
            AND NOT EXISTS (SELECT 1 FROM sessions s WHERE s.account = a.id AND s.created_at <= a.created_at + 5);
    END IF;
END $$;
ALTER TABLE accounts ADD COLUMN IF NOT EXISTS number BIGINT NOT NULL DEFAULT 0;
CREATE SEQUENCE IF NOT EXISTS account_number;
CREATE SEQUENCE IF NOT EXISTS made_number;
CREATE TABLE IF NOT EXISTS friends (
    a TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    b TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    state TEXT NOT NULL,
    created_at BIGINT NOT NULL,
    PRIMARY KEY (a, b)
);
"#;

/// Every account gets a number in the order they came and keeps it, also when others are deleted. Accounts the
/// founder made and the old probe accounts count on their own, below zero.
const NUMBERS: &str = r#"
WITH n AS MATERIALIZED (
    SELECT id, CASE WHEN made THEN -nextval('made_number') ELSE nextval('account_number') END AS number
    FROM (SELECT id, made_for OR username ~ '^probe[0-9]+$' AS made FROM accounts WHERE number = 0 ORDER BY created_at, id) o
)
UPDATE accounts a SET number = n.number FROM n WHERE a.id = n.id AND a.number = 0;
"#;

/// Once: the first two accounts get the first two numbers, whoever had them takes theirs.
const FIRST_NUMBERS: &str = r#"
DO $$
DECLARE r RECORD; a RECORD;
BEGIN
    IF to_regclass('first_numbers') IS NOT NULL THEN RETURN; END IF;
    CREATE TABLE first_numbers (at TIMESTAMPTZ NOT NULL DEFAULT now());
    FOR r IN SELECT * FROM (VALUES ('t3x', 1::BIGINT), ('hellokitty', 2::BIGINT)) v(name, n) LOOP
        SELECT id, number INTO a FROM accounts WHERE username = r.name;
        IF FOUND AND a.number <> r.n THEN
            PERFORM setval('account_number', GREATEST((SELECT last_value FROM account_number), 2));
            UPDATE accounts SET number = CASE WHEN a.number > 0 THEN a.number ELSE nextval('account_number') END WHERE number = r.n;
            UPDATE accounts SET number = r.n WHERE id = a.id;
        END IF;
    END LOOP;
END $$;
"#;

/// Open calls: everyone in a room hears what the others send.
type Rooms = std::sync::Arc<std::sync::Mutex<std::collections::HashMap<String, tokio::sync::broadcast::Sender<(u64, axum::extract::ws::Message)>>>>;

#[derive(Clone)]
struct App {
    db: PgPool,
    rooms: Rooms,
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
    #[serde(default)]
    phone: String,
    password: String,
    /// A brand new account, not one moving over from an older app version.
    #[serde(default)]
    fresh: bool,
}

fn valid_email(e: &str) -> bool {
    let e = e.trim();
    e.len() <= 120 && e.split_once('@').map(|(a, b)| !a.is_empty() && b.contains('.') && !b.starts_with('.') && !b.ends_with('.')).unwrap_or(false) && !e.contains(char::is_whitespace)
}

fn clean_phone(p: &str) -> Option<String> {
    let t: String = p.chars().filter(|c| !c.is_whitespace() && *c != '-' && *c != '/' && *c != '(' && *c != ')').collect();
    let digits = t.trim_start_matches('+');
    (digits.len() >= 6 && digits.len() <= 16 && digits.chars().all(|c| c.is_ascii_digit()) && (t.starts_with('+') || t.starts_with('0'))).then_some(t)
}

#[derive(Deserialize)]
struct Login {
    username: String,
    password: String,
    /// the second step, when two-factor is on
    #[serde(default)]
    code: String,
}

#[derive(Serialize)]
struct Profile {
    id: String,
    username: String,
    display_name: String,
    created_at: i64,
    avatar_v: i64,
    banner_v: i64,
    /// The status dot they drew: a strip of 16x16 frames, and its version.
    dot_v: i64,
    accent: String,
    bio: String,
    /// Badges everyone may see on the profile.
    badges: Vec<String>,
    /// Friends with the founder of SUBNET.
    founder_friend: bool,
    /// Favourite game, games in rotation, games they like.
    board: Value,
    /// Linked accounts they show on the profile.
    connections: Value,
    /// Badges the app shows for itself: signed codes (anyone can check them) and subscription steps.
    shown: Value,
    /// Banner gradient, name font, picture frame and name plate.
    look: Value,
    /// Banned right now: the profile shows the hammer.
    banned: bool,
}

/// Keeps only a second colour and three short ids, so a look can carry nothing else.
fn clean_look(v: &Value) -> Value {
    let id = |k: &str| v[k].as_str().filter(|s| s.len() <= 24 && s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')).unwrap_or("").to_string();
    let hex = |k: &str| v[k].as_str().filter(|s| s.len() == 7 && s.starts_with('#') && s[1..].chars().all(|c| c.is_ascii_hexdigit())).unwrap_or("").to_string();
    let text = |k: &str, n: usize| v[k].as_str().unwrap_or("").chars().filter(|c| !c.is_control()).take(n).collect::<String>();
    json!({ "accent2": hex("accent2"), "font": id("font"), "frame": id("frame"), "plate": id("plate"), "fx": id("fx"), "nc1": hex("nc1"), "nc2": hex("nc2"), "status": text("status", 64), "semoji": text("semoji", 40), "dname": text("dname", 32), "dfps": v["dfps"].as_i64().unwrap_or(0).clamp(0, 30) })
}

/// Usernames from ADMIN_USERS (comma separated) are admins and have the Founder badge.
async fn seed_staff(db: &PgPool) {
    let list: Vec<String> = std::env::var("ADMIN_USERS").unwrap_or_default().split(',').map(|u| u.trim().to_lowercase()).filter(|u| !u.is_empty()).collect();
    for u in list {
        let _ = sqlx::query("UPDATE accounts SET admin = TRUE, badges = CASE WHEN 'founder' = ANY(badges) THEN badges ELSE array_append(badges, 'founder') END WHERE username = $1")
            .bind(u)
            .execute(db)
            .await;
    }
}

/// Banned right now; a ban whose end has passed is lifted here.
async fn is_banned(db: &PgPool, id: &str) -> bool {
    let r = sqlx::query("SELECT banned, banned_until FROM accounts WHERE id = $1").bind(id).fetch_optional(db).await.ok().flatten();
    let Some((banned, until)) = r.map(|r| (r.get::<bool, _>(0), r.get::<i64, _>(1))) else { return false };
    if banned && until > 0 && until <= now() {
        let _ = sqlx::query("UPDATE accounts SET banned = false, banned_until = 0, ban_reason = '' WHERE id = $1").bind(id).execute(db).await;
        restand(db, id).await;
        return false;
    }
    banned
}

const BANNED: &str = "Dieses Konto ist gesperrt.";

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
    let id = me_even_banned(db, headers).await?;
    if is_banned(db, &id).await {
        return Err(err(StatusCode::FORBIDDEN, BANNED));
    }
    Ok(id)
}

/// Signed in, banned or not: a banned account still sees itself and may ask to be unbanned.
async fn me_even_banned(db: &PgPool, headers: &HeaderMap) -> Result<String, (StatusCode, Json<Value>)> {
    let t = headers.get("authorization").and_then(|v| v.to_str().ok()).and_then(|v| v.strip_prefix("Bearer ")).unwrap_or("");
    let row = sqlx::query("SELECT account FROM sessions WHERE token = $1").bind(token_hash(t)).fetch_optional(db).await.ok().flatten();
    let id = row.map(|r| r.get::<String, _>(0)).ok_or_else(|| err(StatusCode::UNAUTHORIZED, "Bitte melde dich neu an."))?;
    let _ = sqlx::query("UPDATE accounts SET last_seen = $2 WHERE id = $1").bind(&id).bind(now()).execute(db).await;
    Ok(id)
}

/// Admins and moderators: they can look people up, ban and handle reports.
async fn staff(db: &PgPool, headers: &HeaderMap) -> Result<(String, bool), (StatusCode, Json<Value>)> {
    let id = me(db, headers).await?;
    // developers stand level with admins
    let r = sqlx::query("SELECT admin OR 'developer' = ANY(badges), moderator FROM accounts WHERE id = $1").bind(&id).fetch_optional(db).await.ok().flatten();
    match r.map(|r| (r.get::<bool, _>(0), r.get::<bool, _>(1))) {
        Some((true, _)) => Ok((id, true)),
        Some((false, true)) => Ok((id, false)),
        _ => Err(err(StatusCode::FORBIDDEN, "Nur für das SUBNET-Team.")),
    }
}

/// The whole team, Supporters too: they read reports, bugs and ideas and answer them.
async fn helper(db: &PgPool, headers: &HeaderMap) -> Result<(String, bool), (StatusCode, Json<Value>)> {
    if let Ok(s) = staff(db, headers).await {
        return Ok(s);
    }
    let id = me(db, headers).await?;
    let r = sqlx::query("SELECT 'team-supporter' = ANY(badges) FROM accounts WHERE id = $1").bind(&id).fetch_optional(db).await.ok().flatten();
    match r.map(|r| r.get::<bool, _>(0)) {
        Some(true) => Ok((id, false)),
        _ => Err(err(StatusCode::FORBIDDEN, "Nur für das SUBNET-Team.")),
    }
}

async fn admin(db: &PgPool, headers: &HeaderMap) -> Result<String, (StatusCode, Json<Value>)> {
    let id = me(db, headers).await?;
    let ok = sqlx::query("SELECT admin OR 'developer' = ANY(badges) FROM accounts WHERE id = $1").bind(&id).fetch_optional(db).await.ok().flatten().map(|r| r.get::<bool, _>(0)).unwrap_or(false);
    if ok { Ok(id) } else { Err(err(StatusCode::FORBIDDEN, "Nur für Admins.")) }
}

async fn profile(db: &PgPool, id: &str) -> Option<Profile> {
    let r = sqlx::query(
        "SELECT id, username, display_name, created_at, avatar_v, banner_v, accent, bio, badges, board, shown, look,
            ('founder-friend' = ANY(badges)) OR (NOT ('founder' = ANY(badges)) AND EXISTS (
                SELECT 1 FROM friends f JOIN accounts x ON x.id = CASE WHEN f.a = accounts.id THEN f.b ELSE f.a END
                WHERE (f.a = accounts.id OR f.b = accounts.id) AND f.state = 'friends' AND 'founder' = ANY(x.badges)))
            , banned AND (banned_until = 0 OR banned_until > $2), dot_v
         FROM accounts WHERE id = $1",
    )
    .bind(id)
    .bind(now())
    .fetch_optional(db)
    .await
    .ok()??;
    Some(Profile { id: r.get(0), username: r.get(1), display_name: r.get(2), created_at: r.get(3), avatar_v: r.get(4), banner_v: r.get(5), accent: r.get(6), bio: r.get(7), badges: r.get(8), board: serde_json::from_str(&r.get::<String, _>(9)).unwrap_or(Value::Null), shown: serde_json::from_str(&r.get::<String, _>(10)).unwrap_or(Value::Null), look: serde_json::from_str(&r.get::<String, _>(11)).unwrap_or(Value::Null), founder_friend: r.get(12), banned: r.get(13), dot_v: r.get(14), connections: oauth::list(db, id, true).await })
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
    // new accounts need both; accounts moving over from an older app version fill them in later
    let moving = !r.fresh;
    if !moving && !valid_email(&r.email) {
        return Err(err(StatusCode::BAD_REQUEST, "Gib eine gültige E-Mail-Adresse an."));
    }
    let phone = clean_phone(&r.phone);
    if !moving && phone.is_none() {
        return Err(err(StatusCode::BAD_REQUEST, "Gib eine gültige Telefonnummer an, zum Beispiel +49 170 1234567."));
    }
    let hash = Argon2::default()
        .hash_password(r.password.as_bytes(), &SaltString::generate(&mut OsRng))
        .map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "Das Passwort konnte nicht gesichert werden."))?
        .to_string();
    let id = if r.id.len() == 32 && r.id.chars().all(|c| c.is_ascii_hexdigit()) { r.id.to_lowercase() } else { random_hex(16) };
    let res = sqlx::query("INSERT INTO accounts (id, username, display_name, email, password, created_at, phone) VALUES ($1, $2, $3, $4, $5, $6, $7)")
        .bind(&id)
        .bind(&username)
        .bind(display)
        .bind(r.email.trim().to_lowercase())
        .bind(hash)
        .bind(now())
        .bind(phone.unwrap_or_default())
        .execute(&app.db)
        .await;
    if res.is_err() {
        return Err(err(StatusCode::CONFLICT, "Diesen Benutzernamen gibt es schon."));
    }
    // one that fails here gets its number at the next start
    let _ = sqlx::raw_sql(NUMBERS).execute(&app.db).await;
    seed_staff(&app.db).await;
    let token = new_session(&app.db, &id).await?;
    Ok(Json(json!({ "token": token, "account": profile(&app.db, &id).await })))
}

/// Where a sign-in comes from, as a hash per account: the address itself is never stored.
/// The proxy in front adds the caller as the last entry; of IPv6 only the network counts, the rest changes daily.
fn place(headers: &HeaderMap, account: &str) -> Option<String> {
    let ip: std::net::IpAddr = headers.get("x-forwarded-for")?.to_str().ok()?.rsplit(',').next()?.trim().parse().ok()?;
    let net = match ip {
        std::net::IpAddr::V4(v) => v.to_string(),
        std::net::IpAddr::V6(v) => format!("{:x?}", &v.segments()[..4]),
    };
    Some(token_hash(&format!("{account}/{net}")))
}

async fn login(State(app): State<App>, headers: HeaderMap, Json(l): Json<Login>) -> Res {
    let username = l.username.trim().to_lowercase();
    let row = sqlx::query("SELECT id, password FROM accounts WHERE username = $1").bind(&username).fetch_optional(&app.db).await.ok().flatten();
    let wrong = || err(StatusCode::UNAUTHORIZED, "Benutzername oder Passwort stimmt nicht.");
    let row = row.ok_or_else(wrong)?;
    let (id, stored): (String, String) = (row.get(0), row.get(1));
    let parsed = PasswordHash::new(&stored).map_err(|_| wrong())?;
    Argon2::default().verify_password(l.password.as_bytes(), &parsed).map_err(|_| wrong())?;
    twofa::check(&app.db, &id, &l.code).await?;
    let token = new_session(&app.db, &id).await?;
    // accounts the founder made see the welcome film once at every new place
    let film = match place(&headers, &id) {
        Some(p) => sqlx::query("INSERT INTO known_places (account, place) SELECT id, $2 FROM accounts WHERE id = $1 AND made_for ON CONFLICT DO NOTHING")
            .bind(&id).bind(p).execute(&app.db).await.is_ok_and(|r| r.rows_affected() == 1),
        None => false,
    };
    Ok(Json(json!({ "token": token, "account": profile(&app.db, &id).await, "film": film })))
}

#[derive(Deserialize)]
struct Appeal {
    text: String,
}

/// A banned account asks to be unbanned; the team sees it with the reports.
async fn appeal(State(app): State<App>, headers: HeaderMap, Json(a): Json<Appeal>) -> Res {
    let id = me_even_banned(&app.db, &headers).await?;
    if !is_banned(&app.db, &id).await {
        return Err(err(StatusCode::BAD_REQUEST, "Dein Konto ist nicht gesperrt."));
    }
    let text: String = a.text.trim().chars().take(1500).collect();
    if text.chars().count() < 20 {
        return Err(err(StatusCode::BAD_REQUEST, "Schreib in ein paar Sätzen, warum du entsperrt werden möchtest."));
    }
    let open = sqlx::query("SELECT 1 FROM reports WHERE target = $1 AND reporter = $1 AND state = 'open' AND reason LIKE 'Entbannungsantrag%'").bind(&id).fetch_optional(&app.db).await.ok().flatten().is_some();
    if open {
        return Err(err(StatusCode::CONFLICT, "Dein Antrag liegt schon beim Team."));
    }
    sqlx::query("INSERT INTO reports (id, reporter, target, reason, excerpt, created_at) VALUES ($1, $2, $2, $3, '', $4)")
        .bind(random_hex(8)).bind(&id).bind(format!("Entbannungsantrag: {text}")).bind(now())
        .execute(&app.db).await.map_err(db_fail)?;
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
struct TeamAnswer {
    accept: bool,
    #[serde(default)]
    full_name: String,
    #[serde(default)]
    birthday: String,
    #[serde(default)]
    location: String,
    #[serde(default)]
    why: String,
}

/// Yes or no to a team rank the team offered; a yes needs who you really are.
async fn team_answer(State(app): State<App>, headers: HeaderMap, Json(t): Json<TeamAnswer>) -> Res {
    let id = me(&app.db, &headers).await?;
    let offer: String = sqlx::query("SELECT team_offer FROM accounts WHERE id = $1").bind(&id).fetch_one(&app.db).await.map(|r| r.get(0)).map_err(db_fail)?;
    if offer.is_empty() {
        return Err(err(StatusCode::BAD_REQUEST, "Für dich liegt kein Angebot vor."));
    }
    if !t.accept {
        sqlx::query("UPDATE accounts SET team_offer = '' WHERE id = $1").bind(&id).execute(&app.db).await.map_err(db_fail)?;
        return Ok(Json(json!({ "ok": true })));
    }
    let clip = |s: &str, n: usize| s.trim().chars().take(n).collect::<String>();
    let (name, birthday, location, why) = (clip(&t.full_name, 80), clip(&t.birthday, 20), clip(&t.location, 80), clip(&t.why, 800));
    if name.split_whitespace().count() < 2 || birthday.is_empty() || location.is_empty() {
        return Err(err(StatusCode::BAD_REQUEST, "Bitte gib deinen vollen Namen, dein Geburtsdatum und deinen Wohnort an."));
    }
    let info = json!({ "full_name": name, "birthday": birthday, "location": location, "why": why, "at": now() }).to_string();
    give_rank(&app.db, &id, &offer).await.map_err(db_fail)?;
    sqlx::query("UPDATE accounts SET team_info = $2 WHERE id = $1").bind(&id).bind(info).execute(&app.db).await.map_err(db_fail)?;
    Ok(Json(json!({ "ok": true })))
}

async fn logout(State(app): State<App>, headers: HeaderMap) -> Res {
    let t = headers.get("authorization").and_then(|v| v.to_str().ok()).and_then(|v| v.strip_prefix("Bearer ")).unwrap_or("");
    let _ = sqlx::query("DELETE FROM sessions WHERE token = $1").bind(token_hash(t)).execute(&app.db).await;
    Ok(Json(json!({ "ok": true })))
}

async fn whoami(State(app): State<App>, headers: HeaderMap) -> Res {
    let id = me_even_banned(&app.db, &headers).await?;
    let banned = is_banned(&app.db, &id).await;
    let b = sqlx::query("SELECT banned_until, ban_reason, team_offer FROM accounts WHERE id = $1").bind(&id).fetch_optional(&app.db).await.ok().flatten();
    let (banned_until, ban_reason, team_offer): (i64, String, String) = b.map(|r| (r.get(0), r.get(1), r.get(2))).unwrap_or_default();
    let r = sqlx::query("SELECT admin, badges, moderator, number FROM accounts WHERE id = $1").bind(&id).fetch_one(&app.db).await.map_err(|_| err(StatusCode::NOT_FOUND, "Konto fehlt."))?;
    let grants = sqlx::query("SELECT id, kind, months, note FROM grants WHERE account = $1 ORDER BY created_at").bind(&id).fetch_all(&app.db).await.unwrap_or_default();
    let badges: Vec<String> = r.get(1);
    let lifetime_fiber = has_lifetime(&badges) || grants.iter().any(|g| g.get::<String, _>(1) == "fiber-lifetime");
    let lifetime_uplinks: i64 = sqlx::query("SELECT COUNT(*) FROM uplinks WHERE holder = $1").bind(&id).fetch_one(&app.db).await.map(|r| r.get::<i64, _>(0)).unwrap_or(0);
    let sh = sqlx::query("SELECT shards, shards_earned, shards_spent, shards_first_at FROM accounts WHERE id = $1").bind(&id).fetch_one(&app.db).await.ok();
    let (shards, shards_earned, shards_spent, shards_first_at): (i64, i64, i64, i64) = sh.map(|r| (r.get(0), r.get(1), r.get(2), r.get(3))).unwrap_or_default();
    let contact = sqlx::query("SELECT email, phone, username_changed_at, username_locked FROM accounts WHERE id = $1").bind(&id).fetch_optional(&app.db).await.ok().flatten();
    let (email, phone, renamed, name_locked): (String, String, i64, bool) = contact.map(|c| (c.get(0), c.get(1), c.get(2), c.get(3))).unwrap_or_default();
    let username_next = if renamed > 0 { renamed + 360 * 86_400 } else { 0 };
    let st = sqlx::query("SELECT standing, muted_until FROM accounts WHERE id = $1").bind(&id).fetch_one(&app.db).await.ok();
    let (standing, muted_until): (i32, i64) = st.map(|r| (r.get(0), r.get(1))).unwrap_or((5, 0));
    // ended warnings are gone for you; when one ends only the team knows
    let strikes = sqlx::query("SELECT reason, weight, created_at FROM strikes WHERE account = $1 AND (until = 0 OR until > $2) ORDER BY created_at DESC").bind(&id).bind(now()).fetch_all(&app.db).await.unwrap_or_default();
    let strikes: Vec<Value> = strikes.iter().map(|s| json!({ "reason": s.get::<String, _>(0), "weight": s.get::<i32, _>(1), "at": s.get::<i64, _>(2) })).collect();
    let grants: Vec<Value> = grants.iter().map(|g| json!({ "id": g.get::<String, _>(0), "kind": g.get::<String, _>(1), "months": g.get::<i32, _>(2), "note": g.get::<String, _>(3) })).collect();
    Ok(Json(json!({ "account": profile(&app.db, &id).await, "admin": r.get::<bool, _>(0), "moderator": r.get::<bool, _>(2), "number": r.get::<i64, _>(3), "badges": badges, "grants": grants, "bugs": bug_count(&app.db, &id).await, "ideas": idea_count(&app.db, &id).await, "lifetime_fiber": lifetime_fiber, "lifetime_uplinks": lifetime_uplinks, "shards": shards, "shards_earned": shards_earned, "shards_spent": shards_spent, "shards_first_at": shards_first_at, "email": email, "phone": phone, "username_next": username_next, "username_locked": name_locked, "twofa": twofa::is_on(&app.db, &id).await, "now": now(), "standing": standing, "muted_until": muted_until, "strikes": strikes, "banned": banned, "banned_until": if banned { banned_until } else { 0 }, "ban_reason": if banned { ban_reason } else { String::new() }, "team_offer": team_offer })))
}

#[derive(Deserialize)]
struct StateReport {
    balance_cents: i64,
}

/// The app tells the server its balance, so the admin overview can show it.
async fn report_state(State(app): State<App>, headers: HeaderMap, Json(s): Json<StateReport>) -> Res {
    let id = me(&app.db, &headers).await?;
    let _ = sqlx::query("UPDATE accounts SET balance_cents = $2 WHERE id = $1").bind(&id).bind(s.balance_cents.clamp(0, 100_000_000)).execute(&app.db).await;
    Ok(Json(json!({ "ok": true })))
}

/// Fiber Lifetime comes from the team, a code or a gift; the badge is there in every case.
fn has_lifetime(badges: &[String]) -> bool {
    badges.iter().any(|b| b == "fiber-lifetime")
}

async fn admin_users(State(app): State<App>, headers: HeaderMap) -> Res {
    staff(&app.db, &headers).await?;
    let rows = sqlx::query("SELECT id, username, display_name, email, created_at, admin, banned, badges, balance_cents, last_seen, moderator, phone, standing, muted_until, shards, number FROM accounts ORDER BY created_at DESC LIMIT 1000")
        .fetch_all(&app.db)
        .await
        .unwrap_or_default();
    let mut users = Vec::new();
    for r in rows {
        let id: String = r.get(0);
        let fiber = sqlx::query("SELECT kind, COALESCE(SUM(months), 0)::INT FROM grants WHERE account = $1 AND kind IN ('fiber', 'fiber-lifetime') GROUP BY kind").bind(&id).fetch_all(&app.db).await.unwrap_or_default();
        let lifetime = has_lifetime(&r.get::<Vec<String>, _>(7)) || fiber.iter().any(|f| f.get::<String, _>(0) == "fiber-lifetime");
        let months: i32 = fiber.iter().filter(|f| f.get::<String, _>(0) == "fiber").map(|f| f.get::<i32, _>(1)).sum();
        let uplinks: i64 = sqlx::query("SELECT COUNT(*) FROM uplinks WHERE owner = $1").bind(&id).fetch_one(&app.db).await.map(|r| r.get::<i64, _>(0)).unwrap_or(0);
        let strikes = sqlx::query("SELECT id, reason, weight, created_at, until FROM strikes WHERE account = $1 ORDER BY created_at DESC").bind(&id).fetch_all(&app.db).await.unwrap_or_default();
        let strikes: Vec<Value> = strikes.iter().map(|s| json!({ "id": s.get::<String, _>(0), "reason": s.get::<String, _>(1), "weight": s.get::<i32, _>(2), "at": s.get::<i64, _>(3), "until": s.get::<i64, _>(4) })).collect();
        let t = sqlx::query("SELECT team_offer, team_info, banned_until, ban_reason, fb_bypass, bio, accent, avatar_v, banner_v, username_changed_at, username_locked FROM accounts WHERE id = $1").bind(&id).fetch_one(&app.db).await.ok();
        let (renamed, name_locked): (i64, bool) = t.as_ref().map(|r| (r.get(9), r.get(10))).unwrap_or_default();
        let twofa = twofa::is_on(&app.db, &id).await;
        let (team_offer, team_info, banned_until, ban_reason, fb_bypass): (String, String, i64, String, bool) = t.as_ref().map(|r| (r.get(0), r.get(1), r.get(2), r.get(3), r.get(4))).unwrap_or_default();
        let (bio, accent, avatar_v, banner_v): (String, String, i64, i64) = t.map(|r| (r.get(5), r.get(6), r.get(7), r.get(8))).unwrap_or_default();
        let ideas: i64 = sqlx::query("SELECT COUNT(*) FROM feedback WHERE account = $1 AND kind = 'idea' AND state = 'accepted'").bind(&id).fetch_one(&app.db).await.map(|r| r.get(0)).unwrap_or(0);
        let notes = sqlx::query("SELECT n.text, n.created_at, COALESCE(a.username, '') FROM staff_notes n LEFT JOIN accounts a ON a.id = n.by_id WHERE n.account = $1 ORDER BY n.created_at DESC LIMIT 20").bind(&id).fetch_all(&app.db).await.unwrap_or_default();
        let notes: Vec<Value> = notes.iter().map(|n| json!({ "text": n.get::<String, _>(0), "at": n.get::<i64, _>(1), "by": n.get::<String, _>(2) })).collect();
        users.push(json!({
            "id": id, "username": r.get::<String, _>(1), "display_name": r.get::<String, _>(2), "email": r.get::<String, _>(3),
            "created_at": r.get::<i64, _>(4), "admin": r.get::<bool, _>(5), "banned": r.get::<bool, _>(6), "badges": r.get::<Vec<String>, _>(7),
            "balance_cents": r.get::<i64, _>(8), "last_seen": r.get::<i64, _>(9), "moderator": r.get::<bool, _>(10), "fiber_lifetime": lifetime, "fiber_months": months, "uplinks_lifetime": uplinks, "phone": r.get::<String, _>(11),
            "standing": r.get::<i32, _>(12), "muted_until": r.get::<i64, _>(13), "shards": r.get::<i64, _>(14), "number": r.get::<i64, _>(15), "strikes": strikes, "notes": notes,
            "team_offer": team_offer, "team_info": serde_json::from_str::<Value>(&team_info).unwrap_or(Value::Null), "banned_until": banned_until, "ban_reason": ban_reason,
            "fb_bypass": fb_bypass, "ideas": ideas, "bio": bio, "accent": accent, "avatar_v": avatar_v, "banner_v": banner_v,
            "username_next": if renamed > 0 { renamed + 360 * 86_400 } else { 0 }, "username_locked": name_locked, "twofa": twofa,
        }));
    }
    Ok(Json(json!({ "users": users })))
}

#[derive(Deserialize)]
struct AdminAction {
    action: String,
    #[serde(default)]
    badge: String,
    #[serde(default)]
    months: i32,
    /// reason, note, new password or new username, depending on the action
    #[serde(default)]
    text: String,
    /// how long a warning or ban lasts; 0 for always
    #[serde(default)]
    days: i32,
    /// a length typed in by hand, in minutes; beats days and months
    #[serde(default)]
    mins: i64,
}

impl AdminAction {
    /// When a ban or warning ends, 0 for never.
    fn until(&self) -> i64 {
        const MAX: i64 = 3650 * 86_400;
        if self.mins > 0 { now() + self.mins.min(MAX / 60) * 60 } else if self.days > 0 { now() + (self.days as i64 * 86_400).min(MAX) } else { 0 }
    }
}

/// What moderators may do; everything else is for admins.
const MOD_ACTIONS: [&str; 7] = ["ban", "unban", "warn", "pardon", "mute", "unmute", "note"];

/// Recomputes the account standing from its strikes: 5 all good, 1 banned.
async fn restand(db: &PgPool, id: &str) {
    let w: i64 = sqlx::query("SELECT COALESCE(SUM(weight), 0)::BIGINT FROM strikes WHERE account = $1 AND (until = 0 OR until > $2)").bind(id).bind(now()).fetch_one(db).await.map(|r| r.get(0)).unwrap_or(0);
    let banned = sqlx::query("SELECT banned FROM accounts WHERE id = $1").bind(id).fetch_optional(db).await.ok().flatten().is_some_and(|r| r.get::<bool, _>(0));
    let standing = if banned { 1 } else { (5 - w).clamp(2, 5) as i32 };
    let _ = sqlx::query("UPDATE accounts SET standing = $2 WHERE id = $1").bind(id).bind(standing).execute(db).await;
}

const GRANTABLE: [&str; 20] = ["founder", "moderator", "supporter", "developer", "team-supporter", "creator", "admin", "bughunter1", "bughunter2", "bughunter3", "verified", "partner", "schwimmer", "fiber-lifetime", "alpha", "founder-friend", "distributor", "distributor2", "distributor3", "distributor4"];

const FOUNDER_ONLY: &str = "Das Konto des Founders ändert nur der Founder.";

async fn admin_act(State(app): State<App>, headers: HeaderMap, Path(id): Path<String>, Json(a): Json<AdminAction>) -> Res {
    let (by, is_admin) = staff(&app.db, &headers).await?;
    let db = &app.db;
    if !is_admin && !MOD_ACTIONS.contains(&a.action.as_str()) {
        return Err(err(StatusCode::FORBIDDEN, "Nur für Admins."));
    }
    if a.text.chars().count() > 500 {
        return Err(err(StatusCode::BAD_REQUEST, "Der Text ist zu lang."));
    }
    if !is_admin {
        let target_staff = sqlx::query("SELECT admin OR moderator OR badges && ARRAY['developer', 'team-supporter', 'founder'] FROM accounts WHERE id = $1").bind(&id).fetch_optional(db).await.ok().flatten().map(|r| r.get::<bool, _>(0)).unwrap_or(false);
        if target_staff {
            return Err(err(StatusCode::FORBIDDEN, "Moderatoren können kein Team-Konto sperren."));
        }
    }
    if id != by && a.action != "note" && is_founder(db, &id).await {
        return Err(err(StatusCode::FORBIDDEN, FOUNDER_ONLY));
    }
    let _ = sqlx::query("INSERT INTO staff_log (id, by_id, target, action, detail, created_at) VALUES ($1, $2, $3, $4, $5, $6)")
        .bind(random_hex(8)).bind(&by).bind(&id).bind(&a.action)
        .bind(if a.action == "set_password" { String::new() } else { format!("{} {} {}", a.badge, if a.months != 0 { a.months.to_string() } else { String::new() }, a.text).trim().to_string() })
        .bind(now()).execute(db).await;
    let fail = |_| err(StatusCode::INTERNAL_SERVER_ERROR, "Das hat nicht geklappt.");
    match a.action.as_str() {
        "ban" | "unban" => {
            if id == by {
                return Err(err(StatusCode::BAD_REQUEST, "Du kannst dich nicht selbst sperren."));
            }
            // a banned account stays signed in: it sees the ban and may ask to be unbanned
            let until = if a.action == "ban" { a.until() } else { 0 };
            let reason = if a.action == "ban" { a.text.trim().to_string() } else { String::new() };
            sqlx::query("UPDATE accounts SET banned = $2, banned_until = $3, ban_reason = $4 WHERE id = $1").bind(&id).bind(a.action == "ban").bind(until).bind(reason).execute(db).await.map_err(fail)?;
            restand(db, &id).await;
        }
        "warn" => {
            if id == by {
                return Err(err(StatusCode::BAD_REQUEST, "Du kannst dich nicht selbst verwarnen."));
            }
            if a.text.trim().is_empty() {
                return Err(err(StatusCode::BAD_REQUEST, "Schreib einen Grund für die Verwarnung."));
            }
            let until = a.until();
            sqlx::query("INSERT INTO strikes (id, account, by_id, reason, weight, created_at, until) VALUES ($1, $2, $3, $4, $5, $6, $7)")
                .bind(random_hex(8)).bind(&id).bind(&by).bind(a.text.trim()).bind(a.months.clamp(1, 2)).bind(now()).bind(until)
                .execute(db).await.map_err(fail)?;
            restand(db, &id).await;
        }
        "pardon" => {
            // the newest strike, or the one named in text
            if a.text.is_empty() {
                sqlx::query("DELETE FROM strikes WHERE id = (SELECT id FROM strikes WHERE account = $1 ORDER BY created_at DESC LIMIT 1)").bind(&id).execute(db).await.map_err(fail)?;
            } else {
                sqlx::query("DELETE FROM strikes WHERE account = $1 AND id = $2").bind(&id).bind(&a.text).execute(db).await.map_err(fail)?;
            }
            restand(db, &id).await;
        }
        "mute" => {
            if id == by {
                return Err(err(StatusCode::BAD_REQUEST, "Du kannst dich nicht selbst stummschalten."));
            }
            let secs = if a.mins > 0 { a.mins.min(3650 * 1440) * 60 } else { a.months.clamp(1, 24 * 28) as i64 * 3600 };
            sqlx::query("UPDATE accounts SET muted_until = $2 WHERE id = $1").bind(&id).bind(now() + secs).execute(db).await.map_err(fail)?;
        }
        "unmute" => {
            sqlx::query("UPDATE accounts SET muted_until = 0 WHERE id = $1").bind(&id).execute(db).await.map_err(fail)?;
        }
        "note" => {
            if a.text.trim().is_empty() {
                return Err(err(StatusCode::BAD_REQUEST, "Die Notiz ist leer."));
            }
            sqlx::query("INSERT INTO staff_notes (id, account, by_id, text, created_at) VALUES ($1, $2, $3, $4, $5)")
                .bind(random_hex(8)).bind(&id).bind(&by).bind(a.text.trim()).bind(now())
                .execute(db).await.map_err(fail)?;
        }
        "logout_all" => {
            sqlx::query("DELETE FROM sessions WHERE account = $1").bind(&id).execute(db).await.map_err(fail)?;
        }
        "set_password" => {
            if a.text.chars().count() < 8 {
                return Err(err(StatusCode::BAD_REQUEST, "Das Passwort braucht mindestens 8 Zeichen."));
            }
            let hash = Argon2::default().hash_password(a.text.as_bytes(), &SaltString::generate(&mut OsRng)).map_err(db_fail)?.to_string();
            sqlx::query("UPDATE accounts SET password = $2 WHERE id = $1").bind(&id).bind(hash).execute(db).await.map_err(fail)?;
            sqlx::query("DELETE FROM sessions WHERE account = $1").bind(&id).execute(db).await.map_err(fail)?;
        }
        "rename" => {
            let username = a.text.trim().trim_start_matches('@').to_lowercase();
            if !valid_username(&username) {
                return Err(err(StatusCode::BAD_REQUEST, "Der Benutzername braucht 3 bis 24 Zeichen: Kleinbuchstaben, Zahlen, Punkt oder Unterstrich."));
            }
            sqlx::query("UPDATE accounts SET username = $2 WHERE id = $1").bind(&id).bind(&username).execute(db).await
                .map_err(|_| err(StatusCode::CONFLICT, "Diesen Benutzernamen gibt es schon."))?;
        }
        "name_reset" => {
            // the 360 days between two username changes are over right now
            sqlx::query("UPDATE accounts SET username_changed_at = 0, username_locked = FALSE WHERE id = $1").bind(&id).execute(db).await.map_err(fail)?;
            tell(db, &id, "notice", "Du kannst deinen Benutzernamen wieder ändern.").await;
        }
        "name_lock" => {
            sqlx::query("UPDATE accounts SET username_locked = $2 WHERE id = $1").bind(&id).bind(a.text == "on").execute(db).await.map_err(fail)?;
        }
        "twofa_off" => {
            // someone lost their phone and the backup codes
            sqlx::query("DELETE FROM twofa WHERE account = $1").bind(&id).execute(db).await.map_err(fail)?;
            tell(db, &id, "notice", "Das SUBNET-Team hat die Zwei-Faktor-Anmeldung für dein Konto ausgeschaltet.").await;
        }
        "uplinks_remove" => {
            // the given number, free ones first
            sqlx::query("DELETE FROM uplinks WHERE id IN (SELECT id FROM uplinks WHERE owner = $1 ORDER BY (server_id <> ''), created_at DESC LIMIT $2)")
                .bind(&id).bind(a.months.clamp(1, 100) as i64).execute(db).await.map_err(fail)?;
        }
        "badge_add" | "badge_remove" => {
            if !GRANTABLE.contains(&a.badge.as_str()) {
                return Err(err(StatusCode::BAD_REQUEST, "Dieses Abzeichen gibt es nicht."));
            }
            if a.badge == "schwimmer" {
                if a.action == "badge_add" {
                    let holder = sqlx::query("SELECT username FROM accounts WHERE 'schwimmer' = ANY(badges) AND id <> $1").bind(&id).fetch_optional(db).await.ok().flatten().map(|r| r.get::<String, _>(0));
                    if let Some(h) = holder {
                        return Err(err(StatusCode::CONFLICT, &format!("Kleiner Schwimmer gibt es nur einmal. @{h} hat ihn schon.")));
                    }
                } else if !is_founder(db, &by).await {
                    return Err(err(StatusCode::FORBIDDEN, "Kleiner Schwimmer kann nur der Founder entfernen."));
                }
            }
            if a.badge == "founder" && !is_founder(db, &by).await {
                return Err(err(StatusCode::FORBIDDEN, "Founder vergibt nur der Founder."));
            }
            let q = if a.action == "badge_add" {
                "UPDATE accounts SET badges = CASE WHEN $2 = ANY(badges) THEN badges ELSE array_append(badges, $2) END WHERE id = $1"
            } else {
                "UPDATE accounts SET badges = array_remove(badges, $2) WHERE id = $1"
            };
            sqlx::query(q).bind(&id).bind(&a.badge).execute(db).await.map_err(fail)?;
        }
        "fiber" => {
            // 1 to 12 months, or 0 for Fiber Lifetime
            let (kind, months) = if a.months == 0 { ("fiber-lifetime", 0) } else { ("fiber", a.months.clamp(1, 12)) };
            sqlx::query("INSERT INTO grants (id, account, kind, months, created_at) VALUES ($1, $2, $3, $4, $5)")
                .bind(random_hex(8)).bind(&id).bind(kind).bind(months).bind(now())
                .execute(db).await.map_err(fail)?;
            if kind == "fiber-lifetime" {
                let had = sqlx::query("SELECT 'fiber-lifetime' = ANY(badges) FROM accounts WHERE id = $1").bind(&id).fetch_one(db).await.map(|r| r.get::<bool, _>(0)).unwrap_or(true);
                sqlx::query("UPDATE accounts SET badges = CASE WHEN 'fiber-lifetime' = ANY(badges) THEN badges ELSE array_append(badges, 'fiber-lifetime') END WHERE id = $1").bind(&id).execute(db).await.map_err(fail)?;
                // Lifetime brings 4 uplinks that stay
                if !had {
                    for _ in 0..4 {
                        sqlx::query("INSERT INTO uplinks (id, owner, holder, created_at) VALUES ($1, $2, $2, $3)")
                            .bind(random_hex(8)).bind(&id).bind(now())
                            .execute(db).await.map_err(fail)?;
                    }
                }
            }
        }
        "fiber_revoke" => {
            sqlx::query("DELETE FROM grants WHERE account = $1 AND kind = 'fiber-lifetime'").bind(&id).execute(db).await.map_err(fail)?;
            sqlx::query("UPDATE accounts SET badges = array_remove(badges, 'fiber-lifetime') WHERE id = $1").bind(&id).execute(db).await.map_err(fail)?;
        }
        "uplinks" => {
            // lifetime uplinks, 1 to 20 at a time
            for _ in 0..a.months.clamp(1, 20) {
                sqlx::query("INSERT INTO uplinks (id, owner, holder, created_at) VALUES ($1, $2, $2, $3)")
                    .bind(random_hex(8)).bind(&id).bind(now())
                    .execute(db).await.map_err(fail)?;
            }
        }
        "shards" => {
            // add (or with a minus, take away) Shards; never below zero
            let n = (a.months as i64).clamp(-10_000_000, 10_000_000);
            sqlx::query("UPDATE accounts SET shards = GREATEST(0, shards + $2) WHERE id = $1").bind(&id).bind(n).execute(db).await.map_err(fail)?;
            if n > 0 {
                quests::earned(db, &id, n).await;
            }
            let what = if n >= 0 { format!("Das SUBNET-Team hat dir {n} Shards gegeben.") } else { format!("Das SUBNET-Team hat dir {} Shards abgezogen.", -n) };
            tell(db, &id, "notice", &what).await;
        }
        "credit" => {
            // SUBNET balance in cent: plus to give, minus to take away; it arrives with the next sync
            let cents = (a.months as i64).clamp(-10_000_000, 10_000_000);
            if cents == 0 {
                return Err(err(StatusCode::BAD_REQUEST, "Trag einen Betrag ein."));
            }
            let kind = if cents > 0 { "credit" } else { "debit" };
            sqlx::query("INSERT INTO grants (id, account, kind, months, created_at, note) VALUES ($1, $2, $3, $4, $5, $6)")
                .bind(random_hex(8)).bind(&id).bind(kind).bind(cents.abs() as i32).bind(now()).bind(a.text.trim())
                .execute(db).await.map_err(fail)?;
        }
        "set_name" | "set_bio" | "set_accent" | "clear_picture" => {
            // the team changes someone's profile; the person is told with the next sync
            let t = a.text.trim();
            let what = match a.action.as_str() {
                "set_name" => {
                    let n: String = t.chars().filter(|c| !c.is_control()).take(32).collect();
                    if n.trim().is_empty() {
                        return Err(err(StatusCode::BAD_REQUEST, "Trag einen Namen ein."));
                    }
                    sqlx::query("UPDATE accounts SET display_name = $2 WHERE id = $1").bind(&id).bind(&n).execute(db).await.map_err(fail)?;
                    format!("Dein Anzeigename ist jetzt „{n}“.")
                }
                "set_bio" => {
                    let b: String = t.chars().take(1000).collect();
                    sqlx::query("UPDATE accounts SET bio = $2 WHERE id = $1").bind(&id).bind(&b).execute(db).await.map_err(fail)?;
                    "Dein „Über mich“ wurde geändert.".to_string()
                }
                "set_accent" => {
                    if !(t.len() == 7 && t.starts_with('#') && t[1..].chars().all(|c| c.is_ascii_hexdigit())) {
                        return Err(err(StatusCode::BAD_REQUEST, "Keine gültige Farbe."));
                    }
                    sqlx::query("UPDATE accounts SET accent = $2 WHERE id = $1").bind(&id).bind(t).execute(db).await.map_err(fail)?;
                    "Deine Profilfarbe wurde geändert.".to_string()
                }
                _ => {
                    let q = if a.badge == "banner" { "UPDATE accounts SET banner = NULL, banner_v = 0 WHERE id = $1" } else { "UPDATE accounts SET avatar = NULL, avatar_v = 0 WHERE id = $1" };
                    sqlx::query(q).bind(&id).execute(db).await.map_err(fail)?;
                    if a.badge == "banner" { "Dein Banner wurde entfernt.".to_string() } else { "Dein Profilbild wurde entfernt.".to_string() }
                }
            };
            tell(db, &id, "profile", &what).await;
        }
        "fb_bypass" => {
            // internal: this account may send feedback without waiting
            sqlx::query("UPDATE accounts SET fb_bypass = $2 WHERE id = $1").bind(&id).bind(a.text == "on").execute(db).await.map_err(fail)?;
        }
        "uplinks_revoke" => {
            sqlx::query("DELETE FROM uplinks WHERE owner = $1").bind(&id).execute(db).await.map_err(fail)?;
        }
        "role" => {
            if id == by {
                return Err(err(StatusCode::BAD_REQUEST, "Deinen eigenen Rang kannst du nicht ändern."));
            }
            if is_founder(db, &id).await {
                return Err(err(StatusCode::FORBIDDEN, "Den Rang des Founders kann niemand ändern."));
            }
            // "ask": the person gets an offer and answers it; anything else takes effect at once
            if !["none", "team-supporter", "moderator", "developer", "admin"].contains(&a.badge.as_str()) {
                return Err(err(StatusCode::BAD_REQUEST, "Diesen Rang gibt es nicht."));
            }
            if a.text == "ask" && a.badge != "none" {
                sqlx::query("UPDATE accounts SET team_offer = $2 WHERE id = $1").bind(&id).bind(&a.badge).execute(db).await.map_err(fail)?;
            } else {
                give_rank(db, &id, &a.badge).await.map_err(fail)?;
                tell(db, &id, "notice", &if a.badge == "none" { "Du bist nicht mehr im SUBNET-Team.".to_string() } else { format!("Du bist jetzt {} im SUBNET-Team.", rank_name(&a.badge)) }).await;
            }
        }
        _ => return Err(err(StatusCode::BAD_REQUEST, "Unbekannte Aktion.")),
    }
    Ok(Json(json!({ "ok": true })))
}

fn rank_name(r: &str) -> &'static str {
    match r {
        "admin" => "Admin",
        "developer" => "Developer",
        "moderator" => "Moderator",
        _ => "Supporter",
    }
}

/// Puts someone on exactly one team rank, or on none.
async fn give_rank(db: &PgPool, id: &str, rank: &str) -> Result<(), sqlx::Error> {
    let badge = match rank {
        "none" => "",
        r => r,
    };
    sqlx::query(
        "UPDATE accounts SET admin = $2, moderator = $3, team_offer = '',
            badges = (SELECT COALESCE(array_agg(b), '{}') FROM unnest(badges) b WHERE b NOT IN ('admin', 'moderator', 'developer', 'team-supporter'))
                || CASE WHEN $4 = '' THEN '{}'::TEXT[] ELSE ARRAY[$4] END
         WHERE id = $1",
    )
    .bind(id).bind(rank == "admin").bind(rank == "admin" || rank == "moderator").bind(badge)
    .execute(db).await?;
    Ok(())
}

#[derive(Deserialize)]
struct NewReport {
    target: String,
    reason: String,
    #[serde(default)]
    excerpt: String,
}

/// Anyone can report an account or a message. The team sees it under Moderation.
async fn report(State(app): State<App>, headers: HeaderMap, Json(r): Json<NewReport>) -> Res {
    let me_id = me(&app.db, &headers).await?;
    let reason: String = r.reason.trim().chars().take(500).collect();
    if reason.is_empty() {
        return Err(err(StatusCode::BAD_REQUEST, "Schreib kurz, was los ist."));
    }
    sqlx::query("INSERT INTO reports (id, reporter, target, reason, excerpt, created_at) VALUES ($1, $2, $3, $4, $5, $6)")
        .bind(random_hex(8)).bind(&me_id).bind(&r.target).bind(reason).bind(r.excerpt.chars().take(2000).collect::<String>()).bind(now())
        .execute(&app.db).await.map_err(|_| err(StatusCode::BAD_REQUEST, "Dieses Konto gibt es nicht."))?;
    Ok(Json(json!({ "ok": true })))
}

async fn reports(State(app): State<App>, headers: HeaderMap) -> Res {
    helper(&app.db, &headers).await?;
    let rows = sqlx::query(
        "SELECT r.id, r.reason, r.excerpt, r.state, r.created_at, a.id, a.username, a.display_name, b.username, a.banned          FROM reports r JOIN accounts a ON a.id = r.target JOIN accounts b ON b.id = r.reporter ORDER BY (r.state = 'open') DESC, r.created_at DESC LIMIT 300",
    )
    .fetch_all(&app.db)
    .await
    .unwrap_or_default();
    let list: Vec<Value> = rows.iter().map(|r| json!({
        "id": r.get::<String, _>(0), "reason": r.get::<String, _>(1), "excerpt": r.get::<String, _>(2), "state": r.get::<String, _>(3),
        "created_at": r.get::<i64, _>(4), "target": r.get::<String, _>(5), "target_username": r.get::<String, _>(6), "target_name": r.get::<String, _>(7),
        "reporter": r.get::<String, _>(8), "target_banned": r.get::<bool, _>(9),
    })).collect();
    Ok(Json(json!({ "reports": list })))
}

async fn close_report(State(app): State<App>, headers: HeaderMap, Path(id): Path<String>) -> Res {
    let (by, _) = helper(&app.db, &headers).await?;
    sqlx::query("UPDATE reports SET state = 'closed', closed_by = $2 WHERE id = $1").bind(&id).bind(&by).execute(&app.db).await.ok();
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
struct NewFeedback {
    kind: String,
    body: String,
    #[serde(default)]
    version: String,
}

fn feedback_dir() -> String {
    std::env::var("FEEDBACK_DIR").unwrap_or_else(|_| "/data/feedback".into())
}

/// Bugs and ideas from Settings, "Feedback & Bugs". The team reads them under Moderation.
async fn feedback(State(app): State<App>, headers: HeaderMap, Json(f): Json<NewFeedback>) -> Res {
    let me_id = me(&app.db, &headers).await?;
    let body: String = f.body.trim().chars().take(4000).collect();
    if body.chars().count() < 5 {
        return Err(err(StatusCode::BAD_REQUEST, "Schreib bitte etwas mehr dazu."));
    }
    // one report every ten minutes; the team and accounts with the tick in the admin panel send freely
    let free = sqlx::query("SELECT admin OR moderator OR fb_bypass OR 'developer' = ANY(badges) OR 'team-supporter' = ANY(badges) FROM accounts WHERE id = $1")
        .bind(&me_id).fetch_one(&app.db).await.map(|r| r.get::<bool, _>(0)).unwrap_or(false);
    if !free {
        let last: i64 = sqlx::query("SELECT COALESCE(MAX(created_at), 0) FROM feedback WHERE account = $1").bind(&me_id).fetch_one(&app.db).await.map(|r| r.get(0)).unwrap_or(0);
        let wait = last + 600 - now();
        if wait > 0 {
            let min = (wait + 59) / 60;
            return Err(err(StatusCode::TOO_MANY_REQUESTS, &format!("Du kannst alle 10 Minuten etwas schicken. Noch {min} {}.", if min == 1 { "Minute" } else { "Minuten" })));
        }
    }
    let kind = if f.kind == "idea" { "idea" } else { "bug" };
    let id = random_hex(8);
    sqlx::query("INSERT INTO feedback (id, account, kind, body, version, created_at) VALUES ($1, $2, $3, $4, $5, $6)")
        .bind(&id).bind(&me_id).bind(kind).bind(body).bind(f.version.chars().take(20).collect::<String>()).bind(now())
        .execute(&app.db).await.map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "Senden hat nicht geklappt."))?;
    Ok(Json(json!({ "ok": true, "id": id })))
}

/// The video to a report: MP4 only, from the person who wrote it.
async fn feedback_video(State(app): State<App>, headers: HeaderMap, Path(id): Path<String>, body: axum::body::Bytes) -> Res {
    let me_id = me(&app.db, &headers).await?;
    let mine = sqlx::query("SELECT 1 FROM feedback WHERE id = $1 AND account = $2").bind(&id).bind(&me_id).fetch_optional(&app.db).await.ok().flatten().is_some();
    if !mine || !id.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(err(StatusCode::NOT_FOUND, "Meldung fehlt."));
    }
    if body.len() < 12 || &body[4..8] != b"ftyp" {
        return Err(err(StatusCode::BAD_REQUEST, "Nur MP4-Videos."));
    }
    let dir = feedback_dir();
    let _ = tokio::fs::create_dir_all(&dir).await;
    tokio::fs::write(format!("{dir}/{id}.mp4"), &body).await.map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "Speichern fehlgeschlagen."))?;
    sqlx::query("UPDATE feedback SET video = $2 WHERE id = $1").bind(&id).bind(body.len() as i64).execute(&app.db).await.ok();
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
struct FileName {
    #[serde(default)]
    name: String,
}

/// Any file to a report, up to 100 MB, from the person who wrote it.
async fn feedback_file(State(app): State<App>, headers: HeaderMap, Path(id): Path<String>, axum::extract::Query(q): axum::extract::Query<FileName>, body: axum::body::Bytes) -> Res {
    let me_id = me(&app.db, &headers).await?;
    let mine = sqlx::query("SELECT 1 FROM feedback WHERE id = $1 AND account = $2").bind(&id).bind(&me_id).fetch_optional(&app.db).await.ok().flatten().is_some();
    if !mine || !id.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(err(StatusCode::NOT_FOUND, "Meldung fehlt."));
    }
    if body.is_empty() {
        return Err(err(StatusCode::BAD_REQUEST, "Die Datei ist leer."));
    }
    let name: String = q.name.chars().filter(|c| !c.is_control() && !matches!(c, '/' | '\\' | ':')).take(120).collect();
    let dir = feedback_dir();
    let _ = tokio::fs::create_dir_all(&dir).await;
    tokio::fs::write(format!("{dir}/{id}.bin"), &body).await.map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "Speichern fehlgeschlagen."))?;
    sqlx::query("UPDATE feedback SET video = $2, file_name = $3 WHERE id = $1").bind(&id).bind(body.len() as i64).bind(if name.is_empty() { "datei".to_string() } else { name })
        .execute(&app.db).await.ok();
    Ok(Json(json!({ "ok": true })))
}

/// Gone for good, with its file.
async fn delete_feedback(State(app): State<App>, headers: HeaderMap, Path(id): Path<String>) -> Res {
    let (by, is_admin) = staff(&app.db, &headers).await?;
    if !is_admin {
        return Err(err(StatusCode::FORBIDDEN, "Löschen dürfen nur Admins."));
    }
    if !id.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(err(StatusCode::NOT_FOUND, "Meldung fehlt."));
    }
    sqlx::query("DELETE FROM feedback WHERE id = $1").bind(&id).execute(&app.db).await.map_err(db_fail)?;
    for ext in ["mp4", "bin"] {
        let _ = tokio::fs::remove_file(format!("{}/{id}.{ext}", feedback_dir())).await;
    }
    let _ = sqlx::query("INSERT INTO staff_log (id, by_id, target, action, detail, created_at) VALUES ($1, $2, '', 'feedback_delete', $3, $4)")
        .bind(random_hex(8)).bind(&by).bind(&id).bind(now()).execute(&app.db).await;
    Ok(Json(json!({ "ok": true })))
}

async fn feedback_list(State(app): State<App>, headers: HeaderMap) -> Res {
    helper(&app.db, &headers).await?;
    let rows = sqlx::query("SELECT f.id, f.kind, f.body, f.video, f.version, f.state, f.created_at, a.id, a.username, f.file_name FROM feedback f JOIN accounts a ON a.id = f.account ORDER BY (f.state = 'open') DESC, f.created_at DESC LIMIT 500")
        .fetch_all(&app.db).await.unwrap_or_default();
    let list: Vec<Value> = rows.iter().map(|r| json!({
        "id": r.get::<String, _>(0), "kind": r.get::<String, _>(1), "body": r.get::<String, _>(2), "video": r.get::<i64, _>(3),
        "version": r.get::<String, _>(4), "state": r.get::<String, _>(5), "created_at": r.get::<i64, _>(6), "account": r.get::<String, _>(7), "username": r.get::<String, _>(8),
        "file": r.get::<String, _>(9),
    })).collect();
    Ok(Json(json!({ "feedback": list })))
}

/// Your own bugs and ideas, with what became of them.
async fn feedback_mine(State(app): State<App>, headers: HeaderMap) -> Res {
    let me_id = me(&app.db, &headers).await?;
    let rows = sqlx::query("SELECT id, kind, body, state, created_at FROM feedback WHERE account = $1 ORDER BY created_at DESC LIMIT 100")
        .bind(&me_id).fetch_all(&app.db).await.unwrap_or_default();
    let list: Vec<Value> = rows.iter().map(|r| json!({
        "id": r.get::<String, _>(0), "kind": r.get::<String, _>(1), "body": r.get::<String, _>(2), "state": r.get::<String, _>(3), "created_at": r.get::<i64, _>(4),
    })).collect();
    Ok(Json(json!({ "feedback": list })))
}

async fn feedback_get_video(State(app): State<App>, headers: HeaderMap, Path(id): Path<String>) -> Result<Vec<u8>, (StatusCode, Json<Value>)> {
    helper(&app.db, &headers).await?;
    if !id.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(err(StatusCode::NOT_FOUND, "Fehlt."));
    }
    match tokio::fs::read(format!("{}/{id}.bin", feedback_dir())).await {
        Ok(b) => Ok(b),
        Err(_) => tokio::fs::read(format!("{}/{id}.mp4", feedback_dir())).await.map_err(|_| err(StatusCode::NOT_FOUND, "Keine Datei.")),
    }
}

async fn close_feedback(State(app): State<App>, headers: HeaderMap, Path(id): Path<String>, body: Option<Json<Value>>) -> Res {
    let (by, is_admin) = helper(&app.db, &headers).await?;
    // older apps only close a report, without saying yes or no
    let state = match body.and_then(|b| b["ok"].as_bool()) { Some(true) => "accepted", Some(false) => "rejected", None => "closed" };
    let row = sqlx::query("SELECT account, kind FROM feedback WHERE id = $1").bind(&id).fetch_optional(&app.db).await.ok().flatten();
    let (account, kind): (String, String) = row.map(|r| (r.get(0), r.get(1))).ok_or_else(|| err(StatusCode::NOT_FOUND, "Meldung fehlt."))?;
    let found = state == "accepted" && kind == "bug";
    if found && !is_admin {
        return Err(err(StatusCode::FORBIDDEN, "Bugs bestätigen nur Admins."));
    }
    sqlx::query("UPDATE feedback SET state = $3, closed_by = $2 WHERE id = $1").bind(&id).bind(&by).bind(state).execute(&app.db).await.map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "Speichern fehlgeschlagen."))?;
    if state == "accepted" && kind == "idea" {
        distribute(&app.db).await;
    }
    if !found {
        return Ok(Json(json!({ "ok": true })));
    }
    let bugs = bug_count(&app.db, &account).await;
    if let Some(badge) = bug_badge(bugs) {
        sqlx::query("UPDATE accounts SET badges = CASE WHEN $2 = ANY(badges) THEN badges ELSE array_append(badges, $2) END WHERE id = $1")
            .bind(&account).bind(badge).execute(&app.db).await.map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "Das Abzeichen konnte nicht vergeben werden."))?;
    }
    Ok(Json(json!({ "ok": true, "bugs": bugs })))
}

/// Ten ideas the team took on bring the Data Distributor badge, counting every idea ever accepted.
const IDEAS_FOR_DISTRIBUTOR: i64 = 10;

async fn distribute(db: &PgPool) {
    // four steps: 10, 30, 60 and 100 accepted ideas
    for (badge, need) in [("distributor", IDEAS_FOR_DISTRIBUTOR), ("distributor2", 30), ("distributor3", 60), ("distributor4", 100)] {
        let _ = sqlx::query(
            "UPDATE accounts a SET badges = array_append(a.badges, $2) WHERE NOT ($2 = ANY(a.badges)) \
             AND (SELECT COUNT(*) FROM feedback f WHERE f.account = a.id AND f.kind = 'idea' AND f.state = 'accepted') >= $1",
        )
        .bind(need)
        .bind(badge)
        .execute(db)
        .await;
    }
}

/// How many ideas of this account the team took on.
async fn idea_count(db: &PgPool, account: &str) -> i64 {
    sqlx::query("SELECT COUNT(*) FROM feedback WHERE account = $1 AND kind = 'idea' AND state = 'accepted'").bind(account).fetch_one(db).await.map(|r| r.get(0)).unwrap_or(0)
}

/// How many bugs of this account the team confirmed.
async fn bug_count(db: &PgPool, account: &str) -> i64 {
    sqlx::query("SELECT COUNT(*) FROM feedback WHERE account = $1 AND kind = 'bug' AND state = 'accepted'").bind(account).fetch_one(db).await.map(|r| r.get(0)).unwrap_or(0)
}

/// The Bug Hunter badge for that many confirmed bugs.
fn bug_badge(bugs: i64) -> Option<&'static str> {
    match bugs {
        ..3 => None,
        3..10 => Some("bughunter1"),
        10..20 => Some("bughunter2"),
        _ => Some("bughunter3"),
    }
}

#[cfg(test)]
mod bug_tests {
    #[test]
    fn bug_hunter_steps() {
        assert_eq!([0, 2, 3, 9, 10, 19, 20, 99].map(super::bug_badge), [None, None, Some("bughunter1"), Some("bughunter1"), Some("bughunter2"), Some("bughunter2"), Some("bughunter3"), Some("bughunter3")]);
    }

    #[test]
    fn a_place_is_the_last_hop_and_hides_the_address() {
        let at = |v: &str, a: &str| super::place(&axum::http::HeaderMap::from_iter([("x-forwarded-for".parse().unwrap(), v.parse().unwrap())]), a);
        assert_eq!(at("1.1.1.1, 203.0.113.9", "a"), at("203.0.113.9", "a"));
        assert_ne!(at("203.0.113.9", "a"), at("203.0.113.8", "a"));
        assert_ne!(at("203.0.113.9", "a"), at("203.0.113.9", "b"));
        assert_eq!(at("2001:db8:1:2:aaaa::1", "a"), at("2001:db8:1:2:bbbb::7", "a"));
        assert!(!at("203.0.113.9", "a").unwrap().contains("203"));
        assert_eq!(at("nonsense", "a"), None);
    }

    #[test]
    fn looks_carry_only_ids_and_a_colour() {
        let l = super::clean_look(&serde_json::json!({ "accent2": "#12ab9F", "font": "bebas", "frame": "<b>", "plate": "x".repeat(30), "extra": 1 }));
        assert_eq!(l, serde_json::json!({ "accent2": "#12ab9F", "font": "bebas", "frame": "", "plate": "", "fx": "", "nc1": "", "nc2": "", "status": "", "semoji": "", "dname": "", "dfps": 0 }));
        assert_eq!(super::clean_look(&serde_json::json!({ "accent2": "red" }))["accent2"], "");
    }
}

async fn user(State(app): State<App>, Path(username): Path<String>) -> Res {
    let row = sqlx::query("SELECT id FROM accounts WHERE username = $1").bind(username.trim().to_lowercase()).fetch_optional(&app.db).await.ok().flatten();
    let id: String = row.map(|r| r.get(0)).ok_or_else(|| err(StatusCode::NOT_FOUND, "Diesen Namen gibt es nicht."))?;
    Ok(Json(json!({ "account": profile(&app.db, &id).await })))
}

#[derive(Deserialize)]
struct Who {
    ids: Vec<String>,
}

/// Many profiles at once, with who is online: members of a server and people in a group chat.
async fn people(State(app): State<App>, headers: HeaderMap, Json(w): Json<Who>) -> Res {
    me(&app.db, &headers).await?;
    let mut list = Vec::new();
    for id in w.ids.iter().filter(|i| i.len() <= 64).take(200) {
        if let Some(p) = profile(&app.db, id).await {
            let (online, presence) = seen(&app.db, id).await;
            list.push(json!({ "account": p, "online": online, "presence": presence }));
        }
    }
    Ok(Json(json!({ "people": list })))
}

/// Online right now, and the dot others see. Someone who shows as offline stays offline for everyone.
async fn seen(db: &PgPool, id: &str) -> (bool, String) {
    let (at, p) = sqlx::query("SELECT last_seen, presence FROM accounts WHERE id = $1").bind(id).fetch_optional(db).await.ok().flatten().map(|r| (r.get::<i64, _>(0), r.get::<String, _>(1))).unwrap_or_default();
    let online = now() - at < 40 && p != "offline";
    (online, if online { p } else { "offline".into() })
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

#[derive(Deserialize)]
struct Restore {
    ids: Vec<String>,
}

/// Friendships that an app only kept on its own PC are carried over to the server: each id
/// becomes a request, or a friendship when the other app already asked the same.
async fn friend_restore(State(app): State<App>, headers: HeaderMap, Json(r): Json<Restore>) -> Res {
    let me_id = me(&app.db, &headers).await?;
    let mut done = 0;
    for other in r.ids.iter().take(300) {
        if *other == me_id {
            continue;
        }
        let known = sqlx::query("SELECT 1 FROM accounts WHERE id = $1").bind(other).fetch_optional(&app.db).await.ok().flatten().is_some();
        if !known {
            continue;
        }
        let theirs = sqlx::query("SELECT 1 FROM friends WHERE a = $1 AND b = $2").bind(other).bind(&me_id).fetch_optional(&app.db).await.ok().flatten().is_some();
        if theirs {
            sqlx::query("UPDATE friends SET state = 'friends' WHERE a = $1 AND b = $2").bind(other).bind(&me_id).execute(&app.db).await.ok();
        } else {
            sqlx::query("INSERT INTO friends (a, b, state, created_at) VALUES ($1, $2, 'pending', $3) ON CONFLICT DO NOTHING").bind(&me_id).bind(other).bind(now()).execute(&app.db).await.ok();
        }
        done += 1;
    }
    Ok(Json(json!({ "ok": true, "count": done })))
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
            let (online, presence) = seen(&app.db, other).await;
            list.push(json!({ "account": p, "state": state, "online": online, "presence": presence }));
        }
    }
    Ok(Json(json!({ "friends": list })))
}

/// Puts a new SUBNET.exe, SUBNET.dmg or latest.json into the update folder. Needs the
/// ADMIN_TOKEN that only the team has.
async fn upload_update(Path(file): Path<String>, headers: HeaderMap, body: axum::body::Bytes) -> Res {
    let admin = std::env::var("ADMIN_TOKEN").unwrap_or_default();
    let given = headers.get("authorization").and_then(|v| v.to_str().ok()).and_then(|v| v.strip_prefix("Bearer ")).unwrap_or("");
    if admin.len() < 24 || token_hash(given) != token_hash(&admin) {
        return Err(err(StatusCode::UNAUTHORIZED, "Kein Zugriff."));
    }
    if !["SUBNET.exe", "SUBNET.dmg", "latest.json"].contains(&file.as_str()) {
        return Err(err(StatusCode::BAD_REQUEST, "Nur SUBNET.exe, SUBNET.dmg und latest.json."));
    }
    let dir = std::env::var("UPDATES_DIR").unwrap_or_else(|_| "/data/updates".into());
    let tmp = format!("{dir}/.{file}.part");
    tokio::fs::write(&tmp, &body).await.map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "Speichern fehlgeschlagen."))?;
    tokio::fs::rename(&tmp, format!("{dir}/{file}")).await.map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "Speichern fehlgeschlagen."))?;
    Ok(Json(json!({ "ok": true, "size": body.len() })))
}

/// A call: voice and picture go through here from one PC to the other.
/// The room name is a long random word only the two sides know.
async fn call_ws(State(app): State<App>, Path(room): Path<String>, headers: HeaderMap, ws: axum::extract::ws::WebSocketUpgrade) -> axum::response::Response {
    use axum::response::IntoResponse;
    if me(&app.db, &headers).await.is_err() {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    if !(16..=64).contains(&room.len()) || !room.chars().all(|c| c.is_ascii_alphanumeric()) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    ws.max_message_size(512 * 1024).on_upgrade(move |socket| relay(app.rooms, room, socket, None))
}

/// In a voice channel of a server several people talk at once: every packet then
/// carries who sent it ('M' + 8 bytes), and the channel shows who sits in it.
pub struct Seat {
    pub guild: String,
    pub channel: String,
    pub account: String,
}

async fn relay(rooms: Rooms, room: String, socket: axum::extract::ws::WebSocket, seat: Option<Seat>) {
    use axum::extract::ws::Message;
    use futures_util::{SinkExt, StreamExt};
    let tx = {
        let mut r = rooms.lock().unwrap();
        if r.len() > 2000 && !r.contains_key(&room) {
            return;
        }
        r.entry(room.clone()).or_insert_with(|| tokio::sync::broadcast::channel(512).0).clone()
    };
    if tx.receiver_count() >= if seat.is_some() { 25 } else { 10 } {
        return;
    }
    let mut rx = tx.subscribe();
    let me: u64 = rand::random();
    let tag = |msg: Message| -> Message {
        match (&seat, msg) {
            (Some(_), Message::Binary(b)) => {
                let mut out = Vec::with_capacity(b.len() + 9);
                out.push(b'M');
                out.extend_from_slice(&me.to_le_bytes());
                out.extend_from_slice(&b);
                Message::Binary(out.into())
            }
            (Some(_), Message::Text(t)) => Message::Text(format!("{}:{me:016x}", t.as_str()).into()),
            (_, m) => m,
        }
    };
    if let Some(s) = &seat {
        guilds::sit(&s.guild, &s.account, &s.channel, true);
    }
    let (mut sink, mut stream) = socket.split();
    let out = tokio::spawn(async move {
        loop {
            match rx.recv().await {
                Ok((from, msg)) if from != me => {
                    if sink.send(msg).await.is_err() {
                        break;
                    }
                }
                Ok(_) | Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
                Err(_) => break,
            }
        }
    });
    let _ = tx.send((me, tag(Message::Text("hello".into()))));
    while let Some(Ok(msg)) = stream.next().await {
        if let Some(s) = &seat {
            guilds::sit(&s.guild, &s.account, &s.channel, false);
        }
        match msg {
            Message::Binary(_) | Message::Text(_) => {
                let _ = tx.send((me, tag(msg)));
            }
            Message::Close(_) => break,
            _ => {}
        }
    }
    let _ = tx.send((me, tag(Message::Text("bye".into()))));
    if let Some(s) = &seat {
        guilds::stand(&s.guild, &s.account, &s.channel);
    }
    out.abort();
    let _ = out.await;
    let mut r = rooms.lock().unwrap();
    if r.get(&room).is_some_and(|t| t.receiver_count() == 0) {
        r.remove(&room);
    }
}

async fn health() -> &'static str {
    "ok"
}

#[tokio::main]
async fn main() {
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL fehlt");
    let db = PgPoolOptions::new().max_connections(10).connect(&url).await.expect("Datenbank nicht erreichbar");
    sqlx::raw_sql(SCHEMA).execute(&db).await.expect("Tabellen konnten nicht angelegt werden");
    sqlx::raw_sql(NUMBERS).execute(&db).await.expect("Die Account-Nummern konnten nicht vergeben werden");
    sqlx::raw_sql(FIRST_NUMBERS).execute(&db).await.expect("Die ersten Account-Nummern konnten nicht vergeben werden");
    sqlx::raw_sql(apply::SCHEMA).execute(&db).await.expect("Tabellen konnten nicht angelegt werden");
    sqlx::raw_sql(oauth::SCHEMA).execute(&db).await.expect("Tabellen konnten nicht angelegt werden");
    sqlx::raw_sql(codes::SCHEMA).execute(&db).await.expect("Tabellen konnten nicht angelegt werden");
    sqlx::raw_sql(history::SCHEMA).execute(&db).await.expect("Tabellen konnten nicht angelegt werden");
    sqlx::raw_sql(guilds::SCHEMA).execute(&db).await.expect("Tabellen konnten nicht angelegt werden");
    sqlx::raw_sql(quests::SCHEMA).execute(&db).await.expect("Tabellen konnten nicht angelegt werden");
    if quests::PIONEER_LIVE {
        quests::pioneers(&db).await;
    }
    seed_staff(&db).await;
    sqlx::raw_sql(twofa::SCHEMA).execute(&db).await.expect("Tabellen konnten nicht angelegt werden");
    sqlx::raw_sql(gifts::SCHEMA).execute(&db).await.expect("Tabellen konnten nicht angelegt werden");
    // ideas accepted before the badge existed count too
    distribute(&db).await;
    let updates = std::env::var("UPDATES_DIR").unwrap_or_else(|_| "/data/updates".into());
    let _ = std::fs::create_dir_all(&updates);

    let rooms: Rooms = Default::default();
    // pictures are bigger than everything else, so they get their own limit
    let pictures = Router::new()
        .route("/v1/me/picture/{kind}", axum::routing::put(put_picture))
        .route("/v1/admin/users/{id}/picture/{kind}", axum::routing::put(admin_picture))
        .layer(axum::extract::DefaultBodyLimit::max(12 * 1024 * 1024))
        .with_state(App { db: db.clone(), rooms: rooms.clone() });
    // files to a report, gift pictures and pictures in direct messages: too big for the small limit
    let uploads = Router::new()
        .route("/v1/feedback/{id}/file", axum::routing::put(feedback_file))
        .route("/v1/feedback/{id}/video", axum::routing::put(feedback_video))
        .route("/v1/admin/gift-art", axum::routing::put(gifts::put_art))
        // the inner limit counts: a message carries one small picture at most
        .route("/v1/mail", post(send_mail).layer(axum::extract::DefaultBodyLimit::max(2 * 1024 * 1024)))
        .layer(axum::extract::DefaultBodyLimit::max(100 * 1024 * 1024))
        .with_state(App { db: db.clone(), rooms: rooms.clone() });
    // servers carry big documents and pictures
    let guildr = Router::new()
        .route("/v1/guilds", get(guilds::mine))
        .route("/v1/guilds/{id}", get(guilds::get).put(guilds::put))
        .route("/v1/guilds/{id}/msgs", get(guilds::msgs).post(guilds::post))
        .route("/v1/guilds/{id}/invites", get(guilds::invites).post(guilds::invite))
        .route("/v1/guilds/{id}/act", post(guilds::act))
        .route("/v1/guilds/{id}/voice/{ch}", get(guilds::voice_ws))
        .route("/v1/guilds/{id}/join", post(guilds::join_open))
        .route("/v1/guilds/{id}/picture/{kind}", get(guilds::get_picture).put(guilds::put_picture))
        .route("/v1/invites/{code}", get(guilds::peek))
        .route("/v1/invites/{code}/join", post(guilds::join))
        .route("/v1/network", get(guilds::network))
        .route("/v1/me/history", get(history::pull).post(history::push))
        .route("/v1/me/history/keys", get(history::keys).post(history::put_key))
        .route("/v1/me/history/keys/open", post(history::share_key))
        .route("/v1/admin/guilds", get(guilds::admin_list))
        .route("/v1/admin/guilds/{id}", post(guilds::admin_act))
        .route("/v1/admin/guilds/{id}/reject", post(guilds::admin_reject))
        .layer(axum::extract::DefaultBodyLimit::max(12 * 1024 * 1024))
        .with_state(App { db: db.clone(), rooms: rooms.clone() });
    let app = Router::new()
        .route("/health", get(health))
        .route("/v1/register", post(register))
        .route("/v1/login", post(login))
        .route("/v1/logout", post(logout))
        .route("/v1/me", get(whoami))
        .route("/v1/me/state", post(report_state))
        .route("/v1/me/appeal", post(appeal))
        .route("/v1/me/team", post(team_answer))
        .route("/v1/me/apply", get(apply::mine).post(apply::send))
        .route("/v1/me/apply/withdraw", post(apply::withdraw))
        .route("/v1/admin/apply", get(apply::list))
        .route("/v1/admin/apply/{id}", post(apply::decide))
        .route("/v1/admin/users", get(admin_users))
        .route("/v1/reports", post(report))
        .route("/v1/gifs", get(gifs))
        .route("/v1/me/key", post(set_key))
        .route("/v1/me/password", post(change_password))
        .route("/v1/me/contact", post(set_contact))
        .route("/v1/me/username", post(change_username))
        .route("/v1/me/profile", post(set_profile))
        .route("/v1/me/board", post(set_board))
        .route("/v1/me/presence", post(set_presence))
        .route("/v1/me/shown", post(set_shown))
        .route("/v1/me/2fa/begin", post(twofa::begin))
        .route("/v1/me/2fa/confirm", post(twofa::confirm))
        .route("/v1/me/2fa/off", post(twofa::off))
        .route("/v1/people", post(people))
        .route("/v1/codes/redeem", post(codes::redeem))
        .route("/v1/codes/peek", post(codes::peek))
        .route("/v1/admin/codes", post(codes::create).get(codes::list))
        .route("/v1/admin/codes/{code}/{what}", post(codes::switch))
        .route("/v1/badges/holders", get(codes::holders))
        .route("/v1/users/{id}/mutual", get(mutual))
        .route("/v1/oauth/services", get(oauth::services))
        .route("/v1/oauth/{service}/begin", post(oauth::begin))
        .route("/v1/oauth/{service}/callback", get(oauth::finish))
        .route("/v1/me/connections", get(oauth::mine))
        .route("/v1/me/connections/{service}", post(oauth::change))
        .route("/v1/admin/accounts", post(admin_create))
        .route("/v1/admin/stats", get(admin_stats))
        .route("/v1/admin/log", get(admin_log))
        .route("/v1/uplinks", get(my_uplinks))
        .route("/v1/uplinks/{id}/{action}", post(uplink_act))
        .route("/v1/servers/{id}/uplinks", get(server_uplinks))
        .route("/v1/media/{id}/{kind}", get(get_picture))
        .route("/v1/keys/{id}", get(get_key))
        .route("/v1/mail", get(fetch_mail))
        .route("/v1/mail/waiting", post(fetch_waiting))
        .route("/v1/mail/ack", post(ack_mail))
        .route("/v1/mod/reports", get(reports))
        .route("/v1/feedback", post(feedback))
        .route("/v1/feedback/mine", get(feedback_mine))
        .route("/v1/mod/feedback/{id}/delete", post(delete_feedback))
        .route("/v1/admin/gifts", post(gifts::send))
        .route("/v1/gift-art/{id}", get(gifts::get_art))
        .route("/v1/me/gifts", get(gifts::mine))
        .route("/v1/me/gifts/{id}/{what}", post(gifts::act))
        .route("/v1/mod/feedback", get(feedback_list))
        .route("/v1/mod/feedback/{id}/video", get(feedback_get_video))
        .route("/v1/mod/feedback/{id}/close", post(close_feedback))
        .route("/v1/mod/reports/{id}/close", post(close_report))
        .route("/v1/admin/users/{id}", post(admin_act))
        .route("/v1/users/{username}", get(user))
        .route("/v1/friends", get(friends).post(friend_request))
        .route("/v1/friends/{id}/remove", post(friend_remove))
        .route("/v1/friends/restore", post(friend_restore))
        .route("/v1/quests", get(quests::list).post(quests::create))
        .route("/v1/quests/{id}/ask", post(quests::ask))
        .route("/v1/quests/{id}/act", post(quests::act))
        .route("/v1/quests/{id}/msgs", get(quests::msgs).post(quests::say))
        .route("/v1/shards/tip", post(quests::tip))
        .layer(RequestBodyLimitLayer::new(64 * 1024))
        .with_state(App { db: db.clone(), rooms: rooms.clone() })
        .merge(pictures)
        .merge(uploads)
        .merge(guildr)
        .route("/v1/call/{room}", get(call_ws))
        .with_state(App { db, rooms })
        .route("/v1/admin/updates/{file}", axum::routing::put(upload_update).layer(axum::extract::DefaultBodyLimit::max(300 * 1024 * 1024)))
        .nest_service("/updates", ServeDir::new(updates));

    let port: u16 = std::env::var("PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(8080);
    let listener = tokio::net::TcpListener::bind(SocketAddr::from(([0, 0, 0, 0], port))).await.expect("Port belegt");
    println!("SUBNET-Server läuft auf Port {port}");
    axum::serve(listener, app).with_graceful_shutdown(async { let _ = tokio::signal::ctrl_c().await; }).await.unwrap();
}

#[derive(Deserialize)]
struct GifQuery {
    #[serde(default)]
    q: String,
    #[serde(default)]
    c: String,
}

/// GIF search for the app. The search key stays on the server, so it never ships inside the app.
async fn gifs(axum::extract::Query(g): axum::extract::Query<GifQuery>) -> Res {
    let Some(key) = std::env::var("GIF_KEY").ok().filter(|k| !k.trim().is_empty()) else {
        return Err(err(StatusCode::SERVICE_UNAVAILABLE, "no_key"));
    };
    let body = tokio::task::spawn_blocking(move || -> Option<String> {
        let q: String = g.q.trim().chars().take(100).collect();
        let c: String = g.c.chars().filter(|c| c.is_ascii_alphanumeric()).take(40).collect();
        let what = if q.is_empty() { "trending" } else { "search" };
        let mut req = ureq::get(&format!("https://api.klipy.com/api/v1/{}/gifs/{what}", key.trim()))
            .query("per_page", "24")
            .query("customer_id", if c.is_empty() { "subnet" } else { &c })
            .query("content_filter", "medium")
            .query("locale", "de");
        if !q.is_empty() {
            req = req.query("q", &q);
        }
        let mut res = req.call().ok()?;
        res.body_mut().read_to_string().ok()
    })
    .await
    .ok()
    .flatten()
    .ok_or_else(|| err(StatusCode::BAD_GATEWAY, "Die GIF-Suche ist gerade nicht erreichbar."))?;
    let v: Value = serde_json::from_str(&body).map_err(|_| err(StatusCode::BAD_GATEWAY, "Die GIF-Suche ist gerade nicht erreichbar."))?;
    Ok(Json(v))
}

#[derive(Deserialize)]
struct KeyBody {
    key: String,
}

/// The public half of the key messages to you are locked with. The private half never leaves your PC.
async fn set_key(State(app): State<App>, headers: HeaderMap, Json(k): Json<KeyBody>) -> Res {
    let me_id = me(&app.db, &headers).await?;
    if k.key.len() != 64 || !k.key.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(err(StatusCode::BAD_REQUEST, "Ungültiger Schlüssel."));
    }
    sqlx::query("UPDATE accounts SET e2e_key = $2 WHERE id = $1").bind(&me_id).bind(k.key.to_lowercase()).execute(&app.db).await.map_err(db_fail)?;
    Ok(Json(json!({ "ok": true })))
}

async fn get_key(State(app): State<App>, headers: HeaderMap, Path(id): Path<String>) -> Res {
    me(&app.db, &headers).await?;
    let key = sqlx::query("SELECT e2e_key FROM accounts WHERE id = $1").bind(&id).fetch_optional(&app.db).await.ok().flatten().map(|r| r.get::<String, _>(0)).unwrap_or_default();
    Ok(Json(json!({ "key": key })))
}

#[derive(Deserialize)]
struct MailBody {
    to: String,
    payload: String,
}

/// Hands a locked message to the server. It waits there until the other PC picks it up.
async fn send_mail(State(app): State<App>, headers: HeaderMap, Json(m): Json<MailBody>) -> Res {
    let me_id = me(&app.db, &headers).await?;
    // a picture in a direct message travels in the sealed box too
    if m.payload.len() > 1_500_000 {
        return Err(err(StatusCode::PAYLOAD_TOO_LARGE, "Die Nachricht ist zu groß."));
    }
    let muted: i64 = sqlx::query("SELECT muted_until FROM accounts WHERE id = $1").bind(&me_id).fetch_one(&app.db).await.map(|r| r.get(0)).unwrap_or(0);
    if muted > now() {
        return Err(err(StatusCode::FORBIDDEN, "Du bist gerade stummgeschaltet und kannst keine Nachrichten senden."));
    }
    let ok = sqlx::query("SELECT 1 FROM friends WHERE ((a = $1 AND b = $2) OR (a = $2 AND b = $1)) AND state = 'friends'").bind(&me_id).bind(&m.to).fetch_optional(&app.db).await.ok().flatten().is_some();
    if !ok {
        return Err(err(StatusCode::FORBIDDEN, "Ihr seid nicht befreundet."));
    }
    let pending: i64 = sqlx::query("SELECT COUNT(*) FROM mail WHERE recipient = $1").bind(&m.to).fetch_one(&app.db).await.map(|r| r.get(0)).unwrap_or(0);
    if pending > 5000 {
        return Err(err(StatusCode::TOO_MANY_REQUESTS, "Der Posteingang ist gerade voll."));
    }
    sqlx::query("INSERT INTO mail (id, sender, recipient, payload, created_at, skey) SELECT $1, id, $3, $4, $5, e2e_key FROM accounts WHERE id = $2")
        .bind(random_hex(12)).bind(&me_id).bind(&m.to).bind(&m.payload).bind(now())
        .execute(&app.db).await.map_err(db_fail)?;
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
struct Skip {
    /// Boxes this PC could not open and leaves for another one, separated by commas.
    #[serde(default)]
    skip: String,
}

async fn fetch_mail(State(app): State<App>, headers: HeaderMap, axum::extract::Query(q): axum::extract::Query<Skip>) -> Res {
    waiting(&app, &headers, q.skip.split(',').filter(|s| !s.is_empty()).take(200).map(String::from).collect()).await
}

#[derive(Deserialize)]
struct SkipList {
    skip: Vec<String>,
}

/// The same with room for every box in the inbox; apps up to v0.4.046 use the address above.
async fn fetch_waiting(State(app): State<App>, headers: HeaderMap, Json(s): Json<SkipList>) -> Res {
    waiting(&app, &headers, s.skip).await
}

async fn waiting(app: &App, headers: &HeaderMap, skip: Vec<String>) -> Res {
    let me_id = me(&app.db, headers).await?;
    let rows = sqlx::query("SELECT id, sender, payload, created_at, skey FROM mail WHERE recipient = $1 AND id <> ALL($2) ORDER BY created_at LIMIT 300").bind(&me_id).bind(&skip).fetch_all(&app.db).await.unwrap_or_default();
    let list: Vec<Value> = rows.iter().map(|r| json!({ "id": r.get::<String, _>(0), "from": r.get::<String, _>(1), "payload": r.get::<String, _>(2), "at": r.get::<i64, _>(3), "key": r.get::<String, _>(4) })).collect();
    Ok(Json(json!({ "mail": list })))
}

#[derive(Deserialize)]
struct Ack {
    ids: Vec<String>,
}

async fn ack_mail(State(app): State<App>, headers: HeaderMap, Json(a): Json<Ack>) -> Res {
    let me_id = me(&app.db, &headers).await?;
    sqlx::query("DELETE FROM mail WHERE recipient = $1 AND id = ANY($2)").bind(&me_id).bind(&a.ids).execute(&app.db).await.map_err(db_fail)?;
    Ok(Json(json!({ "ok": true })))
}

fn db_fail<E>(_: E) -> (StatusCode, Json<Value>) {
    err(StatusCode::INTERNAL_SERVER_ERROR, "Der Server hat gerade ein Problem. Versuch es gleich noch mal.")
}

async fn is_founder(db: &PgPool, id: &str) -> bool {
    sqlx::query("SELECT 'founder' = ANY(badges) FROM accounts WHERE id = $1").bind(id).fetch_optional(db).await.ok().flatten().map(|r| r.get::<bool, _>(0)).unwrap_or(false)
}

#[derive(Deserialize)]
struct NewAccount {
    username: String,
    display_name: String,
    #[serde(default)]
    email: String,
    #[serde(default)]
    phone: String,
    password: String,
    #[serde(default)]
    bio: String,
    #[serde(default)]
    accent: String,
}

/// The founder creates an account for someone, password included.
async fn admin_create(State(app): State<App>, headers: HeaderMap, Json(n): Json<NewAccount>) -> Res {
    let by = me(&app.db, &headers).await?;
    if !is_founder(&app.db, &by).await {
        return Err(err(StatusCode::FORBIDDEN, "Konten anlegen kann nur der Founder."));
    }
    let username = n.username.trim().to_lowercase();
    if !valid_username(&username) {
        return Err(err(StatusCode::BAD_REQUEST, "Der Benutzername braucht 3 bis 24 Zeichen: Kleinbuchstaben, Zahlen, Punkt oder Unterstrich."));
    }
    let display = n.display_name.trim();
    if display.is_empty() || display.chars().count() > 32 {
        return Err(err(StatusCode::BAD_REQUEST, "Der Anzeigename braucht 1 bis 32 Zeichen."));
    }
    if n.password.chars().count() < 8 {
        return Err(err(StatusCode::BAD_REQUEST, "Das Passwort braucht mindestens 8 Zeichen."));
    }
    // the founder may leave e-mail and phone empty; given ones must be valid
    if !n.email.trim().is_empty() && !valid_email(&n.email) {
        return Err(err(StatusCode::BAD_REQUEST, "Die E-Mail-Adresse stimmt nicht. Lass das Feld leer oder gib eine gültige an."));
    }
    let phone = if n.phone.trim().is_empty() { String::new() } else {
        clean_phone(&n.phone).ok_or_else(|| err(StatusCode::BAD_REQUEST, "Die Telefonnummer stimmt nicht. Lass das Feld leer oder gib eine gültige an."))?
    };
    let hash = Argon2::default()
        .hash_password(n.password.as_bytes(), &SaltString::generate(&mut OsRng))
        .map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "Das Passwort konnte nicht gesichert werden."))?
        .to_string();
    let id = random_hex(16);
    let accent = if n.accent.len() == 7 && n.accent.starts_with('#') { n.accent.clone() } else { String::new() };
    sqlx::query("INSERT INTO accounts (id, username, display_name, email, password, created_at, phone, bio, accent, made_for) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, TRUE)")
        .bind(&id).bind(&username).bind(display).bind(n.email.trim().to_lowercase()).bind(hash).bind(now()).bind(phone)
        .bind(n.bio.chars().take(1000).collect::<String>()).bind(accent)
        .execute(&app.db).await
        .map_err(|_| err(StatusCode::CONFLICT, "Diesen Benutzernamen gibt es schon."))?;
    let _ = sqlx::raw_sql(NUMBERS).execute(&app.db).await;
    Ok(Json(json!({ "ok": true, "id": id })))
}

#[derive(Deserialize)]
struct PasswordChange {
    /// The keys to the chats, locked with the new password.
    #[serde(default)]
    wraps: Vec<history::Wrap>,
    old: String,
    new: String,
}

/// Changing the password needs the old one. Other sessions are signed out.
async fn change_password(State(app): State<App>, headers: HeaderMap, Json(p): Json<PasswordChange>) -> Res {
    let id = me(&app.db, &headers).await?;
    let stored: String = sqlx::query("SELECT password FROM accounts WHERE id = $1").bind(&id).fetch_one(&app.db).await.map(|r| r.get(0)).map_err(db_fail)?;
    let parsed = PasswordHash::new(&stored).map_err(db_fail)?;
    Argon2::default().verify_password(p.old.as_bytes(), &parsed).map_err(|_| err(StatusCode::UNAUTHORIZED, "Dein bisheriges Passwort stimmt nicht."))?;
    if p.new.chars().count() < 8 {
        return Err(err(StatusCode::BAD_REQUEST, "Das neue Passwort braucht mindestens 8 Zeichen."));
    }
    let hash = Argon2::default().hash_password(p.new.as_bytes(), &SaltString::generate(&mut OsRng)).map_err(db_fail)?.to_string();
    let mut tx = app.db.begin().await.map_err(db_fail)?;
    sqlx::query("UPDATE accounts SET password = $2 WHERE id = $1").bind(&id).bind(hash).execute(&mut *tx).await.map_err(db_fail)?;
    history::rewrap(&mut tx, &id, &p.wraps).await.map_err(db_fail)?;
    tx.commit().await.map_err(db_fail)?;
    let mine = token_hash(headers.get("authorization").and_then(|v| v.to_str().ok()).and_then(|v| v.strip_prefix("Bearer ")).unwrap_or(""));
    let _ = sqlx::query("DELETE FROM sessions WHERE account = $1 AND token <> $2").bind(&id).bind(mine).execute(&app.db).await;
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
struct Contact {
    email: String,
    phone: String,
}

async fn set_contact(State(app): State<App>, headers: HeaderMap, Json(c): Json<Contact>) -> Res {
    let id = me(&app.db, &headers).await?;
    if !valid_email(&c.email) {
        return Err(err(StatusCode::BAD_REQUEST, "Gib eine gültige E-Mail-Adresse an."));
    }
    let phone = clean_phone(&c.phone).ok_or_else(|| err(StatusCode::BAD_REQUEST, "Gib eine gültige Telefonnummer an, zum Beispiel +49 170 1234567."))?;
    sqlx::query("UPDATE accounts SET email = $2, phone = $3 WHERE id = $1").bind(&id).bind(c.email.trim().to_lowercase()).bind(phone).execute(&app.db).await.map_err(db_fail)?;
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
struct ProfileText {
    #[serde(default)]
    display_name: String,
    #[serde(default)]
    bio: String,
    #[serde(default)]
    accent: String,
    /// Left out by older apps: then the look stays as it is.
    #[serde(default)]
    look: Option<Value>,
}

async fn set_profile(State(app): State<App>, headers: HeaderMap, Json(p): Json<ProfileText>) -> Res {
    let id = me(&app.db, &headers).await?;
    let display = p.display_name.trim();
    if !display.is_empty() && display.chars().count() <= 32 {
        sqlx::query("UPDATE accounts SET display_name = $2 WHERE id = $1").bind(&id).bind(display).execute(&app.db).await.map_err(db_fail)?;
    }
    let accent = if p.accent.len() == 7 && p.accent.starts_with('#') { p.accent.clone() } else { String::new() };
    sqlx::query("UPDATE accounts SET bio = $2, accent = $3 WHERE id = $1").bind(&id).bind(p.bio.chars().take(1000).collect::<String>()).bind(accent).execute(&app.db).await.map_err(db_fail)?;
    if let Some(l) = &p.look {
        sqlx::query("UPDATE accounts SET look = $2 WHERE id = $1").bind(&id).bind(clean_look(l).to_string()).execute(&app.db).await.map_err(db_fail)?;
    }
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
struct Board {
    #[serde(default)]
    fav: String,
    #[serde(default)]
    rotation: Vec<String>,
    #[serde(default)]
    likes: Vec<String>,
    #[serde(default)]
    pronouns: String,
}

#[derive(Deserialize)]
struct Presence {
    presence: String,
}

/// Online, busy, do not disturb, offline or your own status, as your friends see the dot.
async fn set_presence(State(app): State<App>, headers: HeaderMap, Json(p): Json<Presence>) -> Res {
    let id = me(&app.db, &headers).await?;
    let p = match p.presence.as_str() {
        x @ ("online" | "busy" | "dnd" | "offline" | "custom") => x,
        _ => "online",
    };
    sqlx::query("UPDATE accounts SET presence = $2 WHERE id = $1").bind(&id).bind(p).execute(&app.db).await.map_err(db_fail)?;
    Ok(Json(json!({ "ok": true })))
}

/// The games on your profile board, and the pronouns.
async fn set_board(State(app): State<App>, headers: HeaderMap, Json(b): Json<Board>) -> Res {
    let id = me(&app.db, &headers).await?;
    let clean = |s: &str| s.trim().chars().filter(|c| !c.is_control()).take(48).collect::<String>();
    let list = |l: &[String]| l.iter().map(|s| clean(s)).filter(|s| !s.is_empty()).take(8).collect::<Vec<_>>();
    let v = json!({ "fav": clean(&b.fav), "rotation": list(&b.rotation), "likes": list(&b.likes), "pronouns": b.pronouns.trim().chars().filter(|c| !c.is_control()).take(40).collect::<String>() });
    sqlx::query("UPDATE accounts SET board = $2 WHERE id = $1").bind(&id).bind(v.to_string()).execute(&app.db).await.map_err(db_fail)?;
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
struct Shown {
    #[serde(default)]
    codes: Vec<String>,
    #[serde(default)]
    tiers: Vec<String>,
    #[serde(default)]
    order: Vec<String>,
    #[serde(default)]
    hidden: Vec<String>,
}

async fn set_shown(State(app): State<App>, headers: HeaderMap, Json(b): Json<Shown>) -> Res {
    let id = me(&app.db, &headers).await?;
    let ok = |s: &&String, max: usize| s.len() <= max && s.chars().all(|c| c.is_ascii_graphic());
    let codes: Vec<&String> = b.codes.iter().filter(|c| ok(c, 800)).take(24).collect();
    let tiers: Vec<&String> = b.tiers.iter().filter(|c| ok(c, 40)).take(6).collect();
    let keys: Vec<&String> = b.order.iter().filter(|c| ok(c, 40)).take(40).collect();
    let hidden: Vec<&String> = b.hidden.iter().filter(|c| ok(c, 40)).take(40).collect();
    let v = json!({ "codes": codes, "tiers": tiers, "order": keys, "hidden": hidden });
    sqlx::query("UPDATE accounts SET shown = $2 WHERE id = $1").bind(&id).bind(v.to_string()).execute(&app.db).await.map_err(db_fail)?;
    Ok(Json(json!({ "ok": true })))
}

/// Friends you and someone else both have.
async fn mutual(State(app): State<App>, headers: HeaderMap, Path(other): Path<String>) -> Res {
    let id = me(&app.db, &headers).await?;
    let rows = sqlx::query(
        "SELECT x FROM (SELECT CASE WHEN a = $1 THEN b ELSE a END AS x FROM friends WHERE (a = $1 OR b = $1) AND state = 'friends') mine
         WHERE x <> $2 AND EXISTS (SELECT 1 FROM friends f WHERE f.state = 'friends' AND ((f.a = $2 AND f.b = mine.x) OR (f.b = $2 AND f.a = mine.x)))
         LIMIT 100",
    )
    .bind(&id)
    .bind(&other)
    .fetch_all(&app.db)
    .await
    .unwrap_or_default();
    let mut list = Vec::new();
    for r in rows {
        if let Some(p) = profile(&app.db, &r.get::<String, _>(0)).await {
            list.push(p);
        }
    }
    Ok(Json(json!({ "friends": list })))
}

fn image_ok(b: &[u8]) -> bool {
    b.starts_with(&[0x89, b'P', b'N', b'G']) || b.starts_with(&[0xFF, 0xD8, 0xFF]) || b.starts_with(b"GIF8") || (b.len() > 12 && &b[0..4] == b"RIFF" && &b[8..12] == b"WEBP")
}

async fn store_picture(db: &PgPool, id: &str, kind: &str, body: &[u8]) -> Res {
    if kind == "dot" && (body.len() > 128 * 1024 || !(body.is_empty() || body.starts_with(&[0x89, b'P', b'N', b'G']))) {
        return Err(err(StatusCode::BAD_REQUEST, "Dieser Status-Punkt ist zu groß."));
    }
    if body.is_empty() {
        let q = match kind {
            "avatar" => "UPDATE accounts SET avatar = NULL, avatar_v = $2 WHERE id = $1",
            "dot" => "UPDATE accounts SET dot = NULL, dot_v = $2 WHERE id = $1",
            _ => "UPDATE accounts SET banner = NULL, banner_v = $2 WHERE id = $1",
        };
        sqlx::query(q).bind(id).bind(0i64).execute(db).await.map_err(db_fail)?;
        return Ok(Json(json!({ "ok": true })));
    }
    if !image_ok(body) {
        return Err(err(StatusCode::BAD_REQUEST, "Nur PNG, JPG, WebP oder GIF."));
    }
    let q = match kind {
        "avatar" => "UPDATE accounts SET avatar = $2, avatar_v = $3 WHERE id = $1",
        "dot" => "UPDATE accounts SET dot = $2, dot_v = $3 WHERE id = $1",
        _ => "UPDATE accounts SET banner = $2, banner_v = $3 WHERE id = $1",
    };
    let v = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(1);
    sqlx::query(q).bind(id).bind(body).bind(v).execute(db).await.map_err(db_fail)?;
    Ok(Json(json!({ "ok": true, "v": v })))
}

async fn put_picture(State(app): State<App>, headers: HeaderMap, Path(kind): Path<String>, body: axum::body::Bytes) -> Res {
    let id = me(&app.db, &headers).await?;
    if kind != "avatar" && kind != "banner" && kind != "dot" {
        return Err(err(StatusCode::NOT_FOUND, "Gibt es nicht."));
    }
    store_picture(&app.db, &id, &kind, &body).await
}

/// The founder sets the picture of an account they made.
async fn admin_picture(State(app): State<App>, headers: HeaderMap, Path((id, kind)): Path<(String, String)>, body: axum::body::Bytes) -> Res {
    let (by, is_admin) = staff(&app.db, &headers).await?;
    if !is_admin {
        return Err(err(StatusCode::FORBIDDEN, "Nur für Admins."));
    }
    if kind != "avatar" && kind != "banner" {
        return Err(err(StatusCode::NOT_FOUND, "Gibt es nicht."));
    }
    if id != by && is_founder(&app.db, &id).await {
        return Err(err(StatusCode::FORBIDDEN, FOUNDER_ONLY));
    }
    let r = store_picture(&app.db, &id, &kind, &body).await?;
    let _ = sqlx::query("INSERT INTO staff_log (id, by_id, target, action, detail, created_at) VALUES ($1, $2, $3, $4, '', $5)")
        .bind(random_hex(8)).bind(&by).bind(&id).bind(format!("picture_{kind}")).bind(now()).execute(&app.db).await;
    tell(&app.db, &id, "profile", if kind == "banner" { "Das SUBNET-Team hat dein Banner geändert." } else { "Das SUBNET-Team hat dein Profilbild geändert." }).await;
    Ok(r)
}

/// A note for someone that arrives with their next sync, as a grant that carries no months.
async fn tell(db: &PgPool, id: &str, kind: &str, note: &str) {
    let _ = sqlx::query("INSERT INTO grants (id, account, kind, months, created_at, note) VALUES ($1, $2, $3, 0, $4, $5)")
        .bind(random_hex(8)).bind(id).bind(kind).bind(now()).bind(note).execute(db).await;
}

async fn get_picture(State(app): State<App>, Path((id, kind)): Path<(String, String)>) -> axum::response::Response {
    use axum::response::IntoResponse;
    let q = match kind.as_str() { "avatar" => "SELECT avatar FROM accounts WHERE id = $1", "banner" => "SELECT banner FROM accounts WHERE id = $1", "dot" => "SELECT dot FROM accounts WHERE id = $1", _ => return StatusCode::NOT_FOUND.into_response() };
    let bytes: Option<Vec<u8>> = sqlx::query(q).bind(&id).fetch_optional(&app.db).await.ok().flatten().and_then(|r| r.get::<Option<Vec<u8>>, _>(0));
    match bytes {
        Some(b) => {
            let ct = if b.starts_with(&[0x89, b'P']) { "image/png" } else if b.starts_with(b"GIF8") { "image/gif" } else if b.starts_with(b"RIFF") { "image/webp" } else { "image/jpeg" };
            ([(axum::http::header::CONTENT_TYPE, ct), (axum::http::header::CACHE_CONTROL, "public, max-age=31536000")], b).into_response()
        }
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

/// A linked uplink can move again after 14 days.
const UPLINK_LOCK: i64 = 14 * 86_400;

async fn my_uplinks(State(app): State<App>, headers: HeaderMap) -> Res {
    let id = me(&app.db, &headers).await?;
    let rows = sqlx::query(
        "SELECT u.id, u.owner, u.holder, u.server_id, u.server_name, u.linked_at, o.username, h.username FROM uplinks u \
         JOIN accounts o ON o.id = u.owner JOIN accounts h ON h.id = u.holder WHERE u.holder = $1 OR u.owner = $1 ORDER BY u.created_at",
    )
    .bind(&id)
    .fetch_all(&app.db)
    .await
    .map_err(db_fail)?;
    let list: Vec<Value> = rows
        .iter()
        .map(|r| {
            let linked: i64 = r.get(5);
            json!({
                "id": r.get::<String, _>(0),
                "mine": r.get::<String, _>(1) == id,
                "held": r.get::<String, _>(2) == id,
                "server_id": r.get::<String, _>(3),
                "server_name": r.get::<String, _>(4),
                "linked_at": linked,
                "free_at": if linked == 0 { 0 } else { linked + UPLINK_LOCK },
                "owner": r.get::<String, _>(6),
                "holder": r.get::<String, _>(7),
            })
        })
        .collect();
    Ok(Json(json!({ "uplinks": list, "now": now() })))
}

#[derive(Deserialize, Default)]
struct UplinkAct {
    #[serde(default)]
    server_id: String,
    #[serde(default)]
    server_name: String,
    #[serde(default)]
    username: String,
}

async fn uplink_act(State(app): State<App>, headers: HeaderMap, Path((uid, action)): Path<(String, String)>, body: Option<Json<UplinkAct>>) -> Res {
    let me_id = me(&app.db, &headers).await?;
    let b = body.map(|b| b.0).unwrap_or_default();
    let db = &app.db;
    let row = sqlx::query("SELECT owner, holder, server_id, linked_at FROM uplinks WHERE id = $1").bind(&uid).fetch_optional(db).await.map_err(db_fail)?
        .ok_or_else(|| err(StatusCode::NOT_FOUND, "Diesen Uplink gibt es nicht mehr."))?;
    let (owner, holder, server, linked): (String, String, String, i64) = (row.get(0), row.get(1), row.get(2), row.get(3));
    let locked = linked > 0 && now() < linked + UPLINK_LOCK;
    let lock_msg = || err(StatusCode::CONFLICT, "Ein gelinkter Uplink bleibt 14 Tage auf seinem Server. Danach kannst du ihn lösen.");
    match action.as_str() {
        "link" => {
            if holder != me_id {
                return Err(err(StatusCode::FORBIDDEN, "Dieser Uplink gehört gerade jemand anderem."));
            }
            if !server.is_empty() {
                return Err(err(StatusCode::CONFLICT, "Dieser Uplink ist schon gelinkt. Löse ihn zuerst."));
            }
            let sid = b.server_id.trim();
            if sid.is_empty() || sid.len() > 64 {
                return Err(err(StatusCode::BAD_REQUEST, "Wähl einen Server aus."));
            }
            sqlx::query("UPDATE uplinks SET server_id = $2, server_name = $3, linked_at = $4 WHERE id = $1")
                .bind(&uid).bind(sid).bind(b.server_name.chars().take(64).collect::<String>()).bind(now())
                .execute(db).await.map_err(db_fail)?;
        }
        "unlink" => {
            if holder != me_id {
                return Err(err(StatusCode::FORBIDDEN, "Dieser Uplink gehört gerade jemand anderem."));
            }
            if locked {
                return Err(lock_msg());
            }
            sqlx::query("UPDATE uplinks SET server_id = '', server_name = '', linked_at = 0 WHERE id = $1").bind(&uid).execute(db).await.map_err(db_fail)?;
        }
        "transfer" => {
            if owner != me_id || holder != me_id {
                return Err(err(StatusCode::FORBIDDEN, "Übertragen kannst du nur deine eigenen Uplinks."));
            }
            if !server.is_empty() {
                return Err(err(StatusCode::CONFLICT, "Löse den Uplink zuerst von seinem Server."));
            }
            let user = b.username.trim().trim_start_matches('@').to_lowercase();
            let to: String = sqlx::query("SELECT id FROM accounts WHERE username = $1").bind(&user).fetch_optional(db).await.map_err(db_fail)?
                .map(|r| r.get(0)).ok_or_else(|| err(StatusCode::NOT_FOUND, "Diesen Benutzernamen gibt es nicht."))?;
            if to == me_id {
                return Err(err(StatusCode::BAD_REQUEST, "Der Uplink gehört dir schon."));
            }
            sqlx::query("UPDATE uplinks SET holder = $2 WHERE id = $1").bind(&uid).bind(&to).execute(db).await.map_err(db_fail)?;
        }
        "withdraw" => {
            if owner != me_id || holder == me_id {
                return Err(err(StatusCode::BAD_REQUEST, "Dieser Uplink ist bei dir."));
            }
            if locked {
                return Err(lock_msg());
            }
            sqlx::query("UPDATE uplinks SET holder = owner, server_id = '', server_name = '', linked_at = 0 WHERE id = $1").bind(&uid).execute(db).await.map_err(db_fail)?;
        }
        _ => return Err(err(StatusCode::NOT_FOUND, "Gibt es nicht.")),
    }
    Ok(Json(json!({ "ok": true })))
}

/// How often a server is linked, for its level.
async fn server_uplinks(State(app): State<App>, Path(sid): Path<String>) -> Res {
    let n: i64 = sqlx::query("SELECT COUNT(*) FROM uplinks WHERE server_id = $1").bind(&sid).fetch_one(&app.db).await.map(|r| r.get(0)).unwrap_or(0);
    Ok(Json(json!({ "count": n })))
}

#[derive(Deserialize)]
struct UsernameChange {
    username: String,
    password: String,
}

/// A new username, at most once every 360 days. Needs the password.
async fn change_username(State(app): State<App>, headers: HeaderMap, Json(u): Json<UsernameChange>) -> Res {
    const GAP: i64 = 360 * 86_400;
    let id = me(&app.db, &headers).await?;
    let row = sqlx::query("SELECT password, username, username_changed_at, username_locked FROM accounts WHERE id = $1").bind(&id).fetch_one(&app.db).await.map_err(db_fail)?;
    let (stored, old, last): (String, String, i64) = (row.get(0), row.get(1), row.get(2));
    let parsed = PasswordHash::new(&stored).map_err(db_fail)?;
    Argon2::default().verify_password(u.password.as_bytes(), &parsed).map_err(|_| err(StatusCode::UNAUTHORIZED, "Das Passwort stimmt nicht."))?;
    if row.get::<bool, _>(3) {
        return Err(err(StatusCode::FORBIDDEN, "Dein Benutzername ist vom SUBNET-Team gesperrt und kann nicht geändert werden."));
    }
    let username = u.username.trim().trim_start_matches('@').to_lowercase();
    if username == old {
        return Err(err(StatusCode::BAD_REQUEST, "Das ist schon dein Benutzername."));
    }
    if !valid_username(&username) {
        return Err(err(StatusCode::BAD_REQUEST, "Der Benutzername braucht 3 bis 24 Zeichen: Kleinbuchstaben, Zahlen, Punkt oder Unterstrich."));
    }
    if last > 0 && now() < last + GAP {
        let days = (last + GAP - now() + 86_399) / 86_400;
        return Err(err(StatusCode::CONFLICT, &format!("Deinen Benutzernamen kannst du nur einmal alle 360 Tage ändern. Wieder möglich in {days} Tagen.")));
    }
    sqlx::query("UPDATE accounts SET username = $2, username_changed_at = $3 WHERE id = $1")
        .bind(&id).bind(&username).bind(now())
        .execute(&app.db).await
        .map_err(|_| err(StatusCode::CONFLICT, "Diesen Benutzernamen gibt es schon."))?;
    Ok(Json(json!({ "ok": true, "username": username, "next": now() + GAP })))
}

/// Numbers for the team's overview.
async fn admin_stats(State(app): State<App>, headers: HeaderMap) -> Res {
    staff(&app.db, &headers).await?;
    let one = |q: &'static str| {
        let db = app.db.clone();
        async move { sqlx::query(q).bind(now()).fetch_one(&db).await.map(|r| r.get::<i64, _>(0)).unwrap_or(0) }
    };
    Ok(Json(json!({
        "accounts": one("SELECT COUNT(*) FROM accounts WHERE $1 > 0").await,
        "online": one("SELECT COUNT(*) FROM accounts WHERE last_seen > $1 - 40").await,
        "today": one("SELECT COUNT(*) FROM accounts WHERE created_at > $1 - 86400").await,
        "week": one("SELECT COUNT(*) FROM accounts WHERE last_seen > $1 - 604800").await,
        "banned": one("SELECT COUNT(*) FROM accounts WHERE banned AND $1 > 0").await,
        "muted": one("SELECT COUNT(*) FROM accounts WHERE muted_until > $1").await,
        "reports": one("SELECT COUNT(*) FROM reports WHERE state = 'open' AND $1 > 0").await,
        "mail": one("SELECT COUNT(*) FROM mail WHERE $1 > 0").await,
        "uplinks": one("SELECT COUNT(*) FROM uplinks WHERE $1 > 0").await,
    })))
}

#[derive(Deserialize)]
struct Page {
    #[serde(default)]
    page: i64,
}

/// The team log, a page of 25 at a time, with how many pages there are.
async fn admin_log(State(app): State<App>, headers: HeaderMap, axum::extract::Query(p): axum::extract::Query<Page>) -> Res {
    staff(&app.db, &headers).await?;
    const PER: i64 = 25;
    let total: i64 = sqlx::query("SELECT COUNT(*) FROM staff_log").fetch_one(&app.db).await.map(|r| r.get(0)).unwrap_or(0);
    let pages = ((total + PER - 1) / PER).max(1);
    let page = p.page.clamp(0, pages - 1);
    let rows = sqlx::query(
        "SELECT l.action, l.detail, l.created_at, COALESCE(b.username, ''), COALESCE(t.username, '') FROM staff_log l \
         LEFT JOIN accounts b ON b.id = l.by_id LEFT JOIN accounts t ON t.id = l.target ORDER BY l.created_at DESC LIMIT $1 OFFSET $2",
    )
    .bind(PER)
    .bind(page * PER)
    .fetch_all(&app.db)
    .await
    .map_err(db_fail)?;
    let list: Vec<Value> = rows.iter().map(|r| json!({ "action": r.get::<String, _>(0), "detail": r.get::<String, _>(1), "at": r.get::<i64, _>(2), "by": r.get::<String, _>(3), "target": r.get::<String, _>(4) })).collect();
    Ok(Json(json!({ "log": list, "page": page, "pages": pages, "total": total })))
}
