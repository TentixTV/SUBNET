//! Linked accounts: sign in at another service once, and SUBNET shows that
//! account on your profile. Every service needs its client id and secret in
//! the environment (OAUTH_<SERVICE>_ID and OAUTH_<SERVICE>_SECRET); Steam
//! works without one, STEAM_API_KEY only adds the Steam name.

use std::collections::HashMap;

use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{Html, IntoResponse, Response},
    Json,
};
use base64::Engine;
use rand::RngCore;
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use sqlx::Row;

use super::{err, me, now, App, Res};

pub const SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS connections (
    account TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    service TEXT NOT NULL,
    ext_id TEXT NOT NULL,
    name TEXT NOT NULL,
    shown BOOLEAN NOT NULL DEFAULT TRUE,
    linked_at BIGINT NOT NULL,
    PRIMARY KEY (account, service)
);
CREATE TABLE IF NOT EXISTS oauth_pending (
    state TEXT PRIMARY KEY,
    account TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    service TEXT NOT NULL,
    verifier TEXT NOT NULL,
    created_at BIGINT NOT NULL
);
"#;

struct Prov {
    id: &'static str,
    label: &'static str,
    authorize: &'static str,
    token: &'static str,
    scope: &'static str,
    /// client id and secret go in a Basic header instead of the form
    basic: bool,
    pkce: bool,
}

const PROVIDERS: &[Prov] = &[
    Prov { id: "x", label: "X", authorize: "https://x.com/i/oauth2/authorize", token: "https://api.x.com/2/oauth2/token", scope: "users.read tweet.read", basic: true, pkce: true },
    Prov { id: "twitch", label: "Twitch", authorize: "https://id.twitch.tv/oauth2/authorize", token: "https://id.twitch.tv/oauth2/token", scope: "", basic: false, pkce: false },
    Prov { id: "spotify", label: "Spotify", authorize: "https://accounts.spotify.com/authorize", token: "https://accounts.spotify.com/api/token", scope: "user-read-private", basic: true, pkce: false },
    Prov { id: "github", label: "GitHub", authorize: "https://github.com/login/oauth/authorize", token: "https://github.com/login/oauth/access_token", scope: "read:user", basic: false, pkce: false },
    Prov { id: "reddit", label: "Reddit", authorize: "https://www.reddit.com/api/v1/authorize", token: "https://www.reddit.com/api/v1/access_token", scope: "identity", basic: true, pkce: false },
    Prov { id: "youtube", label: "YouTube", authorize: "https://accounts.google.com/o/oauth2/v2/auth", token: "https://oauth2.googleapis.com/token", scope: "https://www.googleapis.com/auth/youtube.readonly", basic: false, pkce: true },
    Prov { id: "xbox", label: "Xbox", authorize: "https://login.microsoftonline.com/consumers/oauth2/v2.0/authorize", token: "https://login.microsoftonline.com/consumers/oauth2/v2.0/token", scope: "XboxLive.signin", basic: false, pkce: true },
    Prov { id: "battlenet", label: "Battle.net", authorize: "https://oauth.battle.net/authorize", token: "https://oauth.battle.net/token", scope: "openid", basic: true, pkce: false },
    Prov { id: "epic", label: "Epic Games", authorize: "https://www.epicgames.com/id/authorize", token: "https://api.epicgames.dev/epic/oauth/v2/token", scope: "basic_profile", basic: true, pkce: false },
];

fn base() -> String {
    std::env::var("PUBLIC_URL").unwrap_or_else(|_| "https://subnet.tentix.space".into()).trim_end_matches('/').to_string()
}

fn keys(id: &str) -> Option<(String, String)> {
    let up = id.to_uppercase();
    let cid = std::env::var(format!("OAUTH_{up}_ID")).ok().filter(|v| !v.trim().is_empty())?;
    let sec = std::env::var(format!("OAUTH_{up}_SECRET")).ok().filter(|v| !v.trim().is_empty())?;
    Some((cid.trim().to_string(), sec.trim().to_string()))
}

fn callback(id: &str) -> String {
    format!("{}/v1/oauth/{id}/callback", base())
}

