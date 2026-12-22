//! Status-Studio: draw your own status dot on a 16×16 grid, still or animated
//! with up to 60 frames. Pixels are `#rrggbbaa` packed into a u32 (0 = empty).

use slint::{Color, Image, Rgba8Pixel, SharedPixelBuffer};
use subnet_core::userdata::{Bubble, StatusDesign};

pub const N: usize = 16;
pub const CELLS: usize = N * N;
pub const FRAMES_MAX: usize = 60;

pub const PALETTE: [&str; 14] = [
    "#ffffff", "#efeaff", "#9d95b9", "#4a4363", "#7c4dff", "#b44cf2", "#ff5fa2", "#ff4d6d", "#ff8a5c", "#ffc24d", "#3ddc97", "#2ec4d6", "#5b8cff", "#1b1530",
];

/// Ready-made looks for the hover bubble: name, background, text, glow.
pub const BUBBLES: [(&str, &str, &str, &str); 5] = [
    ("Nacht", "#1b1530", "#ffffff", "#7c4dff"),
    ("Neon", "#0b0f1f", "#7ef0ff", "#2ec4d6"),
    ("Bonbon", "#ff5fa2", "#ffffff", "#ffd1e6"),
    ("Glut", "#2a1208", "#ffc24d", "#ff8a5c"),
    ("Wald", "#0d2219", "#c8ffe4", "#3ddc97"),
];

pub const PRESETS: [&str; 9] = ["Orbit", "Puls", "Funkeln", "Herz", "Katze", "Lagerfeuer", "Radar", "Disco", "Finsternis"];

pub fn blank() -> Vec<u32> {
    vec![0; CELLS]
}

pub fn in_circle(i: usize) -> bool {
    let x = (i % N) as f32 + 0.5 - N as f32 / 2.0;
    let y = (i / N) as f32 + 0.5 - N as f32 / 2.0;
    x.hypot(y) <= N as f32 / 2.0
}

pub fn pack(r: u8, g: u8, b: u8, a: u8) -> u32 {
    (r as u32) << 24 | (g as u32) << 16 | (b as u32) << 8 | a as u32
}

pub fn hex_to_pixel(hex: &str, a: u8) -> u32 {
    let h = hex.trim_start_matches('#');
    let v = |i: usize| u8::from_str_radix(h.get(i..i + 2).unwrap_or("00"), 16).unwrap_or(0);
    pack(v(0), v(2), v(4), a)
}

pub fn pixel_to_color(p: u32) -> Color {
    Color::from_argb_u8((p & 0xff) as u8, (p >> 24) as u8, (p >> 16 & 0xff) as u8, (p >> 8 & 0xff) as u8)
}

pub fn pixel_to_hex(p: u32) -> String {
    format!("#{:02x}{:02x}{:02x}", p >> 24, p >> 16 & 0xff, p >> 8 & 0xff)
}

/// Renders one frame as a 16×16 picture, clipped to the circle.
pub fn frame_image(frame: &[u32]) -> Image {
    let mut buf = SharedPixelBuffer::<Rgba8Pixel>::new(N as u32, N as u32);
    for (i, px) in buf.make_mut_slice().iter_mut().enumerate() {
        let p = if in_circle(i) { frame.get(i).copied().unwrap_or(0) } else { 0 };
        *px = Rgba8Pixel { r: (p >> 24) as u8, g: (p >> 16 & 0xff) as u8, b: (p >> 8 & 0xff) as u8, a: (p & 0xff) as u8 };
    }
    Image::from_rgba8(buf)
}

pub fn clip(frame: &[u32]) -> Vec<u32> {
    frame.iter().enumerate().map(|(i, p)| if in_circle(i) { *p } else { 0 }).collect()
}

/// Flood fill inside the circle, like a paint bucket.
pub fn fill(frame: &mut [u32], start: usize, value: u32) {
    let target = frame[start];
    if target == value {
        return;
    }
    let mut stack = vec![start];
    while let Some(i) = stack.pop() {
        if frame[i] != target || !in_circle(i) {
            continue;
        }
        frame[i] = value;
        let x = i % N;
        if x > 0 {
            stack.push(i - 1);
        }
        if x < N - 1 {
            stack.push(i + 1);
        }
        if i >= N {
            stack.push(i - N);
        }
        if i < CELLS - N {
            stack.push(i + N);
        }
    }
}

/// Draws with a soft edge so tiny shapes still look round.
fn disc(f: &mut [u32], cx: f32, cy: f32, r: f32, hex: &str, alpha: f32) {
    for y in 0..N {
        for x in 0..N {
            let d = (x as f32 + 0.5 - cx).hypot(y as f32 + 0.5 - cy);
            let cover = (r - d + 0.5).clamp(0.0, 1.0);
            if cover > 0.05 {
                f[y * N + x] = hex_to_pixel(hex, (255.0 * cover * alpha).round() as u8);
            }
        }
    }
}

