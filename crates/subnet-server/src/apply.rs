//! Applications for the SUBNET team: anyone sends one from Settings, admins take or turn it down,
//! also with another rank than the one asked for. The answer reaches every version of the app as a note.

use axum::{extract::{Path, State}, http::{HeaderMap, StatusCode}, Json};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::Row;

use crate::{admin, db_fail, err, give_rank, is_founder, me, now, random_hex, rank_name, tell, App, Res};

pub const SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS team_apply (
    id TEXT PRIMARY KEY,
    account TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    rank TEXT NOT NULL,
    age INT NOT NULL,
    hours TEXT NOT NULL,
    skills TEXT NOT NULL,
    why TEXT NOT NULL,
    state TEXT NOT NULL DEFAULT 'open',
    got TEXT NOT NULL DEFAULT '',
    answer TEXT NOT NULL DEFAULT '',
    closed_by TEXT NOT NULL DEFAULT '',
    created_at BIGINT NOT NULL,
    closed_at BIGINT NOT NULL DEFAULT 0
);
-- one open application per person, also when two arrive at the same moment
CREATE UNIQUE INDEX IF NOT EXISTS team_apply_open ON team_apply (account) WHERE state = 'open';
"#;

const RANKS: [&str; 4] = ["team-supporter", "moderator", "developer", "admin"];
const HOURS: [&str; 4] = ["1-3", "4-7", "8-14", "15+"];
/// How long a new application has to wait after a no.
const WAIT: i64 = 14 * 86_400;

#[derive(Deserialize)]
pub struct New {
    rank: String,
    age: i32,
    hours: String,
    skills: String,
    why: String,
}

/// Tidied up and checked, or what is missing.
fn clean(n: New) -> Result<New, &'static str> {
    let clip = |s: &str| s.trim().chars().take(1500).collect::<String>();
    let n = New { skills: clip(&n.skills), why: clip(&n.why), ..n };
    if !RANKS.contains(&n.rank.as_str()) {
        Err("Diesen Rang gibt es nicht.")
    } else if !HOURS.contains(&n.hours.as_str()) {
        Err("Sag uns noch, wie viel Zeit du hast.")
    } else if !(16..=99).contains(&n.age) {
        Err("Fürs Team musst du mindestens 16 sein.")
    } else if n.skills.chars().count() < 20 || n.why.chars().count() < 40 {
        Err("Schreib bitte etwas mehr über dich.")
    } else {
        Ok(n)
    }
}

pub async fn send(State(app): State<App>, headers: HeaderMap, Json(n): Json<New>) -> Res {
    let id = me(&app.db, &headers).await?;
    let n = clean(n).map_err(|m| err(StatusCode::BAD_REQUEST, m))?;
    let has: bool = sqlx::query("SELECT 'founder' = ANY(badges) OR $2 = ANY(badges) OR ($2 = 'admin' AND admin) OR ($2 = 'moderator' AND moderator) FROM accounts WHERE id = $1")
        .bind(&id).bind(&n.rank).fetch_one(&app.db).await.map(|r| r.get(0)).map_err(db_fail)?;
    if has {
        return Err(err(StatusCode::BAD_REQUEST, "Diesen Rang hast du schon."));
    }
    let last: i64 = sqlx::query("SELECT COALESCE(MAX(closed_at), 0) FROM team_apply WHERE account = $1 AND state = 'rejected'")
        .bind(&id).fetch_one(&app.db).await.map(|r| r.get(0)).map_err(db_fail)?;
    let wait = last + WAIT - now();
    if wait > 0 {
        let days = (wait + 86_399) / 86_400;
        return Err(err(StatusCode::TOO_MANY_REQUESTS, &format!("Du kannst dich in {days} {} wieder bewerben.", if days == 1 { "Tag" } else { "Tagen" })));
    }
    let done = sqlx::query("INSERT INTO team_apply (id, account, rank, age, hours, skills, why, created_at) VALUES ($1, $2, $3, $4, $5, $6, $7, $8) ON CONFLICT DO NOTHING")
        .bind(random_hex(8)).bind(&id).bind(&n.rank).bind(n.age).bind(&n.hours).bind(&n.skills).bind(&n.why).bind(now())
        .execute(&app.db).await.map_err(db_fail)?;
    if done.rows_affected() == 0 {
        return Err(err(StatusCode::BAD_REQUEST, "Deine letzte Bewerbung ist noch offen."));
    }
    Ok(Json(json!({ "ok": true })))
}

