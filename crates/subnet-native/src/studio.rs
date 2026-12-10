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

pub const PRESETS: [&str; 4] = ["Orbit", "Puls", "Funkeln", "Herz"];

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

/// The four starting points from the old studio: Orbit, Puls, Funkeln, Herz.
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
