//! Audio devices for "Sprache & Video": lists microphones and speakers and runs
//! the local microphone level test. Nothing is recorded or sent anywhere.

use std::sync::{
    atomic::{AtomicU32, Ordering},
    Arc,
};

use rodio::cpal::{
    self,
    traits::{DeviceTrait, HostTrait, StreamTrait},
    SampleFormat, SizedSample,
};

pub fn inputs() -> Vec<String> {
    let host = cpal::default_host();
    host.input_devices().map(|d| d.map(|d| d.to_string()).collect()).unwrap_or_default()
}

pub fn outputs() -> Vec<String> {
    let host = cpal::default_host();
    host.output_devices().map(|d| d.map(|d| d.to_string()).collect()).unwrap_or_default()
}

/// A running microphone test. Dropping it stops the stream.
pub struct MicTest {
    _stream: cpal::Stream,
    level: Arc<AtomicU32>,
}

impl MicTest {
    /// Opens the named microphone (or the default one) and starts measuring.
    pub fn start(name: Option<&str>) -> Result<Self, String> {
        let host = cpal::default_host();
        let device = name
            .and_then(|n| host.input_devices().ok()?.find(|d| d.to_string() == n))
            .or_else(|| host.default_input_device())
            .ok_or("no_device")?;
        let config = device.default_input_config().map_err(|e| e.to_string())?;
        let level = Arc::new(AtomicU32::new(0));
        let stream = match config.sample_format() {
            SampleFormat::F32 => build::<f32>(&device, &config.into(), level.clone(), |s| s),
            SampleFormat::I16 => build::<i16>(&device, &config.into(), level.clone(), |s| s as f32 / i16::MAX as f32),
            SampleFormat::U16 => build::<u16>(&device, &config.into(), level.clone(), |s| (s as f32 - 32768.0) / 32768.0),
            SampleFormat::I32 => build::<i32>(&device, &config.into(), level.clone(), |s| s as f32 / i32::MAX as f32),
            _ => return Err("format".into()),
        }?;
        stream.play().map_err(|e| e.to_string())?;
        Ok(Self { _stream: stream, level })
    }

    /// Loudness from 0 to 1, like the old meter (RMS times six).
    pub fn level(&self) -> f32 {
        f32::from_bits(self.level.load(Ordering::Relaxed))
    }
}

fn build<T: SizedSample + Copy + 'static>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    level: Arc<AtomicU32>,
    to_f32: fn(T) -> f32,
) -> Result<cpal::Stream, String> {
    device
        .build_input_stream::<T, _, _>(
            config.clone(),
            move |data: &[T], _| {
                if data.is_empty() {
                    return;
                }
                let sum: f32 = data.iter().map(|s| to_f32(*s).powi(2)).sum();
                let rms = (sum / data.len() as f32).sqrt();
                level.store((rms * 6.0).min(1.0).to_bits(), Ordering::Relaxed);
            },
            |_| {},
            None,
        )
        .map_err(|e| e.to_string())
}
