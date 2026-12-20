//! Interface sounds, embedded in the EXE and played natively (WASAPI).

use std::io::Cursor;

use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, Source};

const SOUNDS: &[(&str, &[u8])] = &[
    ("mute", include_bytes!("../../../assets/sounds/ui/mute.wav")),
    ("unmute", include_bytes!("../../../assets/sounds/ui/unmute.wav")),
    ("deafen", include_bytes!("../../../assets/sounds/ui/deafen.wav")),
    ("undeafen", include_bytes!("../../../assets/sounds/ui/undeafen.wav")),
    ("message", include_bytes!("../../../assets/sounds/ui/message.wav")),
    ("startup", include_bytes!("../../../assets/sounds/startup-nova.wav")),
    ("ring", include_bytes!("../../../assets/sounds/ui/ring.wav")),
    ("dial", include_bytes!("../../../assets/sounds/ui/dial.wav")),
    ("join", include_bytes!("../../../assets/sounds/ui/join.wav")),
    ("leave", include_bytes!("../../../assets/sounds/ui/leave.wav")),
    ("board-pling", include_bytes!("../../../assets/sounds/board/pling.wav")),
    ("board-tada", include_bytes!("../../../assets/sounds/board/tada.wav")),
    ("board-trommel", include_bytes!("../../../assets/sounds/board/trommel.wav")),
    ("board-whoosh", include_bytes!("../../../assets/sounds/board/whoosh.wav")),
    ("board-boing", include_bytes!("../../../assets/sounds/board/boing.wav")),
    ("board-applaus", include_bytes!("../../../assets/sounds/board/applaus.wav")),
];

pub struct Sounds {
    stream: Option<MixerDeviceSink>,
}

impl Sounds {
    pub fn new() -> Self {
        let stream = DeviceSinkBuilder::open_default_sink().ok().map(|mut s| {
            s.log_on_drop(false);
            s
        });
        Self { stream }
    }

    /// Plays a sound at `volume` (0–1). No audio device: stays quiet.
    pub fn play(&self, name: &str, volume: f32) {
        let (Some(stream), Some((_, bytes))) = (&self.stream, SOUNDS.iter().find(|(n, _)| *n == name)) else { return };
        if let Ok(src) = Decoder::new(Cursor::new(*bytes)) {
            stream.mixer().add(src.amplify(volume.clamp(0.0, 1.0) * 0.8));
        }
    }
}