/// Your own applications, newest first.
pub async fn mine(State(app): State<App>, headers: HeaderMap) -> Res {
    let id = me(&app.db, &headers).await?;
    let rows = sqlx::query("SELECT id, rank, state, got, answer, created_at FROM team_apply WHERE account = $1 ORDER BY created_at DESC LIMIT 20")
        .bind(&id).fetch_all(&app.db).await.map_err(db_fail)?;
    let list: Vec<Value> = rows.iter().map(|r| json!({
        "id": r.get::<String, _>(0), "rank": r.get::<String, _>(1), "state": r.get::<String, _>(2), "got": r.get::<String, _>(3),
        "answer": r.get::<String, _>(4), "created_at": r.get::<i64, _>(5),
    })).collect();
    Ok(Json(json!({ "applications": list })))
}

/// Takes your open application back; nothing of it stays.
pub async fn withdraw(State(app): State<App>, headers: HeaderMap) -> Res {
    let id = me(&app.db, &headers).await?;
    sqlx::query("DELETE FROM team_apply WHERE account = $1 AND state = 'open'").bind(&id).execute(&app.db).await.map_err(db_fail)?;
    Ok(Json(json!({ "ok": true })))
}

pub async fn list(State(app): State<App>, headers: HeaderMap) -> Res {
    admin(&app.db, &headers).await?;
    let rows = sqlx::query(
        "SELECT t.id, t.rank, t.age, t.hours, t.skills, t.why, t.state, t.got, t.answer, t.created_at, a.id, a.username, a.display_name, a.created_at, a.standing, COALESCE(b.username, '') \
         FROM team_apply t JOIN accounts a ON a.id = t.account LEFT JOIN accounts b ON b.id = t.closed_by ORDER BY (t.state = 'open') DESC, t.created_at DESC LIMIT 200",
    ).fetch_all(&app.db).await.map_err(db_fail)?;
    let list: Vec<Value> = rows.iter().map(|r| json!({
        "id": r.get::<String, _>(0), "rank": r.get::<String, _>(1), "age": r.get::<i32, _>(2), "hours": r.get::<String, _>(3), "skills": r.get::<String, _>(4),
        "why": r.get::<String, _>(5), "state": r.get::<String, _>(6), "got": r.get::<String, _>(7), "answer": r.get::<String, _>(8), "created_at": r.get::<i64, _>(9),
        "account": r.get::<String, _>(10), "username": r.get::<String, _>(11), "name": r.get::<String, _>(12), "since": r.get::<i64, _>(13),
        "standing": r.get::<i32, _>(14), "by": r.get::<String, _>(15),
    })).collect();
    Ok(Json(json!({ "applications": list })))
}

#[derive(Deserialize)]
pub struct Decision {
    accept: bool,
    /// The rank to give; empty takes the one the person asked for.
    #[serde(default)]
    rank: String,
    #[serde(default)]
    answer: String,
}

/// The note the person gets.
fn verdict(asked: &str, got: &str, answer: &str) -> String {
    let mut s = if got.is_empty() {
        format!("Deine Bewerbung als {} wurde diesmal nicht angenommen.", rank_name(asked))
    } else if got == asked {
        format!("Deine Bewerbung wurde angenommen. Du bist jetzt {} im SUBNET-Team.", rank_name(got))
    } else {
        format!("Deine Bewerbung als {} wurde angenommen, und zwar als {}. Willkommen im SUBNET-Team.", rank_name(asked), rank_name(got))
    };
    if !answer.is_empty() {
        s += &format!(" {answer}");
    }
    s
}

