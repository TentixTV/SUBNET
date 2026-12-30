//! The Fiber logo: a folded ribbon in the shape of an F. Its arms wave like a flag, and in every loop
//! a light climbs up the tail, runs through the folds and leaves over both arms.

use image::{imageops, RgbaImage};
use slint::{Image, Rgba8Pixel, SharedPixelBuffer};
use std::{cell::RefCell, collections::HashMap, f32::consts::TAU};

// the picture shows this square of the original drawing; all places below are measured in the drawing
const LEFT: f32 = 136.0;
const TOP: f32 = 131.0;
const WIDE: f32 = 1080.0;
/// How far the ribbon moves at most.
const REACH: f32 = 40.0;

struct Layer {
    /// The logo at twice the size, premultiplied.
    pic: RgbaImage,
    /// The samples the ribbon can ever reach.
    touched: Vec<u32>,
}

thread_local! {
    static LAYERS: RefCell<HashMap<u32, Layer>> = RefCell::new(HashMap::new());
    /// The finished steps of the full movement, by size and step.
    static SEEN: RefCell<HashMap<(i32, i32), Image>> = RefCell::new(HashMap::new());
}

fn load(size: u32) -> Option<Layer> {
    let mut all = image::load_from_memory(include_bytes!("../ui/marks/fiber.png")).ok()?.to_rgba8();
    for p in all.pixels_mut() {
        let a = p[3] as u32;
        for c in 0..3 {
            p[c] = (p[c] as u32 * a / 255) as u8;
        }
    }
    let m = size * 2;
    let pic = imageops::resize(&all, m, m, imageops::FilterType::Lanczos3);
    let r = (REACH / WIDE * m as f32).ceil() as i32 + 1;
    let seen = |x: i32, y: i32| x >= 0 && y >= 0 && x < m as i32 && y < m as i32 && pic.get_pixel(x as u32, y as u32)[3] > 0;
    let touched = (0..m * m)
        .filter(|i| {
            let (x, y) = ((i % m) as i32, (i / m) as i32);
            (-r..=r).any(|d| seen(x, y + d) || seen(x + d, y))
        })
        .collect();
    Some(Layer { pic, touched })
}

fn smooth(v: f32) -> f32 {
    let v = v.clamp(0.0, 1.0);
    v * v * (3.0 - 2.0 * v)
}

/// The height of a fold line at `x`.
fn fold(x: f32, line: &[(f32, f32)]) -> f32 {
    let i = line.partition_point(|p| p.0 < x);
    if i == 0 {
        return line[0].1;
    }
    let Some(b) = line.get(i) else { return line[i - 1].1 };
    let a = line[i - 1];
    a.1 + (b.1 - a.1) * (x - a.0) / (b.0 - a.0)
}

/// How far along the ribbon this spot lies (0 at the tip of the tail, 1 at the end of the upper arm),
/// and whether it is the shaded back of the ribbon.
fn way(x: f32, y: f32) -> (f32, bool) {
    const UPPER: [(f32, f32); 7] = [(230.0, 500.0), (260.0, 480.0), (340.0, 460.0), (440.0, 428.0), (540.0, 398.0), (560.0, 450.0), (1200.0, 450.0)];
    const LOWER: [(f32, f32); 7] = [(300.0, 790.0), (320.0, 765.0), (365.0, 742.0), (440.0, 718.0), (565.0, 706.0), (580.0, 760.0), (1200.0, 760.0)];
    const SEAM: [(f32, f32); 3] = [(330.0, 685.0), (400.0, 595.0), (480.0, 518.0)];
    if y < fold(x, &UPPER) {
        (0.56 + (x + y - 520.0) / 920.0 * 0.44, false)
    } else if y > fold(x, &LOWER) {
        ((1150.0 - y) / 400.0 * 0.32, x - 365.0 > (y - 742.0) / 96.0 * 130.0)
    } else {
        if x > 330.0 && y < (460.0 + (x - 340.0) / 140.0 * 58.0).min(518.0) {
            (0.5, true)
        } else if x < 480.0 && y < fold(x, &SEAM) {
            (0.42 + (690.0 - y) / 200.0 * 0.14, false)
        } else {
            (0.32 + (x + y - 910.0) / 655.0 * 0.4, false)
        }
    }
}

/// Steps in one loop of 4.2 seconds.
const STEPS: f32 = 126.0;

/// The logo for the window: every step of the loop is drawn once and then kept.
pub fn frame(t: f32, power: f32, size: i32) -> Image {
    if power <= 0.0 || power >= 1.0 {
        let step = if power <= 0.0 { -1 } else { (t * STEPS) as i32 };
        // shortcut: about 1.6 MB for a mark of 56 pixels; marks above 160 pixels are drawn anew each time
        if size <= 160 {
            return SEEN.with(|s| s.borrow_mut().entry((size, step)).or_insert_with(|| mark(step.max(0) as f32 / STEPS, power.clamp(0.0, 1.0), size)).clone());
        }
    }
    mark(t, power, size)
}

