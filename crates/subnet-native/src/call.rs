//! Calls between two PCs. Voice and, when wanted, the camera picture travel
//! as small packets through a call room on the SUBNET server; only the two
//! sides know the room's name.
//!
//! Packets: 'W' + 20 ms of voice (24 kHz, mu-law, cleanly filtered: voice up to
//! about 11 kHz instead of the telephone's 8), before it 'X' + half a byte per sample
//! that makes it sixteen times finer (older versions leave that out), 'A' the same at 16 kHz from older
//! versions, 'V' + a JPEG of the camera, 'S' + two bytes (microphone on, camera on).

use crate::lang::tr;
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
    /// Screen pictures handed to the line and not yet written out.
    pub video_pending: AtomicU32,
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
    /// the screen share, while it runs: its stop switch
    screen: Option<Arc<AtomicBool>>,
}

impl Drop for Call {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(s) = &self.screen {
            s.store(true, Ordering::Relaxed);
        }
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
            let mut down = HalfBand::new();
            let tap: audio::Tap = Box::new(move |frame: &[f32]| {
                buf.extend_from_slice(frame);
                if buf.len() < 960 {
                    return;
                }
                let rms = (buf.iter().map(|s| s * s).sum::<f32>() / buf.len() as f32).sqrt();
                shared.my_level.store(rms.to_bits(), Ordering::Relaxed);
                // silence and a muted microphone are not sent
                if shared.mic.load(Ordering::Relaxed) && buf.iter().any(|s| s.abs() > 1e-4) {
                    // halved to 24 kHz behind a proper low-pass, so nothing folds back as hiss
                    let mut pkt = Vec::with_capacity(481);
                    pkt.push(b'W');
                    let mut fine = vec![b'X'];
                    for (i, s) in buf.iter().enumerate() {
                        let x = down.push(*s);
                        if i % 2 == 1 {
                            let s = (x.clamp(-1.0, 1.0) * 32767.0) as i16;
                            let code = mulaw_encode(s);
                            let rest = fine_encode(s, code);
                            if pkt.len() % 2 == 1 { fine.push(rest << 4) } else if let Some(b) = fine.last_mut() { *b |= rest }
                            pkt.push(code);
                        }
                    }
                    // one without the other would not fit together
                    if out.try_send(fine).is_ok() {
                        let _ = out.try_send(pkt);
                    }
                }
                buf.clear();
            });
            audio::MicTest::open(s.input_device.as_deref(), None, s, false, Some(tap)).ok()
        };
        if mic.is_none() {
            shared.mic.store(false, Ordering::Relaxed);
        }

        let mut call = Self { shared, stop, out, _mic: mic, _speaker: speaker, cam: None, cam_index, volume, screen: None };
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

    /// Shares the screen in place of the camera: `width` pixels wide, at most `fps`
    /// pictures a second. A picture only goes out when the line has room for it,
    /// so a slow line drops pictures instead of falling behind.
    pub fn set_screen(&mut self, on: bool, width: u32, fps: u32) -> Result<(), String> {
        if let Some(s) = self.screen.take() {
            s.store(true, Ordering::Relaxed);
        }
        if !on {
            self.shared.cam.store(self.cam.is_some(), Ordering::Relaxed);
            self.send_state();
            return Ok(());
        }
        if !screen::available() {
            return Err(tr("Bildschirm übertragen geht bisher nur unter Windows.").into());
        }
        self.cam = None;
        let stop = Arc::new(AtomicBool::new(false));
        self.screen = Some(stop.clone());
        let (out, shared) = (self.out.clone(), self.shared.clone());
        let gap = Duration::from_micros(1_000_000 / fps.clamp(1, 60) as u64);
        std::thread::spawn(move || {
            let mut next = Instant::now();
            while !stop.load(Ordering::Relaxed) {
                next += gap;
                // the line is still busy with the last picture: skip this one, so it never lags behind
                if shared.video_pending.load(Ordering::Relaxed) >= 2 {
                    let now = Instant::now();
                    if next > now { std::thread::sleep(next - now); } else { next = now; }
                    continue;
                }
                if let Some((w, h, rgb)) = screen::grab(width) {
                    if let Some(img) = image::RgbImage::from_raw(w, h, rgb) {
                        let mut jpg = vec![b'V'];
                        if image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpg, 72).encode_image(&img).is_ok() {
                            if out.try_send(jpg).is_ok() {
                                shared.video_pending.fetch_add(1, Ordering::Relaxed);
                            }
                        }
                        // the small preview of what you share
                        let pw = 320u32.min(w);
                        let ph = (h as u64 * pw as u64 / w.max(1) as u64).max(1) as u32;
                        let small = image::imageops::resize(&img, pw, ph, image::imageops::FilterType::Triangle);
                        *shared.my_frame.lock().unwrap() = (small.width(), small.height(), small.into_raw());
                        shared.my_seq.fetch_add(1, Ordering::Relaxed);
                    }
                }
                let now = Instant::now();
                if next > now {
                    std::thread::sleep(next - now);
                } else {
                    next = now;
                }
            }
        });
        self.shared.cam.store(true, Ordering::Relaxed);
        self.send_state();
        Ok(())
    }

    pub fn sharing(&self) -> bool {
        self.screen.is_some()
    }
}

