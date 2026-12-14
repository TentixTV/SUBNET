//! Find your Mate: quests for exactly one teammate, with an optional Shard bounty held
//! in trust until both are done. Real-money bounties come later and are refused here.

use axum::{extract::{Path, State}, http::{HeaderMap, StatusCode}, Json};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::{PgPool, Row};

use super::{err, me, now, random_hex, App, Res};

pub const SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS quests (
    id TEXT PRIMARY KEY,
    owner TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    game TEXT NOT NULL,
    title TEXT NOT NULL,
    body TEXT NOT NULL DEFAULT '',
    mode TEXT NOT NULL DEFAULT 'text',
    tags TEXT NOT NULL DEFAULT '[]',
    slot TEXT NOT NULL DEFAULT '',
    currency TEXT NOT NULL DEFAULT 'none',
    amount BIGINT NOT NULL DEFAULT 0,
    state TEXT NOT NULL DEFAULT 'open',
    helper TEXT NOT NULL DEFAULT '',
    done_at BIGINT NOT NULL DEFAULT 0,
    created_at BIGINT NOT NULL,
    updated_at BIGINT NOT NULL
);
CREATE TABLE IF NOT EXISTS quest_requests (
    quest TEXT NOT NULL REFERENCES quests(id) ON DELETE CASCADE,
    account TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    note TEXT NOT NULL DEFAULT '',
    created_at BIGINT NOT NULL,
    PRIMARY KEY (quest, account)
);
CREATE TABLE IF NOT EXISTS quest_msgs (
    id TEXT PRIMARY KEY,
    quest TEXT NOT NULL REFERENCES quests(id) ON DELETE CASCADE,
    sender TEXT NOT NULL,
    text TEXT NOT NULL,
    created_at BIGINT NOT NULL
);
ALTER TABLE quests ADD COLUMN IF NOT EXISTS meta TEXT NOT NULL DEFAULT '{}';
ALTER TABLE quests ADD COLUMN IF NOT EXISTS voice TEXT NOT NULL DEFAULT '';
CREATE TABLE IF NOT EXISTS quest_kudos (
    quest TEXT NOT NULL REFERENCES quests(id) ON DELETE CASCADE,
    from_id TEXT NOT NULL,
    to_id TEXT NOT NULL,
    created_at BIGINT NOT NULL,
    PRIMARY KEY (quest, from_id)
);
CREATE TABLE IF NOT EXISTS shard_log (
    id TEXT PRIMARY KEY,
    account TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    amount BIGINT NOT NULL,
    note TEXT NOT NULL,
    created_at BIGINT NOT NULL
);
"#;

/// After the helper marked it done, the owner has this long before it pays out by itself.
const AUTO_RELEASE: i64 = 48 * 3600;

fn bad(m: &str) -> (StatusCode, Json<Value>) {
    err(StatusCode::BAD_REQUEST, m)
}

fn fail<E>(_: E) -> (StatusCode, Json<Value>) {
    err(StatusCode::INTERNAL_SERVER_ERROR, "Das hat gerade nicht geklappt. Versuch es gleich noch einmal.")
}

async fn log(db: &PgPool, account: &str, amount: i64, note: &str) {
    let _ = sqlx::query("INSERT INTO shard_log (id, account, amount, note, created_at) VALUES ($1, $2, $3, $4, $5)")
        .bind(random_hex(8)).bind(account).bind(amount).bind(note).bind(now()).execute(db).await;
}

/// Shard-Pionier: everyone who got Shards gets it, but only from SUBNET 1.0 on.
/// Until then the first Shards are only remembered.
pub const PIONEER_LIVE: bool = false;

/// Counts Shards someone received; the first ones ever are remembered.
pub async fn earned(db: &PgPool, account: &str, n: i64) {
    let _ = sqlx::query("UPDATE accounts SET shards_earned = shards_earned + $2, shards_first_at = CASE WHEN shards_first_at = 0 THEN $3 ELSE shards_first_at END WHERE id = $1")
        .bind(account).bind(n).bind(now()).execute(db).await;
    if PIONEER_LIVE {
        pioneers(db).await;
    }
}

