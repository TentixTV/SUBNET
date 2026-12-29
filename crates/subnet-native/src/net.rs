//! Talks to the SUBNET server: sign-in, new accounts and friends.
//! Without the server SUBNET falls back to the accounts on this PC.

use crate::lang::tr;
use std::{fs, path::Path, time::Duration};

use serde_json::{json, Value};
pub use subnet_core::account::Account;

pub const DEFAULT_SERVER: &str = "https://subnet.tentix.space";

pub fn base() -> String {
    std::env::var("SUBNET_SERVER").ok().or_else(|| option_env!("SUBNET_SERVER").map(String::from)).unwrap_or_else(|| DEFAULT_SERVER.to_string()).trim_end_matches('/').to_string()
}

pub enum NetError {
    /// The server answered with an error message for the person.
    Said(u16, String),
    /// The server could not be reached.
    Offline,
}

/// Pictures may take a while on a slow line.
fn patient(secs: u64) -> ureq::Agent {
    ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(secs))).http_status_as_error(false).build().into()
}

pub(crate) fn call(method: &str, path: &str, token: Option<&str>, body: Option<Value>) -> Result<Value, NetError> {
    call_within(8, method, path, token, body)
}

pub(crate) fn call_within(secs: u64, method: &str, path: &str, token: Option<&str>, body: Option<Value>) -> Result<Value, NetError> {
    let url = format!("{}{}", base(), path);
    let a = patient(secs);
    let auth = token.map(|t| format!("Bearer {t}"));
    let res = match (method, body) {
        ("GET", _) => {
            let mut r = a.get(&url).header("User-Agent", "SUBNET");
            if let Some(h) = &auth { r = r.header("Authorization", h); }
            r.call()
        }
        (_, b) => {
            let mut r = if method == "PUT" { a.put(&url) } else { a.post(&url) }.header("User-Agent", "SUBNET").header("Content-Type", "application/json");
            if let Some(h) = &auth { r = r.header("Authorization", h); }
            r.send(b.unwrap_or(json!({})).to_string())
        }
    };
    let mut res = res.map_err(|_| NetError::Offline)?;
    let status = res.status().as_u16();
    let text = res.body_mut().read_to_string().map_err(|_| NetError::Offline)?;
    // an older server answers a path it does not know with an empty 404
    let v: Value = serde_json::from_str(&text).or_else(|e| if status == 404 { Ok(json!({})) } else { Err(e) }).map_err(|_| NetError::Offline)?;
    if status >= 400 {
        return Err(NetError::Said(status, refusal(&v)));
    }
    Ok(v)
}

fn account(v: &Value, email: &str) -> Option<Account> {
    let a = &v["account"];
    Some(Account {
        id: a["id"].as_str()?.to_string(),
        username: a["username"].as_str()?.to_string(),
        display_name: a["display_name"].as_str()?.to_string(),
        created_at: a["created_at"].as_u64().unwrap_or(0),
        email: email.to_string(),
    })
}

/// The server wants (or did not like) the second step of a sign-in.
pub const NEEDS_CODE: u16 = 428;

/// Account, token, and whether the welcome film should run (accounts the founder made, at a new place).
pub fn login(username: &str, password: &str, code: &str) -> Result<(Account, String, bool), NetError> {
    let v = call("POST", "/v1/login", None, Some(json!({ "username": username, "password": password, "code": code })))?;
    let acc = account(&v, "").ok_or(NetError::Offline)?;
    Ok((acc, v["token"].as_str().unwrap_or_default().to_string(), v["film"] == true))
}

pub fn register(id: &str, username: &str, display_name: &str, email: &str, phone: &str, password: &str, fresh: bool) -> Result<(Account, String), NetError> {
    let v = call("POST", "/v1/register", None, Some(json!({ "id": id, "username": username, "display_name": display_name, "email": email, "phone": phone, "password": password, "fresh": fresh })))?;
    let acc = account(&v, email).ok_or(NetError::Offline)?;
    Ok((acc, v["token"].as_str().unwrap_or_default().to_string()))
}

/// What the server shows of someone's profile besides the name.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Looks {
    /// The display name as the server has it.
    pub name: String,
    pub avatar_v: i64,
    pub banner_v: i64,
    /// Version of the status dot they drew, 0 for none.
    pub dot_v: i64,
    pub accent: String,
    pub bio: String,
    /// Badges the server shows for this account, with "founder-friend" when it is friends with the founder.
    pub badges: Vec<String>,
    pub created_at: u64,
    pub fav_game: String,
    pub pronouns: String,
    /// online, busy, dnd, custom or offline, as the friend list says
    pub presence: String,
    pub rotation: Vec<String>,
    pub likes: Vec<String>,
    pub connections: Vec<subnet_core::social::Connection>,
    pub badge_codes: Vec<String>,
    pub tiers: Vec<String>,
    pub badge_order: Vec<String>,
    pub badge_hidden: Vec<String>,
    pub look: subnet_core::userdata::Look,
    pub banned: bool,
}

