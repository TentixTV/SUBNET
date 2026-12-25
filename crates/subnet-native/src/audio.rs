//! Audio for "Sprache & Video": lists microphones and speakers and runs the
//! microphone test with the same chain calls will use: input gain, neural
//! noise suppression (RNNoise), a voice gate and automatic gain. "Mithören"
//! plays the cleaned voice back. Nothing is recorded or sent anywhere.

use std::{
    collections::VecDeque,
    num::NonZero,
    sync::{
        atomic::{AtomicBool, AtomicU32, AtomicU8, Ordering},
        Arc, Mutex,
    },
    time::Duration,
};

use nnnoiseless::DenoiseState;
use rodio::{
    cpal::{
        self,
        traits::{DeviceTrait, HostTrait, StreamTrait},
        SampleFormat, SizedSample,
    },
    DeviceSinkBuilder, MixerDeviceSink, Source,
};
use subnet_core::userdata::Settings;

const RATE: u32 = 48_000;
const FRAME: usize = DenoiseState::FRAME_SIZE;

pub fn inputs() -> Vec<String> {
    let host = cpal::default_host();
    host.input_devices().map(|d| d.map(|d| d.to_string()).collect()).unwrap_or_default()
}

pub fn outputs() -> Vec<String> {
    let host = cpal::default_host();
    host.output_devices().map(|d| d.map(|d| d.to_string()).collect()).unwrap_or_default()
}

fn store(a: &AtomicU32, v: f32) {
    a.store(v.to_bits(), Ordering::Relaxed);
}
fn load(a: &AtomicU32) -> f32 {
    f32::from_bits(a.load(Ordering::Relaxed))
}

/// Settings the audio thread reads on every frame.
struct Params {
    /// 0 off, 1 standard, 2 strong
    noise: AtomicU8,
    auto_gate: AtomicBool,
    /// 0..1, mapped to -70..-10 dBFS
    sensitivity: AtomicU32,
    agc: AtomicBool,
    gain: AtomicU32,
    out_gain: AtomicU32,
}

/// What the meter shows.
struct Meter {
    raw: AtomicU32,
    clean: AtomicU32,
    voice: AtomicBool,
}

/// A running microphone test. Dropping it stops both streams.
pub struct MicTest {
    _input: cpal::Stream,
    _output: Option<MixerDeviceSink>,
    params: Arc<Params>,
    meter: Arc<Meter>,
}

impl MicTest {
    /// Opens the microphone (or the default one) and starts the chain. With
    /// `listen`, the cleaned voice plays on the output device.
    pub fn start(input: Option<&str>, output: Option<&str>, s: &Settings, listen: bool) -> Result<Self, String> {
        Self::open(input, output, s, listen, None)
    }

    /// Like `start`, and every cleaned 10 ms frame (48 kHz mono) also goes to `tap`.
    pub fn open(input: Option<&str>, output: Option<&str>, s: &Settings, listen: bool, tap: Option<Tap>) -> Result<Self, String> {
        let host = cpal::default_host();
        let device = input
            .and_then(|n| host.input_devices().ok()?.find(|d| d.to_string() == n))
            .or_else(|| host.default_input_device())
            .ok_or("no_device")?;
        let config = device.default_input_config().map_err(|e| e.to_string())?;
        let params = Arc::new(Params {
            noise: AtomicU8::new(0),
            auto_gate: AtomicBool::new(true),
            sensitivity: AtomicU32::new(0),
            agc: AtomicBool::new(true),
            gain: AtomicU32::new(0),
            out_gain: AtomicU32::new(0),
        });
        let meter = Arc::new(Meter { raw: AtomicU32::new(0), clean: AtomicU32::new(0), voice: AtomicBool::new(false) });
        let queue = Arc::new(Mutex::new(VecDeque::<f32>::with_capacity(RATE as usize)));
        let mut chain = Chain::new(config.sample_rate(), config.channels() as usize, params.clone(), meter.clone(), listen.then(|| queue.clone()));
        chain.tap = tap;
        let cfg: cpal::StreamConfig = config.clone().into();
        let stream = match config.sample_format() {
            SampleFormat::F32 => build::<f32>(&device, &cfg, move |d| chain.push(d.iter().copied())),
            SampleFormat::I16 => build::<i16>(&device, &cfg, move |d| chain.push(d.iter().map(|s| *s as f32 / 32768.0))),
            SampleFormat::U16 => build::<u16>(&device, &cfg, move |d| chain.push(d.iter().map(|s| (*s as f32 - 32768.0) / 32768.0))),
            SampleFormat::I32 => build::<i32>(&device, &cfg, move |d| chain.push(d.iter().map(|s| *s as f32 / 2147483648.0))),
            _ => return Err("format".into()),
        }?;
        stream.play().map_err(|e| e.to_string())?;
        let output = if listen {
            let dev = output.and_then(|n| host.output_devices().ok()?.find(|d| d.to_string() == n));
            let sink = match dev {
                Some(d) => DeviceSinkBuilder::from_device(d).ok().and_then(|b| b.open_sink_or_fallback().ok()),
                None => DeviceSinkBuilder::open_default_sink().ok(),
            };
            sink.map(|mut sink| {
                sink.log_on_drop(false);
                sink.mixer().add(Playback { queue: queue.clone(), params: params.clone() });
                sink
            })
        } else {
            None
        };
        let test = Self { _input: stream, _output: output, params, meter };
        test.configure(s);
        Ok(test)
    }

