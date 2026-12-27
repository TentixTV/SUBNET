//! Link protection, ported from the old app (src/lib/links.ts): finds links in
//! a message and rates each one with local heuristics, without sending
//! anything anywhere.

use crate::lang::tr;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Risk {
    Ok,
    Caution,
    Danger,
}

pub struct LinkCheck {
    pub url: String,
    pub host: String,
    pub risk: Risk,
    pub reasons: Vec<String>,
}

const BRANDS: &[(&str, &[&str])] = &[
    ("steam", &["steampowered.com", "steamcommunity.com", "steamstatic.com"]),
    ("paypal", &["paypal.com", "paypal.me"]),
    ("google", &["google.com", "google.de", "youtube.com", "youtu.be", "gmail.com"]),
    ("microsoft", &["microsoft.com", "live.com", "outlook.com", "office.com", "xbox.com"]),
    ("apple", &["apple.com", "icloud.com"]),
    ("amazon", &["amazon.com", "amazon.de", "amzn.to"]),
    ("epicgames", &["epicgames.com"]),
    ("instagram", &["instagram.com"]),
    ("facebook", &["facebook.com", "fb.com"]),
    ("twitch", &["twitch.tv"]),
    ("github", &["github.com"]),
    ("netflix", &["netflix.com"]),
    ("spotify", &["spotify.com"]),
    ("roblox", &["roblox.com"]),
    ("binance", &["binance.com"]),
    ("coinbase", &["coinbase.com"]),
    ("sparkasse", &["sparkasse.de"]),
    ("dhl", &["dhl.de", "dhl.com"]),
];

const SHORTENERS: &[&str] = &["bit.ly", "tinyurl.com", "t.co", "goo.gl", "is.gd", "cutt.ly", "rb.gy", "shorturl.at", "ow.ly", "t.ly", "s.id", "v.gd"];
const RISKY_TLDS: &[&str] = &["zip", "mov", "xyz", "top", "click", "gq", "tk", "ml", "cf", "ga", "ru", "cn", "su", "rest", "cam", "icu", "sbs", "cfd", "buzz", "monster", "lol", "quest"];
const BAIT: &[&str] = &[
    "free", "gratis", "gift", "giveaway", "airdrop", "claim", "verify", "verif", "login", "signin", "secure", "account", "wallet", "bonus", "promo", "reward",
    "unlock", "support", "update", "billing", "recovery", "steamgift", "csgo", "skin",
];

fn bait(s: &str) -> bool {
    let s = s.to_lowercase();
    BAIT.iter().any(|b| s.contains(b))
}

/// Character swaps phishers use (rn -> m, 0 -> o, 1 -> l ...).
fn unconfuse(s: &str) -> String {
    s.replace("rn", "m")
        .replace("vv", "w")
        .chars()
        .map(|c| match c {
            '0' => 'o',
            '1' | '|' | '!' => 'l',
            '3' => 'e',
            '5' | '$' => 's',
            '@' => 'a',
            c => c,
        })
        .collect()
}

fn distance(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() {
        let mut cur = vec![i; b.len() + 1];
        for j in 1..=b.len() {
            cur[j] = (prev[j] + 1).min(cur[j - 1] + 1).min(prev[j - 1] + usize::from(a[i - 1] != b[j - 1]));
        }
        prev = cur;
    }
    prev[b.len()]
}

fn registrable(host: &str) -> String {
    let parts: Vec<&str> = host.split('.').collect();
    parts[parts.len().saturating_sub(2)..].join(".")
}

