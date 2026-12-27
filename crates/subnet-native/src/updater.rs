//! Updates itself: at start SUBNET asks the update server for the newest
//! version, downloads it with a progress bar, checks the team signature and
//! swaps the EXE. SUBNET_UPDATE_URL points it elsewhere; set but empty turns it off.

use crate::lang::tr;
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
    time::Duration,
};

use ed25519_dalek::{Signature, Verifier, VerifyingKey};

pub struct Latest {
    pub version: String,
    pub url: String,
    pub size: u64,
    pub sig: String,
}

fn base() -> Option<String> {
    Some(std::env::var("SUBNET_UPDATE_URL").unwrap_or_else(|_| format!("{}/updates", crate::net::DEFAULT_SERVER))).map(|u| u.trim_end_matches('/').to_string()).filter(|u| u.starts_with("https://"))
}

fn agent(secs: u64) -> ureq::Agent {
    ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(secs))).http_status_as_error(false).build().into()
}

fn parts(v: &str) -> Vec<u32> {
    v.trim_start_matches('v').split(['.', '-']).take(3).map(|p| p.parse().unwrap_or(0)).collect()
}

/// True when `remote` is a newer version than `local` (both like 0.2.0).
pub fn newer(remote: &str, local: &str) -> bool {
    parts(remote) > parts(local)
}

/// What the server offers, if it is newer than this build.
pub fn check(local: &str) -> Option<Latest> {
    // the server only offers the Windows EXE
    if !cfg!(windows) {
        return None;
    }
    let url = format!("{}/latest.json", base()?);
    let mut res = agent(6).get(&url).header("User-Agent", "SUBNET").call().ok()?;
    if res.status() != 200 {
        return None;
    }
    let v: serde_json::Value = serde_json::from_str(&res.body_mut().read_to_string().ok()?).ok()?;
    let l = Latest {
        version: v["version"].as_str()?.to_string(),
        url: v["url"].as_str()?.to_string(),
        size: v["size"].as_u64().unwrap_or(0),
        sig: v["sig"].as_str()?.to_string(),
    };
    (l.url.starts_with("https://") && newer(&l.version, local)).then_some(l)
}

/// The signed message: a fixed prefix, the version and the whole file.
fn message(version: &str, bytes: &[u8]) -> Vec<u8> {
    let mut m = b"subnet-update\0".to_vec();
    m.extend_from_slice(version.as_bytes());
    m.push(0);
    m.extend_from_slice(bytes);
    m
}

pub fn signed(version: &str, bytes: &[u8], sig: &str) -> bool {
    let key = crate::badges::b64(crate::badges::TEAM_KEY).and_then(|k| <[u8; 32]>::try_from(k).ok()).and_then(|k| VerifyingKey::from_bytes(&k).ok());
    let sig = crate::badges::b64(sig).and_then(|s| <[u8; 64]>::try_from(s).ok()).map(|s| Signature::from_bytes(&s));
    match (key, sig) {
        (Some(k), Some(s)) => k.verify(&message(version, bytes), &s).is_ok(),
        _ => false,
    }
}

/// Downloads the update, reporting progress from 0 to 1, checks it and puts it
/// in place of the running EXE. Returns the path to start next.
pub fn install(l: &Latest, progress: impl Fn(f32)) -> Result<PathBuf, String> {
    let mut res = agent(600).get(&l.url).header("User-Agent", "SUBNET").call().map_err(|e| e.to_string())?;
    if res.status() != 200 {
        return Err(format!("status {}", res.status()));
    }
    let total = res.headers().get("content-length").and_then(|v| v.to_str().ok()).and_then(|v| v.parse::<u64>().ok()).unwrap_or(l.size).max(1);
    let mut reader = res.body_mut().with_config().limit(400 * 1024 * 1024).reader();
    let mut bytes = Vec::with_capacity(total as usize);
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let n = reader.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        bytes.extend_from_slice(&buf[..n]);
        progress((bytes.len() as f32 / total as f32).min(1.0));
    }
    if !signed(&l.version, &bytes, &l.sig) {
        return Err(tr("Die Signatur des Updates stimmt nicht.").into());
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    swap(&exe, &bytes)?;
    Ok(exe)
}

/// Windows lets a running EXE be renamed: the old one moves aside, the new one takes its name.
fn swap(exe: &Path, bytes: &[u8]) -> Result<(), String> {
    let new = exe.with_extension("new.exe");
    let old = exe.with_extension("old.exe");
    fs::write(&new, bytes).map_err(|e| e.to_string())?;
    let _ = fs::remove_file(&old);
    fs::rename(exe, &old).map_err(|e| e.to_string())?;
    if let Err(e) = fs::rename(&new, exe) {
        let _ = fs::rename(&old, exe);
        return Err(e.to_string());
    }
    Ok(())
}

/// Tidies up what the last update left behind.
pub fn cleanup() {
    if let Ok(exe) = std::env::current_exe() {
        let _ = fs::remove_file(exe.with_extension("old.exe"));
        let _ = fs::remove_file(exe.with_extension("new.exe"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_where_to_look() {
        assert!(std::env::var("SUBNET_UPDATE_URL").is_ok() || base().is_some());
    }

    #[test]
    fn compares_versions() {
        assert!(newer("0.2.1", "0.2.0"));
        assert!(newer("0.10.0", "0.9.9"));
        assert!(!newer("0.2.0", "0.2.0"));
        assert!(!newer("0.1.9", "0.2.0"));
        assert!(!signed("0.2.1", b"x", "AAAA"));
    }
}