    pub fn configure(&self, s: &Settings) {
        let p = &self.params;
        p.noise.store(match s.noise_suppression.as_str() { "off" => 0, "standard" => 1, _ => 2 }, Ordering::Relaxed);
        p.auto_gate.store(s.auto_sensitivity, Ordering::Relaxed);
        store(&p.sensitivity, s.input_sensitivity.clamp(0.0, 1.0));
        p.agc.store(s.auto_gain, Ordering::Relaxed);
        store(&p.gain, s.input_volume.clamp(0.0, 2.0));
        store(&p.out_gain, s.output_volume.clamp(0.0, 2.0));
    }

    /// Loudness after the chain, 0 to 1.
    pub fn level(&self) -> f32 {
        load(&self.meter.clean)
    }

    /// Loudness straight from the microphone, 0 to 1.
    pub fn raw(&self) -> f32 {
        load(&self.meter.raw)
    }

    pub fn voice(&self) -> bool {
        self.meter.voice.load(Ordering::Relaxed)
    }
}

fn build<T: SizedSample + Copy + 'static>(device: &cpal::Device, config: &cpal::StreamConfig, mut on_data: impl FnMut(&[T]) + Send + 'static) -> Result<cpal::Stream, String> {
    device
        .build_input_stream::<T, _, _>(config.clone(), move |data: &[T], _| on_data(data), |_| {}, None)
        .map_err(|e| e.to_string())
}

/// How many 10 ms frames the voice waits for the gate.
const LOOKAHEAD: usize = 2;

/// Leaves everything up to 0.8 as it is and bends louder peaks softly below 1 instead of cutting them.
pub fn soft_limit(x: f32) -> f32 {
    let a = x.abs();
    if a <= 0.8 { x } else { (0.8 + 0.2 * ((a - 0.8) / 0.2).tanh()).copysign(x) }
}

/// Meter value from an RMS level: -60 dBFS is empty, 0 dBFS full.
fn meter(rms: f32) -> f32 {
    let db = 20.0 * rms.max(1e-6).log10();
    ((db + 60.0) / 60.0).clamp(0.0, 1.0)
}

/// The processing chain, run on the audio thread.
struct Chain {
    channels: usize,
    step: f64,
    pos: f64,
    prev: f32,
    acc: f32,
    acc_n: usize,
    frame: Vec<f32>,
    denoise: Box<DenoiseState<'static>>,
    out: Vec<f32>,
    /// The last frames on their way out: the gate hears a word before it has to open for it.
    late: VecDeque<Vec<f32>>,
    gate: f32,
    hold: u32,
    agc: f32,
    params: Arc<Params>,
    meter: Arc<Meter>,
    queue: Option<Arc<Mutex<VecDeque<f32>>>>,
    tap: Option<Tap>,
}

/// Gets each cleaned frame of the microphone.
pub type Tap = Box<dyn FnMut(&[f32]) + Send>;

impl Chain {
    fn new(rate: u32, channels: usize, params: Arc<Params>, meter: Arc<Meter>, queue: Option<Arc<Mutex<VecDeque<f32>>>>) -> Self {
        Self {
            channels: channels.max(1),
            step: rate as f64 / RATE as f64,
            pos: 0.0,
            prev: 0.0,
            acc: 0.0,
            acc_n: 0,
            frame: Vec::with_capacity(FRAME),
            denoise: DenoiseState::new(),
            out: vec![0.0; FRAME],
            late: VecDeque::from(vec![vec![0.0; FRAME]; LOOKAHEAD]),
            gate: 0.0,
            hold: 0,
            agc: 1.0,
            params,
            meter,
            queue,
            tap: None,
        }
    }