pub fn check(raw: &str) -> LinkCheck {
    let mut reasons = Vec::new();
    let broken = |raw: &str| LinkCheck { url: raw.into(), host: raw.into(), risk: Risk::Danger, reasons: vec![tr("Die Adresse ist kaputt.").into()] };
    let Some((scheme, rest)) = raw.split_once("://") else { return broken(raw) };
    let scheme = scheme.to_lowercase();
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let (authority, path) = rest.split_at(end);
    let (userinfo, hostport) = match authority.rsplit_once('@') {
        Some((u, h)) => (Some(u), h),
        None => (None, authority),
    };
    let host = if hostport.starts_with('[') {
        hostport.split(']').next().map(|h| format!("{h}]")).unwrap_or_default()
    } else {
        hostport.split(':').next().unwrap_or("").to_string()
    }
    .to_lowercase();
    if host.is_empty() {
        return broken(raw);
    }
    let base = registrable(&host);
    let label = base.split('.').next().unwrap_or("").to_string();
    let tld = host.rsplit('.').next().unwrap_or("").to_string();
    let mut score = 0;

    if userinfo.is_some() || raw.contains('@') {
        score += 3;
        reasons.push(tr("Enthält ein @: das wahre Ziel steht dahinter.").into());
    }
    let is_ip = host.split('.').count() == 4 && host.split('.').all(|p| !p.is_empty() && p.len() <= 3 && p.chars().all(|c| c.is_ascii_digit()));
    if is_ip || host.starts_with('[') {
        score += 3;
        reasons.push(tr("Führt auf eine nackte IP-Adresse statt auf eine Domain.").into());
    }
    if host.split('.').any(|p| p.starts_with("xn--")) {
        score += 3;
        reasons.push(tr("Nutzt Sonderzeichen, die wie normale Buchstaben aussehen (Punycode).").into());
    }
    if scheme == "http" {
        score += 1;
        reasons.push(tr("Unverschlüsselt (http statt https).").into());
    }
    if RISKY_TLDS.contains(&tld.as_str()) {
        score += 1;
        reasons.push(crate::lang::say(format!("Die Endung .{tld} wird oft für Betrug genutzt.")));
    }
    if SHORTENERS.contains(&base.as_str()) {
        score += 1;
        reasons.push(tr("Kurzlink: das echte Ziel ist versteckt.").into());
    }
    if host.split('.').count() > 4 {
        score += 1;
        reasons.push(tr("Ungewöhnlich viele Subdomains.").into());
    }
    let official = BRANDS.iter().any(|(_, d)| d.contains(&base.as_str()));
    if !official {
        let plain = unconfuse(&host.replace(['-', '.'], ""));
        for (brand, domains) in BRANDS {
            let near = distance(&unconfuse(&label), brand) <= if brand.len() > 6 { 2 } else { 1 } && label != *brand;
            if plain.contains(brand) || near {
                score += 4;
                reasons.push(crate::lang::say(format!("Sieht aus wie {brand}, gehört aber nicht dazu (echt wäre {}).", domains[0])));
                break;
            }
        }
    }
    if bait(&host) || (score > 0 && bait(path)) {
        score += 2;
        reasons.push(tr("Lockwörter wie Gratis, Gift oder Login in der Adresse.").into());
    }
    let risk = if score >= 4 { Risk::Danger } else if score >= 2 { Risk::Caution } else { Risk::Ok };
    LinkCheck { url: raw.into(), host, risk, reasons }
}

pub enum Part<'a> {
    Text(&'a str),
    Link(LinkCheck),
}

/// Splits text into plain parts and checked links.
pub fn split(text: &str) -> Vec<Part<'_>> {
    let mut out = Vec::new();
    let mut last = 0;
    let mut i = 0;
    let lower = text.to_ascii_lowercase();
    while i < text.len() {
        let rest = &lower[i..];
        let starts = rest.starts_with("http://") || rest.starts_with("https://");
        let boundary = i == 0 || !text[..i].chars().last().map(|c| c.is_alphanumeric()).unwrap_or(false);
        if starts && boundary {
            let mut end = text[i..].find(|c: char| c.is_whitespace() || "<>\"'".contains(c)).map(|e| i + e).unwrap_or(text.len());
            while end > i && text[..end].ends_with(['.', ',', ';', ':', '!', '?', ')', ']']) {
                end -= 1;
            }
            let url = &text[i..end];
            if url.len() > 8 {
                if i > last {
                    out.push(Part::Text(&text[last..i]));
                }
                out.push(Part::Link(check(url)));
                last = end;
                i = end;
                continue;
            }
        }
        i += text[i..].chars().next().map(|c| c.len_utf8()).unwrap_or(1);
    }
    if last < text.len() {
        out.push(Part::Text(&text[last..]));
    }
    out
}

/// Escapes text so the markdown renderer shows it as typed.
pub fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if c.is_ascii_punctuation() {
            out.push('\\');
        }
        if c == '\n' {
            out.push_str("  \n");
            continue;
        }
        out.push(c);
    }
    out
}

/// Like `escape`, but keeps **bold**, *italic*, ~~strike~~ and `code`
/// working. Everything that could build links, HTML or headings stays escaped.
pub fn escape_inline(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if c.is_ascii_punctuation() && !matches!(c, '*' | '~' | '`' | '.' | ',' | '!' | '?' | ':' | ';' | '\'' | '"' | '(' | ')') {
            out.push('\\');
        }
        if c == '\n' {
            out.push_str("  \n");
            continue;
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rates_links() {
        assert_eq!(check("https://github.com").risk, Risk::Ok);
        assert_eq!(check("https://discord-nitro-gift.xyz/claim").risk, Risk::Caution);
        assert_eq!(check("https://steamcomrnunity.com/login").risk, Risk::Danger);
        assert_eq!(check("http://192.168.0.1/").risk, Risk::Danger);
        let parts = split("Schau: https://github.com/x. Und mehr");
        assert!(matches!(parts[1], Part::Link(ref l) if l.url == "https://github.com/x"));
    }
}