/// Pictures of the whole main screen.
mod screen {
    #[cfg(windows)]
    pub fn available() -> bool {
        true
    }
    #[cfg(not(windows))]
    pub fn available() -> bool {
        false
    }

    /// The main screen as RGB, scaled to `width` pixels (never wider than the screen).
    #[cfg(windows)]
    pub fn grab(width: u32) -> Option<(u32, u32, Vec<u8>)> {
        use windows::Win32::Graphics::Gdi::*;
        use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN};
        unsafe {
            let (sw, sh) = (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN));
            if sw <= 0 || sh <= 0 {
                return None;
            }
            let w = (width as i32).clamp(160, sw);
            let h = ((sh as i64 * w as i64) / sw as i64) as i32 & !1;
            let screen = GetDC(None);
            let mem = CreateCompatibleDC(Some(screen));
            let bmp = CreateCompatibleBitmap(screen, w, h);
            let old = SelectObject(mem, bmp.into());
            // the graphics card scales it down, which is fast and smooth
            SetStretchBltMode(mem, HALFTONE);
            let ok = StretchBlt(mem, 0, 0, w, h, Some(screen), 0, 0, sw, sh, SRCCOPY | CAPTUREBLT).as_bool();
            let mut info = BITMAPINFO::default();
            info.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
            info.bmiHeader.biWidth = w;
            info.bmiHeader.biHeight = -h;
            info.bmiHeader.biPlanes = 1;
            info.bmiHeader.biBitCount = 32;
            let mut bgra = vec![0u8; (w * h * 4) as usize];
            let rows = if ok { GetDIBits(mem, bmp, 0, h as u32, Some(bgra.as_mut_ptr() as *mut _), &mut info, DIB_RGB_COLORS) } else { 0 };
            SelectObject(mem, old);
            let _ = DeleteObject(bmp.into());
            let _ = DeleteDC(mem);
            ReleaseDC(None, screen);
            if rows == 0 {
                return None;
            }
            let mut rgb = Vec::with_capacity((w * h * 3) as usize);
            for p in bgra.chunks_exact(4) {
                rgb.extend_from_slice(&[p[2], p[1], p[0]]);
            }
            Some((w as u32, h as u32, rgb))
        }
    }
    #[cfg(not(windows))]
    pub fn grab(_width: u32) -> Option<(u32, u32, Vec<u8>)> {
        None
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
            let video = pkt.first() == Some(&b'V');
            let ok = soft(ws.write(Message::Binary(pkt.into())));
            if video {
                let _ = shared.video_pending.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| Some(n.saturating_sub(1)));
            }
            if !ok {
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
    /// each sender's filter for doubling 24 kHz back to 48
    ups: std::collections::HashMap<u64, HalfBand>,
    /// each sender's fine half bytes for the voice packet that follows
    fine: std::collections::HashMap<u64, Vec<u8>>,
}

/// A windowed-sinc low-pass at 48 kHz that lets voice through up to about
/// 10.5 kHz: before halving the rate it keeps high tones from folding back,
/// after doubling it smooths the steps away.
struct HalfBand {
    taps: [f32; 31],
    hist: [f32; 31],
    at: usize,
}

impl HalfBand {
    fn new() -> Self {
        use std::f32::consts::PI;
        let n = 31usize;
        let fc = 10_500.0 / RATE as f32;
        let mut taps = [0.0f32; 31];
        for (i, t) in taps.iter_mut().enumerate() {
            let m = i as f32 - (n - 1) as f32 / 2.0;
            let sinc = if m == 0.0 { 2.0 * fc } else { (2.0 * PI * fc * m).sin() / (PI * m) };
            let w = 0.42 - 0.5 * (2.0 * PI * i as f32 / (n - 1) as f32).cos() + 0.08 * (4.0 * PI * i as f32 / (n - 1) as f32).cos();
            *t = sinc * w;
        }
        let sum: f32 = taps.iter().sum();
        taps.iter_mut().for_each(|t| *t /= sum);
        Self { taps, hist: [0.0; 31], at: 0 }
    }

    fn push(&mut self, x: f32) -> f32 {
        self.hist[self.at] = x;
        self.at = (self.at + 1) % 31;
        let mut y = 0.0;
        for (k, t) in self.taps.iter().enumerate() {
            y += t * self.hist[(self.at + k) % 31];
        }
        y
    }
}

impl Default for HalfBand {
    fn default() -> Self {
        Self::new()
    }
}

/// How much is kept ahead of the speaker: 60 ms.
const CUSHION: usize = RATE * 60 / 1000;

