//! Interface sounds, embedded in the EXE and played natively (WASAPI).

use std::cell::RefCell;
use std::collections::HashMap;
use std::io::Cursor;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, Source};

const SOUNDS: &[(&str, &[u8])] = &[
    ("mute", include_bytes!("../../../assets/sounds/ui/mute.wav")),
    ("unmute", include_bytes!("../../../assets/sounds/ui/unmute.wav")),
    ("deafen", include_bytes!("../../../assets/sounds/ui/deafen.wav")),
    ("undeafen", include_bytes!("../../../assets/sounds/ui/undeafen.wav")),
    ("message", include_bytes!("../../../assets/sounds/ui/message.wav")),
    ("startup", include_bytes!("../../../assets/sounds/startup-nova.wav")),
    #[cfg(windows)]
    ("film", include_bytes!("../../../assets/film/intro.wav")),
    #[cfg(not(windows))]
    ("film", include_bytes!("../../../assets/sounds/film.wav")),
    ("ring", include_bytes!("../../../assets/sounds/ui/ring.wav")),
    ("dial", include_bytes!("../../../assets/sounds/ui/dial.wav")),
    ("join", include_bytes!("../../../assets/sounds/ui/join.wav")),
    ("leave", include_bytes!("../../../assets/sounds/ui/leave.wav")),
    ("mute-2", include_bytes!("../../../assets/sounds/ui/mute-2.wav")),
    ("mute-3", include_bytes!("../../../assets/sounds/ui/mute-3.wav")),
    ("mute-4", include_bytes!("../../../assets/sounds/ui/mute-4.wav")),
    ("mute-5", include_bytes!("../../../assets/sounds/ui/mute-5.wav")),
    ("unmute-2", include_bytes!("../../../assets/sounds/ui/unmute-2.wav")),
    ("unmute-3", include_bytes!("../../../assets/sounds/ui/unmute-3.wav")),
    ("unmute-4", include_bytes!("../../../assets/sounds/ui/unmute-4.wav")),
    ("unmute-5", include_bytes!("../../../assets/sounds/ui/unmute-5.wav")),
    ("deafen-2", include_bytes!("../../../assets/sounds/ui/deafen-2.wav")),
    ("deafen-3", include_bytes!("../../../assets/sounds/ui/deafen-3.wav")),
    ("deafen-4", include_bytes!("../../../assets/sounds/ui/deafen-4.wav")),
    ("deafen-5", include_bytes!("../../../assets/sounds/ui/deafen-5.wav")),
    ("undeafen-2", include_bytes!("../../../assets/sounds/ui/undeafen-2.wav")),
    ("undeafen-3", include_bytes!("../../../assets/sounds/ui/undeafen-3.wav")),
    ("undeafen-4", include_bytes!("../../../assets/sounds/ui/undeafen-4.wav")),
    ("undeafen-5", include_bytes!("../../../assets/sounds/ui/undeafen-5.wav")),
    ("message-2", include_bytes!("../../../assets/sounds/ui/message-2.wav")),
    ("message-3", include_bytes!("../../../assets/sounds/ui/message-3.wav")),
    ("message-4", include_bytes!("../../../assets/sounds/ui/message-4.wav")),
    ("message-5", include_bytes!("../../../assets/sounds/ui/message-5.wav")),
    ("ring-2", include_bytes!("../../../assets/sounds/ui/ring-2.wav")),
    ("ring-3", include_bytes!("../../../assets/sounds/ui/ring-3.wav")),
    ("ring-4", include_bytes!("../../../assets/sounds/ui/ring-4.wav")),
    ("ring-5", include_bytes!("../../../assets/sounds/ui/ring-5.wav")),
    ("dial-2", include_bytes!("../../../assets/sounds/ui/dial-2.wav")),
    ("dial-3", include_bytes!("../../../assets/sounds/ui/dial-3.wav")),
    ("dial-4", include_bytes!("../../../assets/sounds/ui/dial-4.wav")),
    ("dial-5", include_bytes!("../../../assets/sounds/ui/dial-5.wav")),
    ("board-pling", include_bytes!("../../../assets/sounds/board/pling.wav")),
    ("board-tada", include_bytes!("../../../assets/sounds/board/tada.wav")),
    ("board-trommel", include_bytes!("../../../assets/sounds/board/trommel.wav")),
    ("board-whoosh", include_bytes!("../../../assets/sounds/board/whoosh.wav")),
    ("board-boing", include_bytes!("../../../assets/sounds/board/boing.wav")),
    ("board-applaus", include_bytes!("../../../assets/sounds/board/applaus.wav")),
];