/// The logo `size` pixels wide at `t` (0 to 1) of its loop. `power` 0 is the still logo, 1 the full movement.
pub fn mark(t: f32, power: f32, size: i32) -> Image {
    let size = size.clamp(8, 400) as u32;
    LAYERS.with(|l| {
        let mut l = l.borrow_mut();
        if !l.contains_key(&size) {
            let Some(layer) = load(size) else { return Image::default() };
            l.insert(size, layer);
        }
        let Layer { pic, touched } = &l[&size];
        let (n, m) = (size as usize, size as usize * 2);
        let (unit, src) = (WIDE / m as f32, pic.as_raw());
        let light = smooth(t / 0.6) * 1.6 - 0.15;
        let mut sum = vec![[0.0f32; 4]; n * n];
        for &i in touched {
            let (px, py) = (i as usize % m, i as usize / m);
            let (x, y) = (LEFT + (px as f32 + 0.5) * unit, TOP + (py as f32 + 0.5) * unit);
            // the arms wave up and down, more the further out; the tail swings a little to the side
            let (arm, tail) = (smooth((x - 470.0) / 620.0), smooth((y - 800.0) / 360.0));
            let (sa, ca) = (TAU * (t - (x - 470.0) / 900.0 - y / 1500.0)).sin_cos();
            let (st, ct) = (TAU * (t + (y - 800.0) / 900.0 + 0.3)).sin_cos();
            let (x, y) = (x - power * 20.0 * tail * st, y - power * 34.0 * arm * sa);
            let (fx, fy) = (((x - LEFT) / unit - 0.5).clamp(0.0, m as f32 - 1.01), ((y - TOP) / unit - 0.5).clamp(0.0, m as f32 - 1.01));
            let (ix, iy) = (fx as usize, fy as usize);
            let (fx, fy) = (fx - ix as f32, fy - iy as f32);
            let at = |dx: usize, dy: usize, c: usize| src[((iy + dy) * m + ix + dx) * 4 + c] as f32;
            let get = |c: usize| (at(0, 0, c) * (1.0 - fx) + at(1, 0, c) * fx) * (1.0 - fy) + (at(0, 1, c) * (1.0 - fx) + at(1, 1, c) * fx) * fy;
            let a = get(3);
            if a <= 0.0 {
                continue;
            }
            let (along, back) = way(x, y);
            let d = along - light;
            let hot = (-(d / if d > 0.0 { 0.05 } else { 0.17 }).powi(2)).exp() * power * if back { 0.2 } else { 0.82 };
            // the slopes of the wave catch light and shade
            let shade = 1.0 + power * 0.24 * (ca * arm + ct * tail * 0.6);
            let o = &mut sum[py / 2 * n + px / 2];
            for (c, to) in [1.0, 0.94, 1.0].into_iter().enumerate() {
                let v = (get(c) * shade).min(a);
                o[c] += v + (a * to - v) * hot;
            }
            o[3] += a;
        }
        let mut out = SharedPixelBuffer::<Rgba8Pixel>::new(size, size);
        for (o, s) in out.make_mut_slice().iter_mut().zip(&sum) {
            let by = |v: f32| (v / 4.0 + 0.5) as u8;
            *o = Rgba8Pixel::new(by(s[0]), by(s[1]), by(s[2]), by(s[3]));
        }
        Image::from_rgba8_premultiplied(out)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_loop_closes_and_the_ribbon_moves() {
        let shot = |t: f32, power: f32| mark(t, power, 48).to_rgba8_premultiplied().unwrap().as_slice().to_vec();
        let apart = |a: &[Rgba8Pixel], b: &[Rgba8Pixel]| a.iter().zip(b).map(|(a, b)| a.r.abs_diff(b.r).max(a.a.abs_diff(b.a))).max().unwrap();
        assert!(apart(&shot(0.0, 1.0), &shot(1.0, 1.0)) < 12);
        assert!(apart(&shot(0.0, 1.0), &shot(0.5, 1.0)) > 60);
        assert_eq!(shot(0.2, 0.0), shot(0.7, 0.0));
        assert!(shot(0.35, 1.0).iter().all(|p| p.r <= p.a && p.g <= p.a && p.b <= p.a));
    }

    #[test]
    fn the_light_climbs_the_ribbon() {
        let (tip, middle, lower_arm, upper_arm) = (way(220.0, 1130.0), way(330.0, 850.0), way(900.0, 560.0), way(1100.0, 230.0));
        assert!(tip.0 < middle.0 && middle.0 < lower_arm.0 && lower_arm.0 < upper_arm.0);
        assert!(way(490.0, 450.0).1 && way(500.0, 760.0).1 && !lower_arm.1 && !upper_arm.1);
    }
}