    /// Takes interleaved samples, mixes them to mono and resamples to 48 kHz.
    fn push(&mut self, samples: impl Iterator<Item = f32>) {
        for s in samples {
            self.acc += s;
            self.acc_n += 1;
            if self.acc_n < self.channels {
                continue;
            }
            let x = self.acc / self.channels as f32;
            self.acc = 0.0;
            self.acc_n = 0;
            // linear resampler: emit every output sample that falls before x
            while self.pos <= 1.0 {
                let y = self.prev + (x - self.prev) * self.pos as f32;
                self.frame.push(y);
                if self.frame.len() == FRAME {
                    self.process();
                }
                self.pos += self.step;
            }
            self.pos -= 1.0;
            self.prev = x;
        }
    }

    fn process(&mut self) {
        let p = &self.params;
        let gain = load(&p.gain);
        let input: Vec<f32> = self.frame.drain(..).map(|s| s * gain * 32768.0).collect();
        let raw_rms = (input.iter().map(|s| s * s).sum::<f32>() / FRAME as f32).sqrt() / 32768.0;
        store(&self.meter.raw, meter(raw_rms));

        let mode = p.noise.load(Ordering::Relaxed);
        let mut vad = 0.0;
        let mut buf = input;
        if mode >= 1 {
            // one pass only: a second one takes parts of the voice with it and sounds like a robot
            vad = self.denoise.process_frame(&mut self.out, &buf);
            buf.copy_from_slice(&self.out);
        }
        let rms = (buf.iter().map(|s| s * s).sum::<f32>() / FRAME as f32).sqrt() / 32768.0;

        // voice gate: by voice detection (auto) or by a loudness threshold
        let open = if p.auto_gate.load(Ordering::Relaxed) {
            if mode >= 1 {
                // once open, quiet ends of words keep it open
                vad > if self.hold > 0 { 0.25 } else if mode >= 2 { 0.6 } else { 0.45 }
            } else {
                rms > 0.012
            }
        } else {
            let db = -70.0 + 60.0 * load(&p.sensitivity);
            20.0 * rms.max(1e-6).log10() > db
        };
        if open {
            self.hold = 30; // 300 ms hold so word endings are not cut
        } else if self.hold > 0 {
            self.hold -= 1;
        }
        let target = if self.hold > 0 { 1.0 } else { 0.0 };
        let from = self.gate;
        // fast attack, soft release
        self.gate = if target > from { (from + 0.5).min(1.0) } else { (from - 0.08).max(0.0) };

        // automatic gain towards -20 dBFS while speaking
        let agc_on = p.agc.load(Ordering::Relaxed);
        let agc_from = self.agc;
        if agc_on && open && rms > 0.003 {
            let want = (0.1 / rms).clamp(0.5, 4.0);
            // down quickly when it gets loud, up slowly, so it does not pump
            self.agc += (want - self.agc) * if want < self.agc { 0.08 } else { 0.015 };
        } else if !agc_on {
            self.agc = 1.0;
        }
        self.late.push_back(buf);
        let mut buf = self.late.pop_front().unwrap_or_default();
        let n = buf.len() as f32;
        let (gate, agc) = (self.gate, self.agc);
        for (i, s) in buf.iter_mut().enumerate() {
            // both move from sample to sample: a jump at the start of a frame would crackle
            let k = i as f32 / n;
            *s = soft_limit(*s / 32768.0 * (from + (gate - from) * k) * (agc_from + (agc - agc_from) * k));
        }
        let clean = (buf.iter().map(|s| s * s).sum::<f32>() / n).sqrt();
        store(&self.meter.clean, meter(clean));
        self.meter.voice.store(self.hold > 0, Ordering::Relaxed);

        if let Some(t) = &mut self.tap {
            t(&buf);
        }
        if let Some(q) = &self.queue {
            if let Ok(mut q) = q.lock() {
                if q.len() > RATE as usize / 4 {
                    q.clear();
                }
                q.extend(buf.iter());
            }
        }
    }
}

/// Plays what comes in from the other side of a call.
pub struct Speaker {
    _sink: MixerDeviceSink,
}