fn enc(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn b64url(b: &[u8]) -> String {
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(b)
}

fn random() -> String {
    let mut b = [0u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut b);
    b64url(&b)
}

/// Which services can be linked right now.
pub async fn services() -> Res {
    let mut list = vec!["steam".to_string()];
    list.extend(PROVIDERS.iter().filter(|p| keys(p.id).is_some()).map(|p| p.id.to_string()));
    Ok(Json(json!({ "services": list })))
}

/// Starts linking: returns the address the app opens in the browser.
pub async fn begin(State(app): State<App>, Path(service): Path<String>, headers: HeaderMap) -> Res {
    let id = me(&app.db, &headers).await?;
    let state = random();
    let verifier = random();
    let _ = sqlx::query("DELETE FROM oauth_pending WHERE created_at < $1").bind(now() - 900).execute(&app.db).await;
    if service == "steam" {
        sqlx::query("INSERT INTO oauth_pending (state, account, service, verifier, created_at) VALUES ($1, $2, $3, '', $4)")
            .bind(&state)
            .bind(&id)
            .bind(&service)
            .bind(now())
            .execute(&app.db)
            .await
            .map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "Speichern fehlgeschlagen."))?;
        let ret = format!("{}?state={}", callback("steam"), state);
        let url = format!(
            "https://steamcommunity.com/openid/login?openid.ns={}&openid.mode=checkid_setup&openid.return_to={}&openid.realm={}&openid.identity={}&openid.claimed_id={}",
            enc("http://specs.openid.net/auth/2.0"),
            enc(&ret),
            enc(&base()),
            enc("http://specs.openid.net/auth/2.0/identifier_select"),
            enc("http://specs.openid.net/auth/2.0/identifier_select"),
        );
        return Ok(Json(json!({ "url": url })));
    }
    let p = PROVIDERS.iter().find(|p| p.id == service).ok_or_else(|| err(StatusCode::NOT_FOUND, "Diesen Dienst gibt es nicht."))?;
    let (cid, _) = keys(p.id).ok_or_else(|| err(StatusCode::SERVICE_UNAVAILABLE, "Diese Verknüpfung ist noch nicht eingerichtet."))?;
    sqlx::query("INSERT INTO oauth_pending (state, account, service, verifier, created_at) VALUES ($1, $2, $3, $4, $5)")
        .bind(&state)
        .bind(&id)
        .bind(&service)
        .bind(&verifier)
        .bind(now())
        .execute(&app.db)
        .await
        .map_err(|_| err(StatusCode::INTERNAL_SERVER_ERROR, "Speichern fehlgeschlagen."))?;
    let mut url = format!("{}?response_type=code&client_id={}&redirect_uri={}&state={}", p.authorize, enc(&cid), enc(&callback(p.id)), enc(&state));
    if !p.scope.is_empty() {
        url.push_str(&format!("&scope={}", enc(p.scope)));
    }
    if p.pkce {
        let challenge = b64url(&Sha256::digest(verifier.as_bytes()));
        url.push_str(&format!("&code_challenge={challenge}&code_challenge_method=S256"));
    }
    if p.id == "reddit" {
        url.push_str("&duration=temporary");
    }
    Ok(Json(json!({ "url": url })))
}

