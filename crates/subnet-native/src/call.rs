//! Calls between two PCs. Voice and, when wanted, the camera picture travel
//! as small packets through a call room on the SUBNET server; only the two
//! sides know the room's name.
//!
//! Packets: 'A' + 20 ms of voice (16 kHz, G.711 mu-law), 'V' + a JPEG of the
//! camera, 'S' + two bytes (microphone on, camera on).

use std::{
    collections::VecDeque,
    sync::{
        atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering},
        mpsc, Arc, Mutex,
    },
    time::{Duration, Instant},
};

use subnet_core::userdata::Settings;
use tungstenite::{client::IntoClientRequest, stream::MaybeTlsStream, Message};

use crate::{audio, camera};

const RATE: usize = 48_000;

/// What both the call threads and the window look at.
#[derive(Default)]
pub struct Shared {
    /// The other side is in the room.
    pub here: AtomicBool,
    /// The other side was here and left.
    pub left: AtomicBool,
    /// The connection broke.
    pub broken: AtomicBool,
    pub their_mic: AtomicBool,
    pub their_cam: AtomicBool,
    /// Loudness of their voice, 0..1, as f32 bits.
    pub their_level: AtomicU32,
    /// Their newest camera picture (JPEG) and a counter that moves with every new one.
    pub their_frame: Mutex<Vec<u8>>,
    pub their_seq: AtomicU64,
    /// Your own camera picture for the small preview (RGB, width, height).
    pub my_frame: Mutex<(u32, u32, Vec<u8>)>,
    pub my_seq: AtomicU64,
    /// Your microphone and camera as the other side should see them.
    pub mic: AtomicBool,
    pub cam: AtomicBool,
    pub my_level: AtomicU32,
    /// In a server's voice channel: everyone else by their connection.
    pub peers: Mutex<std::collections::HashMap<u64, Peer>>,
    /// Your own account, sent along in group calls so the others know who talks.
    pub account: Mutex<String>,
}

/// Someone else in a group call.
#[derive(Clone, Debug, Default)]
pub struct Peer {
    pub account: String,
    pub level: f32,
    pub mic: bool,
    pub cam: bool,
    pub spoke: Option<Instant>,
}

impl Shared {
    /// Accounts in the call that talked in the last moment.
    pub fn speaking(&self) -> Vec<String> {
        self.peers.lock().map(|p| p.values().filter(|x| x.spoke.is_some_and(|t| t.elapsed() < Duration::from_millis(350))).map(|x| x.account.clone()).collect()).unwrap_or_default()
    }

    fn state_packet(&self) -> Vec<u8> {
        let mut s = vec![b'S', self.mic.load(Ordering::Relaxed) as u8, self.cam.load(Ordering::Relaxed) as u8];
        s.extend_from_slice(self.account.lock().map(|a| a.clone()).unwrap_or_default().as_bytes());
        s
    }
}

pub fn level(a: &AtomicU32) -> f32 {
    f32::from_bits(a.load(Ordering::Relaxed))
}

/// A running call. Dropping it hangs up.
pub struct Call {
    pub shared: Arc<Shared>,
    stop: Arc<AtomicBool>,
    out: mpsc::SyncSender<Vec<u8>>,
    _mic: Option<audio::MicTest>,
    _speaker: Option<audio::Speaker>,
    cam: Option<camera::Stream>,
    cam_index: u32,
    pub volume: Arc<AtomicU32>,
}

impl Drop for Call {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

impl Call {
    /// Joins room `room` and starts the microphone, the speaker and, with `video`, the camera.
    pub fn start(token: &str, room: &str, s: &Settings, video: bool, cam_index: u32) -> Result<Self, String> {
        Self::open(token, &format!("/v1/call/{room}"), s, video, cam_index, "")
    }

    /// Sits down in a voice channel of a server, with everyone else there.
    pub fn join_channel(token: &str, guild: &str, channel: &str, account: &str, s: &Settings) -> Result<Self, String> {
        Self::open(token, &format!("/v1/guilds/{guild}/voice/{channel}"), s, false, 0, account)
    }