fn conns(v: &Value) -> Vec<subnet_core::social::Connection> {
    v.as_array()
        .map(|l| {
            l.iter()
                .map(|c| subnet_core::social::Connection {
                    service: c["service"].as_str().unwrap_or_default().to_string(),
                    name: c["name"].as_str().unwrap_or_default().to_string(),
                    shown: c["shown"].as_bool().unwrap_or(true),
                    url: c["url"].as_str().unwrap_or_default().to_string(),
                })
                .filter(|c| !c.service.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

/// Tells the server which of your badges your friends' apps should show.
pub fn set_shown(token: &str, codes: &[String], tiers: &[String], order: &[String], hidden: &[String]) -> Result<(), NetError> {
    call("POST", "/v1/me/shown", Some(token), Some(json!({ "codes": codes, "tiers": tiers, "order": order, "hidden": hidden }))).map(|_| ())
}

/// Redeems a XXXX-XXXX-XXXX-XXXX code: what it gives, and the mark that keeps it from counting twice here.
pub fn redeem_code(token: &str, code: &str) -> Result<(String, Value, String), NetError> {
    let v = call("POST", "/v1/codes/redeem", Some(token), Some(json!({ "code": code })))?;
    Ok((v["kind"].as_str().unwrap_or_default().to_string(), v["value"].clone(), v["mark"].as_str().unwrap_or_default().to_string()))
}

/// Who holds the badges only one person can have.
/// Who holds the one-off badges, and how many people have each badge.
pub fn badge_holders(token: &str) -> Result<(Vec<(String, Account, Looks)>, Vec<(String, i64)>), NetError> {
    let v = call("GET", "/v1/badges/holders", Some(token), None)?;
    let holders = v["holders"].as_array().map(|l| l.iter().filter_map(|h| Some((h["badge"].as_str()?.to_string(), account(h, "")?, looks(h)))).collect()).unwrap_or_default();
    let counts = v["counts"].as_object().map(|m| m.iter().map(|(k, n)| (k.clone(), n.as_i64().unwrap_or(0))).collect()).unwrap_or_default();
    Ok((holders, counts))
}

/// What everyone may see of an account.
pub fn user(username: &str) -> Result<(Account, Looks), NetError> {
    let v = call("GET", &format!("/v1/users/{username}"), None, None)?;
    account(&v, "").map(|a| (a, looks(&v))).ok_or(NetError::Offline)
}

/// Services that can be linked right now.
pub fn oauth_services() -> Result<Vec<String>, NetError> {
    let v = call("GET", "/v1/oauth/services", None, None)?;
    Ok(strings(&v["services"]))
}

/// The sign-in page of `service` to open in the browser.
pub fn oauth_begin(token: &str, service: &str) -> Result<String, NetError> {
    let v = call("POST", &format!("/v1/oauth/{service}/begin"), Some(token), Some(json!({})))?;
    Ok(v["url"].as_str().unwrap_or_default().to_string())
}

pub fn my_connections(token: &str) -> Result<Vec<subnet_core::social::Connection>, NetError> {
    let v = call("GET", "/v1/me/connections", Some(token), None)?;
    Ok(conns(&v["connections"]))
}

pub fn change_connection(token: &str, service: &str, shown: Option<bool>, remove: bool) -> Result<Vec<subnet_core::social::Connection>, NetError> {
    let v = call("POST", &format!("/v1/me/connections/{service}"), Some(token), Some(json!({ "shown": shown, "remove": remove })))?;
    Ok(conns(&v["connections"]))
}

fn strings(v: &Value) -> Vec<String> {
    v.as_array().map(|l| l.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default()
}

fn looks(v: &Value) -> Looks {
    let a = &v["account"];
    Looks {
        avatar_v: a["avatar_v"].as_i64().unwrap_or(0),
        banner_v: a["banner_v"].as_i64().unwrap_or(0),
        dot_v: a["dot_v"].as_i64().unwrap_or(0),
        accent: a["accent"].as_str().unwrap_or_default().to_string(),
        bio: a["bio"].as_str().unwrap_or_default().to_string(),
        badges: {
            let mut b: Vec<String> = a["badges"].as_array().map(|l| l.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
            if a["founder_friend"].as_bool().unwrap_or(false) {
                b.push("founder-friend".into());
            }
            b
        },
        name: a["display_name"].as_str().unwrap_or_default().chars().take(32).collect(),
        created_at: a["created_at"].as_u64().unwrap_or(0),
        fav_game: a["board"]["fav"].as_str().unwrap_or_default().to_string(),
        pronouns: a["board"]["pronouns"].as_str().unwrap_or_default().chars().take(40).collect(),
        presence: String::new(),
        rotation: strings(&a["board"]["rotation"]),
        likes: strings(&a["board"]["likes"]),
        connections: conns(&a["connections"]),
        badge_codes: strings(&a["shown"]["codes"]),
        tiers: strings(&a["shown"]["tiers"]),
        badge_order: strings(&a["shown"]["order"]),
        badge_hidden: strings(&a["shown"]["hidden"]),
        look: serde_json::from_value::<subnet_core::userdata::Look>(a["look"].clone()).unwrap_or_default().clean(),
        banned: a["banned"].as_bool().unwrap_or(false),
    }
}

/// Friends with their state, whether they are online right now, and their looks.
pub fn friends(token: &str) -> Result<Vec<(Account, String, bool, Looks)>, NetError> {
    let v = call("GET", "/v1/friends", Some(token), None)?;
    Ok(v["friends"]
        .as_array()
        .map(|l| {
            l.iter()
                .filter_map(|f| {
                    let mut lk = looks(f);
                    lk.presence = f["presence"].as_str().unwrap_or("online").to_string();
                    Some((account(f, "")?, f["state"].as_str()?.to_string(), f["online"].as_bool().unwrap_or(false), lk))
                })
                .collect()
        })
        .unwrap_or_default())
}

/// Many profiles at once, each with the dot it shows ("offline" when nobody is there).
pub fn people(token: &str, ids: &[String]) -> Result<Vec<(Account, Looks)>, NetError> {
    let v = call("POST", "/v1/people", Some(token), Some(json!({ "ids": ids })))?;
    Ok(v["people"]
        .as_array()
        .map(|l| {
            l.iter()
                .filter_map(|p| {
                    let mut lk = looks(p);
                    lk.presence = p["presence"].as_str().unwrap_or("offline").to_string();
                    Some((account(p, "")?, lk))
                })
                .collect()
        })
        .unwrap_or_default())
}

/// Starts two-factor: the secret for the authenticator app, plain and as a link for the QR code.
pub fn twofa_begin(token: &str) -> Result<(String, String), NetError> {
    let v = call("POST", "/v1/me/2fa/begin", Some(token), None)?;
    Ok((v["secret"].as_str().unwrap_or_default().to_string(), v["url"].as_str().unwrap_or_default().to_string()))
}

/// Switches two-factor on; gives the backup codes, shown this one time.
pub fn twofa_confirm(token: &str, code: &str) -> Result<Vec<String>, NetError> {
    let v = call("POST", "/v1/me/2fa/confirm", Some(token), Some(json!({ "code": code })))?;
    Ok(strings(&v["backup"]))
}

pub fn twofa_off(token: &str, password: &str, code: &str) -> Result<(), NetError> {
    call("POST", "/v1/me/2fa/off", Some(token), Some(json!({ "password": password, "code": code }))).map(|_| ())
}

/// Tells the server which dot your friends should see.
pub fn set_presence(token: &str, presence: &str) -> Result<(), NetError> {
    call("POST", "/v1/me/presence", Some(token), Some(json!({ "presence": presence }))).map(|_| ())
}

/// Downloads someone's profile picture or banner.
pub fn picture(id: &str, kind: &str) -> Option<Vec<u8>> {
    let mut res = patient(120).get(&format!("{}/v1/media/{id}/{kind}", base())).call().ok()?;
    if !res.status().is_success() {
        return None;
    }
    res.body_mut().with_config().limit(12 * 1024 * 1024).read_to_vec().ok()
}

/// Uploads your own picture or banner; empty bytes remove it.
pub fn put_picture(token: &str, kind: &str, bytes: Vec<u8>) -> Result<i64, NetError> {
    upload(token, &format!("/v1/me/picture/{kind}"), bytes)
}

pub fn admin_picture(token: &str, id: &str, kind: &str, bytes: Vec<u8>) -> Result<i64, NetError> {
    upload(token, &format!("/v1/admin/users/{id}/picture/{kind}"), bytes)
}

pub(crate) fn upload_to(token: &str, path: &str, bytes: Vec<u8>) -> Result<i64, NetError> {
    upload(token, path, bytes)
}

/// Why the server said no, in the chosen language.
fn refusal(v: &Value) -> String {
    crate::lang::say(v["error"].as_str().unwrap_or("Das hat nicht geklappt."))
}

/// A big upload such as a video, with time for a slow line.
pub(crate) fn big_put(token: &str, path: &str, bytes: &[u8]) -> Result<(), NetError> {
    let a: ureq::Agent = ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(900))).http_status_as_error(false).build().into();
    let mut res = a
        .put(&format!("{}{path}", base()))
        .header("Authorization", &format!("Bearer {token}"))
        .header("Content-Type", "application/octet-stream")
        .send(bytes)
        .map_err(|_| NetError::Offline)?;
    if res.status().is_success() {
        return Ok(());
    }
    let v: Value = res.body_mut().read_to_string().ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null);
    Err(NetError::Said(res.status().as_u16(), refusal(&v)))
}

/// A big download for the team, such as a video to a bug report.
pub(crate) fn big_get(token: &str, path: &str) -> Option<Vec<u8>> {
    let a: ureq::Agent = ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(600))).http_status_as_error(false).build().into();
    let mut res = a.get(&format!("{}{path}", base())).header("Authorization", &format!("Bearer {token}")).call().ok()?;
    if !res.status().is_success() {
        return None;
    }
    res.body_mut().with_config().limit(120 * 1024 * 1024).read_to_vec().ok()
}

/// Any picture the SUBNET server hands out without signing in.
pub(crate) fn raw_get(path: &str) -> Option<Vec<u8>> {
    let mut res = patient(120).get(&format!("{}{path}", base())).call().ok()?;
    if !res.status().is_success() {
        return None;
    }
    res.body_mut().with_config().limit(12 * 1024 * 1024).read_to_vec().ok()
}

fn upload(token: &str, path: &str, bytes: Vec<u8>) -> Result<i64, NetError> {
    let mut res = patient(120)
        .put(&format!("{}{path}", base()))
        .header("Authorization", &format!("Bearer {token}"))
        .header("Content-Type", "application/octet-stream")
        .send(&bytes[..])
        .map_err(|_| NetError::Offline)?;
    let ok = res.status().is_success();
    let v: Value = res.body_mut().read_to_string().ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null);
    if ok {
        return Ok(v["v"].as_i64().unwrap_or(0));
    }
    Err(NetError::Said(res.status().as_u16(), refusal(&v)))
}

