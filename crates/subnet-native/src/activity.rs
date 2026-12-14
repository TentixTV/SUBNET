//! Finds out what you are doing right now: a known game that runs, or the
//! song Spotify plays. Runs in the background every few seconds and only
//! looks at process names and the Spotify window title on this PC.

use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Activity {
    /// "game" or "music".
    pub kind: String,
    pub name: String,
    pub detail: String,
    pub artist: String,
    pub since: u64,
    /// Song position and length in ms (0 when unknown), and whether it plays.
    pub pos_ms: u64,
    pub len_ms: u64,
    pub playing: bool,
    /// Seconds since SUBNET started when the position was read.
    pub stamp: f32,
    /// Album, shuffle and repeat (0 off, 1 list, 2 song) of the player.
    pub album: String,
    pub shuffle: bool,
    pub repeat: u8,
    /// Cover picture as PNG or JPEG bytes.
    pub cover: Option<std::sync::Arc<Vec<u8>>>,
    /// What else runs at the same time (a song while you play).
    pub also: Vec<Activity>,
}

/// Process names of games and how SUBNET shows them.
const GAMES: &[(&str, &str)] = &[
    ("fortniteclient-win64-shipping.exe", "Fortnite"),
    ("valorant-win64-shipping.exe", "VALORANT"),
    ("cs2.exe", "Counter-Strike 2"),
    ("rocketleague.exe", "Rocket League"),
    ("league of legends.exe", "League of Legends"),
    ("gta5.exe", "Grand Theft Auto V"),
    ("gta5_enhanced.exe", "Grand Theft Auto V"),
    ("r5apex.exe", "Apex Legends"),
    ("r5apex_dx12.exe", "Apex Legends"),
    ("overwatch.exe", "Overwatch 2"),
    ("eldenring.exe", "ELDEN RING"),
    ("robloxplayerbeta.exe", "Roblox"),
    ("minecraft.windows.exe", "Minecraft"),
    ("cyberpunk2077.exe", "Cyberpunk 2077"),
    ("dota2.exe", "Dota 2"),
    ("rainbowsix.exe", "Rainbow Six Siege"),
    ("destiny2.exe", "Destiny 2"),
    ("witcher3.exe", "The Witcher 3"),
    ("fc25.exe", "EA SPORTS FC 25"),
    ("fc26.exe", "EA SPORTS FC 26"),
    ("cod.exe", "Call of Duty"),
    ("bf2042.exe", "Battlefield 2042"),
    ("deadbydaylight-win64-shipping.exe", "Dead by Daylight"),
    ("rustclient.exe", "Rust"),
    ("pubg.exe", "PUBG: BATTLEGROUNDS"),
    ("tslgame.exe", "PUBG: BATTLEGROUNDS"),
    ("hearthstone.exe", "Hearthstone"),
    ("wow.exe", "World of Warcraft"),
    ("diablo iv.exe", "Diablo IV"),
    ("palworld-win64-shipping.exe", "Palworld"),
    ("helldivers2.exe", "HELLDIVERS 2"),
    ("marvel-win64-shipping.exe", "Marvel Rivals"),
    ("thefinals.exe", "THE FINALS"),
    ("bg3.exe", "Baldur's Gate 3"),
    ("bg3_dx11.exe", "Baldur's Gate 3"),
    ("stardew valley.exe", "Stardew Valley"),
    ("terraria.exe", "Terraria"),
    ("among us.exe", "Among Us"),
    ("fallguys_client_game.exe", "Fall Guys"),
    ("forzahorizon5.exe", "Forza Horizon 5"),
    ("starfield.exe", "Starfield"),
    ("eurotrucks2.exe", "Euro Truck Simulator 2"),
    ("geometrydash.exe", "Geometry Dash"),
];

pub type Shared = Arc<Mutex<Option<Activity>>>;

fn run(args: &[&str]) -> String {
    let mut cmd = std::process::Command::new("tasklist");
    cmd.args(args);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    cmd.output().map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default()
}

fn csv_fields(line: &str) -> Vec<String> {
    line.trim().trim_matches('"').split("\",\"").map(|s| s.to_string()).collect()
}