/// Hands out Shard-Pionier to everyone who has had Shards and does not wear it yet.
pub async fn pioneers(db: &PgPool) {
    let _ = sqlx::query("UPDATE accounts SET badges = array_append(badges, 'shard') WHERE shards_first_at > 0 AND NOT ('shard' = ANY(badges))").execute(db).await;
}

async fn spent(db: &PgPool, account: &str, n: i64) {
    let _ = sqlx::query("UPDATE accounts SET shards_spent = shards_spent + $2 WHERE id = $1").bind(account).bind(n).execute(db).await;
}

/// Pays out quests whose helper waited long enough.
async fn settle(db: &PgPool) {
    let due = sqlx::query("SELECT id FROM quests WHERE state = 'pending' AND done_at > 0 AND done_at < $1")
        .bind(now() - AUTO_RELEASE).fetch_all(db).await.unwrap_or_default();
    for r in due {
        let id: String = r.get(0);
        let _ = release(db, &id).await;
    }
}

async fn release(db: &PgPool, id: &str) -> Result<(), (StatusCode, Json<Value>)> {
    let mut tx = db.begin().await.map_err(fail)?;
    let q = sqlx::query("SELECT helper, currency, amount, title, owner FROM quests WHERE id = $1 AND state IN ('pending', 'session', 'matched', 'disputed') FOR UPDATE")
        .bind(id).fetch_optional(&mut *tx).await.map_err(fail)?.ok_or_else(|| bad("Diese Quest kann gerade nicht ausgezahlt werden."))?;
    let (helper, cur, amount, title, owner): (String, String, i64, String, String) = (q.get(0), q.get(1), q.get(2), q.get(3), q.get(4));
    if cur == "shards" && amount > 0 {
        sqlx::query("UPDATE accounts SET shards = shards + $2 WHERE id = $1").bind(&helper).bind(amount).execute(&mut *tx).await.map_err(fail)?;
    }
    sqlx::query("UPDATE quests SET state = 'done', updated_at = $2 WHERE id = $1").bind(id).bind(now()).execute(&mut *tx).await.map_err(fail)?;
    tx.commit().await.map_err(fail)?;
    if cur == "shards" && amount > 0 {
        log(db, &helper, amount, &format!("Bounty für „{title}“")).await;
        earned(db, &helper, amount).await;
        spent(db, &owner, amount).await;
    }
    Ok(())
}

async fn refund(db: &PgPool, id: &str, to_state: &str) -> Result<(), (StatusCode, Json<Value>)> {
    let mut tx = db.begin().await.map_err(fail)?;
    let q = sqlx::query("SELECT owner, currency, amount, title FROM quests WHERE id = $1 AND state NOT IN ('done', 'cancelled') FOR UPDATE")
        .bind(id).fetch_optional(&mut *tx).await.map_err(fail)?.ok_or_else(|| bad("Diese Quest ist schon beendet."))?;
    let (owner, cur, amount, title): (String, String, i64, String) = (q.get(0), q.get(1), q.get(2), q.get(3));
    if cur == "shards" && amount > 0 {
        sqlx::query("UPDATE accounts SET shards = shards + $2 WHERE id = $1").bind(&owner).bind(amount).execute(&mut *tx).await.map_err(fail)?;
    }
    sqlx::query("UPDATE quests SET state = $2, updated_at = $3 WHERE id = $1").bind(id).bind(to_state).bind(now()).execute(&mut *tx).await.map_err(fail)?;
    tx.commit().await.map_err(fail)?;
    if cur == "shards" && amount > 0 {
        log(db, &owner, amount, &format!("Zurück aus der Treuhand: „{title}“")).await;
    }
    Ok(())
}