    fn open(token: &str, path: &str, s: &Settings, video: bool, cam_index: u32, account: &str) -> Result<Self, String> {
        let shared = Arc::new(Shared::default());
        shared.mic.store(true, Ordering::Relaxed);
        if let Ok(mut a) = shared.account.lock() {
            *a = account.to_string();
        }
        let stop = Arc::new(AtomicBool::new(false));
        let (out, rx) = mpsc::sync_channel::<Vec<u8>>(256);

        // the connection to the room
        let url = format!("{}{path}", crate::net::base().replacen("https://", "wss://", 1).replacen("http://", "ws://", 1));
        let mut req = url.into_client_request().map_err(|e| e.to_string())?;
        req.headers_mut().insert("Authorization", format!("Bearer {token}").parse().map_err(|_| "token")?);
        {
            let (shared, stop) = (shared.clone(), stop.clone());
            std::thread::spawn(move || run(req, rx, shared, stop));
        }

        // their voice
        let queue = Arc::new(Mutex::new(VecDeque::<f32>::with_capacity(RATE)));
        let volume = Arc::new(AtomicU32::new(s.output_volume.clamp(0.0, 2.0).to_bits()));
        *QUEUE.lock().unwrap() = Some(queue.clone());
        let speaker = audio::Speaker::open(s.output_device.as_deref(), queue, volume.clone());

        // your voice: cleaned frames, two of them per packet
        let mic = {
            let (out, shared) = (out.clone(), shared.clone());
            let mut buf: Vec<f32> = Vec::with_capacity(960);
            let tap: audio::Tap = Box::new(move |frame: &[f32]| {
                buf.extend_from_slice(frame);
                if buf.len() < 960 {
                    return;
                }
                let rms = (buf.iter().map(|s| s * s).sum::<f32>() / buf.len() as f32).sqrt();
                shared.my_level.store(rms.to_bits(), Ordering::Relaxed);
                // silence and a muted microphone are not sent
                if shared.mic.load(Ordering::Relaxed) && buf.iter().any(|s| s.abs() > 1e-4) {
                    let mut pkt = Vec::with_capacity(321);
                    pkt.push(b'A');
                    for c in buf.chunks(3) {
                        let x = c.iter().sum::<f32>() / c.len() as f32;
                        pkt.push(mulaw_encode((x.clamp(-1.0, 1.0) * 32767.0) as i16));
                    }
                    let _ = out.try_send(pkt);
                }
                buf.clear();
            });
            audio::MicTest::open(s.input_device.as_deref(), None, s, false, Some(tap)).ok()
        };
        if mic.is_none() {
            shared.mic.store(false, Ordering::Relaxed);
        }

        let mut call = Self { shared, stop, out, _mic: mic, _speaker: speaker, cam: None, cam_index, volume };
        if video {
            call.set_cam(true);
        }
        call.send_state();
        Ok(call)
    }

    pub fn set_mic(&self, on: bool) {
        self.shared.mic.store(on, Ordering::Relaxed);
        self.send_state();
    }

    pub fn set_cam(&mut self, on: bool) {
        if on && self.cam.is_none() {
            let (out, shared) = (self.out.clone(), self.shared.clone());
            let last = Mutex::new(Instant::now() - Duration::from_secs(1));
            self.cam = Some(camera::start(
                self.cam_index,
                move |f| {
                    // about ten pictures a second, 320 wide
                    let mut l = last.lock().unwrap();
                    if l.elapsed() < Duration::from_millis(100) {
                        return;
                    }
                    *l = Instant::now();
                    let Some(img) = image::RgbImage::from_raw(f.w, f.h, f.rgb) else { return };
                    let w = 320u32.min(f.w.max(1));
                    let h = (f.h as u64 * w as u64 / f.w.max(1) as u64) as u32;
                    let small = image::imageops::resize(&img, w, h.max(1), image::imageops::FilterType::Triangle);
                    let mut jpg = vec![b'V'];
                    if image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpg, 62).encode_image(&small).is_ok() && shared.cam.load(Ordering::Relaxed) {
                        let _ = out.try_send(jpg);
                    }
                    *shared.my_frame.lock().unwrap() = (small.width(), small.height(), small.into_raw());
                    shared.my_seq.fetch_add(1, Ordering::Relaxed);
                },
                |_| {},
            ));
        } else if !on {
            self.cam = None;
        }
        self.shared.cam.store(on, Ordering::Relaxed);
        self.send_state();
    }

    pub fn send_state(&self) {
        let _ = self.out.try_send(self.shared.state_packet());
    }
}

static QUEUE: Mutex<Option<Arc<Mutex<VecDeque<f32>>>>> = Mutex::new(None);

/// Puts the socket under the connection in non-blocking mode, so one thread can
/// send and receive without waiting on either.
fn set_nonblocking(ws: &mut tungstenite::WebSocket<MaybeTlsStream<std::net::TcpStream>>) {
    let tcp = match ws.get_mut() {
        MaybeTlsStream::Plain(s) => s,
        MaybeTlsStream::Rustls(s) => s.get_mut(),
        _ => return,
    };
    let _ = tcp.set_nodelay(true);
    let _ = tcp.set_nonblocking(true);
}

/// A full socket is not an error: the frame stays queued and goes out on the next flush.
fn soft(r: Result<(), tungstenite::Error>) -> bool {
    match r {
        Ok(()) => true,
        Err(tungstenite::Error::Io(e)) => e.kind() == std::io::ErrorKind::WouldBlock,
        Err(_) => false,
    }
}