pub async fn decide(State(app): State<App>, headers: HeaderMap, Path(id): Path<String>, Json(d): Json<Decision>) -> Res {
    let by = admin(&app.db, &headers).await?;
    let row = sqlx::query("SELECT account, rank FROM team_apply WHERE id = $1").bind(&id).fetch_optional(&app.db).await.map_err(db_fail)?;
    let (account, asked): (String, String) = row.map(|r| (r.get(0), r.get(1))).ok_or_else(|| err(StatusCode::NOT_FOUND, "Diese Bewerbung gibt es nicht mehr."))?;
    if account == by {
        return Err(err(StatusCode::FORBIDDEN, "Über deine eigene Bewerbung entscheidet jemand anderes."));
    }
    let got = if !d.accept { "" } else if d.rank.is_empty() { asked.as_str() } else { d.rank.as_str() };
    if d.accept && !RANKS.contains(&got) {
        return Err(err(StatusCode::BAD_REQUEST, "Diesen Rang gibt es nicht."));
    }
    if d.accept && is_founder(&app.db, &account).await {
        return Err(err(StatusCode::FORBIDDEN, "Den Rang des Founders kann niemand ändern."));
    }
    let answer: String = d.answer.trim().chars().take(300).collect();
    // only the first of two admins who click at the same time decides
    let done = sqlx::query("UPDATE team_apply SET state = $2, got = $3, answer = $4, closed_by = $5, closed_at = $6 WHERE id = $1 AND state = 'open'")
        .bind(&id).bind(if d.accept { "accepted" } else { "rejected" }).bind(got).bind(&answer).bind(&by).bind(now())
        .execute(&app.db).await.map_err(db_fail)?;
    if done.rows_affected() == 0 {
        return Err(err(StatusCode::CONFLICT, "Über diese Bewerbung wurde schon entschieden."));
    }
    if d.accept {
        if let Err(e) = give_rank(&app.db, &account, got).await {
            let _ = sqlx::query("UPDATE team_apply SET state = 'open', got = '', answer = '', closed_by = '', closed_at = 0 WHERE id = $1").bind(&id).execute(&app.db).await;
            return Err(db_fail(e));
        }
    }
    tell(&app.db, &account, "notice", &verdict(&asked, got, &answer)).await;
    let _ = sqlx::query("INSERT INTO staff_log (id, by_id, target, action, detail, created_at) VALUES ($1, $2, $3, $4, $5, $6)")
        .bind(random_hex(8)).bind(&by).bind(&account).bind(if d.accept { "apply_yes" } else { "apply_no" }).bind(if d.accept { got } else { asked.as_str() }).bind(now())
        .execute(&app.db).await;
    Ok(Json(json!({ "ok": true })))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn new(rank: &str, age: i32, hours: &str, skills: usize, why: usize) -> New {
        New { rank: rank.into(), age, hours: hours.into(), skills: "x".repeat(skills), why: format!("  {} ", "y".repeat(why)) }
    }

    #[test]
    fn an_application_is_checked() {
        assert!(clean(new("moderator", 16, "4-7", 20, 40)).is_ok());
        for bad in [new("founder", 20, "4-7", 20, 40), new("moderator", 15, "4-7", 20, 40), new("moderator", 20, "24", 20, 40), new("moderator", 20, "4-7", 19, 40), new("moderator", 20, "4-7", 20, 39)] {
            assert!(clean(bad).is_err());
        }
        assert_eq!(clean(new("admin", 30, "15+", 9000, 9000)).ok().unwrap().why.len(), 1500);
    }

    #[test]
    fn the_answer_names_the_rank() {
        assert!(verdict("moderator", "moderator", "").contains("jetzt Moderator"));
        let other = verdict("admin", "team-supporter", "Bis bald!");
        assert!(other.contains("als Admin") && other.contains("als Supporter") && other.ends_with("Bis bald!"));
        assert!(verdict("developer", "", "").contains("nicht angenommen"));
    }
}