async fn card(db: &PgPool, r: &sqlx::postgres::PgRow, me_id: &str) -> Value {
    let id: String = r.get("id");
    let owner: String = r.get("owner");
    let helper: String = r.get("helper");
    let who = |acc: String| async move {
        if acc.is_empty() {
            return Value::Null;
        }
        let kudos: i64 = sqlx::query("SELECT COUNT(*) FROM quest_kudos WHERE to_id = $1").bind(&acc).fetch_one(db).await.map(|r| r.get(0)).unwrap_or(0);
        let played: i64 = sqlx::query("SELECT COUNT(*) FROM quests WHERE state = 'done' AND (owner = $1 OR helper = $1)").bind(&acc).fetch_one(db).await.map(|r| r.get(0)).unwrap_or(0);
        sqlx::query("SELECT username, display_name, accent, avatar_v FROM accounts WHERE id = $1").bind(&acc).fetch_optional(db).await.ok().flatten()
            .map(|a| json!({ "id": acc, "username": a.get::<String, _>(0), "display_name": a.get::<String, _>(1), "accent": a.get::<String, _>(2), "avatar_v": a.get::<i64, _>(3), "kudos": kudos, "played": played }))
            .unwrap_or(Value::Null)
    };
    let mine = owner == me_id;
    let requests: Vec<Value> = if mine {
        let rows = sqlx::query("SELECT r.account, r.note, a.username, a.display_name, a.accent FROM quest_requests r JOIN accounts a ON a.id = r.account WHERE r.quest = $1 ORDER BY r.created_at")
            .bind(&id).fetch_all(db).await.unwrap_or_default();
        rows.iter().map(|x| json!({ "id": x.get::<String, _>(0), "note": x.get::<String, _>(1), "username": x.get::<String, _>(2), "display_name": x.get::<String, _>(3), "accent": x.get::<String, _>(4) })).collect()
    } else {
        Vec::new()
    };
    let asked = sqlx::query("SELECT 1 FROM quest_requests WHERE quest = $1 AND account = $2").bind(&id).bind(me_id).fetch_optional(db).await.ok().flatten().is_some();
    let inside = mine || (!helper.is_empty() && helper == me_id);
    let thanked = sqlx::query("SELECT 1 FROM quest_kudos WHERE quest = $1 AND from_id = $2").bind(&id).bind(me_id).fetch_optional(db).await.ok().flatten().is_some();
    let asks: i64 = sqlx::query("SELECT COUNT(*) FROM quest_requests WHERE quest = $1").bind(&id).fetch_one(db).await.map(|r| r.get(0)).unwrap_or(0);
    json!({
        "id": id, "game": r.get::<String, _>("game"), "title": r.get::<String, _>("title"), "body": r.get::<String, _>("body"),
        "mode": r.get::<String, _>("mode"), "tags": serde_json::from_str::<Value>(&r.get::<String, _>("tags")).unwrap_or(json!([])),
        "slot": r.get::<String, _>("slot"), "currency": r.get::<String, _>("currency"), "amount": r.get::<i64, _>("amount"),
        "state": r.get::<String, _>("state"), "done_at": r.get::<i64, _>("done_at"), "created_at": r.get::<i64, _>("created_at"),
        "owner": who(owner).await, "helper": who(helper).await, "mine": mine, "asked": asked, "requests": requests,
        "meta": serde_json::from_str::<Value>(&r.get::<String, _>("meta")).unwrap_or(json!({})),
        "voice": if inside { r.get::<String, _>("voice") } else { String::new() }, "thanked": thanked, "asks": asks,
    })
}

/// The open feed and your own quests, plus your Shards and what sits in trust.
pub async fn list(State(app): State<App>, headers: HeaderMap) -> Res {
    let me_id = me(&app.db, &headers).await?;
    settle(&app.db).await;
    let open = sqlx::query("SELECT * FROM quests WHERE state = 'open' AND owner <> $1 ORDER BY created_at DESC LIMIT 80").bind(&me_id).fetch_all(&app.db).await.unwrap_or_default();
    let mine = sqlx::query("SELECT * FROM quests WHERE (owner = $1 OR helper = $1) AND (state NOT IN ('done', 'cancelled') OR updated_at > $2) ORDER BY updated_at DESC LIMIT 60")
        .bind(&me_id).bind(now() - 14 * 86400).fetch_all(&app.db).await.unwrap_or_default();
    let mut feed = Vec::new();
    for r in &open {
        feed.push(card(&app.db, r, &me_id).await);
    }
    let mut own = Vec::new();
    for r in &mine {
        own.push(card(&app.db, r, &me_id).await);
    }
    let shards: i64 = sqlx::query("SELECT shards FROM accounts WHERE id = $1").bind(&me_id).fetch_one(&app.db).await.map(|r| r.get(0)).unwrap_or(0);
    let held: i64 = sqlx::query("SELECT COALESCE(SUM(amount), 0)::BIGINT FROM quests WHERE owner = $1 AND currency = 'shards' AND state NOT IN ('done', 'cancelled')")
        .bind(&me_id).fetch_one(&app.db).await.map(|r| r.get(0)).unwrap_or(0);
    Ok(Json(json!({ "feed": feed, "mine": own, "shards": shards, "held": held })))
}