/// The sounds with several versions to choose from; the four switches share one choice.
pub const PICKS: [&str; 4] = ["mute", "message", "dial", "ring"];

/// The file for a sound in the version someone picked: "ring" stays itself for version 1, else "ring-3".
fn file_of(name: &str, picks: &HashMap<String, u8>) -> String {
    let family = if ["unmute", "deafen", "undeafen"].contains(&name) { "mute" } else { name };
    match picks.get(family) {
        Some(v @ 2..=5) if PICKS.contains(&family) => format!("{name}-{v}"),
        _ => name.to_string(),
    }
}

pub struct Sounds {
    stream: Option<MixerDeviceSink>,
    /// version by sound, from the settings
    pub picks: RefCell<HashMap<String, u8>>,
    /// set to end what plays alone: the film's music or a sound someone listens to
    quiet: RefCell<Arc<AtomicBool>>,
}

impl Sounds {
    pub fn new() -> Self {
        let stream = DeviceSinkBuilder::open_default_sink().ok().map(|mut s| {
            s.log_on_drop(false);
            s
        });
        Self { stream, picks: Default::default(), quiet: Default::default() }
    }

    /// Plays exactly this file alone, the music of the welcome film for one; it fades out when `solo_stop` is called.
    pub fn solo(&self, name: &str, volume: f32) {
        self.solo_stop();
        let quiet = Arc::new(AtomicBool::new(false));
        *self.quiet.borrow_mut() = quiet.clone();
        let (Some(stream), Some((_, bytes))) = (&self.stream, SOUNDS.iter().find(|(n, _)| *n == name)) else { return };
        let Ok(src) = Decoder::new(Cursor::new(*bytes)) else { return };
        let mut left = 1.0f32;
        let src = src.amplify(volume.clamp(0.0, 1.0) * 0.8).amplify(1.0).stoppable().periodic_access(Duration::from_millis(20), move |s| {
            if quiet.load(Ordering::Relaxed) {
                left -= 0.04;
                s.inner_mut().set_factor(left.max(0.0));
                if left <= 0.0 {
                    s.stop();
                }
            }
        });
        stream.mixer().add(src);
    }

    pub fn solo_stop(&self) {
        self.quiet.borrow().store(true, Ordering::Relaxed);
    }

    /// Plays a sound at `volume` (0–1). No audio device: stays quiet.
    pub fn play(&self, name: &str, volume: f32) {
        let name = file_of(name, &self.picks.borrow());
        let (Some(stream), Some((_, bytes))) = (&self.stream, SOUNDS.iter().find(|(n, _)| *n == name)) else { return };
        if let Ok(src) = Decoder::new(Cursor::new(*bytes)) {
            stream.mixer().add(src.amplify(volume.clamp(0.0, 1.0) * 0.8));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_version_has_a_file() {
        let has = |n: &str| SOUNDS.iter().any(|(k, _)| *k == n);
        for name in ["mute", "unmute", "deafen", "undeafen", "message", "dial", "ring"] {
            for v in 0..=9u8 {
                let picks = PICKS.iter().map(|k| (k.to_string(), v)).collect();
                assert!(has(&file_of(name, &picks)), "{name} {v}");
            }
        }
        let picks = HashMap::from([("mute".to_string(), 3), ("join".to_string(), 2)]);
        assert_eq!((file_of("undeafen", &picks).as_str(), file_of("join", &picks).as_str(), file_of("ring", &picks).as_str()), ("undeafen-3", "join", "ring"));
    }
}
