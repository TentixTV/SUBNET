//! Real pictures of games, kept in the data folder: from the Steam store, for games that are not
//! there (Minecraft, Roblox, Fortnite) the app icon, and last the picture of their Wikipedia page.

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

fn json(req: ureq::RequestBuilder<ureq::typestate::WithoutBody>) -> Option<serde_json::Value> {
    let mut res = req.header("User-Agent", "SUBNET").call().ok()?;
    serde_json::from_str(&res.body_mut().with_config().limit(1024 * 1024).read_to_string().ok()?).ok()
}

fn bytes(url: &str) -> Option<Vec<u8>> {
    let mut res = agent().get(url).header("User-Agent", "SUBNET").call().ok()?;
    if res.status() != 200 {
        return None;
    }
    res.body_mut().with_config().limit(2 * 1024 * 1024).read_to_vec().ok()
}

fn fetch(name: &str) -> Option<Vec<u8>> {
    from_steam(name).or_else(|| from_apps(name)).or_else(|| from_wiki(name))
}

/// Steam calls these differently or no longer sells them, but still has their picture.
const KNOWN: [(&str, i64); 3] = [("Grand Theft Auto V", 271590), ("Rainbow Six Siege", 359550), ("Fall Guys", 1097150)];

fn from_steam(name: &str) -> Option<Vec<u8>> {
    if let Some((_, id)) = KNOWN.iter().find(|(n, _)| *n == name) {
        return header(*id);
    }
    let v = json(agent().get("https://store.steampowered.com/api/storesearch/").query("term", name).query("cc", "DE").query("l", "german"))?;
    let id = v["items"].as_array()?.iter().find(|i| i["type"] == "app" && i["name"].as_str().is_some_and(|n| same(name, n)))?["id"].as_i64()?;
    header(id)
}

/// The store picture of a Steam game. The newest games keep it at an address only the store knows.
fn header(id: i64) -> Option<Vec<u8>> {
    bytes(&format!("https://cdn.cloudflare.steamstatic.com/steam/apps/{id}/header.jpg")).or_else(|| {
        let v = json(agent().get("https://store.steampowered.com/api/appdetails").query("appids", id.to_string()).query("filters", "basic"))?;
        bytes(v[id.to_string()]["data"]["header_image"].as_str()?)
    })
}

fn from_apps(name: &str) -> Option<Vec<u8>> {
    let v = json(agent().get("https://itunes.apple.com/search").query("term", name).query("entity", "software").query("country", "de").query("limit", "10"))?;
    let hit = v["results"].as_array()?.iter().find(|r| r["primaryGenreName"] == "Games" && r["trackName"].as_str().is_some_and(|n| key(n) == key(name)))?;
    bytes(hit["artworkUrl512"].as_str()?)
}

fn from_wiki(name: &str) -> Option<Vec<u8>> {
    [name.to_string(), format!("{name} (video game)")].iter().find_map(|title| {
        let q = agent().get("https://en.wikipedia.org/w/api.php").query("titles", title).query("action", "query").query("prop", "pageimages|description");
        let v = json(q.query("piprop", "thumbnail").query("pithumbsize", "500").query("pilicense", "any").query("redirects", "1").query("format", "json"))?;
        let page = v["query"]["pages"].as_object()?.values().next()?.clone();
        if !page["description"].as_str()?.contains("game") {
            return None;
        }
        on_tile(&bytes(page["thumbnail"]["source"].as_str()?)?)
    })
}

/// A logo is wide and see-through: it gets a dark tile with room around it. A cover stays as it is.
fn on_tile(pic: &[u8]) -> Option<Vec<u8>> {
    let img = image::load_from_memory(pic).ok()?.to_rgba8();
    let see_through = img.pixels().filter(|p| p[3] < 128).count() * 20 > img.pixels().len();
    let mut tile = image::RgbaImage::from_pixel(400, 400, image::Rgba([24, 18, 42, 255]));
    if see_through || img.width() > img.height() * 3 / 2 {
        let small = image::DynamicImage::ImageRgba8(img).thumbnail(320, 320).to_rgba8();
        image::imageops::overlay(&mut tile, &small, (400 - small.width() as i64) / 2, (400 - small.height() as i64) / 2);
    } else {
        tile = img;
    }
    let mut out = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(tile).to_rgb8().write_to(&mut out, image::ImageFormat::Jpeg).ok()?;
    Some(out.into_inner())
}

/// What a Steam number stands for: None without an answer, Some(None) for a program that is no game.
pub fn steam_name(id: u32) -> Option<Option<String>> {
    let v = json(agent().get("https://store.steampowered.com/api/appdetails").query("appids", id.to_string()).query("filters", "basic"))?;
    let d = &v[id.to_string()]["data"];
    let name = d["name"].as_str().filter(|_| d["type"] == "game").map(|n| n.replace(['™', '®'], "").chars().take(48).collect::<String>());
    if let Some(n) = &name {
        keep(n, id as i64);
    }
    Some(name)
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
    if let Some(bytes) = header(id) {
        let _ = fs::create_dir_all(dir());
        let _ = fs::write(&file, bytes);
        let _ = fs::remove_file(dir().join(format!("{k}.miss")));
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
    let (file, none) = (dir().join(format!("{k}.jpg")), dir().join(format!("{k}.miss")));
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
    /// Needs the network: `cargo test -- --ignored real_pictures`.
    #[test]
    #[ignore]
    fn real_pictures() {
        std::thread::scope(|s| {
            let all: Vec<_> = crate::activity::GAMES.iter().map(|(_, n)| (*n, s.spawn(move || super::fetch(n)))).collect::<Vec<_>>()
                .into_iter()
                .map(|(n, t)| (n, t.join().unwrap()))
                .collect();
            for (n, p) in &all {
                if let (Some(d), Some(p)) = (std::env::var_os("SUBNET_PICS"), p) {
                    std::fs::write(std::path::Path::new(&d).join(format!("{}.jpg", super::key(n))), p).unwrap();
                }
            }
            let none: Vec<_> = all.iter().filter(|(_, p)| p.is_none()).map(|(n, _)| n).collect();
            assert!(none.is_empty(), "no picture: {none:?}");
        });
    }

    #[test]
    fn matches_only_the_same_game() {
        assert!(super::same("elden ring", "ELDEN RING"));
        assert!(super::same("Baldur's Gate 3", "Baldur's Gate 3"));
        assert!(super::same("cyberpunk", "Cyberpunk 2077"));
        assert!(!super::same("Fortnite", "Fortnite Simulator Pro"));
        assert!(!super::same("", "Rust"));
    }
}