fn ring(f: &mut [u32], cx: f32, cy: f32, r: f32, w: f32, hex: &str, alpha: f32) {
    for y in 0..N {
        for x in 0..N {
            let d = ((x as f32 + 0.5 - cx).hypot(y as f32 + 0.5 - cy) - r).abs();
            let cover = (w / 2.0 - d + 0.5).clamp(0.0, 1.0);
            if cover > 0.05 && f[y * N + x] == 0 {
                f[y * N + x] = hex_to_pixel(hex, (255.0 * cover * alpha).round() as u8);
            }
        }
    }
}

/// The starting points, by the names in PRESETS.
pub fn preset(name: &str) -> (u32, Vec<Vec<u32>>) {
    use std::f32::consts::PI;
    match name {
        "Puls" => (
            12,
            (0..16)
                .map(|i| {
                    let mut f = blank();
                    let p = i as f32 / 16.0;
                    disc(&mut f, 8.0, 8.0, 3.8, "#3ddc97", 1.0);
                    ring(&mut f, 8.0, 8.0, 4.5 + p * 3.3, 1.6, "#3ddc97", 1.0 - p);
                    f
                })
                .collect(),
        ),
        "Funkeln" => (
            10,
            (0..12)
                .map(|i| {
                    let mut f = blank();
                    let s = 0.55 + 0.45 * (i as f32 / 12.0 * PI * 2.0).sin();
                    for y in 0..N {
                        for x in 0..N {
                            let v = (x as f32 + 0.5 - 8.0).abs().sqrt() + (y as f32 + 0.5 - 8.0).abs().sqrt();
                            if v < 2.9 * s + 0.4 {
                                f[y * N + x] = hex_to_pixel(if v < 1.6 * s { "#ffffff" } else { "#ffc24d" }, 255);
                            }
                        }
                    }
                    f
                })
                .collect(),
        ),
        "Herz" => (
            8,
            (0..8)
                .map(|i| {
                    let mut f = blank();
                    let s = if i < 2 { 1.12 } else if i < 4 { 1.0 } else if i < 5 { 1.06 } else { 1.0 };
                    for y in 0..N {
                        for x in 0..N {
                            let px = (x as f32 + 0.5 - 8.0) / 6.2 / s;
                            let py = -(y as f32 + 0.5 - 8.6) / 6.2 / s;
                            let v = (px * px + py * py - 0.5).powi(3) - px * px * py.powi(3) * 1.1;
                            if v <= 0.0 {
                                f[y * N + x] = hex_to_pixel("#ff5fa2", 255);
                            }
                        }
                    }
                    f
                })
                .collect(),
        ),
        "Katze" => (
            10,
            (0..30)
                .map(|i| {
                    let mut f = blank();
                    let dark = hex_to_pixel("#2b2140", 255);
                    // ears: two triangles, the left one twitches
                    let twitch = usize::from(i == 20 || i == 22);
                    for y in 1..6usize {
                        for x in 0..y {
                            f[y * N + 2 + twitch + x.min(4)] = hex_to_pixel("#ffb066", 255);
                            f[y * N + 13 - x.min(4)] = hex_to_pixel("#ffb066", 255);
                        }
                    }
                    disc(&mut f, 8.0, 9.0, 5.9, "#ffb066", 1.0);
                    disc(&mut f, 8.0, 11.6, 2.3, "#fff1de", 1.0);
                    // stripes, nose and eyes that blink
                    for (x, y) in [(7, 3), (8, 3), (7, 4), (8, 4)] {
                        f[y * N + x] = hex_to_pixel("#e5823a", 255);
                    }
                    for x in [7, 8] {
                        f[11 * N + x] = hex_to_pixel("#ff5fa2", 255);
                    }
                    let shut = (10..12).contains(&i) || (14..16).contains(&i);
                    for x in [4, 5, 10, 11] {
                        f[9 * N + x] = dark;
                        if !shut {
                            f[8 * N + x] = if x == 4 || x == 10 { hex_to_pixel("#ffffff", 255) } else { dark };
                        }
                    }
                    f
                })
                .collect(),
        ),
        "Lagerfeuer" => (
            12,
            (0..20)
                .map(|i| {
                    let mut f = blank();
                    let t = i as f32 / 20.0 * PI * 2.0;
                    disc(&mut f, 8.0, 8.0, 7.9, "#1a1030", 1.0);
                    for y in 1..13usize {
                        for x in 0..N {
                            // a flame that gets thin towards the top and sways there
                            let up = (12.0 - y as f32) / 11.0;
                            let sway = (t + up * 4.0).sin() * 1.6 * up + (t * 2.0 + up * 7.0).sin() * 0.7 * up;
                            let d = (x as f32 + 0.5 - 8.0 - sway).abs() / (4.6 * (1.0 - up).powf(0.62) + 0.25);
                            let hex = if d < 0.32 { "#fff3b0" } else if d < 0.62 { "#ffc24d" } else if d < 1.0 { "#ff6a3d" } else { continue };
                            f[y * N + x] = hex_to_pixel(hex, 255);
                        }
                    }
                    for x in 3..13usize {
                        f[13 * N + x] = hex_to_pixel(if x % 3 == 0 { "#5d3420" } else { "#8a5230" }, 255);
                    }
                    // one spark flies off
                    let s = i % 10;
                    let (sx, sy) = (if i < 10 { 4 } else { 11 }, 10 - s);
                    if s > 3 {
                        f[sy * N + sx] = hex_to_pixel("#ffc24d", 255 - s as u8 * 20);
                    }
                    f
                })
                .collect(),
        ),
        "Radar" => (
            15,
            (0..30)
                .map(|i| {
                    let mut f = blank();
                    let at = i as f32 / 30.0 * PI * 2.0;
                    for y in 0..N {
                        for x in 0..N {
                            let (dx, dy) = (x as f32 + 0.5 - 8.0, y as f32 + 0.5 - 8.0);
                            let r = dx.hypot(dy);
                            if r > 8.0 {
                                continue;
                            }
                            // the beam and its tail over a dark screen with rings
                            let behind = (at - dy.atan2(dx)).rem_euclid(PI * 2.0) / (PI * 2.0);
                            let glow = (1.0 - behind * 2.2).max(0.0).powi(2);
                            let line = if (r - 7.3).abs() < 0.6 { 0.55 } else if (r - 3.9).abs() < 0.45 { 0.3 } else { 0.0 };
                            let v = (glow * 0.9 + line).min(1.0);
                            f[y * N + x] = pack((8.0 + 90.0 * glow) as u8, (34.0 + 205.0 * v) as u8, (30.0 + 110.0 * v) as u8, 255);
                        }
                    }
                    // two finds that light up when the beam passes
                    for (x, y) in [(11usize, 5usize), (5, 11)] {
                        let a = (y as f32 + 0.5 - 8.0).atan2(x as f32 + 0.5 - 8.0);
                        let since = (at - a).rem_euclid(PI * 2.0) / (PI * 2.0);
                        if since < 0.6 {
                            let v = 1.0 - since / 0.6;
                            f[y * N + x] = pack((60.0 + 195.0 * v) as u8, 255, (120.0 + 120.0 * v) as u8, 255);
                        }
                    }
                    f
                })
                .collect(),
        ),
        "Disco" => (
            8,
            (0..24)
                .map(|i| {
                    const C: [&str; 6] = ["#ff5fa2", "#7c4dff", "#2ec4d6", "#ffc24d", "#3ddc97", "#5b8cff"];
                    let mut f = blank();
                    for y in 0..N {
                        for x in 0..N {
                            let (dx, dy) = ((x as f32 + 0.5 - 8.0) / 8.0, (y as f32 + 0.5 - 8.0) / 8.0);
                            if dx.hypot(dy) > 1.0 {
                                continue;
                            }
                            // tiles bent around a ball that turns: narrower towards the rim
                            let row = (dy.asin() / PI * 7.0 + 8.0) as usize;
                            let wide = (1.0 - dy * dy).sqrt().max(0.05);
                            let turn = i as f32 / 24.0 * 6.0;
                            let col = ((dx / wide).clamp(-1.0, 1.0).asin() / PI * 6.0 + 12.0 + turn) as usize;
                            let tile = (col * 7 + row * 5) % 6;
                            let shine = (1.0 - (dx + 0.35).hypot(dy + 0.4)).clamp(0.0, 1.0);
                            let blink = (col * 3 + row * 2 + i / 2) % 7 == 0;
                            let p = hex_to_pixel(C[tile], 255);
                            let mix = |s: u32| {
                                let v = (p >> s & 0xff) as f32 * (0.45 + 0.6 * shine);
                                if blink { 235 } else { (v + 70.0 * shine * shine).min(255.0) as u8 }
                            };
                            f[y * N + x] = pack(mix(24), mix(16), mix(8), 255);
                        }
                    }
                    f
                })
                .collect(),
        ),
        "Finsternis" => (
            12,
            (0..36)
                .map(|i| {
                    let mut f = blank();
                    // the moon slides over the sun, rests, and slides off again
                    let p = (i as f32 / 36.0 * PI * 2.0).cos();
                    let away = p.abs().powf(0.7) * p.signum() * 11.0;
                    let full = (1.0 - away.abs() / 3.0).max(0.0);
                    disc(&mut f, 8.0, 8.0, 7.9, "#140d28", 1.0);
                    for y in 0..N {
                        for x in 0..N {
                            let r = (x as f32 + 0.5 - 8.0).hypot(y as f32 + 0.5 - 8.0);
                            if r <= 7.9 && r > 4.6 {
                                let v = (1.0 - (r - 4.6) / 3.3) * (0.35 + 0.65 * full);
                                f[y * N + x] = pack((20.0 + 235.0 * v) as u8, (13.0 + 160.0 * v) as u8, (40.0 + 50.0 * v) as u8, 255);
                            }
                        }
                    }
                    disc(&mut f, 8.0, 8.0, 4.9, "#ffc24d", 1.0);
                    disc(&mut f, 7.4, 7.4, 2.6, "#fff0b8", 1.0);
                    disc(&mut f, 8.0 + away, 8.0 - away * 0.15, 4.7, "#1d1338", 1.0);
                    f
                })
                .collect(),
        ),
        _ => (
            16,
            (0..24)
                .map(|i| {
                    let mut f = blank();
                    disc(&mut f, 8.0, 8.0, 4.4, "#7c4dff", 1.0);
                    for t in (0..=4).rev() {
                        let a = (i as f32 - t as f32 * 0.9) / 24.0 * PI * 2.0;
                        let hex = if t > 0 { "#b44cf2" } else { "#ffe9fb" };
                        disc(&mut f, 8.0 + a.cos() * 5.6, 8.0 + a.sin() * 5.6, 2.0 - t as f32 * 0.25, hex, 1.0 - t as f32 * 0.2);
                    }
                    f
                })
                .collect(),
        ),
    }
}

