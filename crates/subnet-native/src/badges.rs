//! Badges. Team badges (Founder, Moderator, Supporter, Bug Hunter) come as
//! codes signed with the SUBNET team key; the app checks the signature with
//! the public key below, so a code cannot be forged or moved to another
//! account. Every account made before v0.5 has the Alpha badge, later ones
//! the Beta badge.

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use ed25519_dalek::{Signature, Verifier, VerifyingKey};

pub struct Badge {
    pub id: &'static str,
    pub name: &'static str,
    pub desc: &'static str,
    pub how: &'static str,
    pub rarity: &'static str,
}

pub const BADGES: [Badge; 22] = [
    Badge { id: "founder", name: "Founder", desc: "Hat SUBNET gegründet.", how: "Nur für den Gründer von SUBNET.", rarity: "Legendär" },
    Badge { id: "admin", name: "Administrator", desc: "Leitet SUBNET mit und hat den Schlüssel zu allem.", how: "Gehört zum SUBNET-Team.", rarity: "Legendär" },
    Badge { id: "developer", name: "Developer", desc: "Baut SUBNET mit.", how: "Gehört zum SUBNET-Team.", rarity: "Legendär" },
    Badge { id: "team-supporter", name: "Supporter", desc: "Hilft Leuten bei SUBNET weiter, wenn etwas hakt.", how: "Gehört zum SUBNET-Team.", rarity: "Episch" },
    Badge { id: "moderator", name: "Moderator", desc: "Hält SUBNET sicher und freundlich.", how: "Vom SUBNET-Team vergeben.", rarity: "Episch" },
    Badge { id: "creator", name: "Creator", desc: "Macht Inhalte rund um SUBNET.", how: "Vom SUBNET-Team an Creator vergeben.", rarity: "Episch" },
    Badge { id: "supporter", name: "Early Supporter", desc: "Hat SUBNET mit Fiber unterstützt, bevor es groß wurde.", how: "Fiber in der Startphase holen.", rarity: "Episch" },
    Badge { id: "alpha", name: "Alpha-Tester", desc: "War in der Alpha von SUBNET dabei.", how: "Bekommt jedes Konto, das vor v0.5 entstanden ist.", rarity: "Kosmisch" },
    Badge { id: "beta", name: "Beta-Tester", desc: "War in der Beta von SUBNET dabei.", how: "Bekommt jedes Konto, das ab v0.5 entsteht.", rarity: "Mythisch" },
    Badge { id: "founder-friend", name: "Mit t3x befreundet", desc: "Ist mit t3x befreundet, dem Gründer von SUBNET.", how: "Mit t3x befreundet sein.", rarity: "Episch" },
    Badge { id: "bughunter1", name: "Bug Hunter", desc: "Hat Fehler in SUBNET gefunden und gemeldet.", how: "3 bestätigte Fehler melden.", rarity: "Besonders" },
    Badge { id: "bughunter2", name: "Bug Hunter Elite", desc: "Hat mehrere Fehler gefunden und gemeldet.", how: "10 bestätigte Fehler melden.", rarity: "Episch" },
    Badge { id: "verified", name: "Verifizierter Server", desc: "Besitzt einen vom SUBNET-Team verifizierten Community-Server.", how: "Einen Community-Server beim SUBNET-Team verifizieren lassen.", rarity: "Selten" },
    Badge { id: "bughunter3", name: "Bug Hunter Legende", desc: "Hat SUBNET mit vielen Funden stabiler gemacht.", how: "20 bestätigte Fehler melden.", rarity: "Legendär" },
    Badge { id: "partner", name: "Partner-Server", desc: "Besitzt einen Partner-Server von SUBNET.", how: "Mit einem Community-Server Partner von SUBNET werden.", rarity: "Episch" },
    Badge { id: "fiber-lifetime", name: "Fiber Lifetime", desc: "Hat Fiber für immer.", how: "Fiber Lifetime kaufen oder vom SUBNET-Team geschenkt bekommen.", rarity: "Legendär" },
    Badge { id: "schwimmer", name: "Kleiner Schwimmer", desc: "Schwimmt bei SUBNET von Anfang an mit.", how: "Vom SUBNET-Team vergeben.", rarity: "Legendär" },
    Badge { id: "shard", name: "Shard-Pionier", desc: "Gehört zu den Ersten, die in SUBNET Shards gesammelt haben.", how: "Bekommt jeder, der zum ersten Mal Shards erhält, egal wie. Wird ab SUBNET 1.0 vergeben.", rarity: "Kosmisch" },
    Badge { id: "distributor", name: "Data Distributor", desc: "Hat eigene Ideen in die SUBNET-App gebracht.", how: "10 Ideen einbringen, die das SUBNET-Team annimmt.", rarity: "Visionär" },
    Badge { id: "distributor2", name: "Data Distributor Elite", desc: "Prägt SUBNET mit vielen eigenen Ideen.", how: "30 Ideen einbringen, die das SUBNET-Team annimmt.", rarity: "Erleuchtet" },
    Badge { id: "distributor3", name: "Data Distributor Legende", desc: "Ganze Teile von SUBNET gehen auf diese Ideen zurück.", how: "60 Ideen einbringen, die das SUBNET-Team annimmt.", rarity: "Erleuchtet" },
    Badge { id: "distributor4", name: "Data Distributor Ikone", desc: "Hat SUBNET mit über hundert Ideen mitgebaut.", how: "100 Ideen einbringen, die das SUBNET-Team annimmt.", rarity: "Erleuchtet" },
];