/// "Artist - Song" from the Spotify window, None while paused.
pub fn parse_spotify(title: &str) -> Option<(String, String)> {
    let t = title.trim();
    if t.is_empty() || t.starts_with("Spotify") || t == "N/A" || t == "Nicht verfügbar" || !t.contains(" - ") {
        return None;
    }
    let (artist, song) = t.split_once(" - ")?;
    Some((artist.trim().to_string(), song.trim().to_string()))
}

pub fn game_for(process: &str) -> Option<&'static str> {
    let p = process.to_ascii_lowercase();
    GAMES.iter().find(|(exe, _)| *exe == p).map(|(_, n)| *n)
}

fn look(prev: &Option<Activity>) -> Option<Activity> {
    let now = subnet_core::account::now_secs();
    // what was running before keeps its start time
    let before: Vec<&Activity> = prev.iter().flat_map(|p| std::iter::once(p).chain(p.also.iter())).collect();
    let keep_since = |kind: &str, name: &str, detail: &str| before.iter().find(|p| p.kind == kind && p.name == name && p.detail == detail).map(|p| p.since).unwrap_or(now);
    let mut game = None;
    for line in run(&["/fo", "csv", "/nh"]).lines() {
        let f = csv_fields(line);
        if let Some(name) = f.first().and_then(|p| game_for(p)) {
            game = Some(Activity { kind: "game".into(), name: name.into(), since: keep_since("game", name, ""), ..Default::default() });
            break;
        }
    }
    let mut music = None;
    // the Windows media overlay knows position, length and cover
    if let Some(m) = crate::media::now().filter(|m| m.app.to_lowercase().contains("spotify") && m.playing) {
        let cover = before.iter().find(|p| p.kind == "music" && p.detail == m.title && p.cover.is_some()).and_then(|p| p.cover.clone()).or_else(|| m.cover.map(std::sync::Arc::new));
        music = Some(Activity {
            kind: "music".into(),
            name: "Spotify".into(),
            since: keep_since("music", "Spotify", &m.title),
            detail: m.title,
            artist: m.artist,
            pos_ms: m.pos_ms,
            len_ms: m.len_ms,
            playing: m.playing,
            stamp: crate::clock(),
            album: m.album,
            shuffle: m.shuffle,
            repeat: m.repeat,
            cover,
            also: Vec::new(),
        });
    } else {
        for line in run(&["/v", "/fo", "csv", "/nh", "/fi", "imagename eq Spotify.exe"]).lines() {
            let f = csv_fields(line);
            if let Some((artist, song)) = f.last().and_then(|t| parse_spotify(t)) {
                music = Some(Activity { kind: "music".into(), name: "Spotify".into(), since: keep_since("music", "Spotify", &song), detail: song, artist, playing: true, stamp: crate::clock(), ..Default::default() });
                break;
            }
        }
    }
    // the song comes first, the game rides along
    match (music, game) {
        (Some(mut m), Some(g)) => {
            m.also.push(g);
            Some(m)
        }
        (m, g) => m.or(g),
    }
}

static POKE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Makes the background check look again right away.
pub fn poke() {
    POKE.store(true, std::sync::atomic::Ordering::Relaxed);
}

/// Starts the background check and returns where the latest result lands.
pub fn start() -> Shared {
    let shared: Shared = Arc::new(Mutex::new(None));
    let out = shared.clone();
    std::thread::spawn(move || loop {
        let prev = out.lock().ok().and_then(|g| g.clone());
        let now = look(&prev);
        if let Ok(mut g) = out.lock() {
            *g = now;
        }
        // a player button asks for a fresh look sooner
        for _ in 0..40 {
            if POKE.swap(false, std::sync::atomic::Ordering::Relaxed) {
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    });
    shared
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spotify_titles_and_games() {
        assert_eq!(parse_spotify("Daft Punk - One More Time"), Some(("Daft Punk".into(), "One More Time".into())));
        assert_eq!(parse_spotify("Spotify Premium"), None);
        assert_eq!(game_for("VALORANT-Win64-Shipping.exe"), Some("VALORANT"));
        assert_eq!(game_for("explorer.exe"), None);
    }
}