/// The design being edited, plus the editor's own state.
pub struct Studio {
    pub fps: u32,
    pub frames: Vec<Vec<u32>>,
    pub name: String,
    pub bubble: Bubble,
    pub current: usize,
    pub tool: String,
    pub color: String,
    pub onion: bool,
    pub playing: bool,
    /// Frame shown in the animated preview.
    pub tick: usize,
}

impl Studio {
    pub fn from(design: Option<&StatusDesign>) -> Self {
        let d = design.cloned().filter(|d| !d.frames.is_empty());
        Self {
            fps: d.as_ref().map(|d| d.fps.clamp(1, 30)).unwrap_or(12),
            frames: d.as_ref().map(|d| d.frames.clone()).unwrap_or_else(|| vec![blank()]),
            name: d.as_ref().map(|d| d.name.clone()).unwrap_or_default(),
            bubble: d.map(|d| d.bubble).unwrap_or(Bubble { bg: "#1b1530".into(), fg: "#ffffff".into(), accent: "#7c4dff".into() }),
            current: 0,
            tool: "pen".into(),
            color: "#7c4dff".into(),
            onion: true,
            playing: true,
            tick: 0,
        }
    }

    pub fn frame(&self) -> &Vec<u32> {
        &self.frames[self.current.min(self.frames.len() - 1)]
    }

