//! Which brand a gift belongs to, from its name or from the shape of its code,
//! and gift codes or gift links inside a message.

/// Known brands: id, name, words that point to it.
const BRANDS: &[(&str, &str, &[&str])] = &[
    ("subnet", "SUBNET", &["subnet", "fiber", "uplink", "shard"]),
    ("steam", "Steam", &["steam", "valve"]),
    ("playstation", "PlayStation", &["playstation", "psn", "ps5", "ps4", "ps plus"]),
    ("xbox", "Xbox", &["xbox", "game pass", "gamepass", "microsoft"]),
    ("nintendo", "Nintendo", &["nintendo", "eshop", "switch"]),
    ("amazon", "Amazon", &["amazon", "prime"]),
    ("apple", "Apple", &["apple", "itunes", "app store"]),
    ("googleplay", "Google Play", &["google play", "googleplay", "google"]),
    ("netflix", "Netflix", &["netflix"]),
    ("spotify", "Spotify", &["spotify"]),
    ("paysafecard", "paysafecard", &["paysafe", "paysafecard", "psc"]),
    ("roblox", "Roblox", &["roblox", "robux"]),
    ("epic", "Epic Games", &["epic", "fortnite", "v-bucks", "vbucks"]),
    ("riot", "Riot Games", &["riot", "valorant", "league of legends", "lol rp"]),
    ("battlenet", "Battle.net", &["battle.net", "blizzard", "battlenet"]),
    ("twitch", "Twitch", &["twitch"]),
    ("discord", "Discord", &["discord", "nitro"]),
];

pub fn name(id: &str) -> &'static str {
    BRANDS.iter().find(|b| b.0 == id).map(|b| b.1).unwrap_or("Geschenk")
}

const SUBNET_ALPHABET: &str = "ABCDEFGHJKLMNPQRSTUVWXYZ23456789";

/// The brand behind a gift: first by the words in its name, else by the shape of the code.
pub fn guess(title: &str, code: &str) -> &'static str {
    let t = title.to_lowercase();
    if let Some(b) = BRANDS.iter().find(|b| b.2.iter().any(|w| t.contains(w))) {
        return b.0;
    }
    let groups: Vec<&str> = code.trim().split(['-', ' ']).filter(|g| !g.is_empty()).collect();
    let lens: Vec<usize> = groups.iter().map(|g| g.len()).collect();
    let flat: String = groups.concat().to_uppercase();
    let digits = !flat.is_empty() && flat.chars().all(|c| c.is_ascii_digit());
    match (lens.as_slice(), flat.len()) {
        ([4, 4, 4, 4], 16) if flat.chars().all(|c| SUBNET_ALPHABET.contains(c)) => "subnet",
        ([5, 5, 5], 15) => "steam",
        ([5, 5, 5, 5, 5], 25) => "xbox",
        ([4, 4, 4], 12) => "playstation",
        (_, 16) if digits => "paysafecard",
        ([4, 6, 4], 14) | ([4, 6, 5], 15) => "amazon",
        (_, 16) if flat.starts_with('X') => "apple",
        (_, 20) => "googleplay",
        (_, 16) => "nintendo",
        _ => "",
    }
}

/// A SUBNET code inside a text, as XXXX-XXXX-XXXX-XXXX.
pub fn subnet_code(text: &str) -> Option<String> {
    // only a to z change, so places in the text stay the same
    let up = text.to_ascii_uppercase();
    let b = up.as_bytes();
    if b.len() < 19 {
        return None;
    }
    for i in 0..=b.len() - 19 {
        let Some(w) = up.get(i..i + 19) else { continue };
        let ok = w.char_indices().all(|(j, c)| if j % 5 == 4 { c == '-' } else { SUBNET_ALPHABET.contains(c) });
        let edge_l = i == 0 || !b[i - 1].is_ascii_alphanumeric();
        let edge_r = i + 19 == b.len() || !b[i + 19].is_ascii_alphanumeric();
        if ok && edge_l && edge_r {
            return Some(w.to_string());
        }
    }
    None
}

/// Official gift links that get a gift card in the chat: brand and the link.
const GIFT_HOSTS: &[(&str, &str)] = &[
    ("subnet.gift/", "subnet"),
    ("subnet.app/gift/", "subnet"),
    ("discord.gift/", "discord"),
    ("store.steampowered.com/gift", "steam"),
    ("steamcommunity.com/gift", "steam"),
    ("amazon.de/gc/", "amazon"),
    ("amazon.com/gc/", "amazon"),
];

/// A gift in a message: (brand, code or link), if there is one.
pub fn find(text: &str) -> Option<(&'static str, String)> {
    let low = text.to_lowercase();
    for (host, brand) in GIFT_HOSTS {
        if let Some(i) = low.find(host) {
            // the whole link, up to the next space
            let start = low[..i].rfind(|c: char| c.is_whitespace()).map(|s| s + 1).unwrap_or(0);
            let end = low[i..].find(|c: char| c.is_whitespace()).map(|e| i + e).unwrap_or(low.len());
            let link = &text[start..end];
            if *brand == "subnet" {
                if let Some(code) = subnet_code(&link.replace('/', " ")) {
                    return Some(("subnet", code));
                }
            }
            return Some((brand, link.to_string()));
        }
    }
    subnet_code(text).map(|c| ("subnet", c))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_between_umlauts() {
        assert_eq!(subnet_code("schöne größe für süße äpfel überall"), None);
        assert_eq!(subnet_code("für dich ß: abcd-efgh-jklm-npqr, schön"), Some("ABCD-EFGH-JKLM-NPQR".into()));
        assert_eq!(find("Größe: ABCD-EFGH-JKLM-NPQR"), Some(("subnet", "ABCD-EFGH-JKLM-NPQR".to_string())));
    }

    #[test]
    fn brands_by_name_and_code() {
        assert_eq!(guess("Steam Guthaben 20 €", ""), "steam");
        assert_eq!(guess("PSN Karte", ""), "playstation");
        assert_eq!(guess("", "ABCD2-EFGH3-JKLM4"), "steam");
        assert_eq!(guess("", "AAAAA-BBBBB-CCCCC-DDDDD-EEEEE"), "xbox");
        assert_eq!(guess("", "ABCD-EFGH-JKLM-NPQR"), "subnet");
        assert_eq!(guess("", "1234 5678 9012 3456"), "paysafecard");
        assert_eq!(guess("Etwas", "??"), "");
    }

    #[test]
    fn gifts_in_messages() {
        assert_eq!(find("schau: ABCD-EFGH-JKLM-NPQR danke"), Some(("subnet", "ABCD-EFGH-JKLM-NPQR".into())));
        assert_eq!(find("https://subnet.gift/ABCD-EFGH-JKLM-NPQR"), Some(("subnet", "ABCD-EFGH-JKLM-NPQR".into())));
        assert_eq!(find("hol dir https://discord.gift/xyz").map(|g| g.0), Some("discord"));
        assert_eq!(find("ABCD-EFGH-JKLM-NPQRX"), None);
        assert_eq!(find("nur text"), None);
    }
}
