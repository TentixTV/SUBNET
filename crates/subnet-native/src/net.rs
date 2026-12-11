//! Talks to the SUBNET server: sign-in, new accounts and friends.
//! Without the server SUBNET falls back to the accounts on this PC.

use std::{fs, path::Path, time::Duration};

use serde_json::{json, Value};
use subnet_core::account::Account;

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

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(8))).http_status_as_error(false).build().into()
}

fn call(method: &str, path: &str, token: Option<&str>, body: Option<Value>) -> Result<Value, NetError> {
    let url = format!("{}{}", base(), path);
    let a = agent();
    let auth = token.map(|t| format!("Bearer {t}"));
    let res = match (method, body) {
        ("GET", _) => {
            let mut r = a.get(&url).header("User-Agent", "SUBNET");
            if let Some(h) = &auth { r = r.header("Authorization", h); }
            r.call()
        }
        (_, b) => {
            let mut r = a.post(&url).header("User-Agent", "SUBNET").header("Content-Type", "application/json");
            if let Some(h) = &auth { r = r.header("Authorization", h); }
            r.send(b.unwrap_or(json!({})).to_string())
        }
    };
    let mut res = res.map_err(|_| NetError::Offline)?;
    let status = res.status().as_u16();
    let text = res.body_mut().read_to_string().map_err(|_| NetError::Offline)?;
    let v: Value = serde_json::from_str(&text).map_err(|_| NetError::Offline)?;
    if status >= 400 {
        return Err(NetError::Said(status, v["error"].as_str().unwrap_or("Das hat nicht geklappt.").to_string()));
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

pub fn login(username: &str, password: &str) -> Result<(Account, String), NetError> {
    let v = call("POST", "/v1/login", None, Some(json!({ "username": username, "password": password })))?;
    let acc = account(&v, "").ok_or(NetError::Offline)?;
    Ok((acc, v["token"].as_str().unwrap_or_default().to_string()))
}

pub fn register(id: &str, username: &str, display_name: &str, email: &str, password: &str) -> Result<(Account, String), NetError> {
    let v = call("POST", "/v1/register", None, Some(json!({ "id": id, "username": username, "display_name": display_name, "email": email, "password": password })))?;
    let acc = account(&v, email).ok_or(NetError::Offline)?;
    Ok((acc, v["token"].as_str().unwrap_or_default().to_string()))
}

pub fn friends(token: &str) -> Result<Vec<(Account, String)>, NetError> {
    let v = call("GET", "/v1/friends", Some(token), None)?;
    Ok(v["friends"].as_array().map(|l| l.iter().filter_map(|f| Some((account(f, "")?, f["state"].as_str()?.to_string()))).collect()).unwrap_or_default())
}

pub fn add_friend(token: &str, username: &str) -> Result<String, NetError> {
    let v = call("POST", "/v1/friends", Some(token), Some(json!({ "username": username })))?;
    Ok(v["state"].as_str().unwrap_or("pending").to_string())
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