/// The service sends the browser back here.
pub async fn finish(State(app): State<App>, Path(service): Path<String>, Query(q): Query<HashMap<String, String>>) -> Response {
    let state = q.get("state").cloned().unwrap_or_default();
    let row = sqlx::query("DELETE FROM oauth_pending WHERE state = $1 AND service = $2 RETURNING account, verifier, created_at")
        .bind(&state)
        .bind(&service)
        .fetch_optional(&app.db)
        .await
        .ok()
        .flatten();
    let Some(row) = row else {
        return page(false, "Dieser Link ist abgelaufen. Starte die Verknüpfung in SUBNET bitte noch einmal.");
    };
    let (account, verifier, at): (String, String, i64) = (row.get(0), row.get(1), row.get(2));
    if now() - at > 900 {
        return page(false, "Dieser Link ist abgelaufen. Starte die Verknüpfung in SUBNET bitte noch einmal.");
    }
    if q.contains_key("error") {
        return page(false, "Die Verknüpfung wurde abgebrochen. Du kannst es in SUBNET jederzeit noch einmal versuchen.");
    }
    let label = if service == "steam" { "Steam" } else { PROVIDERS.iter().find(|p| p.id == service).map(|p| p.label).unwrap_or("Der Dienst") };
    let svc = service.clone();
    let got = tokio::task::spawn_blocking(move || if svc == "steam" { steam(&q) } else { identify(&svc, q.get("code").map(String::as_str).unwrap_or_default(), &verifier) })
        .await
        .ok()
        .flatten();
    let Some((ext, name)) = got else {
        return page(false, &format!("{label} hat die Anmeldung nicht bestätigt. Versuch es bitte noch einmal."));
    };
    let name: String = name.chars().take(60).collect();
    let saved = sqlx::query(
        "INSERT INTO connections (account, service, ext_id, name, shown, linked_at) VALUES ($1, $2, $3, $4, TRUE, $5)
         ON CONFLICT (account, service) DO UPDATE SET ext_id = $3, name = $4, linked_at = $5",
    )
    .bind(&account)
    .bind(&service)
    .bind(&ext)
    .bind(&name)
    .bind(now())
    .execute(&app.db)
    .await;
    if saved.is_err() {
        return page(false, "Speichern hat nicht geklappt. Versuch es bitte gleich noch einmal.");
    }
    page(true, &format!("{label} ist jetzt als {name} mit SUBNET verknüpft. Du kannst dieses Fenster schließen und zu SUBNET zurückgehen."))
}

fn get_json(url: &str, token: &str, extra: &[(&str, &str)]) -> Option<Value> {
    let mut req = ureq::get(url).header("Authorization", &format!("Bearer {token}")).header("User-Agent", "SUBNET/1.0 (by subnet.tentix.space)").header("Accept", "application/json");
    for (k, v) in extra {
        req = req.header(*k, *v);
    }
    let mut res = req.call().ok()?;
    serde_json::from_str(&res.body_mut().read_to_string().ok()?).ok()
}

fn post_json(url: &str, body: &Value) -> Option<Value> {
    let mut res = ureq::post(url).header("Content-Type", "application/json").header("Accept", "application/json").header("x-xbl-contract-version", "1").send(body.to_string()).ok()?;
    serde_json::from_str(&res.body_mut().read_to_string().ok()?).ok()
}