/// Art of the Bug Hunter stages, for the stage ladder on the badge page.
pub fn art(id: &str) -> Option<&'static [u8]> {
    Some(match id {
        "bughunter1" => include_bytes!("../ui/badges/bughunter1.png"),
        "bughunter2" => include_bytes!("../ui/badges/bughunter2.png"),
        "bughunter3" => include_bytes!("../ui/badges/bughunter3.png"),
        "distributor" => include_bytes!("../ui/badges/distributor.png"),
        "distributor2" => include_bytes!("../ui/badges/distributor2.png"),
        "distributor3" => include_bytes!("../ui/badges/distributor3.png"),
        "distributor4" => include_bytes!("../ui/badges/distributor4.png"),
        _ => return None,
    })
}

pub const TEAM_KEY: &str = "x4r_iS6RgL05ND7ekZEYce37VhPJoYL7ZpOKCS-cdZY";

/// When v0.5 came out; accounts made from then on get Beta instead of Alpha.
/// 0 while v0.5 is not out yet.
pub const BETA_FROM: u64 = 0;

/// "alpha" or "beta", by when the account was made.
pub fn early(created_at: u64) -> &'static str {
    if BETA_FROM == 0 || created_at < BETA_FROM { "alpha" } else { "beta" }
}

pub fn info(id: &str) -> &'static Badge {
    BADGES.iter().find(|b| b.id == id).or_else(|| BADGES.iter().find(|b| b.id == "alpha")).unwrap()
}

pub fn b64(s: &str) -> Option<Vec<u8>> {
    URL_SAFE_NO_PAD.decode(s.trim_end_matches('=').replace('+', "-").replace('/', "_")).ok()
}

/// Checks one code for this account and returns the badges it grants.
pub fn verify(code: &str, account_id: &str) -> Vec<&'static str> {
    let mut parts = code.trim().split('.');
    let (Some("SNB1"), Some(payload), Some(sig)) = (parts.next(), parts.next(), parts.next()) else { return vec![] };
    let Some(key) = b64(TEAM_KEY).and_then(|k| <[u8; 32]>::try_from(k).ok()).and_then(|k| VerifyingKey::from_bytes(&k).ok()) else { return vec![] };
    let Some(sig) = b64(sig).and_then(|s| <[u8; 64]>::try_from(s).ok()).map(|s| Signature::from_bytes(&s)) else { return vec![] };
    if key.verify(payload.as_bytes(), &sig).is_err() {
        return vec![];
    }
    let Some(data) = b64(payload).and_then(|p| serde_json::from_slice::<serde_json::Value>(&p).ok()) else { return vec![] };
    let me: String = account_id.chars().take(16).collect::<String>().to_lowercase();
    if data["u"].as_str() != Some(me.as_str()) {
        return vec![];
    }
    let list = data["b"].as_array().cloned().unwrap_or_default();
    BADGES.iter().map(|b| b.id).filter(|id| !["alpha", "beta", "founder-friend"].contains(id) && list.iter().any(|v| v.as_str() == Some(id))).collect()
}

/// All badges of an account in display order; only the top Bug Hunter tier shows.
/// Badges from verified codes plus the ones the SUBNET server gave this account.
pub fn resolve(codes: &[String], account_id: &str, server: &[String], created_at: u64) -> Vec<&'static str> {
    let mut got: Vec<&str> = vec![early(created_at)];
    got.extend(BADGES.iter().map(|b| b.id).filter(|id| server.iter().any(|s| s == id)));
    for c in codes {
        got.extend(verify(c, account_id));
    }
    if got.contains(&"bughunter3") {
        got.retain(|b| *b != "bughunter2");
    }
    if got.contains(&"bughunter3") || got.contains(&"bughunter2") {
        got.retain(|b| *b != "bughunter1");
    }
    // only the highest Data Distributor step shows
    let steps = ["distributor", "distributor2", "distributor3", "distributor4"];
    if let Some(top) = steps.iter().rposition(|s| got.contains(s)) {
        got.retain(|b| !steps[..top].contains(b));
    }
    BADGES.iter().map(|b| b.id).filter(|id| got.contains(id)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forged_codes_grant_nothing() {
        assert!(verify("SNB1.eyJ1IjoiYWJjIiwiYiI6WyJmb3VuZGVyIl19.AAAA", "abc").is_empty());
        assert!(verify("nonsense", "abc").is_empty());
        assert_eq!(resolve(&[], "abc", &[], 0), vec!["alpha"]);
    }
}
