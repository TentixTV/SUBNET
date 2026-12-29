//! The ambient light above a profile card: the colours of the banner's top edge spill
//! softly over the upper rim, frame by frame when the banner moves.

use std::cell::RefCell;
use std::collections::HashMap;

use slint::{Image, Model, ModelRc, Rgba8Pixel, SharedPixelBuffer};

const W: usize = 132;
const H: usize = 40;
/// How far the light reaches past the card on the left, right and top. `Ambient` in
/// flair.slint lays the picture out with the same share of the card's width.
const PAD: usize = 22;
const COLS: usize = 24;

/// How strong the light is at each spot: brightest at the rim, gone soon below it, so it
/// sits around the top and not along the sides.
fn mask() -> Vec<f32> {
    let (l, r, t, round) = (PAD as f32, (W - PAD) as f32, PAD as f32, 5.0);
    let mut m = Vec::with_capacity(W * H);
    for y in 0..H {
        for x in 0..W {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            // distance to the card, whose upper corners are round
            let dx = (l + round - px).max(px - (r - round)).max(0.0);
            let dy = (t + round - py).max(0.0);
            // the light leaves upwards; next to the card it is gone sooner
            let d = ((dx * 1.7).hypot(dy) - round).max(0.0);
            let near = (-(d / (PAD as f32 * 0.42)).powi(2)).exp();
            let edge = (px.min(W as f32 - px) / 4.0).min(py / 4.0).min(1.0);
            let below = (1.0 - (py - t).max(0.0) / (H - PAD) as f32).max(0.0).powf(1.6);
            m.push(near * edge * below * 0.9);
        }
    }
    m
}

/// The colour of each column, taken from the upper two thirds of the picture. What is close to
/// the rim and what is colourful counts most, so something moving there shows in the light.
/// The fourth value is how strong it shines, 0 to 1: dark spots stay nearly dark.
fn columns(px: &[Rgba8Pixel], w: usize, h: usize) -> [[f32; 4]; COLS] {
    let mut out = [[0.0; 4]; COLS];
    let rows = (h * 2 / 3).max(1);
    for (c, o) in out.iter_mut().enumerate() {
        let mut n = 0.0;
        for sy in 0..10 {
            for sx in 0..4 {
                let (x, y) = (((c * 4 + sx) * w / (COLS * 4)).min(w - 1), (sy * rows / 10).min(h - 1));
                let p = px[y * w + x];
                let vivid = (p.r.max(p.g).max(p.b) - p.r.min(p.g).min(p.b)) as f32 / 255.0;
                let a = p.a as f32 / 255.0 * (0.15 + vivid) * (1.0 - sy as f32 * 0.07);
                for (v, s) in o.iter_mut().zip([p.r, p.g, p.b]) {
                    *v += s as f32 * a;
                }
                n += a;
            }
        }
        if n > 0.0 {
            o[..3].iter_mut().for_each(|v| *v /= n);
        }
        // light is purer than the picture it comes from, and a dark one still shines a little
        let mean = (o[0] + o[1] + o[2]) / 3.0;
        o[..3].iter_mut().for_each(|v| *v = (mean + (*v - mean) * 1.35).clamp(0.0, 255.0));
        let top = o[0].max(o[1]).max(o[2]);
        o[3] = 0.15 + 0.85 * (top / 120.0).min(1.0);
        if top > 1.0 && top < 120.0 {
            o[..3].iter_mut().for_each(|v| *v *= 120.0 / top);
        }
    }
    // light has no hard edges: neighbours run into each other
    for _ in 0..3 {
        let was = out;
        for (c, o) in out.iter_mut().enumerate() {
            let (l, r) = (was[c.saturating_sub(1)], was[(c + 1).min(COLS - 1)]);
            for (i, v) in o.iter_mut().enumerate() {
                *v = (l[i] + 2.0 * was[c][i] + r[i]) / 4.0;
            }
        }
    }
    out
}

/// How bright the part of the picture next to the rim is, 0 to 1.
fn shine(img: &Image) -> f32 {
    let Some(src) = img.to_rgba8() else { return 0.0 };
    let (w, h) = (src.width() as usize, src.height() as usize);
    let (mut sum, mut n) = (0.0, 0.0);
    for y in 0..8 {
        for x in 0..24 {
            let Some(p) = src.as_slice().get(y * h * 2 / 3 / 8 * w + x * w / 24) else { continue };
            sum += p.r.max(p.g).max(p.b) as f32 / 255.0 * (p.a as f32 / 255.0);
            n += 1.0;
        }
    }
    if n > 0.0 { sum / n } else { 0.0 }
}

type Cols = [[f32; 4]; COLS];

/// The colours of one picture. `power` dims them: a dark frame of a GIF glows less than a bright one.
fn colours(img: &Image, power: f32) -> Cols {
    let Some(src) = img.to_rgba8().filter(|s| s.width() > 0 && s.height() > 0) else { return Default::default() };
    let mut c = columns(src.as_slice(), src.width() as usize, src.height() as usize);
    c.iter_mut().for_each(|o| o[3] *= power);
    c
}

/// Light changes slowly, even when the GIF cuts hard: every step mixes what is up to `reach`
/// frames away, the nearest counting most. `parts` steps lie between two frames.
fn glide(all: &[Cols], parts: usize, reach: f32) -> Vec<Cols> {
    let step = |k: usize| {
        let t = k as f32 / parts as f32;
        let (mut out, mut sum) = (Cols::default(), 0.0);
        for j in (t - reach).ceil() as i32..=(t + reach).floor() as i32 {
            let w = 1.0 - (j as f32 - t).abs() / reach;
            let c = &all[j.rem_euclid(all.len() as i32) as usize];
            sum += w;
            for (o, c) in out.iter_mut().zip(c) {
                (0..3).for_each(|i| o[i] += c[i] * c[3] * w);
                o[3] += c[3] * w;
            }
        }
        for o in &mut out {
            let lit = o[3].max(0.001);
            o[..3].iter_mut().for_each(|v| *v /= lit);
            o[3] /= sum;
        }
        out
    };
    (0..all.len() * parts).map(step).collect()
}

