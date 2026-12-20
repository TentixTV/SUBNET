//! What you are doing right now, shared with the others: every few seconds
//! SUBNET writes your activity (song, position, cover) to a small file that
//! other accounts read. Later the network carries the same lines.

use crate::activity::Activity;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

/// Older than this, the other SUBNET is closed.
const FRESH_MS: u64 = 15_000;

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

fn file(dir: &Path, id: &str, ext: &str) -> PathBuf {
    dir.join("live").join(format!("{id}.{ext}"))
}

fn clean(s: &str) -> String {
    s.replace(['\n', '\r'], " ")
}

/// Which cover was written last, so it is not written again.
static WRITTEN: AtomicUsize = AtomicUsize::new(0);

thread_local! {
    /// Covers read from the others: file time and bytes.
    static READ: std::cell::RefCell<HashMap<String, (SystemTime, Arc<Vec<u8>>)>> = std::cell::RefCell::new(HashMap::new());
}

/// Writes that you are here and what you are doing (nothing when hidden).
pub fn publish(dir: &Path, id: &str, act: Option<&Activity>) {
    let _ = fs::create_dir_all(dir.join("live"));
    let at = now_ms();
    let mut body = format!("at={at}\n");
    if let Some(a) = act {
        // the position as it is right now
        let ran = ((crate::clock() - a.stamp).max(0.0) * 1000.0) as u64;
        let pos = if a.playing { (a.pos_ms + ran).min(a.len_ms.max(a.pos_ms + ran)) } else { a.pos_ms };
        body += &format!(
            "kind={}\nname={}\ndetail={}\nartist={}\nsince={}\npos={}\nlen={}\nplaying={}\ncover={}\n",
            clean(&a.kind),
            clean(&a.name),
            clean(&a.detail),
            clean(&a.artist),
            a.since,
            pos,
            a.len_ms,
            a.playing as u8,
            a.cover.is_some() as u8
        );
        if let Some(c) = &a.cover {
            let key = Arc::as_ptr(c) as usize;
            if WRITTEN.load(Relaxed) != key {
                let tmp = file(dir, id, "cover.tmp");
                if fs::write(&tmp, c.as_slice()).is_ok() && fs::rename(&tmp, file(dir, id, "cover")).is_ok() {
                    WRITTEN.store(key, Relaxed);
                }
            }
        }
    }
    let tmp = file(dir, id, "tmp");
    if fs::write(&tmp, body).is_ok() {
        let _ = fs::rename(&tmp, file(dir, id, "txt"));
    }
}

/// Removes your line when SUBNET closes or you log out.
pub fn leave(dir: &Path, id: &str) {
    let _ = fs::remove_file(file(dir, id, "txt"));
}

/// Someone else's state: None when their SUBNET is closed, else what they do.
pub fn read(dir: &Path, id: &str) -> Option<Option<Activity>> {
    let body = fs::read_to_string(file(dir, id, "txt")).ok()?;
    let v: HashMap<&str, &str> = body.lines().filter_map(|l| l.split_once('=')).collect();
    let at: u64 = v.get("at")?.parse().ok()?;
    let now = now_ms();
    if now.saturating_sub(at) > FRESH_MS {
        return None;
    }
    let Some(kind) = v.get("kind") else { return Some(None) };
    let num = |k: &str| v.get(k).and_then(|x| x.parse::<u64>().ok()).unwrap_or(0);
    let playing = num("playing") == 1;
    let cover = if num("cover") == 1 { cover(dir, id) } else { None };
    Some(Some(Activity {
        kind: kind.to_string(),
        name: v.get("name").unwrap_or(&"").to_string(),
        detail: v.get("detail").unwrap_or(&"").to_string(),
        artist: v.get("artist").unwrap_or(&"").to_string(),
        since: num("since"),
        pos_ms: num("pos"),
        len_ms: num("len"),
        playing,
        // the position was right at "at", so move the stamp back by the delay
        stamp: crate::clock() - now.saturating_sub(at) as f32 / 1000.0,
        cover,
        ..Default::default()
    }))
}

fn cover(dir: &Path, id: &str) -> Option<Arc<Vec<u8>>> {
    let path = file(dir, id, "cover");
    let time = fs::metadata(&path).and_then(|m| m.modified()).ok()?;
    READ.with(|r| {
        if let Some((t, b)) = r.borrow().get(id) {
            if *t == time {
                return Some(b.clone());
            }
        }
        let bytes = Arc::new(fs::read(&path).ok()?);
        r.borrow_mut().insert(id.to_string(), (time, bytes.clone()));
        Some(bytes)
    })
}