/// The connection thread: sends what is queued and hands on what arrives.
fn run(req: tungstenite::http::Request<()>, rx: mpsc::Receiver<Vec<u8>>, shared: Arc<Shared>, stop: Arc<AtomicBool>) {
    let Ok((mut ws, _)) = tungstenite::connect(req) else {
        shared.broken.store(true, Ordering::Relaxed);
        return;
    };
    set_nonblocking(&mut ws);
    let queue = QUEUE.lock().unwrap().clone();
    let mut mix = Mixer::default();
    let mut last_in = Instant::now();
    let mut last_ping = Instant::now();
    loop {
        if stop.load(Ordering::Relaxed) {
            let _ = ws.close(None);
            let _ = ws.flush();
            break;
        }
        let mut sent = false;
        while let Ok(pkt) = rx.try_recv() {
            if !soft(ws.write(Message::Binary(pkt.into()))) {
                shared.broken.store(true, Ordering::Relaxed);
                return;
            }
            sent = true;
        }
        if last_ping.elapsed() > Duration::from_secs(5) {
            if !soft(ws.write(Message::Ping(Vec::new().into()))) {
                shared.broken.store(true, Ordering::Relaxed);
                return;
            }
            last_ping = Instant::now();
            sent = true;
        }
        if sent && !soft(ws.flush()) {
            shared.broken.store(true, Ordering::Relaxed);
            return;
        }
        let got = ws.read();
        let idle = matches!(&got, Err(tungstenite::Error::Io(e)) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut));
        match got {
            Ok(Message::Binary(b)) => {
                last_in = Instant::now();
                shared.here.store(true, Ordering::Relaxed);
                // in a server's channel every packet says who sent it
                let (tag, b) = if b.first() == Some(&b'M') && b.len() > 9 { (u64::from_le_bytes(b[1..9].try_into().unwrap_or_default()), &b[9..]) } else { (0, &b[..]) };
                handle(&shared, &queue, &mut mix, tag, b);
            }
            Ok(Message::Text(t)) => {
                last_in = Instant::now();
                let (word, who) = t.as_str().split_once(':').map(|(w, h)| (w, u64::from_str_radix(h, 16).unwrap_or(0))).unwrap_or((t.as_str(), 0));
                if word == "hello" {
                    // someone came in: tell them how we are
                    shared.here.store(true, Ordering::Relaxed);
                    let _ = soft(ws.write(Message::Binary(shared.state_packet().into())));
                    let _ = soft(ws.flush());
                } else if word == "bye" {
                    if who != 0 {
                        if let Ok(mut p) = shared.peers.lock() {
                            p.remove(&who);
                        }
                        mix.cursors.remove(&who);
                    } else {
                        shared.here.store(false, Ordering::Relaxed);
                        shared.left.store(true, Ordering::Relaxed);
                    }
                }
            }
            Ok(_) => last_in = Instant::now(),
            Err(tungstenite::Error::Io(e)) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => {}
            Err(_) => {
                shared.broken.store(true, Ordering::Relaxed);
                return;
            }
        }
        if last_in.elapsed() > Duration::from_secs(20) {
            shared.broken.store(true, Ordering::Relaxed);
            return;
        }
        if !sent && idle {
            std::thread::sleep(Duration::from_millis(3));
        }
    }
}

/// Puts several voices on top of each other in the one speaker queue: every
/// sender has its own write position, counted in samples since the call began.
#[derive(Default)]
struct Mixer {
    /// absolute position of the end of the queue
    end: usize,
    cursors: std::collections::HashMap<u64, usize>,
}

impl Mixer {
    fn add(&mut self, q: &mut VecDeque<f32>, tag: u64, samples: &[f32]) {
        let base = self.end.saturating_sub(q.len());
        let mut pos = self.cursors.get(&tag).copied().unwrap_or(base).max(base);
        // never more than a quarter second behind
        if pos - base > RATE / 4 {
            pos = base + RATE / 10;
        }
        for (i, s) in samples.iter().enumerate() {
            let at = pos - base + i;
            if at < q.len() {
                q[at] = (q[at] + s).clamp(-1.0, 1.0);
            } else {
                q.push_back(*s);
            }
        }
        self.cursors.insert(tag, pos + samples.len());
        self.end = base + q.len();
        // cutting the front moves the start, not the end
        if q.len() > RATE / 2 {
            let cut = q.len() - RATE / 10;
            q.drain(..cut);
        }
    }
}