#[derive(Deserialize)]
pub struct NewQuest {
    game: String,
    title: String,
    #[serde(default)]
    body: String,
    #[serde(default)]
    mode: String,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    slot: String,
    #[serde(default)]
    currency: String,
    #[serde(default)]
    amount: i64,
    /// age, language, platform, level, voice channel wanted
    #[serde(default)]
    meta: Value,
}

pub async fn create(State(app): State<App>, headers: HeaderMap, Json(q): Json<NewQuest>) -> Res {
    let me_id = me(&app.db, &headers).await?;
    let clip = |s: &str, n: usize| s.trim().chars().take(n).collect::<String>();
    let (game, title, body, slot) = (clip(&q.game, 40), clip(&q.title, 80), clip(&q.body, 600), clip(&q.slot, 40));
    if game.is_empty() || title.is_empty() {
        return Err(bad("Gib ein Spiel und einen Titel an."));
    }
    let mode = if ["text", "textfirst", "voice"].contains(&q.mode.as_str()) { q.mode.clone() } else { "text".into() };
    let tags: Vec<String> = q.tags.iter().map(|t| clip(t, 24)).filter(|t| !t.is_empty()).take(6).collect();
    let (currency, amount) = match q.currency.as_str() {
        "shards" if q.amount > 0 => ("shards", q.amount.min(1_000_000)),
        "money" => return Err(bad("Echtgeld-Bounties kommen mit SUBNET 1.0.")),
        _ => ("none", 0),
    };
    // only short, known fields survive
    let mut meta = serde_json::Map::new();
    for k in ["age", "lang", "platform", "level"] {
        if let Some(v) = q.meta[k].as_str() {
            meta.insert(k.into(), json!(clip(v, 24)));
        }
    }
    meta.insert("voice".into(), json!(q.meta["voice"].as_bool().unwrap_or(false)));
    let open: i64 = sqlx::query("SELECT COUNT(*) FROM quests WHERE owner = $1 AND state = 'open'").bind(&me_id).fetch_one(&app.db).await.map(|r| r.get(0)).unwrap_or(0);
    if open >= 5 {
        return Err(bad("Du hast schon 5 offene Quests. Schließ eine, bevor du eine neue anlegst."));
    }
    let id = random_hex(8);
    let mut tx = app.db.begin().await.map_err(fail)?;
    if currency == "shards" {
        let took = sqlx::query("UPDATE accounts SET shards = shards - $2 WHERE id = $1 AND shards >= $2").bind(&me_id).bind(amount).execute(&mut *tx).await.map_err(fail)?;
        if took.rows_affected() == 0 {
            return Err(bad("Dafür hast du nicht genug Shards."));
        }
    }
    sqlx::query("INSERT INTO quests (id, owner, game, title, body, mode, tags, slot, currency, amount, created_at, updated_at, meta) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $11, $12)")
        .bind(&id).bind(&me_id).bind(&game).bind(&title).bind(&body).bind(&mode).bind(json!(tags).to_string()).bind(&slot).bind(currency).bind(amount).bind(now()).bind(Value::Object(meta).to_string())
        .execute(&mut *tx).await.map_err(fail)?;
    tx.commit().await.map_err(fail)?;
    if currency == "shards" {
        log(&app.db, &me_id, -amount, &format!("In Treuhand: „{title}“")).await;
    }
    Ok(Json(json!({ "id": id })))
}

#[derive(Deserialize)]
pub struct Ask {
    #[serde(default)]
    note: String,
}

