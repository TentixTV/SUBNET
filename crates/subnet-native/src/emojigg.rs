//! Emojis from emoji.gg: the public list, a search over it, and the pictures.
//! The list is kept for a day in the data folder so searching stays quick.

use std::{fs, path::PathBuf, time::Duration};

use serde_json::Value;

const LIST_URL: &str = "https://emoji.gg/api/";
/// Category 9 on emoji.gg is adult content; it never shows up here.
const HIDDEN_CATEGORY: i64 = 9;
/// What the page shows before you search: blobs, thinking faces, pepe, cute ones, animals and reactions.
const START_CATEGORIES: [i64; 6] = [6, 7, 13, 15, 17, 22];
/// Names that stay out of SUBNET even when searched for.
const BLOCKED: [&str; 8] = ["loli", "nsfw", "hentai", "nude", "porn", "sex", "thot", "nazi"];

#[derive(Clone, Debug)]
pub struct Entry {
    pub category: i64,
    pub title: String,
    pub slug: String,
    pub image: String,
    pub faves: i64,
}

impl Entry {
    pub fn animated(&self) -> bool {
        self.image.to_lowercase().ends_with(".gif")
    }
}

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(20))).http_status_as_error(false).build().into()
}

fn base() -> PathBuf {
    std::env::var_os("SUBNET_DATA_DIR")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("APPDATA").map(|a| PathBuf::from(a).join("net.subnet.desktop")))
        .unwrap_or_else(|| PathBuf::from("."))
}

fn fresh(p: &PathBuf) -> bool {
    fs::metadata(p).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|age| age < Duration::from_secs(24 * 3600))
}

fn parse(text: &str) -> Vec<Entry> {
    let Ok(Value::Array(items)) = serde_json::from_str::<Value>(text) else { return Vec::new() };
    items
        .iter()
        .filter(|v| v["category"].as_i64() != Some(HIDDEN_CATEGORY))
        .filter(|v| v["title"].as_str().is_some_and(|t| !BLOCKED.iter().any(|b| t.to_lowercase().contains(b))))
        .filter_map(|v| {
            let image = v["image"].as_str()?.to_string();
            if !image.starts_with("https://") {
                return None;
            }
            Some(Entry { category: v["category"].as_i64().unwrap_or(0), title: v["title"].as_str()?.to_string(), slug: v["slug"].as_str()?.to_string(), image, faves: v["faves"].as_i64().unwrap_or(0) })
        })
        .collect()
}

/// The whole list, from the day-old copy or fresh from emoji.gg.
pub fn list() -> Result<Vec<Entry>, String> {
    let file = base().join("emojigg.json");
    if fresh(&file) {
        if let Ok(text) = fs::read_to_string(&file) {
            let l = parse(&text);
            if !l.is_empty() {
                return Ok(l);
            }
        }
    }
    let mut res = agent().get(LIST_URL).header("User-Agent", "SUBNET").call().map_err(|e| e.to_string())?;
    if res.status() != 200 {
        return Err(format!("status {}", res.status()));
    }
    let text = res.body_mut().with_config().limit(32 * 1024 * 1024).read_to_string().map_err(|e| e.to_string())?;
    let l = parse(&text);
    if l.is_empty() {
        return Err("empty".into());
    }
    let _ = fs::write(&file, &text);
    Ok(l)
}

/// The slug from an emoji.gg page link or picture link, if `text` is one.
pub fn slug_from_link(text: &str) -> Option<String> {
    let t = text.trim();
    if !t.contains("emoji.gg/") {
        return None;
    }
    let path = t.split(['?', '#']).next()?.trim_end_matches('/');
    let last = path.rsplit('/').next()?;
    let slug = last.rsplit_once('.').map(|(a, _)| a).unwrap_or(last);
    (!slug.is_empty()).then(|| slug.to_string())
}

/// Search by name; an empty query shows the favourites of emoji.gg.
pub fn search(all: &[Entry], query: &str, limit: usize) -> Vec<Entry> {
    if let Some(slug) = slug_from_link(query) {
        return all.iter().filter(|e| e.slug.eq_ignore_ascii_case(&slug)).cloned().collect();
    }
    let q = query.trim().to_lowercase().replace([' ', '-'], "_");
    let mut hits: Vec<&Entry> = all
        .iter()
        .filter(|e| if q.is_empty() { START_CATEGORIES.contains(&e.category) } else { e.title.to_lowercase().contains(&q) })
        .collect();
    hits.sort_by_key(|e| (if e.title.to_lowercase() == q { 0 } else { 1 }, -e.faves));
    hits.into_iter().take(limit).cloned().collect()
}

/// The picture, downloaded once into the cache folder; returns where it lies.
pub fn image(e: &Entry) -> Option<PathBuf> {
    let dir = base().join("emojigg-cache");
    let name = e.image.rsplit('/').next()?.replace(['\\', ':'], "_");
    let file = dir.join(&name);
    if file.exists() {
        return Some(file);
    }
    let mut res = agent().get(&e.image).header("User-Agent", "SUBNET").call().ok()?;
    if res.status() != 200 {
        return None;
    }
    let bytes = res.body_mut().with_config().limit(8 * 1024 * 1024).read_to_vec().ok()?;
    fs::create_dir_all(&dir).ok()?;
    fs::write(&file, &bytes).ok()?;
    Some(file)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_links() {
        assert_eq!(slug_from_link("https://emoji.gg/emoji/4384_falco_stare").as_deref(), Some("4384_falco_stare"));
        assert_eq!(slug_from_link("https://cdn3.emoji.gg/emojis/4384_falco_stare.png").as_deref(), Some("4384_falco_stare"));
        assert_eq!(slug_from_link("falco"), None);
    }
}