fn handle(shared: &Shared, queue: &Option<Arc<Mutex<VecDeque<f32>>>>, mix: &mut Mixer, tag: u64, b: &[u8]) {
    match b.first() {
        Some(b'A') => {
            let mut sum = 0.0f32;
            let mut up = Vec::with_capacity((b.len() - 1) * 3);
            let mut prev = 0.0f32;
            for &c in &b[1..] {
                let x = mulaw_decode(c) as f32 / 32768.0;
                sum += x * x;
                for k in 1..=3 {
                    up.push(prev + (x - prev) * k as f32 / 3.0);
                }
                prev = x;
            }
            let rms = (sum / (b.len().max(2) - 1) as f32).sqrt();
            shared.their_level.store(rms.to_bits(), Ordering::Relaxed);
            if tag != 0 {
                if let Ok(mut p) = shared.peers.lock() {
                    let e = p.entry(tag).or_default();
                    e.level = rms;
                    if rms > 0.02 {
                        e.spoke = Some(Instant::now());
                    }
                }
            }
            if let Some(q) = queue {
                if let Ok(mut q) = q.lock() {
                    mix.add(&mut q, tag, &up);
                }
            }
        }
        Some(b'V') => {
            *shared.their_frame.lock().unwrap() = b[1..].to_vec();
            shared.their_seq.fetch_add(1, Ordering::Relaxed);
        }
        Some(b'S') if b.len() >= 3 => {
            shared.their_mic.store(b[1] != 0, Ordering::Relaxed);
            shared.their_cam.store(b[2] != 0, Ordering::Relaxed);
            if tag != 0 {
                if let Ok(mut p) = shared.peers.lock() {
                    let e = p.entry(tag).or_default();
                    e.mic = b[1] != 0;
                    e.cam = b[2] != 0;
                    e.account = String::from_utf8_lossy(&b[3..]).chars().take(64).collect();
                }
            }
        }
        _ => {}
    }
}

/// A long random room name.
pub fn new_room() -> String {
    use rand_core::RngCore;
    let mut b = [0u8; 16];
    rand_core::OsRng.fill_bytes(&mut b);
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn mulaw_encode(sample: i16) -> u8 {
    const BIAS: i32 = 0x84;
    const CLIP: i32 = 32635;
    let mut s = sample as i32;
    let sign = if s < 0 { 0x80 } else { 0 };
    if s < 0 {
        s = -s;
    }
    s = s.min(CLIP) + BIAS;
    let mut exp = 7;
    let mut mask = 0x4000;
    while exp > 0 && s & mask == 0 {
        exp -= 1;
        mask >>= 1;
    }
    let mant = (s >> (exp + 3)) & 0x0f;
    !(sign | (exp << 4) | mant) as u8
}

fn mulaw_decode(u: u8) -> i16 {
    let u = !u as i32;
    let sign = u & 0x80;
    let exp = (u >> 4) & 0x07;
    let mant = u & 0x0f;
    let s = (((mant << 3) + 0x84) << exp) - 0x84;
    (if sign != 0 { -s } else { s }) as i16
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two sides meet in one room on the real server. Needs SUBNET_TEST_TOKEN.
    #[test]
    #[ignore]
    fn two_sides_meet() {
        let Ok(token) = std::env::var("SUBNET_TEST_TOKEN") else { return };
        let room = new_room();
        let s = Settings::default();
        let a = Call::start(&token, &room, &s, false, 0).expect("a");
        std::thread::sleep(Duration::from_millis(800));
        let b = Call::start(&token, &room, &s, false, 0).expect("b");
        std::thread::sleep(Duration::from_millis(1500));
        let mut pkt = vec![b'A'];
        pkt.extend(std::iter::repeat_n(0x10u8, 320));
        for _ in 0..20 {
            let _ = b.out.try_send(pkt.clone());
            std::thread::sleep(Duration::from_millis(20));
        }
        std::thread::sleep(Duration::from_millis(1500));
        let (sa, sb) = (&a.shared, &b.shared);
        eprintln!("a here {} broken {} level {}", sa.here.load(Ordering::Relaxed), sa.broken.load(Ordering::Relaxed), level(&sa.their_level));
        eprintln!("b here {} broken {}", sb.here.load(Ordering::Relaxed), sb.broken.load(Ordering::Relaxed));
        std::thread::sleep(Duration::from_secs(25));
        eprintln!("after 25s: a broken {} b broken {}", sa.broken.load(Ordering::Relaxed), sb.broken.load(Ordering::Relaxed));
        assert!(sa.here.load(Ordering::Relaxed) && sb.here.load(Ordering::Relaxed));
        assert!(level(&sa.their_level) > 0.0);
        assert!(!sa.broken.load(Ordering::Relaxed) && !sb.broken.load(Ordering::Relaxed));
    }

    #[test]
    fn mulaw_round_trip_is_close() {
        for s in [-30000i16, -1000, -10, 0, 10, 1000, 30000] {
            let d = mulaw_decode(mulaw_encode(s));
            assert!((d as i32 - s as i32).abs() <= (s as i32).abs() / 16 + 16, "{s} -> {d}");
        }
    }
}