/// Trades the code for a token and asks the service who this is.
fn identify(service: &str, code: &str, verifier: &str) -> Option<(String, String)> {
    let p = PROVIDERS.iter().find(|p| p.id == service)?;
    let (cid, sec) = keys(p.id)?;
    let cb = callback(p.id);
    let mut form: Vec<(&str, &str)> = vec![("grant_type", "authorization_code"), ("code", code), ("redirect_uri", &cb)];
    if p.pkce {
        form.push(("code_verifier", verifier));
    }
    let mut req = ureq::post(p.token).header("Accept", "application/json").header("User-Agent", "SUBNET/1.0 (by subnet.tentix.space)");
    let basic;
    if p.basic {
        basic = format!("Basic {}", base64::engine::general_purpose::STANDARD.encode(format!("{cid}:{sec}")));
        req = req.header("Authorization", &basic);
        form.push(("client_id", &cid));
    } else {
        form.push(("client_id", &cid));
        form.push(("client_secret", &sec));
    }
    let mut res = req.send_form(form).ok()?;
    let tok: Value = serde_json::from_str(&res.body_mut().read_to_string().ok()?).ok()?;
    let t = tok["access_token"].as_str()?.to_string();
    let s = |v: &Value| v.as_str().map(str::to_string);
    match service {
        "x" => {
            let v = get_json("https://api.x.com/2/users/me", &t, &[])?;
            Some((s(&v["data"]["id"])?, format!("@{}", s(&v["data"]["username"])?)))
        }
        "twitch" => {
            let v = get_json("https://api.twitch.tv/helix/users", &t, &[("Client-Id", &cid)])?;
            let u = &v["data"][0];
            Some((s(&u["id"])?, s(&u["display_name"]).or_else(|| s(&u["login"]))?))
        }
        "spotify" => {
            let v = get_json("https://api.spotify.com/v1/me", &t, &[])?;
            Some((s(&v["id"])?, s(&v["display_name"]).or_else(|| s(&v["id"]))?))
        }
        "github" => {
            let v = get_json("https://api.github.com/user", &t, &[])?;
            Some((v["id"].as_i64()?.to_string(), s(&v["login"])?))
        }
        "reddit" => {
            let v = get_json("https://oauth.reddit.com/api/v1/me", &t, &[])?;
            Some((s(&v["id"])?, format!("u/{}", s(&v["name"])?)))
        }
        "youtube" => {
            let v = get_json("https://www.googleapis.com/youtube/v3/channels?part=snippet&mine=true", &t, &[])?;
            let c = &v["items"][0];
            Some((s(&c["id"])?, s(&c["snippet"]["title"])?))
        }
        "battlenet" => {
            let v = get_json("https://oauth.battle.net/userinfo", &t, &[])?;
            Some((v["id"].as_i64().map(|i| i.to_string()).or_else(|| s(&v["sub"]))?, s(&v["battletag"])?))
        }
        "epic" => {
            let v = get_json("https://api.epicgames.dev/epic/oauth/v2/userInfo", &t, &[])?;
            Some((s(&v["sub"])?, s(&v["preferred_username"])?))
        }
        "xbox" => {
            // Microsoft account, then Xbox Live, then the gamertag
            let user = post_json(
                "https://user.auth.xboxlive.com/user/authenticate",
                &json!({ "Properties": { "AuthMethod": "RPS", "SiteName": "user.auth.xboxlive.com", "RpsTicket": format!("d={t}") }, "RelyingParty": "http://auth.xboxlive.com", "TokenType": "JWT" }),
            )?;
            let xsts = post_json(
                "https://xsts.auth.xboxlive.com/xsts/authorize",
                &json!({ "Properties": { "SandboxId": "RETAIL", "UserTokens": [user["Token"].as_str()?] }, "RelyingParty": "http://xboxlive.com", "TokenType": "JWT" }),
            )?;
            let x = &xsts["DisplayClaims"]["xui"][0];
            Some((s(&x["xid"]).or_else(|| s(&x["uhs"]))?, s(&x["gtg"])?))
        }
        _ => None,
    }
}

/// Steam signs in with OpenID: Steam confirms the answer, then the id is in the address.
fn steam(q: &HashMap<String, String>) -> Option<(String, String)> {
    let claimed = q.get("openid.claimed_id")?;
    let sid = claimed.strip_prefix("https://steamcommunity.com/openid/id/")?.to_string();
    if sid.is_empty() || !sid.chars().all(|c| c.is_ascii_digit()) || q.get("openid.op_endpoint").map(String::as_str) != Some("https://steamcommunity.com/openid/login") {
        return None;
    }
    let mut form: Vec<(&str, &str)> = q.iter().filter(|(k, _)| k.starts_with("openid.") && k.as_str() != "openid.mode").map(|(k, v)| (k.as_str(), v.as_str())).collect();
    form.push(("openid.mode", "check_authentication"));
    let mut res = ureq::post("https://steamcommunity.com/openid/login").send_form(form).ok()?;
    let body = res.body_mut().read_to_string().ok()?;
    if !body.lines().any(|l| l.trim() == "is_valid:true") {
        return None;
    }
    let name = std::env::var("STEAM_API_KEY")
        .ok()
        .filter(|k| !k.trim().is_empty())
        .and_then(|k| {
            let mut r = ureq::get("https://api.steampowered.com/ISteamUser/GetPlayerSummaries/v2/").query("key", k.trim()).query("steamids", &sid).call().ok()?;
            let v: Value = serde_json::from_str(&r.body_mut().read_to_string().ok()?).ok()?;
            v["response"]["players"][0]["personaname"].as_str().map(str::to_string)
        })
        .unwrap_or_else(|| sid.clone());
    Some((sid, name))
}

