//! Pictures of games from the Steam store, kept in the data folder.
//! A game Steam does not know keeps its coloured tile.

use std::{cell::RefCell, collections::HashMap, fs, path::PathBuf, time::Duration};

use slint::Image;

thread_local! {
    static ART: RefCell<HashMap<String, Option<Image>>> = RefCell::new(HashMap::new());
    static PENDING: RefCell<std::collections::HashSet<String>> = RefCell::new(Default::default());
}

fn dir() -> PathBuf {
    std::env::var_os("SUBNET_DATA_DIR")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("APPDATA").map(|a| PathBuf::from(a).join("net.subnet.desktop")))
        .unwrap_or_else(|| PathBuf::from("."))
        .join("game-art")
}

/// Letters and digits only, so a game name is a safe file name.
fn key(name: &str) -> String {
    name.to_lowercase().chars().filter(|c| c.is_alphanumeric()).take(60).collect()
}

/// Whether a Steam title is the game that was asked for, not just something close.
fn same(asked: &str, found: &str) -> bool {
    let (a, f) = (key(asked), key(found));
    // "cyberpunk" finds "Cyberpunk 2077", but "fortnite" not "Fortnite Simulator"
    let tail_is_number = |long: &str, short: &str| long.strip_prefix(short).is_some_and(|t| t.chars().all(|c| c.is_ascii_digit()));
    !a.is_empty() && (f == a || tail_is_number(&f, &a) || (a.starts_with(&f) && f.len() >= 6))
}

fn fetch(name: &str) -> Option<Vec<u8>> {
    let agent: ureq::Agent = ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(15))).http_status_as_error(false).build().into();
    let mut res = agent.get("https://store.steampowered.com/api/storesearch/").query("term", name).query("cc", "DE").query("l", "german").call().ok()?;
    let v: serde_json::Value = serde_json::from_str(&res.body_mut().with_config().limit(1024 * 1024).read_to_string().ok()?).ok()?;
    let id = v["items"].as_array()?.iter().find(|i| i["type"] == "app" && i["name"].as_str().is_some_and(|n| same(name, n)))?["id"].as_i64()?;
    let mut res = agent.get(&format!("https://cdn.cloudflare.steamstatic.com/steam/apps/{id}/header.jpg")).call().ok()?;
    if res.status() != 200 {
        return None;
    }
    res.body_mut().with_config().limit(2 * 1024 * 1024).read_to_vec().ok()
}

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(15))).http_status_as_error(false).build().into()
}

/// Games on Steam for a search, with their store id: the name exactly as Steam writes it.
pub fn search(term: &str) -> Vec<(i64, String)> {
    let Ok(mut res) = agent().get("https://store.steampowered.com/api/storesearch/").query("term", term).query("cc", "DE").query("l", "german").call() else { return Vec::new() };
    let Some(v) = res.body_mut().with_config().limit(1024 * 1024).read_to_string().ok().and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok()) else { return Vec::new() };
    v["items"]
        .as_array()
        .map(|a| a.iter().filter(|i| i["type"] == "app").filter_map(|i| Some((i["id"].as_i64()?, i["name"].as_str()?.chars().take(48).collect::<String>()))).take(12).collect())
        .unwrap_or_default()
}

/// Fetches the store picture of a game found by `search`, so `art` has it right away.
/// Runs off the window's thread.
pub fn keep(name: &str, id: i64) {
    let k = key(name);
    let file = dir().join(format!("{k}.jpg"));
    if k.is_empty() || file.exists() {
        return;
    }
    let Ok(mut res) = agent().get(&format!("https://cdn.cloudflare.steamstatic.com/steam/apps/{id}/header.jpg")).call() else { return };
    if res.status() != 200 {
        return;
    }
    if let Ok(bytes) = res.body_mut().with_config().limit(2 * 1024 * 1024).read_to_vec() {
        let _ = fs::create_dir_all(dir());
        let _ = fs::write(&file, bytes);
        let _ = fs::remove_file(dir().join(format!("{k}.none")));
    }
}

/// Forgets what `art` remembered for a game, after `keep` brought its picture.
pub fn forget(name: &str) {
    ART.with(|a| a.borrow_mut().remove(&key(name)));
}

/// The picture of a game, or None while it loads or when Steam has none.
/// A picture that arrives later redraws the window.
pub fn art(name: &str) -> Option<Image> {
    let k = key(name);
    if k.is_empty() {
        return None;
    }
    if let Some(v) = ART.with(|a| a.borrow().get(&k).cloned()) {
        return v;
    }
    let (file, none) = (dir().join(format!("{k}.jpg")), dir().join(format!("{k}.none")));
    let none_fresh = fs::metadata(&none).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|age| age < Duration::from_secs(24 * 3600));
    if file.exists() || none_fresh {
        let img = Image::load_from_path(&file).ok();
        ART.with(|a| a.borrow_mut().insert(k, img.clone()));
        return img;
    }
    if PENDING.with(|p| p.borrow_mut().insert(k.clone())) {
        let name = name.to_string();
        std::thread::spawn(move || {
            let _ = fs::create_dir_all(dir());
            match fetch(&name) {
                Some(bytes) => fs::write(&file, bytes),
                // asked again after a day, the game may be on Steam by then
                None => fs::write(&none, b""),
            }
            .ok();
            let _ = slint::invoke_from_event_loop(move || {
                PENDING.with(|p| p.borrow_mut().remove(&k));
                crate::refresh_later();
            });
        });
    }
    None
}

#[cfg(test)]
mod tests {
    #[test]
    fn matches_only_the_same_game() {
        assert!(super::same("elden ring", "ELDEN RING"));
        assert!(super::same("Baldur's Gate 3", "Baldur's Gate 3"));
        assert!(super::same("cyberpunk", "Cyberpunk 2077"));
        assert!(!super::same("Fortnite", "Fortnite Simulator Pro"));
        assert!(!super::same("", "Rust"));
    }
}
