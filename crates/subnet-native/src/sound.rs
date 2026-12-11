//! Interface sounds, embedded in the EXE and played natively (WASAPI).

use std::io::Cursor;

use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, Source};

const SOUNDS: &[(&str, &[u8])] = &[
    ("mute", include_bytes!("../../../assets/sounds/ui/mute.wav")),
    ("unmute", include_bytes!("../../../assets/sounds/ui/unmute.wav")),
    ("deafen", include_bytes!("../../../assets/sounds/ui/deafen.wav")),
    ("undeafen", include_bytes!("../../../assets/sounds/ui/undeafen.wav")),
    ("message", include_bytes!("../../../assets/sounds/ui/message.wav")),
    ("startup", include_bytes!("../../../assets/sounds/startup-comet.wav")),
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
