//! Which Minecraft server you play on, and its real picture. The game writes the address into its
//! own log; the picture comes from the server itself, with the same question the server list asks.

use std::{
    collections::HashMap,
    fs,
    io::{Read, Seek, SeekFrom, Write},
    net::{TcpStream, ToSocketAddrs},
    path::PathBuf,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

const WAIT: Duration = Duration::from_secs(4);
/// A server's answer is a small JSON text; anything bigger is not one.
const MOST: usize = 512 * 1024;

/// The log the running game writes: the newest one of all launchers.
fn log_file() -> Option<PathBuf> {
    let env = |k: &str| std::env::var_os(k).map(PathBuf::from);
    let (app, home) = (env("APPDATA")?, env("USERPROFILE")?);
    let mut games = vec![app.join(".minecraft")];
    for many in [app.join("PrismLauncher/instances"), app.join("ModrinthApp/profiles"), home.join("curseforge/minecraft/Instances")] {
        for e in fs::read_dir(many).into_iter().flatten().flatten() {
            games.extend([e.path(), e.path().join(".minecraft"), e.path().join("minecraft")]);
        }
    }
    let logs = games.into_iter().map(|g| g.join("logs/latest.log"));
    logs.filter_map(|l| Some((fs::metadata(&l).ok()?.modified().ok()?, l))).max().map(|(_, l)| l)
}

/// "[Render thread/INFO]: Connecting to play.example.net, 25565". A chat line carries "[CHAT]" in between and never counts.
fn address(line: &str) -> Option<(String, u16)> {
    let (host, port) = line.split_once("]: Connecting to ")?.1.trim().rsplit_once(", ")?;
    Some((host.trim_end_matches('.').to_lowercase(), port.parse().ok()?))
}

/// Only a public name is shown to others, never the number of someone's own line at home.
fn public(host: &str) -> bool {
    let end = host.rsplit('.').next().unwrap_or_default();
    host.len() <= 80
        && host.contains('.')
        && end.len() >= 2
        && end.chars().all(|c| c.is_ascii_alphabetic())
        && !["local", "lan", "home", "internal", "box"].contains(&end)
        && host.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')
}

/// "Minecraft 1.21 - Multiplayer (3rd-party Server)" in every language; alone, in a home network
/// or on a Realm there is no address to show.
/// shortcut: launchers with a window title of their own show the game without its server, read their logs when someone asks.
fn on_server(title: &str) -> bool {
    title.contains(" - ") && title.ends_with(')') && !title.contains("LAN") && !title.contains("Realms")
}

/// The server behind the game window with this title.
pub fn current(title: &str) -> Option<(String, u16)> {
    // how far the log was read, and the last address in it
    static READ: Mutex<Option<(PathBuf, u64, Option<(String, u16)>)>> = Mutex::new(None);
    if !on_server(title) {
        return None;
    }
    let path = log_file()?;
    let mut f = fs::File::open(&path).ok()?;
    let len = f.metadata().ok()?.len();
    let mut read = READ.lock().ok()?;
    let (from, mut last) = match read.take() {
        Some((p, at, last)) if p == path && at <= len => (at, last),
        _ => (0, None),
    };
    f.seek(SeekFrom::Start(from)).ok()?;
    let mut new = Vec::new();
    f.take(64 * 1024 * 1024).read_to_end(&mut new).ok()?;
    // a line the game is still writing waits for the next look
    let whole = new.iter().rposition(|b| *b == b'\n').map_or(0, |i| i + 1);
    if let Some(a) = String::from_utf8_lossy(&new[..whole]).lines().rev().find_map(address) {
        last = Some(a);
    }
    *read = Some((path, from + whole as u64, last.clone()));
    last.filter(|(h, _)| public(h))
}

fn varint(mut v: u32, out: &mut Vec<u8>) {
    while v >= 0x80 {
        out.push(v as u8 | 0x80);
        v >>= 7;
    }
    out.push(v as u8);
}

fn read_varint(s: &mut impl Read) -> Option<usize> {
    let mut v = 0usize;
    for i in 0..5 {
        let mut b = [0u8];
        s.read_exact(&mut b).ok()?;
        v |= ((b[0] & 0x7f) as usize) << (7 * i);
        if b[0] & 0x80 == 0 {
            return Some(v);
        }
    }
    None
}

/// Asks a server for its picture, the way the server list in the game does.
fn ask(host: &str, connect: &str, port: u16) -> Option<Vec<u8>> {
    let to = (connect, port).to_socket_addrs().ok()?.next()?;
    let mut s = TcpStream::connect_timeout(&to, WAIT).ok()?;
    s.set_read_timeout(Some(WAIT)).ok()?;
    s.set_write_timeout(Some(WAIT)).ok()?;
    let mut hello = vec![0];
    varint(767, &mut hello);
    varint(host.len() as u32, &mut hello);
    hello.extend(host.as_bytes());
    hello.extend(port.to_be_bytes());
    hello.push(1);
    let mut out = Vec::new();
    varint(hello.len() as u32, &mut out);
    out.extend(hello);
    out.extend([1, 0]);
    s.write_all(&out).ok()?;
    let _ = read_varint(&mut s)?;
    if read_varint(&mut s)? != 0 {
        return None;
    }
    let len = read_varint(&mut s).filter(|l| *l <= MOST)?;
    let mut text = vec![0; len];
    s.read_exact(&mut text).ok()?;
    let v: serde_json::Value = serde_json::from_slice(&text).ok()?;
    let b64: String = v["favicon"].as_str()?.strip_prefix("data:image/png;base64,")?.split_whitespace().collect();
    use base64::Engine;
    let png = base64::engine::general_purpose::STANDARD.decode(b64).ok()?;
    // the picture of a server is 64 x 64; the size stands at a fixed place in a PNG
    let side = |at: usize| Some(u32::from_be_bytes(png.get(at..at + 4)?.try_into().ok()?));
    (side(16)? <= 256 && side(20)? <= 256).then_some(png)
}

/// Many servers keep the game on another address than their name; the name service knows it.
fn moved(host: &str) -> Option<(String, u16)> {
    let text = crate::activity::run("nslookup", &["-type=SRV", &format!("_minecraft._tcp.{host}")]);
    let after = |k: &str| text.lines().find_map(|l| l.trim().strip_prefix(k)?.split_once('=').map(|(_, v)| v.trim().trim_end_matches('.').to_string()));
    Some((after("svr hostname")?, after("port")?.parse().ok()?))
}

/// The picture of a server, asked for once and kept; a server that did not answer is asked again later.
pub fn icon(host: &str, port: u16) -> Option<Arc<Vec<u8>>> {
    static KNOWN: Mutex<Option<HashMap<(String, u16), (Instant, Option<Arc<Vec<u8>>>)>>> = Mutex::new(None);
    let at = (host.to_string(), port);
    if let Some((when, i)) = KNOWN.lock().ok()?.get_or_insert_default().get(&at) {
        if i.is_some() || when.elapsed() < Duration::from_secs(300) {
            return i.clone();
        }
    }
    let to = (port == 25565).then(|| moved(host)).flatten().unwrap_or_else(|| at.clone());
    let got = ask(host, &to.0, to.1).map(Arc::new);
    KNOWN.lock().ok()?.get_or_insert_default().insert(at, (Instant::now(), got.clone()));
    got
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_server_in_the_log() {
        assert_eq!(address("[17:06:20] [Render thread/INFO]: Connecting to Play.Example.net., 25565"), Some(("play.example.net".into(), 25565)));
        assert_eq!(address("[17:06:20] [Render thread/INFO]: [CHAT] Connecting to evil.example, 1"), None);
        assert!(public("play.example.net"));
        for home in ["localhost", "192.168.0.4", "84.12.3.9", "pc.local", "[::1]"] {
            assert!(!public(home), "{home}");
        }
        assert!(on_server("Minecraft* 1.21.4 - Mehrspieler (Drittanbieter-Server)"));
        assert!(!on_server("Minecraft 1.21.4 - Einzelspieler") && !on_server("Minecraft 1.21.4") && !on_server("Minecraft 1.21.4 - Multiplayer (LAN)"));
    }

    #[test]
    fn asks_a_server_for_its_picture() {
        use base64::Engine;
        let mut png = vec![0u8; 24];
        png[19] = 64;
        png[23] = 64;
        let json = format!("{{\"favicon\":\"data:image/png;base64,{}\"}}", base64::engine::general_purpose::STANDARD.encode(&png));
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        let t = std::thread::spawn(move || {
            let (mut s, _) = l.accept().unwrap();
            let mut hello = vec![0; read_varint(&mut s).unwrap()];
            s.read_exact(&mut hello).unwrap();
            let mut body = vec![0];
            varint(json.len() as u32, &mut body);
            body.extend(json.as_bytes());
            let mut out = Vec::new();
            varint(body.len() as u32, &mut out);
            out.extend(body);
            s.write_all(&out).unwrap();
            hello
        });
        assert_eq!(ask("localhost", "127.0.0.1", port), Some(png));
        assert_eq!(t.join().unwrap().last(), Some(&1));
    }

    /// Needs the network: `cargo test -- --ignored real_server`.
    #[test]
    #[ignore]
    fn real_server() {
        assert!(icon("mc.hypixel.net", 25565).is_some());
    }
}
