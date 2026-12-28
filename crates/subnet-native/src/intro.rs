//! The logo of the startup animation, drawn fresh for every frame: the ring
//! appears behind the star while it flies, white hot at the tip and then violet.

use image::{imageops, RgbaImage};
use slint::{Image, Rgba8Pixel, SharedPixelBuffer};
use std::cell::RefCell;

// the star's way around the planet in the 360-pixel logo; ui/intro.slint flies the same one
const CENTER: (f32, f32) = (178.0, 180.0);
const WIDE: f32 = 177.0;
const FRONT: f32 = 31.4;
const BACK: f32 = 64.62;
const HOME: f32 = -41.91;

struct Layers {
    size: u32,
    /// The planet without the two cuts the ring makes, and the same as it looks before the flight.
    planet: RgbaImage,
    still: SharedPixelBuffer<Rgba8Pixel>,
    /// The pixels the ring, its glow or its cuts ever touch.
    touched: Vec<u32>,
    ring: RgbaImage,
    glow: RgbaImage,
    cut: RgbaImage,
    /// After how many degrees of flight the star passes each pixel.
    pass: Vec<f32>,
}

thread_local! {
    static LAYERS: RefCell<Option<Layers>> = const { RefCell::new(None) };
}

/// How far the star has flown (0 to 360 degrees) when it is next to this spot of the logo.
fn pass(x: f32, y: f32) -> f32 {
    let (dx, dy) = (x - CENTER.0, y - CENTER.1);
    let (u, v) = (dx * 0.93358 - dy * 0.35837, dx * 0.35837 + dy * 0.93358);
    let at = (v / if v > 0.0 { FRONT } else { BACK }).atan2(u / WIDE).to_degrees();
    (HOME - at).rem_euclid(360.0)
}

fn load(size: u32) -> Option<Layers> {
    let all = image::load_from_memory(include_bytes!("../ui/marks/intro-layers.png")).ok()?.to_rgba8();
    let n = all.width();
    let layer = |i: u32| imageops::resize(&imageops::crop_imm(&all, 0, n * i, n, n).to_image(), size, size, imageops::FilterType::Lanczos3);
    let ring = layer(1);
    let k = 360.0 / size as f32;
    let (planet, cut, glow) = (layer(0), layer(2), imageops::blur(&ring, size as f32 * 0.016));
    let mut still = SharedPixelBuffer::<Rgba8Pixel>::new(size, size);
    for (o, p) in still.make_mut_slice().iter_mut().zip(planet.pixels()) {
        let by = |c: u8| (c as u32 * p[3] as u32 / 255) as u8;
        *o = Rgba8Pixel::new(by(p[0]), by(p[1]), by(p[2]), p[3]);
    }
    let touched = (0..size * size).filter(|i| [&ring, &glow, &cut].iter().any(|l| l.as_raw()[*i as usize * 4 + 3] > 0)).collect();
    Some(Layers {
        size,
        planet,
        still,
        touched,
        glow,
        cut,
        pass: (0..size * size).map(|i| pass(((i % size) as f32 + 0.5) * k, ((i / size) as f32 + 0.5) * k)).collect(),
        ring,
    })
}

/// The ribbon of light behind the star as an SVG path: from angle `at` it reaches `len` degrees back
/// and gets thinner, with a pointed tip at its start. Only the part behind the planet, or only the part in front of it.
/// Its points sit at fixed angles, also where the two parts meet: points that move along with the star make the ends of the ring flicker.
pub fn trail(at: f32, len: f32, width: f32, back: bool) -> slint::SharedString {
    const STEP: f32 = 2.0;
    let spot = |angle: f32| {
        let (sin, cos) = angle.to_radians().sin_cos();
        let deep = if sin > 0.0 { FRONT } else { BACK } * sin;
        (CENTER.0 + WIDE * cos * 0.93358 + deep * 0.35837, CENTER.1 - WIDE * cos * 0.35837 + deep * 0.93358, sin)
    };
    let mut angles = vec![at];
    angles.extend(((at / STEP).floor() as i32 + 1..((at + len) / STEP).ceil() as i32).map(|i| i as f32 * STEP));
    angles.push(at + len);
    let mut out = String::new();
    let (mut left, mut right) = (Vec::new(), Vec::new());
    for (i, &angle) in angles.iter().enumerate() {
        let u = (angle - at) / len;
        let ((x, y, depth), (x0, y0, _), (x1, y1, _)) = (spot(angle), spot(angle - 1.0), spot(angle + 1.0));
        // the part behind reaches two degrees under the one in front, so no seam shows
        let here = if back { depth < 0.04 } else { depth > -1e-4 };
        if here {
            let (dx, dy) = (x1 - x0, y1 - y0);
            let h = width / 2.0 * (1.0 - u).powf(1.3) * (u / 0.12).min(1.0).sqrt() * (1.24 + 0.36 * depth) / dx.hypot(dy).max(0.001);
            left.push((x - dy * h, y + dx * h));
            right.push((x + dy * h, y - dx * h));
        }
        if left.len() > 1 && (!here || i == angles.len() - 1) {
            for (j, (x, y)) in left.iter().chain(right.iter().rev()).enumerate() {
                out += &format!("{}{x:.2} {y:.2}", if j == 0 { 'M' } else { 'L' });
            }
            out.push('Z');
        }
        if !here {
            left.clear();
            right.clear();
        }
    }
    out.into()
}