pub struct Uplink {
    pub id: String,
    pub mine: bool,
    pub held: bool,
    pub server_id: String,
    pub server_name: String,
    pub linked_at: u64,
    pub free_at: u64,
    pub owner: String,
    pub holder: String,
}

/// Your uplinks and the ones you handed to someone, plus the server's clock.
pub fn uplinks(token: &str) -> Result<(Vec<Uplink>, u64), NetError> {
    let v = call("GET", "/v1/uplinks", Some(token), None)?;
    let list = v["uplinks"]
        .as_array()
        .map(|l| {
            l.iter()
                .filter_map(|u| {
                    Some(Uplink {
                        id: u["id"].as_str()?.to_string(),
                        mine: u["mine"].as_bool().unwrap_or(false),
                        held: u["held"].as_bool().unwrap_or(false),
                        server_id: u["server_id"].as_str().unwrap_or_default().to_string(),
                        server_name: u["server_name"].as_str().unwrap_or_default().to_string(),
                        linked_at: u["linked_at"].as_u64().unwrap_or(0),
                        free_at: u["free_at"].as_u64().unwrap_or(0),
                        owner: u["owner"].as_str().unwrap_or_default().to_string(),
                        holder: u["holder"].as_str().unwrap_or_default().to_string(),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    Ok((list, v["now"].as_u64().unwrap_or(0)))
}

pub fn uplink_act(token: &str, id: &str, action: &str, server_id: &str, server_name: &str, username: &str) -> Result<(), NetError> {
    call("POST", &format!("/v1/uplinks/{id}/{action}"), Some(token), Some(json!({ "server_id": server_id, "server_name": server_name, "username": username }))).map(|_| ())
}

pub fn change_username(token: &str, username: &str, password: &str) -> Result<String, NetError> {
    let v = call("POST", "/v1/me/username", Some(token), Some(json!({ "username": username, "password": password })))?;
    Ok(v["username"].as_str().unwrap_or_default().to_string())
}

pub fn change_password(token: &str, old: &str, new: &str, wraps: Value) -> Result<(), NetError> {
    call("POST", "/v1/me/password", Some(token), Some(json!({ "old": old, "new": new, "wraps": wraps }))).map(|_| ())
}

pub fn set_contact(token: &str, email: &str, phone: &str) -> Result<(), NetError> {
    call("POST", "/v1/me/contact", Some(token), Some(json!({ "email": email, "phone": phone }))).map(|_| ())
}

pub fn set_profile(token: &str, display_name: &str, bio: &str, accent: &str, look: &subnet_core::userdata::Look) -> Result<(), NetError> {
    call("POST", "/v1/me/profile", Some(token), Some(json!({ "display_name": display_name, "bio": bio, "accent": accent, "look": look }))).map(|_| ())
}

pub fn set_board(token: &str, fav: &str, rotation: &[String], likes: &[String], pronouns: &str) -> Result<(), NetError> {
    call("POST", "/v1/me/board", Some(token), Some(json!({ "fav": fav, "rotation": rotation, "likes": likes, "pronouns": pronouns }))).map(|_| ())
}

/// Friends you share with someone: id, display name, username, accent.
pub fn mutual(token: &str, id: &str) -> Result<Vec<(String, String, String, String)>, NetError> {
    let v = call("GET", &format!("/v1/users/{id}/mutual"), Some(token), None)?;
    Ok(v["friends"]
        .as_array()
        .map(|l| l.iter().map(|p| (p["id"].as_str().unwrap_or_default().to_string(), p["display_name"].as_str().unwrap_or_default().to_string(), p["username"].as_str().unwrap_or_default().to_string(), p["accent"].as_str().unwrap_or_default().to_string())).collect())
        .unwrap_or_default())
}

pub fn admin_create(token: &str, username: &str, display_name: &str, email: &str, phone: &str, password: &str, bio: &str) -> Result<String, NetError> {
    let v = call("POST", "/v1/admin/accounts", Some(token), Some(json!({ "username": username, "display_name": display_name, "email": email, "phone": phone, "password": password, "bio": bio })))?;
    Ok(v["id"].as_str().unwrap_or_default().to_string())
}

pub fn add_friend(token: &str, username: &str) -> Result<String, NetError> {
    let v = call("POST", "/v1/friends", Some(token), Some(json!({ "username": username })))?;
    Ok(v["state"].as_str().unwrap_or("pending").to_string())
}

/// Hands the server friendships that until now only lived on this PC.
pub fn restore_friends(token: &str, ids: &[String]) -> Result<(), NetError> {
    call("POST", "/v1/friends/restore", Some(token), Some(json!({ "ids": ids }))).map(|_| ())
}

pub fn remove_friend(token: &str, id: &str) -> Result<(), NetError> {
    call("POST", &format!("/v1/friends/{id}/remove"), Some(token), None).map(|_| ())
}

/// The sign-in token for one account, kept next to its data on this PC.
pub fn token(dir: &Path, account: &str) -> Option<String> {
    fs::read_to_string(dir.join("net").join(format!("{account}.token"))).ok().map(|t| t.trim().to_string()).filter(|t| !t.is_empty())
}

pub fn save_token(dir: &Path, account: &str, token: &str) {
    let d = dir.join("net");
    let _ = fs::create_dir_all(&d);
    let _ = fs::write(d.join(format!("{account}.token")), token);
}

pub fn forget_token(dir: &Path, account: &str) {
    let _ = fs::remove_file(dir.join("net").join(format!("{account}.token")));
}

/// What the server knows about the signed-in account.
pub struct Me {
    pub admin: bool,
    pub moderator: bool,
    pub badges: Vec<String>,
    pub bugs: u32,
    pub ideas: u32,
    /// Fiber the team gave: (grant id, "fiber" or "fiber-lifetime", months).
    pub grants: Vec<(String, String, u32)>,
    /// a word from the team to a grant, like why credit was added
    pub grant_notes: Vec<(String, String)>,
    pub lifetime_fiber: bool,
    pub lifetime_uplinks: u32,
    pub shards: i64,
    pub shards_earned: i64,
    pub shards_spent: i64,
    pub shards_first_at: i64,
    pub email: String,
    pub phone: String,
    pub looks: Looks,
    /// When the username may change again (0: any time), and the server's clock.
    pub username_next: u64,
    /// The team locked the username for good.
    pub username_locked: bool,
    /// Two-factor sign-in is on.
    pub twofa: bool,
    pub now: u64,
    /// 5 all good down to 1 banned, see the account page.
    pub standing: i32,
    /// The how-manieth account this is; bots and test accounts count below zero.
    pub number: i64,
    pub muted_until: u64,
    /// Warnings: reason, weight, when.
    pub strikes: Vec<(String, i32, u64)>,
    /// Banned: until when (0 for always) and why.
    pub banned: bool,
    pub banned_until: u64,
    pub ban_reason: String,
    /// "moderator" or "admin" when the team offers you a rank.
    pub team_offer: String,
}

pub fn me(token: &str) -> Result<Me, NetError> {
    let v = call("GET", "/v1/me", Some(token), None)?;
    Ok(Me {
        admin: v["admin"].as_bool().unwrap_or(false),
        moderator: v["moderator"].as_bool().unwrap_or(false),
        badges: v["badges"].as_array().map(|a| a.iter().filter_map(|b| b.as_str().map(String::from)).collect()).unwrap_or_default(),
        bugs: v["bugs"].as_u64().unwrap_or(0) as u32,
        ideas: v["ideas"].as_u64().unwrap_or(0) as u32,
        lifetime_fiber: v["lifetime_fiber"].as_bool().unwrap_or(false),
        lifetime_uplinks: v["lifetime_uplinks"].as_u64().unwrap_or(0) as u32,
        shards: v["shards"].as_i64().unwrap_or(0),
        shards_earned: v["shards_earned"].as_i64().unwrap_or(0),
        shards_spent: v["shards_spent"].as_i64().unwrap_or(0),
        shards_first_at: v["shards_first_at"].as_i64().unwrap_or(0),
        email: v["email"].as_str().unwrap_or_default().to_string(),
        phone: v["phone"].as_str().unwrap_or_default().to_string(),
        looks: looks(&v),
        username_next: v["username_next"].as_u64().unwrap_or(0),
        username_locked: v["username_locked"].as_bool().unwrap_or(false),
        twofa: v["twofa"].as_bool().unwrap_or(false),
        now: v["now"].as_u64().unwrap_or(0),
        standing: v["standing"].as_i64().unwrap_or(5) as i32,
        number: v["number"].as_i64().unwrap_or(0),
        muted_until: v["muted_until"].as_u64().unwrap_or(0),
        strikes: v["strikes"].as_array().map(|a| a.iter().map(|s| (s["reason"].as_str().unwrap_or_default().to_string(), s["weight"].as_i64().unwrap_or(1) as i32, s["at"].as_u64().unwrap_or(0))).collect()).unwrap_or_default(),
        grants: v["grants"].as_array().map(|a| a.iter().filter_map(|g| Some((g["id"].as_str()?.to_string(), g["kind"].as_str()?.to_string(), g["months"].as_u64().unwrap_or(0) as u32))).collect()).unwrap_or_default(),
        grant_notes: v["grants"].as_array().map(|a| a.iter().filter_map(|g| Some((g["id"].as_str()?.to_string(), g["note"].as_str().unwrap_or_default().to_string()))).collect()).unwrap_or_default(),
        banned: v["banned"].as_bool().unwrap_or(false),
        banned_until: v["banned_until"].as_u64().unwrap_or(0),
        ban_reason: v["ban_reason"].as_str().unwrap_or_default().to_string(),
        team_offer: v["team_offer"].as_str().unwrap_or_default().to_string(),
    })
}

/// Asks the team to lift your ban.
pub fn appeal(token: &str, text: &str) -> Result<(), NetError> {
    call("POST", "/v1/me/appeal", Some(token), Some(json!({ "text": text }))).map(|_| ())
}

/// Yes (with who you really are) or no to a team rank.
pub fn team_answer(token: &str, accept: bool, full_name: &str, birthday: &str, location: &str, why: &str) -> Result<(), NetError> {
    call("POST", "/v1/me/team", Some(token), Some(json!({ "accept": accept, "full_name": full_name, "birthday": birthday, "location": location, "why": why }))).map(|_| ())
}

pub fn report_balance(token: &str, cents: i64) {
    let _ = call("POST", "/v1/me/state", Some(token), Some(json!({ "balance_cents": cents })));
}

pub struct AdminUser {
    pub id: String,
    /// Which account this is; below 0 for bots and test accounts, 0 from a server that does not send it.
    pub number: i64,
    pub username: String,
    pub display_name: String,
    pub email: String,
    pub created_at: u64,
    pub last_seen: u64,
    pub admin: bool,
    pub moderator: bool,
    pub banned: bool,
    pub badges: Vec<String>,
    pub balance_cents: i64,
    pub fiber_lifetime: bool,
    pub fiber_months: u32,
    pub uplinks_lifetime: u32,
    pub shards: i64,
    pub phone: String,
    pub standing: i32,
    pub muted_until: u64,
    /// id, reason, weight, when
    /// id, reason, weight, when, until when (0: always; only the team sees it)
    pub strikes: Vec<(String, String, i32, u64, u64)>,
    /// text, when, by whom
    pub notes: Vec<(String, u64, String)>,
    pub fb_bypass: bool,
    pub ideas: u32,
    pub bio: String,
    pub accent: String,
    pub avatar_v: i64,
    pub banner_v: i64,
    pub username_next: u64,
    pub username_locked: bool,
    pub twofa: bool,
    /// The rank they were offered and did not answer yet.
    pub team_offer: String,
    pub banned_until: u64,
    pub ban_reason: String,
}

pub fn admin_users(token: &str) -> Result<Vec<AdminUser>, NetError> {
    let v = call("GET", "/v1/admin/users", Some(token), None)?;
    Ok(v["users"]
        .as_array()
        .map(|l| {
            l.iter()
                .filter_map(|u| {
                    Some(AdminUser {
                        id: u["id"].as_str()?.to_string(),
                        number: u["number"].as_i64().unwrap_or(0),
                        username: u["username"].as_str()?.to_string(),
                        display_name: u["display_name"].as_str().unwrap_or_default().to_string(),
                        email: u["email"].as_str().unwrap_or_default().to_string(),
                        created_at: u["created_at"].as_u64().unwrap_or(0),
                        last_seen: u["last_seen"].as_u64().unwrap_or(0),
                        admin: u["admin"].as_bool().unwrap_or(false),
                        moderator: u["moderator"].as_bool().unwrap_or(false),
                        banned: u["banned"].as_bool().unwrap_or(false),
                        badges: u["badges"].as_array().map(|a| a.iter().filter_map(|b| b.as_str().map(String::from)).collect()).unwrap_or_default(),
                        balance_cents: u["balance_cents"].as_i64().unwrap_or(0),
                        fiber_lifetime: u["fiber_lifetime"].as_bool().unwrap_or(false),
                        fiber_months: u["fiber_months"].as_u64().unwrap_or(0) as u32,
                        uplinks_lifetime: u["uplinks_lifetime"].as_u64().unwrap_or(0) as u32,
                        shards: u["shards"].as_i64().unwrap_or(0),
                        phone: u["phone"].as_str().unwrap_or_default().to_string(),
                        standing: u["standing"].as_i64().unwrap_or(5) as i32,
                        muted_until: u["muted_until"].as_u64().unwrap_or(0),
                        strikes: u["strikes"].as_array().map(|a| a.iter().map(|s| (s["id"].as_str().unwrap_or_default().to_string(), s["reason"].as_str().unwrap_or_default().to_string(), s["weight"].as_i64().unwrap_or(1) as i32, s["at"].as_u64().unwrap_or(0), s["until"].as_u64().unwrap_or(0))).collect()).unwrap_or_default(),
                        notes: u["notes"].as_array().map(|a| a.iter().map(|n| (n["text"].as_str().unwrap_or_default().to_string(), n["at"].as_u64().unwrap_or(0), n["by"].as_str().unwrap_or_default().to_string())).collect()).unwrap_or_default(),
                        fb_bypass: u["fb_bypass"].as_bool().unwrap_or(false),
                        ideas: u["ideas"].as_u64().unwrap_or(0) as u32,
                        bio: u["bio"].as_str().unwrap_or_default().to_string(),
                        accent: u["accent"].as_str().unwrap_or_default().to_string(),
                        avatar_v: u["avatar_v"].as_i64().unwrap_or(0),
                        banner_v: u["banner_v"].as_i64().unwrap_or(0),
                        username_next: u["username_next"].as_u64().unwrap_or(0),
                        username_locked: u["username_locked"].as_bool().unwrap_or(false),
                        twofa: u["twofa"].as_bool().unwrap_or(false),
                        team_offer: u["team_offer"].as_str().unwrap_or_default().to_string(),
                        banned_until: u["banned_until"].as_u64().unwrap_or(0),
                        ban_reason: u["ban_reason"].as_str().unwrap_or_default().to_string(),
                    })
                })
                .collect()
        })
        .unwrap_or_default())
}

pub fn admin_act(token: &str, id: &str, action: &str, badge: &str, months: i32, text: &str, days: i32, mins: i64) -> Result<(), NetError> {
    call("POST", &format!("/v1/admin/users/{id}"), Some(token), Some(json!({ "action": action, "badge": badge, "months": months, "text": text, "days": days, "mins": mins }))).map(|_| ())
}

/// A redeem code from the server in the short form XXXX-XXXX-XXXX-XXXX, only for this account.
pub fn admin_code(token: &str, account: &str, kind: &str, amount: i64) -> Result<String, NetError> {
    let value = if kind == "credit" { json!({ "c": amount }) } else { json!({ "m": amount }) };
    let v = call("POST", "/v1/admin/codes", Some(token), Some(json!({ "kind": kind, "value": value, "account": account })))?;
    Ok(v["code"].as_str().unwrap_or_default().to_string())
}

/// A code to pass on: anyone may redeem it, `uses` times in all and `per` times each, for `days` (0: no end).
pub fn open_code(token: &str, kind: &str, amount: i64, uses: i32, per: i32, days: i64, title: &str) -> Result<String, NetError> {
    let value = if kind == "credit" { json!({ "c": amount }) } else { json!({ "m": amount }) };
    let v = call("POST", "/v1/admin/codes", Some(token), Some(json!({ "kind": kind, "value": value, "uses": uses, "per": per, "days": days, "title": title })))?;
    Ok(v["code"].as_str().unwrap_or_default().to_string())
}

/// The codes the team made to pass on, as the server lists them.
pub fn open_codes(token: &str) -> Result<Vec<Value>, NetError> {
    Ok(call("GET", "/v1/admin/codes", Some(token), None)?["codes"].as_array().cloned().unwrap_or_default())
}

pub fn switch_code(token: &str, code: &str, on: bool) -> Result<(), NetError> {
    call("POST", &format!("/v1/admin/codes/{code}/{}", if on { "on" } else { "off" }), Some(token), None).map(|_| ())
}

/// Whether a gift code still works for you, without redeeming it.
pub fn peek_code(token: &str, code: &str) -> Result<Value, NetError> {
    call("POST", "/v1/codes/peek", Some(token), Some(json!({ "code": code })))
}

/// The team overview: counters by name.
pub fn admin_stats(token: &str) -> Result<Vec<(String, i64)>, NetError> {
    let v = call("GET", "/v1/admin/stats", Some(token), None)?;
    Ok(v.as_object().map(|o| o.iter().map(|(k, n)| (k.clone(), n.as_i64().unwrap_or(0))).collect()).unwrap_or_default())
}

/// The newest team actions: action, detail, when, by, target.
/// One page of the team log, and how many pages there are.
pub fn admin_log(token: &str, page: i32) -> Result<(Vec<(String, String, u64, String, String)>, i32, i32), NetError> {
    let v = call("GET", &format!("/v1/admin/log?page={}", page.max(0)), Some(token), None)?;
    let (at, pages) = (v["page"].as_i64().unwrap_or(0) as i32, v["pages"].as_i64().unwrap_or(1).max(1) as i32);
    Ok((v["log"].as_array().map(|l| l.iter().map(|e| (
        e["action"].as_str().unwrap_or_default().to_string(),
        e["detail"].as_str().unwrap_or_default().to_string(),
        e["at"].as_u64().unwrap_or(0),
        e["by"].as_str().unwrap_or_default().to_string(),
        e["target"].as_str().unwrap_or_default().to_string(),
    )).collect()).unwrap_or_default(), at, pages))
}

/// A put that answers with JSON, such as a gift picture and its new id.
pub(crate) fn put_json(token: &str, path: &str, bytes: &[u8]) -> Result<Value, NetError> {
    let a: ureq::Agent = ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(300))).http_status_as_error(false).build().into();
    let mut res = a
        .put(&format!("{}{path}", base()))
        .header("Authorization", &format!("Bearer {token}"))
        .header("Content-Type", "application/octet-stream")
        .send(bytes)
        .map_err(|_| NetError::Offline)?;
    let ok = res.status().is_success();
    let v: Value = res.body_mut().read_to_string().ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null);
    if ok { Ok(v) } else { Err(NetError::Said(res.status().as_u16(), refusal(&v))) }
}

/// Letters and digits stay, everything else is written as %XX, for a value in an address.
pub fn url_part(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

pub fn report(token: &str, target: &str, reason: &str, excerpt: &str) -> Result<(), NetError> {
    call("POST", "/v1/reports", Some(token), Some(json!({ "target": target, "reason": reason, "excerpt": excerpt }))).map(|_| ())
}

pub struct Report {
    pub id: String,
    pub reason: String,
    pub excerpt: String,
    pub open: bool,
    pub created_at: u64,
    pub target: String,
    pub target_username: String,
    pub target_name: String,
    pub reporter: String,
    pub target_banned: bool,
}

pub fn reports(token: &str) -> Result<Vec<Report>, NetError> {
    let v = call("GET", "/v1/mod/reports", Some(token), None)?;
    let s = |r: &Value, k: &str| r[k].as_str().unwrap_or_default().to_string();
    Ok(v["reports"].as_array().map(|l| l.iter().map(|r| Report {
        id: s(r, "id"), reason: s(r, "reason"), excerpt: s(r, "excerpt"), open: r["state"].as_str() == Some("open"),
        created_at: r["created_at"].as_u64().unwrap_or(0), target: s(r, "target"), target_username: s(r, "target_username"),
        target_name: s(r, "target_name"), reporter: s(r, "reporter"), target_banned: r["target_banned"].as_bool().unwrap_or(false),
    }).collect()).unwrap_or_default())
}

pub fn close_report(token: &str, id: &str) -> Result<(), NetError> {
    call("POST", &format!("/v1/mod/reports/{id}/close"), Some(token), None).map(|_| ())
}

/// Find your Mate: the open board, your own quests, your Shards and what waits in trust.
pub fn quests(token: &str) -> Result<(Value, Value, i64, i64), NetError> {
    let v = call("GET", "/v1/quests", Some(token), None)?;
    Ok((v["feed"].clone(), v["mine"].clone(), v["shards"].as_i64().unwrap_or(0), v["held"].as_i64().unwrap_or(0)))
}

pub fn quest_create(token: &str, body: Value) -> Result<(), NetError> {
    call("POST", "/v1/quests", Some(token), Some(body)).map(|_| ())
}

pub fn quest_ask(token: &str, id: &str, note: &str) -> Result<(), NetError> {
    call("POST", &format!("/v1/quests/{id}/ask"), Some(token), Some(json!({ "note": note }))).map(|_| ())
}

pub fn quest_act(token: &str, id: &str, action: &str, account: &str) -> Result<(), NetError> {
    call("POST", &format!("/v1/quests/{id}/act"), Some(token), Some(json!({ "action": action, "account": account }))).map(|_| ())
}

pub fn quest_msgs(token: &str, id: &str) -> Result<Vec<(String, String, u64)>, NetError> {
    let v = call("GET", &format!("/v1/quests/{id}/msgs"), Some(token), None)?;
    Ok(v["msgs"].as_array().map(|l| l.iter().map(|m| (m["from"].as_str().unwrap_or_default().to_string(), m["text"].as_str().unwrap_or_default().to_string(), m["at"].as_u64().unwrap_or(0))).collect()).unwrap_or_default())
}

pub fn quest_say(token: &str, id: &str, text: &str) -> Result<(), NetError> {
    call("POST", &format!("/v1/quests/{id}/msgs"), Some(token), Some(json!({ "text": text }))).map(|_| ())
}

pub fn shard_tip(token: &str, to: &str, amount: i64) -> Result<(), NetError> {
    call("POST", "/v1/shards/tip", Some(token), Some(json!({ "to": to, "amount": amount }))).map(|_| ())
}

impl NetError {
    /// What to tell the person.
    pub fn text(&self) -> String {
        match self {
            NetError::Said(_, m) => crate::lang::say(m.clone()),
            NetError::Offline => tr("Der SUBNET-Server ist gerade nicht erreichbar.").into(),
        }
    }
}
