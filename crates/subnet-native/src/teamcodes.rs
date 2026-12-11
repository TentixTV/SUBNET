//! Makes signed gift codes (SNG1) inside the app, on the team's own PC.
//! Works only where %USERPROFILE%\.subnet\keys\badge-signing.key exists and
//! matches the public team key, so nobody else can make codes.

use base64::{engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD}, Engine};
use ed25519_dalek::{Signer, SigningKey};
use serde_json::json;

fn key() -> Option<SigningKey> {
    let home = std::env::var("USERPROFILE").ok()?;
    let raw = std::fs::read(std::path::Path::new(&home).join(".subnet").join("keys").join("badge-signing.key")).ok()?;
    let der = match std::str::from_utf8(&raw) {
        Ok(t) if t.contains("-----BEGIN") => STANDARD.decode(t.lines().filter(|l| !l.starts_with("-----")).collect::<String>().trim()).ok()?,
        _ => raw,
    };
    let seed: [u8; 32] = der.get(der.len().checked_sub(32)?..)?.try_into().ok()?;
    let k = SigningKey::from_bytes(&seed);
    let public = crate::badges::b64(crate::badges::TEAM_KEY)?;
    (k.verifying_key().as_bytes()[..] == public[..]).then_some(k)
}

pub fn available() -> bool {
    key().is_some()
}

/// kind "credit" takes cents, "fiber", "fiber-classic" and "uplink" take months.
pub fn gift(account_id: &str, kind: &str, amount: i64) -> Option<String> {
    let k = key()?;
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok()?.as_secs();
    let u: String = account_id.chars().take(16).collect::<String>().to_lowercase();
    let body = if kind == "credit" { json!({ "u": u, "g": kind, "t": t, "c": amount.clamp(1, 100_000) }) } else { json!({ "u": u, "g": kind, "t": t, "m": amount.clamp(1, 12) }) };
    let payload = URL_SAFE_NO_PAD.encode(body.to_string());
    let sig = URL_SAFE_NO_PAD.encode(k.sign(payload.as_bytes()).to_bytes());
    Some(format!("SNG1.{payload}.{sig}"))
}