pub async fn ask(State(app): State<App>, headers: HeaderMap, Path(id): Path<String>, Json(a): Json<Ask>) -> Res {
    let me_id = me(&app.db, &headers).await?;
    let q = sqlx::query("SELECT owner, state FROM quests WHERE id = $1").bind(&id).fetch_optional(&app.db).await.ok().flatten().ok_or_else(|| bad("Diese Quest gibt es nicht mehr."))?;
    if q.get::<String, _>(0) == me_id {
        return Err(bad("Das ist deine eigene Quest."));
    }
    if q.get::<String, _>(1) != "open" {
        return Err(bad("Für diese Quest hat sich schon jemand gefunden."));
    }
    let note: String = a.note.trim().chars().take(240).collect();
    sqlx::query("INSERT INTO quest_requests (quest, account, note, created_at) VALUES ($1, $2, $3, $4) ON CONFLICT (quest, account) DO UPDATE SET note = EXCLUDED.note")
        .bind(&id).bind(&me_id).bind(note).bind(now()).execute(&app.db).await.map_err(fail)?;
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
pub struct Act {
    action: String,
    #[serde(default)]
    account: String,
}

/// Moves a quest along: accept, start, done, release, cancel, dispute, withdraw.
pub async fn act(State(app): State<App>, headers: HeaderMap, Path(id): Path<String>, Json(a): Json<Act>) -> Res {
    let me_id = me(&app.db, &headers).await?;
    let q = sqlx::query("SELECT owner, helper, state FROM quests WHERE id = $1").bind(&id).fetch_optional(&app.db).await.ok().flatten().ok_or_else(|| bad("Diese Quest gibt es nicht mehr."))?;
    let (owner, helper, state): (String, String, String) = (q.get(0), q.get(1), q.get(2));
    let is_owner = owner == me_id;
    let is_helper = !helper.is_empty() && helper == me_id;
    let set = |s: &'static str| {
        let (db, id) = (app.db.clone(), id.clone());
        async move { sqlx::query("UPDATE quests SET state = $2, updated_at = $3 WHERE id = $1").bind(&id).bind(s).bind(now()).execute(&db).await.map(|_| ()).map_err(fail) }
    };
    match a.action.as_str() {
        "accept" if is_owner && state == "open" => {
            let asked = sqlx::query("SELECT 1 FROM quest_requests WHERE quest = $1 AND account = $2").bind(&id).bind(&a.account).fetch_optional(&app.db).await.ok().flatten().is_some();
            if !asked {
                return Err(bad("Diese Anfrage gibt es nicht mehr."));
            }
            // the voice room only these two know
            sqlx::query("UPDATE quests SET state = 'matched', helper = $2, updated_at = $3, voice = $4 WHERE id = $1").bind(&id).bind(&a.account).bind(now()).bind(random_hex(16)).execute(&app.db).await.map_err(fail)?;
            sqlx::query("DELETE FROM quest_requests WHERE quest = $1").bind(&id).execute(&app.db).await.ok();
        }
        "withdraw" if !is_owner && state == "open" => {
            sqlx::query("DELETE FROM quest_requests WHERE quest = $1 AND account = $2").bind(&id).bind(&me_id).execute(&app.db).await.ok();
        }
        "start" if (is_owner || is_helper) && state == "matched" => set("session").await?,
        "done" if is_helper && (state == "matched" || state == "session") => {
            sqlx::query("UPDATE quests SET state = 'pending', done_at = $2, updated_at = $2 WHERE id = $1").bind(&id).bind(now()).execute(&app.db).await.map_err(fail)?;
        }
        "release" if is_owner && ["matched", "session", "pending", "disputed"].contains(&state.as_str()) => release(&app.db, &id).await?,
        "dispute" if is_owner && state == "pending" => set("disputed").await?,
        // a quiet "good mate" after a finished round, once per side
        "kudos" if (is_owner || is_helper) && state == "done" => {
            let to = if is_owner { helper.clone() } else { owner.clone() };
            sqlx::query("INSERT INTO quest_kudos (quest, from_id, to_id, created_at) VALUES ($1, $2, $3, $4) ON CONFLICT DO NOTHING")
                .bind(&id).bind(&me_id).bind(&to).bind(now()).execute(&app.db).await.map_err(fail)?;
        }
        // calm stop: nobody is to blame, the bounty goes back
        "cancel" if (is_owner && state != "pending") || (is_helper && (state == "matched" || state == "session")) => refund(&app.db, &id, "cancelled").await?,
        _ => return Err(bad("Das geht in diesem Schritt nicht.")),
    }
    Ok(Json(json!({ "ok": true })))
}