impl Speaker {
    /// Opens the output device (or the default) and plays 48 kHz mono samples from `queue`.
    pub fn open(output: Option<&str>, queue: Arc<Mutex<VecDeque<f32>>>, volume: Arc<AtomicU32>) -> Option<Self> {
        let host = cpal::default_host();
        let dev = output.and_then(|n| host.output_devices().ok()?.find(|d| d.to_string() == n));
        let mut sink = match dev {
            Some(d) => DeviceSinkBuilder::from_device(d).ok().and_then(|b| b.open_sink_or_fallback().ok()),
            None => DeviceSinkBuilder::open_default_sink().ok(),
        }?;
        sink.log_on_drop(false);
        sink.mixer().add(Remote { queue, volume, last: 0.0 });
        Some(Self { _sink: sink })
    }
}

struct Remote {
    queue: Arc<Mutex<VecDeque<f32>>>,
    volume: Arc<AtomicU32>,
    last: f32,
}

impl Iterator for Remote {
    type Item = rodio::Sample;
    fn next(&mut self) -> Option<rodio::Sample> {
        // a gap in the net fades out instead of ending with a click
        self.last = self.queue.lock().ok().and_then(|mut q| q.pop_front()).unwrap_or(self.last * 0.995);
        Some(soft_limit(self.last * load(&self.volume)) as rodio::Sample)
    }
}

impl Source for Remote {
    fn current_span_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> rodio::ChannelCount {
        NonZero::new(1).unwrap()
    }
    fn sample_rate(&self) -> rodio::SampleRate {
        NonZero::new(RATE).unwrap()
    }
    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

/// Plays the cleaned microphone for "Mithören".
struct Playback {
    queue: Arc<Mutex<VecDeque<f32>>>,
    params: Arc<Params>,
}

impl Iterator for Playback {
    type Item = rodio::Sample;
    fn next(&mut self) -> Option<rodio::Sample> {
        let s = self.queue.lock().ok().and_then(|mut q| q.pop_front()).unwrap_or(0.0);
        Some((s * load(&self.params.out_gain)) as rodio::Sample)
    }
}

impl Source for Playback {
    fn current_span_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> rodio::ChannelCount {
        NonZero::new(1).unwrap()
    }
    fn sample_rate(&self) -> rodio::SampleRate {
        NonZero::new(RATE).unwrap()
    }
    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tone through the chain without noise suppression, as the other side gets it.
    fn heard(loud: impl Fn(usize) -> f32) -> Vec<f32> {
        let params = Arc::new(Params {
            noise: AtomicU8::new(0),
            auto_gate: AtomicBool::new(true),
            sensitivity: AtomicU32::new(0),
            agc: AtomicBool::new(true),
            gain: AtomicU32::new(1f32.to_bits()),
            out_gain: AtomicU32::new(1f32.to_bits()),
        });
        let meter = Arc::new(Meter { raw: AtomicU32::new(0), clean: AtomicU32::new(0), voice: AtomicBool::new(false) });
        let out = Arc::new(Mutex::new(Vec::new()));
        let mut c = Chain::new(RATE, 1, params, meter, None);
        let o = out.clone();
        c.tap = Some(Box::new(move |f| o.lock().unwrap().extend_from_slice(f)));
        c.push((0..RATE as usize).map(|i| loud(i) * (i as f32 * 300.0 * std::f32::consts::TAU / RATE as f32).sin()));
        let v = out.lock().unwrap().clone();
        v
    }

    #[test]
    fn the_start_of_a_word_is_not_cut() {
        // silence, then a voice from the 20th frame on
        let v = heard(|i| if i < 20 * FRAME { 0.0 } else { 0.1 });
        let first = &v[(20 + LOOKAHEAD) * FRAME..(21 + LOOKAHEAD) * FRAME];
        let peak = first.iter().fold(0.0f32, |a, s| a.max(s.abs()));
        assert!(peak > 0.08, "{peak}");
    }

    #[test]
    fn the_level_never_jumps_or_clips() {
        // from quiet to very loud: the steepest step of a 300 Hz tone at full level is 0.04
        let v = heard(|i| if i < 24_000 { 0.02 } else { 0.95 });
        let step = v[..24_000].windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
        assert!(step < 0.008, "{step}");
        assert!(v.iter().all(|s| s.abs() <= 1.0));
        assert_eq!(soft_limit(0.5), 0.5);
        assert!(soft_limit(-3.0) > -1.001 && soft_limit(-3.0) < -0.95);
    }
}