    /// Applies the current tool to one cell. Returns true if the picture changed.
    pub fn paint(&mut self, idx: usize, drag: bool) -> bool {
        if idx >= CELLS || !in_circle(idx) {
            return false;
        }
        let cur = self.current.min(self.frames.len() - 1);
        match self.tool.as_str() {
            "picker" => {
                if !drag {
                    let p = self.frames[cur][idx];
                    if p != 0 {
                        self.color = pixel_to_hex(p);
                    }
                    self.tool = "pen".into();
                }
                false
            }
            "fill" => {
                if drag {
                    return false;
                }
                let v = hex_to_pixel(&self.color, 255);
                fill(&mut self.frames[cur], idx, v);
                true
            }
            t => {
                let v = if t == "eraser" { 0 } else { hex_to_pixel(&self.color, 255) };
                if self.frames[cur][idx] == v {
                    return false;
                }
                self.frames[cur][idx] = v;
                true
            }
        }
    }

    pub fn add_frame(&mut self, copy: bool) {
        if self.frames.len() >= FRAMES_MAX {
            return;
        }
        let f = if copy { self.frame().clone() } else { blank() };
        self.frames.insert(self.current + 1, f);
        self.current += 1;
    }

    pub fn remove_frame(&mut self) {
        if self.frames.len() <= 1 {
            self.frames[0] = blank();
            return;
        }
        self.frames.remove(self.current);
        self.current = self.current.saturating_sub(1);
    }

    pub fn move_frame(&mut self, dir: i32) {
        let to = self.current as i32 + dir;
        if to < 0 || to as usize >= self.frames.len() {
            return;
        }
        self.frames.swap(self.current, to as usize);
        self.current = to as usize;
    }

    pub fn design(&self) -> StatusDesign {
        StatusDesign { fps: self.fps, frames: self.frames.iter().map(|f| clip(f)).collect(), name: self.name.trim().to_string(), bubble: self.bubble.clone() }
    }
}
