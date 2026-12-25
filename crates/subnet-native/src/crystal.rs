//! The crystal of the shop: a real cluster of cut stones, turned in 3D and drawn fresh for every
//! frame. Each facet mirrors a small painted sky, so light runs over it while it turns.

use std::cell::RefCell;
use std::thread::JoinHandle;

use slint::{Image, Rgba8Pixel, SharedPixelBuffer};

type V = [f32; 3];

fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V, b: V) -> V {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn unit(a: V) -> V {
    let l = dot(a, a).sqrt().max(1e-6);
    a.map(|v| v / l)
}

/// One flat side of a stone on the screen: its corners, where it faces, and whether we see it from inside.
struct Facet {
    at: Vec<[f32; 2]>,
    n: V,
    inside: bool,
}

/// The stones: where they stand, how far they lean and in which direction, and their size.
const STONES: [(f32, f32, f32, f32); 8] = [
    // (direction in turns, lean in degrees, length, thickness)
    (0.0, 0.0, 1.5, 0.40),
    (0.04, 27.0, 1.02, 0.24),
    (0.19, 38.0, 0.72, 0.19),
    (0.34, 24.0, 1.12, 0.25),
    (0.50, 40.0, 0.66, 0.18),
    (0.62, 30.0, 0.94, 0.23),
    (0.77, 42.0, 0.60, 0.17),
    (0.89, 25.0, 1.06, 0.22),
];

/// Every facet of the cluster, the farthest stone first.
fn facets(spin: f32, tip: f32, turn: f32, size: f32) -> Vec<Facet> {
    let (ss, cs) = (spin + turn).sin_cos();
    let (st, ct) = tip.sin_cos();
    let place = |p: V| -> V {
        let q = [p[0] * cs + p[2] * ss, p[1], p[2] * cs - p[0] * ss];
        [q[0], q[1] * ct - q[2] * st, q[1] * st + q[2] * ct]
    };
    let mut stones: Vec<(f32, Vec<Facet>)> = STONES
        .iter()
        .enumerate()
        .map(|(i, &(dir, lean, len, thick))| {
            let (sd, cd) = (dir * std::f32::consts::TAU).sin_cos();
            let (sl, cl) = lean.to_radians().sin_cos();
            // leans outwards from the foot of the cluster
            let set = |p: V| -> V {
                let (x, y) = (p[0] * cl + p[1] * sl, p[1] * cl - p[0] * sl);
                let foot = if i == 0 { 0.0 } else { 0.12 };
                place([(x + foot) * cd - p[2] * sd, y - 0.98, (x + foot) * sd + p[2] * cd])
            };
            let ring = |y: f32, r: f32| -> Vec<V> {
                (0..6).map(|k| { let (s, c) = ((k as f32 / 6.0 + i as f32 * 0.13) * std::f32::consts::TAU).sin_cos(); set([c * r, y, s * r]) }).collect()
            };
            let (top, bottom) = (set([thick * 0.12, len * 1.42, 0.0]), set([0.0, if i == 0 { -0.5 } else { -0.2 }, 0.0]));
            let (up, low) = (ring(len * 0.92, thick), ring(len * 0.12, thick * 0.78));
            let mid = set([0.0, len * 0.6, 0.0]);
            let mut out = Vec::new();
            for k in 0..6 {
                let l = (k + 1) % 6;
                for poly in [vec![top, up[k], up[l]], vec![up[k], low[k], low[l], up[l]], vec![low[k], bottom, low[l]]] {
                    let mut n = unit(cross([0, 1, 2].map(|c| poly[1][c] - poly[0][c]), [0, 1, 2].map(|c| poly[2][c] - poly[0][c])));
                    if dot(n, [0, 1, 2].map(|c| poly[0][c] - mid[c])) < 0.0 {
                        n = n.map(|v| -v);
                    }
                    let eye = [0, 1, 2].map(|c| if c == 2 { 5.0 - poly[0][2] } else { -poly[0][c] });
                    let at = poly.iter().map(|p| { let k = size * 0.335 * 5.0 / (5.0 - p[2]); [size / 2.0 + p[0] * k, size * 0.47 - p[1] * k] }).collect();
                    out.push(Facet { at, n, inside: dot(n, eye) < 0.0 });
                }
            }
            out.sort_by_key(|f| !f.inside);
            (mid[2], out)
        })
        .collect();
    stones.sort_by(|a, b| a.0.total_cmp(&b.0));
    stones.into_iter().flat_map(|s| s.1).collect()
}

/// The sky the stones mirror: deep violet below, pale above, pink to the right, icy to the left and two lamps.
fn sky(r: V) -> V {
    let up = (r[1] * 0.5 + 0.5).clamp(0.0, 1.0);
    let (a, b, k) = if up < 0.55 { ([0.07, 0.03, 0.30], [0.42, 0.24, 1.0], up / 0.55) } else { ([0.42, 0.24, 1.0], [0.88, 0.83, 1.0], (up - 0.55) / 0.45) };
    let (pink, ice) = (r[0].max(0.0).powi(2) * 0.8, (-r[0]).max(0.0).powi(2) * 0.8);
    let band = (1.0 - ((r[1] * 1.5 + r[0] * 0.8 - 0.55) / 0.22).powi(2)).max(0.0).powi(2) * 1.1;
    let lamp = (r[0] * -0.45 + r[1] * 0.62 + r[2] * 0.64).max(0.0).powi(24) * 2.2;
    let tint = [pink + ice * 0.2, pink * 0.25 + ice * 0.75, pink * 0.75 + ice];
    [0, 1, 2].map(|c| a[c] + (b[c] - a[c]) * k + tint[c] + band + lamp)
}

/// Draws the rows from `from` on into `out` (premultiplied colour and cover).
fn rows(list: &[Facet], size: usize, from: usize, out: &mut [[f32; 4]]) {
    let to = from + out.len() / size;
    for f in list {
        let n = f.at.len();
        let area: f32 = (0..n).map(|i| { let (a, b) = (f.at[i], f.at[(i + 1) % n]); a[0] * b[1] - b[0] * a[1] }).sum();
        // distance to each side, positive inside
        let sides: Vec<[f32; 3]> = (0..n)
            .map(|i| {
                let (a, b) = (f.at[i], f.at[(i + 1) % n]);
                let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                let l = dx.hypot(dy).max(1e-3) * area.signum();
                [-dy / l, dx / l, (a[0] * dy - a[1] * dx) / l]
            })
            .collect();
        let edge = |c: usize, far: bool| f.at.iter().map(|p| p[c]).fold(if far { f32::MIN } else { f32::MAX }, |m, v| if far { m.max(v) } else { m.min(v) });
        let (x0, x1) = ((edge(0, false) - 1.0).max(0.0) as usize, ((edge(0, true) + 2.0).max(0.0) as usize).min(size));
        let (y0, y1) = (((edge(1, false) - 1.0).max(0.0) as usize).max(from), ((edge(1, true) + 2.0).max(0.0) as usize).min(to));
        let normal = if f.inside { f.n.map(|v| -v) } else { f.n };
        for y in y0..y1 {
            for x in x0..x1 {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let d = sides.iter().map(|s| s[0] * px + s[1] * py + s[2]).fold(f32::MAX, f32::min);
                if d <= -0.5 {
                    continue;
                }
                let cover = (d + 0.5).min(1.0);
                let v = unit([(0.5 - px / size as f32) * 0.9, (py / size as f32 - 0.5) * 0.9, 1.0]);
                let nv = dot(normal, v);
                let rim = 0.10 + 0.90 * (1.0 - nv.abs()).powi(3);
                let mirror = sky([0, 1, 2].map(|c| 2.0 * nv * normal[c] - v[c]));
                let through = sky(unit([0, 1, 2].map(|c| normal[c] * 0.75 - v[c] * 0.6)));
                let line = (1.0 - d / (size as f32 * 0.0045)).max(0.0);
                let (glass, a) = if f.inside { (0.45, 0.85) } else { (0.62, 0.60 + 0.35 * rim) };
                let a = (a + line * 0.3).min(1.0) * cover;
                let o = &mut out[(y - from) * size + x];
                for c in 0..3 {
                    let light = through[c] * glass * (1.0 - rim) + mirror[c] * (rim + 0.18) + line * if f.inside { 0.25 } else { 0.75 };
                    o[c] = light * a + o[c] * (1.0 - a);
                }
                o[3] = a + o[3] * (1.0 - a);
            }
        }
    }
}

type Picture = SharedPixelBuffer<Rgba8Pixel>;

thread_local! {
    /// The picture on screen, and the next one that is being drawn beside the window's own work.
    static NOW: RefCell<(Option<Picture>, Option<JoinHandle<Picture>>)> = const { RefCell::new((None, None)) };
}

/// The cluster turned by `spin` degrees and leaning towards the pointer (`tip`, `turn` in degrees), `size` pixels wide.
/// Hands out the last finished picture, so the window never waits for the drawing.
pub fn show(spin: f32, tip: f32, turn: f32, size: i32) -> Image {
    NOW.with_borrow_mut(|(now, next)| {
        if let Some(done) = next.take_if(|n| n.is_finished()) {
            *now = done.join().ok();
        }
        let shown = now.get_or_insert_with(|| draw(spin, tip, turn, size)).clone();
        if next.is_none() {
            *next = Some(std::thread::spawn(move || draw(spin, tip, turn, size)));
        }
        Image::from_rgba8_premultiplied(shown)
    })
}

fn draw(spin: f32, tip: f32, turn: f32, size: i32) -> Picture {
    let n = size.clamp(64, 900) as usize;
    let list = facets(spin.to_radians(), tip.to_radians(), turn.to_radians(), n as f32);
    let mut light = vec![[0.0f32; 4]; n * n];
    let part = n.div_ceil(4);
    std::thread::scope(|s| {
        for (i, out) in light.chunks_mut(part * n).enumerate() {
            let list = &list;
            s.spawn(move || rows(list, n, i * part, out));
        }
    });
    let mut buf = SharedPixelBuffer::<Rgba8Pixel>::new(n as u32, n as u32);
    for (o, p) in buf.make_mut_slice().iter_mut().zip(&light) {
        // bright spots roll off softly instead of clipping
        let c = |v: f32| ((v / (1.0 + 0.28 * v)).min(p[3]) * 255.0) as u8;
        *o = Rgba8Pixel::new(c(p[0]), c(p[1]), c(p[2]), (p[3] * 255.0) as u8);
    }
    buf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_crystal_stands_in_the_middle_and_turns() {
        let px = |spin: f32| draw(spin, 8.0, 0.0, 240);
        let (a, b) = (px(0.0), px(17.0));
        let at = |x: usize, y: usize| a.as_slice()[y * 240 + x];
        assert!(at(120, 130).a > 200);
        assert!([(0, 0), (239, 0), (0, 239), (239, 239)].iter().all(|&(x, y)| at(x, y).a == 0), "nothing is cut off");
        assert!((0..240).all(|i| at(i, 0).a == 0 && at(i, 239).a == 0 && at(0, i).a == 0 && at(239, i).a == 0));
        assert!(a.as_slice().iter().zip(b.as_slice()).filter(|(p, q)| p.r.abs_diff(q.r) > 12).count() > 2000);
    }
}