/// The logo without its star, after the star has flown `deg` degrees. Beyond 360 the rest of the glow cools down.
pub fn mark(deg: f32, size: i32) -> Image {
    let size = size.clamp(32, 1500) as u32;
    LAYERS.with(|l| {
        let mut l = l.borrow_mut();
        if l.as_ref().is_none_or(|l| l.size != size) {
            *l = load(size);
        }
        let Some(l) = l.as_ref() else { return Image::default() };
        let mut out = l.still.clone();
        let px_out = out.make_mut_slice();
        for &i in &l.touched {
            let i = i as usize;
            let at = i * 4;
            let (p, r, g) = (&l.planet.as_raw()[at..at + 4], &l.ring.as_raw()[at..at + 4], &l.glow.as_raw()[at..at + 4]);
            let behind = deg - l.pass[i];
            if behind < -4.0 {
                continue; // the star has not been here yet
            }
            let shown = |lead: f32| { let t = ((behind + lead) / 5.0).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) };
            // once the star is home, its light runs back along the whole ring and fades
            let after = (deg - 360.0).max(0.0);
            let wave = (-((l.pass[i] - 360.0 + after * 1.6) / 24.0).powi(2)).exp() * (1.0 - after / 240.0).max(0.0) * (after / 12.0).min(1.0);
            let (ring, hot) = (r[3] as f32 / 255.0 * shown(0.0), (-behind.max(0.0) / 26.0).exp().max(wave));
            let glow = g[3] as f32 / 255.0 * shown(0.0) * hot;
            let planet = p[3] as f32 / 255.0 * (1.0 - l.cut.as_raw()[at + 3] as f32 / 255.0 * shown(4.0));
            // planet over glow, ring over both; colors are premultiplied
            let mut px = [0.0f32; 4];
            let light = [214.0, 170.0, 255.0];
            for c in 0..3 {
                let under = p[c] as f32 * planet + light[c] * glow * (1.0 - planet);
                px[c] = (r[c] as f32 + (255.0 - r[c] as f32) * hot * 0.92) * ring + under * (1.0 - ring);
            }
            px[3] = 255.0 * (ring + (planet + glow * (1.0 - planet)) * (1.0 - ring));
            px_out[i] = Rgba8Pixel::new(px[0] as u8, px[1] as u8, px[2] as u8, px[3].min(255.0) as u8);
        }
        Image::from_rgba8_premultiplied(out)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_trail_has_two_halves() {
        assert!(trail(-200.0, 90.0, 5.0, false).starts_with('M') && trail(-200.0, 90.0, 5.0, true).ends_with('Z'));
        assert!(trail(-100.0, 60.0, 5.0, false).is_empty() && !trail(-100.0, 60.0, 5.0, true).contains("NaN"));
    }

    /// Wherever the star is, the part behind and the part in front share both their edge points at the end of the ring.
    #[test]
    fn the_halves_meet() {
        for step in 0..400 {
            let at = step as f32 * 0.37 - 24.0;
            let (behind, front) = (trail(at, 205.0, 21.0, true), trail(at, 205.0, 21.0, false));
            let points = |path: &str| path.split(['M', 'L', 'Z']).map(str::to_string).filter(|p| !p.is_empty()).collect::<std::collections::HashSet<_>>();
            assert!(points(&behind).intersection(&points(&front)).count() >= 2, "{at}");
        }
    }

    /// The ring grows from its left tip over the front to its right tip, and the finished logo has all of it.
    #[test]
    fn the_ring_follows_the_star() {
        let (left_tip, left, front, right, right_tip) = (pass(68.0, 181.0), pass(4.0, 235.0), pass(170.0, 215.0), pass(352.0, 125.0), pass(297.0, 107.0));
        assert!(60.0 < left_tip && left_tip < left && left < front && front < right && right < right_tip && right_tip < 360.0);
        let count = |deg: f32| mark(deg, 360).to_rgba8_premultiplied().unwrap().as_slice().iter().filter(|p| p.a > 128 && p.b as i32 - p.g as i32 > 70).count();
        assert_eq!(count(0.0), 0);
        assert!(count(230.0) > 500 && count(230.0) < count(600.0));
    }
}
