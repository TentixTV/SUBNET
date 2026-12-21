//! The silver layer of the voucher: a real picture that the coin rubs away, soft at the edges,
//! with a few flecks left behind like on a paper scratch card.
use std::cell::RefCell;

/// Logical size of the card and how many pixels each logical pixel gets.
const W: usize = 480;
const H: usize = 260;
const S: usize = 2;
const BRUSH: f32 = 19.0;

struct Layer {
    px: Vec<u8>,
    last: Option<(f32, f32)>,
    gone: usize,
}

thread_local!(static LAYER: RefCell<Option<Layer>> = const { RefCell::new(None) });

fn noise(x: usize, y: usize) -> f32 {
    let mut h = (x as u32).wrapping_mul(374_761_393) ^ (y as u32).wrapping_mul(668_265_263);
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    (h ^ (h >> 16)) as f32 / u32::MAX as f32
}

fn fresh() -> Layer {
    let (w, h) = (W * S, H * S);
    let mut px = vec![0u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let n = noise(x, y);
            // brushed silver: a soft diagonal sheen, fine grain and the odd glint
            let sheen = ((x as f32 * 0.9 + y as f32 * 1.6) / (w as f32) * std::f32::consts::PI * 1.4).sin() * 0.5 + 0.5;
            let grain = noise(x / 3, y) * 10.0 - 5.0;
            let glint = if n > 0.997 { 50.0 } else { 0.0 };
            let v = 172.0 + sheen * 42.0 + grain + glint;
            let i = (y * w + x) * 4;
            px[i] = (v - 6.0).clamp(0.0, 255.0) as u8;
            px[i + 1] = (v - 8.0).clamp(0.0, 255.0) as u8;
            px[i + 2] = (v + 8.0).clamp(0.0, 255.0) as u8;
            px[i + 3] = 255;
        }
    }
    Layer { px, last: None, gone: 0 }
}

fn image(l: &Layer) -> slint::Image {
    let buf = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(&l.px, (W * S) as u32, (H * S) as u32);
    slint::Image::from_rgba8(buf)
}

/// Rubs a soft round spot away.
fn dab(l: &mut Layer, cx: f32, cy: f32) {
    let (w, h) = ((W * S) as i32, (H * S) as i32);
    let r = BRUSH * S as f32;
    let (x0, x1) = (((cx - r) as i32).max(0), ((cx + r) as i32 + 1).min(w));
    let (y0, y1) = (((cy - r) as i32).max(0), ((cy + r) as i32 + 1).min(h));
    for y in y0..y1 {
        for x in x0..x1 {
            let d = ((x as f32 - cx).powi(2) + (y as f32 - cy).powi(2)).sqrt() / r;
            if d >= 1.0 {
                continue;
            }
            // ragged rim, and flecks that stay behind
            let n = noise(x as usize, y as usize);
            let edge = 0.78 + 0.18 * n;
            let take = if d < edge { 1.0 } else { (1.0 - d) / (1.0 - edge) };
            let take = if n > 0.985 { take * 0.35 } else { take };
            let i = ((y * w + x) * 4 + 3) as usize;
            let a = l.px[i] as f32;
            let left = (a * (1.0 - take)).min(a) as u8;
            if a > 96.0 && left <= 96 {
                l.gone += 1;
            }
            l.px[i] = left;
        }
    }
}

/// A new, untouched layer.
pub fn reset() -> slint::Image {
    LAYER.with(|c| {
        let l = fresh();
        let img = image(&l);
        *c.borrow_mut() = Some(l);
        img
    })
}

/// The coin at (x, y) in logical pixels; `start` begins a new stroke instead of joining the last point.
pub fn rub(x: f32, y: f32, start: bool) -> slint::Image {
    LAYER.with(|c| {
        let mut c = c.borrow_mut();
        let l = c.get_or_insert_with(fresh);
        let (x, y) = (x * S as f32, y * S as f32);
        let (fx, fy) = if start { (x, y) } else { l.last.unwrap_or((x, y)) };
        // dabs close enough together that a fast stroke stays one smooth line
        let steps = (((x - fx).hypot(y - fy)) / (BRUSH * S as f32 * 0.3)).ceil().max(1.0) as usize;
        for k in 1..=steps {
            let t = k as f32 / steps as f32;
            dab(l, fx + (x - fx) * t, fy + (y - fy) * t);
        }
        l.last = Some((x, y));
        image(l)
    })
}

/// How much of the silver is gone, 0 to 1.
pub fn cleared() -> f32 {
    LAYER.with(|c| c.borrow().as_ref().map_or(0.0, |l| l.gone as f32 / (W * S * H * S) as f32))
}

#[cfg(test)]
mod tests {
    #[test]
    fn rubbing_clears_a_smooth_line() {
        super::reset();
        super::rub(20.0, 130.0, true);
        super::rub(460.0, 130.0, false);
        let c = super::cleared();
        // a 38 px wide line across 440 px of a 480 x 260 card is about 13 %
        assert!(c > 0.10 && c < 0.18, "{c}");
    }
}