/// The page the browser shows at the end.
fn page(ok: bool, text: &str) -> Response {
    let text = text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    let (title, tone, mark) = if ok { ("Verknüpft", "#3ddc97", "&#10003;") } else { ("Hat nicht geklappt", "#ff4d6d", "!") };
    let html = format!(
        r#"<!DOCTYPE html><html lang="de"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>SUBNET · {title}</title>
<style>
*{{box-sizing:border-box}}body{{margin:0;min-height:100vh;display:grid;place-items:center;background:radial-gradient(1200px 600px at 20% -10%,#3b1f7a 0%,transparent 60%),radial-gradient(900px 500px at 110% 110%,#1b4d6b 0%,transparent 55%),#0b0912;color:#f2eefc;font-family:"Segoe UI Variable","Segoe UI",system-ui,sans-serif}}
.card{{width:min(440px,calc(100vw - 32px));padding:40px 36px 34px;border-radius:24px;background:#16121fcc;border:1px solid #ffffff1a;box-shadow:0 30px 80px #000a;text-align:center;backdrop-filter:blur(12px)}}
.mark{{width:72px;height:72px;margin:0 auto 22px;border-radius:50%;display:grid;place-items:center;font-size:34px;font-weight:800;color:#0b0912;background:{tone};box-shadow:0 0 0 10px {tone}22,0 0 40px {tone}66}}
.brand{{letter-spacing:.32em;font-size:12px;font-weight:700;color:#a89fc4;margin-bottom:26px}}
h1{{margin:0 0 12px;font-size:26px;font-weight:800}}p{{margin:0;color:#c9c2dc;font-size:15.5px;line-height:1.6}}
</style></head><body><div class="card"><div class="brand">SUBNET</div><div class="mark">{mark}</div><h1>{title}</h1><p>{text}</p></div></body></html>"#
    );
    (StatusCode::OK, Html(html)).into_response()
}

#[derive(Deserialize)]
pub struct ConnChange {
    #[serde(default)]
    shown: Option<bool>,
    #[serde(default)]
    remove: bool,
}

/// Your linked accounts.
pub async fn mine(State(app): State<App>, headers: HeaderMap) -> Res {
    let id = me(&app.db, &headers).await?;
    Ok(Json(json!({ "connections": list(&app.db, &id, false).await })))
}

pub async fn change(State(app): State<App>, Path(service): Path<String>, headers: HeaderMap, Json(c): Json<ConnChange>) -> Res {
    let id = me(&app.db, &headers).await?;
    if c.remove {
        let _ = sqlx::query("DELETE FROM connections WHERE account = $1 AND service = $2").bind(&id).bind(&service).execute(&app.db).await;
    } else if let Some(shown) = c.shown {
        let _ = sqlx::query("UPDATE connections SET shown = $3 WHERE account = $1 AND service = $2").bind(&id).bind(&service).bind(shown).execute(&app.db).await;
    }
    Ok(Json(json!({ "connections": list(&app.db, &id, false).await })))
}

/// Linked accounts of `id`; `public` leaves out the hidden ones.
pub async fn list(db: &sqlx::PgPool, id: &str, public: bool) -> Value {
    let rows = sqlx::query("SELECT service, name, shown, ext_id FROM connections WHERE account = $1 AND (shown OR NOT $2) ORDER BY linked_at")
        .bind(id)
        .bind(public)
        .fetch_all(db)
        .await
        .unwrap_or_default();
    Value::Array(
        rows.iter()
            .map(|r| {
                let (svc, name, ext): (String, String, String) = (r.get(0), r.get(1), r.get(3));
                json!({ "service": svc, "name": name, "shown": r.get::<bool, _>(2), "url": profile_url(&svc, &name, &ext) })
            })
            .collect(),
    )
}

fn profile_url(service: &str, name: &str, ext: &str) -> String {
    let n = name.trim_start_matches('@').trim_start_matches("u/");
    match service {
        "x" => format!("https://x.com/{n}"),
        "twitch" => format!("https://twitch.tv/{}", n.to_lowercase()),
        "spotify" => format!("https://open.spotify.com/user/{ext}"),
        "github" => format!("https://github.com/{n}"),
        "reddit" => format!("https://www.reddit.com/user/{n}"),
        "youtube" => format!("https://www.youtube.com/channel/{ext}"),
        "steam" => format!("https://steamcommunity.com/profiles/{ext}"),
        _ => String::new(),
    }
}