fn light(cols: &Cols, m: &[f32]) -> Image {
    let mut buf = SharedPixelBuffer::<Rgba8Pixel>::new(W as u32, H as u32);
    let px = buf.make_mut_slice();
    for x in 0..W {
        // blend between neighbouring columns
        let at = ((x as f32 - PAD as f32) / (W - 2 * PAD) as f32 * COLS as f32 - 0.5).clamp(0.0, COLS as f32 - 1.0);
        let (i, f) = (at as usize, at.fract());
        let (a, b) = (cols[i], cols[(i + 1).min(COLS - 1)]);
        let c = [0, 1, 2].map(|k| (a[k] + (b[k] - a[k]) * f) as u8);
        let lit = a[3] + (b[3] - a[3]) * f;
        for y in 0..H {
            px[y * W + x] = Rgba8Pixel { r: c[0], g: c[1], b: c[2], a: (m[y * W + x] * lit * 255.0) as u8 };
        }
    }
    Image::from_rgba8(buf)
}

/// The light on its own, to be coloured by the card when there is no banner picture.
pub fn plain() -> Image {
    let mut buf = SharedPixelBuffer::<Rgba8Pixel>::new(W as u32, H as u32);
    for (p, a) in buf.make_mut_slice().iter_mut().zip(mask()) {
        *p = Rgba8Pixel { r: 255, g: 255, b: 255, a: (a * 255.0) as u8 };
    }
    Image::from_rgba8(buf)
}

/// The light of a banner file: its still picture and the moving ones. A slow GIF (`ms` per frame)
/// gets steps in between, one every 50 ms at most; `Ambient` counts the same way. Worked out once per file.
pub fn of(name: &str, still: &Image, frames: &ModelRc<Image>, ms: i32) -> (Image, ModelRc<Image>) {
    type Light = (Image, ModelRc<Image>);
    thread_local!(static DONE: RefCell<HashMap<String, Light>> = RefCell::new(HashMap::new()));
    // without Fiber the same GIF stands still, so the number of frames belongs to the key
    let key = format!("{name}/{}", frames.row_count());
    if let Some(l) = DONE.with(|d| d.borrow().get(&key).cloned()) {
        return l;
    }
    let m = mask();
    let first = light(&colours(still, 1.0), &m);
    let shines: Vec<f32> = frames.iter().map(|f| shine(&f)).collect();
    let top = shines.iter().fold(0.05f32, |a, b| a.max(*b));
    let all: Vec<Cols> = frames.iter().zip(shines).map(|(f, s)| colours(&f, 0.35 + 0.65 * s / top)).collect();
    let ms = ms.max(20) as u32;
    let all = glide(&all, ms.div_ceil(50) as usize, (150.0 / ms as f32).max(1.0));
    let l = (first, crate::model(all.iter().map(|c| light(c, &m)).collect()));
    DONE.with(|d| d.borrow_mut().insert(key, l.clone()));
    l
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_moving_banner_moves_its_light() {
        let frame = |c: [u8; 3]| {
            let mut b = SharedPixelBuffer::<Rgba8Pixel>::new(24, 12);
            b.make_mut_slice().fill(Rgba8Pixel { r: c[0], g: c[1], b: c[2], a: 255 });
            Image::from_rgba8(b)
        };
        let still = frame([250, 0, 0]);
        let (_, all) = of("test.gif", &still, &crate::model(vec![still.clone(), frame([0, 0, 250]), frame([0, 0, 40])]), 200);
        assert_eq!(all.row_count(), 12, "a slow GIF gets four steps per frame");
        let at = |i: usize| all.row_data(i * 4).unwrap().to_rgba8().unwrap().as_slice()[(PAD - 2) * W + W / 2];
        assert!(at(0).r > 200 && at(1).b > 200 && at(1).r < 40);
        assert!(at(2).a < at(1).a / 3 * 2, "a dark frame glows less");
        let mid = all.row_data(2).unwrap().to_rgba8().unwrap().as_slice()[(PAD - 2) * W + W / 2];
        assert!(mid.r > 80 && mid.b > 80, "red runs into blue");
    }

    #[test]
    fn light_follows_the_picture_and_stays_on_top() {
        // left red, right blue
        let mut b = SharedPixelBuffer::<Rgba8Pixel>::new(40, 20);
        for (i, p) in b.make_mut_slice().iter_mut().enumerate() {
            *p = if i % 40 < 20 { Rgba8Pixel { r: 200, g: 0, b: 0, a: 255 } } else { Rgba8Pixel { r: 0, g: 0, b: 200, a: 255 } };
        }
        let l = light(&colours(&Image::from_rgba8(b), 1.0), &mask()).to_rgba8().unwrap();
        let at = |x: usize, y: usize| l.as_slice()[y * W + x];
        assert!(at(PAD + 5, PAD - 2).r > 150 && at(PAD + 5, PAD - 2).b < 60);
        assert!(at(W - PAD - 5, PAD - 2).b > 150);
        assert!(at(W / 2, PAD - 2).a > 180, "bright at the rim");
        assert_eq!(at(W / 2, 0).a, at(0, H / 2).a.min(at(W / 2, 0).a), "fades out");
        assert!(at(PAD - 3, H - 3).a < 20, "nothing along the sides");
    }
}
