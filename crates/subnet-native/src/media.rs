//! What the Windows media overlay knows about the song playing right now:
//! title, artist, position, length and the cover. Only read on this PC.

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Now {
    pub app: String,
    pub title: String,
    pub artist: String,
    pub pos_ms: u64,
    pub len_ms: u64,
    pub playing: bool,
    pub album: String,
    pub shuffle: bool,
    /// 0 off, 1 the whole list, 2 this song
    pub repeat: u8,
    pub cover: Option<Vec<u8>>,
}

#[cfg(windows)]
fn session() -> Option<windows::Media::Control::GlobalSystemMediaTransportControlsSession> {
    use windows::Media::Control::GlobalSystemMediaTransportControlsSessionManager as Manager;
    let mgr = Manager::RequestAsync().ok()?.join().ok()?;
    let sessions = mgr.GetSessions().ok()?;
    for i in 0..sessions.Size().ok()? {
        let s = sessions.GetAt(i).ok()?;
        if s.SourceAppUserModelId().map(|id| id.to_string().to_lowercase().contains("spotify")).unwrap_or(false) {
            return Some(s);
        }
    }
    mgr.GetCurrentSession().ok()
}

/// Steers the player like its own buttons: toggle, next, prev, shuffle,
/// repeat, or seek to `arg` seconds. Blocks until the player answered.
#[cfg(windows)]
pub fn command(cmd: &str, arg: f32) -> bool {
    use windows::Media::MediaPlaybackAutoRepeatMode as Rep;
    let Some(s) = session() else { return false };
    let info = s.GetPlaybackInfo().ok();
    let op = match cmd {
        "toggle" => s.TryTogglePlayPauseAsync(),
        "next" => s.TrySkipNextAsync(),
        "prev" => s.TrySkipPreviousAsync(),
        "shuffle" => {
            let on = info.as_ref().and_then(|i| i.IsShuffleActive().ok()).and_then(|r| r.Value().ok()).unwrap_or(false);
            s.TryChangeShuffleActiveAsync(!on)
        }
        "repeat" => {
            let now = info.as_ref().and_then(|i| i.AutoRepeatMode().ok()).and_then(|r| r.Value().ok()).unwrap_or(Rep::None);
            let next = if now == Rep::None { Rep::List } else if now == Rep::List { Rep::Track } else { Rep::None };
            s.TryChangeAutoRepeatModeAsync(next)
        }
        "seek" => s.TryChangePlaybackPositionAsync((arg.max(0.0) as f64 * 10_000_000.0) as i64),
        _ => return false,
    };
    op.ok().and_then(|o| o.join().ok()).unwrap_or(false)
}

#[cfg(not(windows))]
pub fn command(_cmd: &str, _arg: f32) -> bool {
    false
}

#[cfg(windows)]
pub fn now() -> Option<Now> {
    use windows::Media::Control::{GlobalSystemMediaTransportControlsSessionManager as Manager, GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status};
    use windows::Media::MediaPlaybackAutoRepeatMode as Rep;
    use windows::Storage::Streams::DataReader;

    let mgr = Manager::RequestAsync().ok()?.join().ok()?;
    let sessions = mgr.GetSessions().ok()?;
    // Spotify first, else whatever Windows shows as current
    let mut pick = None;
    for i in 0..sessions.Size().ok()? {
        let s = sessions.GetAt(i).ok()?;
        if s.SourceAppUserModelId().map(|id| id.to_string().to_lowercase().contains("spotify")).unwrap_or(false) {
            pick = Some(s);
            break;
        }
    }
    let s = pick.or_else(|| mgr.GetCurrentSession().ok())?;
    let app = s.SourceAppUserModelId().map(|h| h.to_string()).unwrap_or_default();
    let props = s.TryGetMediaPropertiesAsync().ok()?.join().ok()?;
    let title = props.Title().ok()?.to_string();
    if title.is_empty() {
        return None;
    }
    let artist = props.Artist().map(|h| h.to_string()).unwrap_or_default();
    let album = props.AlbumTitle().map(|h| h.to_string()).unwrap_or_default();
    let info = s.GetPlaybackInfo().ok();
    let playing = info.as_ref().and_then(|p| p.PlaybackStatus().ok()).map(|st| st == Status::Playing).unwrap_or(false);
    let shuffle = info.as_ref().and_then(|i| i.IsShuffleActive().ok()).and_then(|r| r.Value().ok()).unwrap_or(false);
    let repeat = match info.as_ref().and_then(|i| i.AutoRepeatMode().ok()).and_then(|r| r.Value().ok()) {
        Some(Rep::List) => 1,
        Some(Rep::Track) => 2,
        _ => 0,
    };
    let (mut pos_ms, mut len_ms) = (0u64, 0u64);
    if let Ok(t) = s.GetTimelineProperties() {
        let ticks = |d: windows::Foundation::TimeSpan| (d.Duration.max(0) as u64) / 10_000;
        len_ms = t.EndTime().map(ticks).unwrap_or(0);
        pos_ms = t.Position().map(ticks).unwrap_or(0);
        // the position is from the last update; move it on to now while playing
        if playing {
            if let Ok(upd) = t.LastUpdatedTime() {
                // DateTime: 100 ns ticks since 1601
                let unix_ms = (upd.UniversalTime / 10_000) as i64 - 11_644_473_600_000;
                let now_ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0);
                if unix_ms > 0 && now_ms > unix_ms {
                    pos_ms += (now_ms - unix_ms) as u64;
                }
            }
        }
        if len_ms > 0 {
            pos_ms = pos_ms.min(len_ms);
        }
    }
    let cover = (|| {
        let r = props.Thumbnail().ok()?;
        let stream = r.OpenReadAsync().ok()?.join().ok()?;
        let size = stream.Size().ok()? as u32;
        if size == 0 || size > 8 * 1024 * 1024 {
            return None;
        }
        let reader = DataReader::CreateDataReader(&stream).ok()?;
        reader.LoadAsync(size).ok()?.join().ok()?;
        let mut buf = vec![0u8; size as usize];
        reader.ReadBytes(&mut buf).ok()?;
        Some(buf)
    })();
    Some(Now { app, title, artist, pos_ms, len_ms, playing, album, shuffle, repeat, cover })
}

#[cfg(not(windows))]
pub fn now() -> Option<Now> {
    None
}