impl Mixer {
    fn add(&mut self, q: &mut VecDeque<f32>, tag: u64, samples: &[f32]) {
        // nothing left to play: start with a short cushion, so packets that come unevenly
        // over the net do not tear holes into the voice
        if q.is_empty() {
            q.extend(std::iter::repeat_n(0.0, CUSHION));
            self.end += CUSHION;
        }
        let base = self.end.saturating_sub(q.len());
        let mut pos = match self.cursors.get(&tag) {
            Some(p) if *p > base => *p,
            _ => base + CUSHION.min(q.len()),
        };
        // never more than a quarter second behind
        if pos - base > RATE / 4 {
            pos = base + RATE / 10;
        }
        for (i, s) in samples.iter().enumerate() {
            let at = pos - base + i;
            if at < q.len() {
                // the speaker bends what gets too loud together
                q[at] += s;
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
        Some(b'X') if b.len() <= 1024 => {
            mix.fine.insert(tag, b[1..].to_vec());
        }
        Some(b'W') => {
            let fine = mix.fine.remove(&tag).filter(|f| f.len() == (b.len() - 1).div_ceil(2));
            let mut sum = 0.0f32;
            let mut up = Vec::with_capacity((b.len() - 1) * 2);
            let f = mix.ups.entry(tag).or_default();
            for (i, &c) in b[1..].iter().enumerate() {
                let x = match &fine {
                    Some(f) => fine_decode(c, if i % 2 == 0 { f[i / 2] >> 4 } else { f[i / 2] & 15 }),
                    None => mulaw_decode(c) as f32,
                } / 32768.0;
                sum += x * x;
                // doubled: every other sample a zero, the filter fills it in
                up.push(f.push(x * 2.0));
                up.push(f.push(0.0));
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

/// How wide the range is that shares one mu-law code.
fn mulaw_step(code: u8) -> f32 {
    (8i32 << ((!code >> 4) & 7)) as f32
}

/// Where in the range of its code a sample lies, in sixteenths.
fn fine_encode(s: i16, code: u8) -> u8 {
    let off = (s as f32).abs() - (mulaw_decode(code) as f32).abs();
    ((off / mulaw_step(code) + 0.5) * 16.0).clamp(0.0, 15.0) as u8
}

fn fine_decode(code: u8, rest: u8) -> f32 {
    let size = (mulaw_decode(code) as f32).abs() + ((rest as f32 + 0.5) / 16.0 - 0.5) * mulaw_step(code);
    // code bit 7 is the inverted sign
    if code & 0x80 == 0 { -size } else { size }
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
    fn voice_filter_keeps_voice_and_cuts_hiss() {
        let gain = |hz: f32| {
            let mut f = HalfBand::new();
            let mut peak = 0.0f32;
            for i in 0..4800 {
                let y = f.push((2.0 * std::f32::consts::PI * hz * i as f32 / RATE as f32).sin());
                if i > 200 {
                    peak = peak.max(y.abs());
                }
            }
            peak
        };
        assert!(gain(1000.0) > 0.95, "{}", gain(1000.0));
        assert!(gain(18_000.0) < 0.05, "{}", gain(18_000.0));
    }

    #[test]
    fn uneven_packets_leave_no_holes() {
        let (mut mix, mut q, mut heard) = (Mixer::default(), VecDeque::new(), Vec::new());
        // 20 ms packets, but they arrive up to 40 ms late, several at once
        let arrive = [0usize, 1, 4, 4, 4, 5, 8, 8, 8, 9, 10, 11];
        for t in 0..14 {
            for _ in arrive.iter().filter(|a| **a == t) {
                mix.add(&mut q, 7, &[0.5; 960]);
            }
            for _ in 0..960 {
                heard.push(q.pop_front().unwrap_or(0.0));
            }
        }
        let first = heard.iter().position(|s| *s > 0.0).unwrap();
        let last = heard.iter().rposition(|s| *s > 0.0).unwrap();
        assert_eq!(first, CUSHION);
        assert!(heard[first..last].iter().all(|s| *s == 0.5));
    }

    #[test]
    fn the_fine_half_makes_the_voice_sixteen_times_cleaner() {
        let noise = |fine: bool| {
            let (mut err, mut sig) = (0.0f64, 0.0f64);
            for i in 0..4800 {
                let s = ((i as f32 * 0.031).sin() * 9000.0) as i16;
                let c = mulaw_encode(s);
                let d = if fine { fine_decode(c, fine_encode(s, c)) } else { mulaw_decode(c) as f32 };
                err += (d as f64 - s as f64).powi(2);
                sig += (s as f64).powi(2);
            }
            10.0 * (sig / err).log10()
        };
        assert!(noise(true) > noise(false) + 20.0, "{} {}", noise(true), noise(false));
        for s in [-32000i16, -500, -1, 0, 1, 77, 32000] {
            let c = mulaw_encode(s);
            assert!((fine_decode(c, fine_encode(s, c)) - s as f32).abs() <= (s as f32).abs() / 256.0 + 1.0, "{s}");
        }
    }

    #[test]
    fn mulaw_round_trip_is_close() {
        for s in [-30000i16, -1000, -10, 0, 10, 1000, 30000] {
            let d = mulaw_decode(mulaw_encode(s));
            assert!((d as i32 - s as i32).abs() <= (s as i32).abs() / 16 + 16, "{s} -> {d}");
        }
    }
}