pub async fn msgs(State(app): State<App>, headers: HeaderMap, Path(id): Path<String>) -> Res {
    let me_id = me(&app.db, &headers).await?;
    let q = sqlx::query("SELECT owner, helper FROM quests WHERE id = $1").bind(&id).fetch_optional(&app.db).await.ok().flatten().ok_or_else(|| bad("Diese Quest gibt es nicht mehr."))?;
    if q.get::<String, _>(0) != me_id && q.get::<String, _>(1) != me_id {
        return Err(err(StatusCode::FORBIDDEN, "Dieser Raum gehört zwei anderen."));
    }
    let rows = sqlx::query("SELECT sender, text, created_at FROM quest_msgs WHERE quest = $1 ORDER BY created_at LIMIT 400").bind(&id).fetch_all(&app.db).await.unwrap_or_default();
    let list: Vec<Value> = rows.iter().map(|r| json!({ "from": r.get::<String, _>(0), "text": r.get::<String, _>(1), "at": r.get::<i64, _>(2) })).collect();
    Ok(Json(json!({ "msgs": list })))
}

#[derive(Deserialize)]
pub struct Say {
    text: String,
}

pub async fn say(State(app): State<App>, headers: HeaderMap, Path(id): Path<String>, Json(s): Json<Say>) -> Res {
    let me_id = me(&app.db, &headers).await?;
    let q = sqlx::query("SELECT owner, helper, state FROM quests WHERE id = $1").bind(&id).fetch_optional(&app.db).await.ok().flatten().ok_or_else(|| bad("Diese Quest gibt es nicht mehr."))?;
    if q.get::<String, _>(0) != me_id && q.get::<String, _>(1) != me_id {
        return Err(err(StatusCode::FORBIDDEN, "Dieser Raum gehört zwei anderen."));
    }
    if ["open", "cancelled"].contains(&q.get::<String, _>(2).as_str()) {
        return Err(bad("Der Raum ist nicht offen."));
    }
    let text: String = s.text.trim().chars().take(1000).collect();
    if text.is_empty() {
        return Err(bad("Die Nachricht ist leer."));
    }
    sqlx::query("INSERT INTO quest_msgs (id, quest, sender, text, created_at) VALUES ($1, $2, $3, $4, $5)")
        .bind(random_hex(8)).bind(&id).bind(&me_id).bind(text).bind(now()).execute(&app.db).await.map_err(fail)?;
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
pub struct Tip {
    to: String,
    amount: i64,
}

/// A quiet thank-you in Shards to someone you played a quest with.
pub async fn tip(State(app): State<App>, headers: HeaderMap, Json(t): Json<Tip>) -> Res {
    let me_id = me(&app.db, &headers).await?;
    if t.amount <= 0 || t.amount > 100_000 {
        return Err(bad("Wähle zwischen 1 und 100.000 Shards."));
    }
    let played = sqlx::query("SELECT 1 FROM quests WHERE helper <> '' AND ((owner = $1 AND helper = $2) OR (owner = $2 AND helper = $1)) LIMIT 1")
        .bind(&me_id).bind(&t.to).fetch_optional(&app.db).await.ok().flatten().is_some();
    if !played {
        return Err(bad("Dankeschöns gehen an Leute, mit denen du eine Quest gespielt hast."));
    }
    let mut tx = app.db.begin().await.map_err(fail)?;
    let took = sqlx::query("UPDATE accounts SET shards = shards - $2 WHERE id = $1 AND shards >= $2").bind(&me_id).bind(t.amount).execute(&mut *tx).await.map_err(fail)?;
    if took.rows_affected() == 0 {
        return Err(bad("Dafür hast du nicht genug Shards."));
    }
    sqlx::query("UPDATE accounts SET shards = shards + $2 WHERE id = $1").bind(&t.to).bind(t.amount).execute(&mut *tx).await.map_err(fail)?;
    tx.commit().await.map_err(fail)?;
    log(&app.db, &me_id, -t.amount, "Dankeschön an einen Teampartner").await;
    spent(&app.db, &me_id, t.amount).await;
    earned(&app.db, &t.to, t.amount).await;
    log(&app.db, &t.to, t.amount, "Dankeschön von einem Teampartner").await;
    Ok(Json(json!({ "ok": true })))
}
