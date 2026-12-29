//! The crystal of the shop: a real cluster of cut stones, turned in 3D and drawn fresh for every
//! frame. Every pixel follows its own ray: into the nearest stone, bent, thrown around inside and
//! out again into a small painted sky. So stones that grow into each other never jump.

use std::cell::RefCell;
use std::thread::JoinHandle;

use slint::{Image, Rgba8Pixel, SharedPixelBuffer};

type V = [f32; 3];

#[inline(always)]
fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V, b: V) -> V {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
/// `a` and `k` times `b`.
#[inline(always)]
fn add(a: V, b: V, k: f32) -> V {
    [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k]
}
#[inline(always)]
fn unit(a: V) -> V {
    let l = dot(a, a).sqrt().max(1e-6);
    a.map(|v| v / l)
}

const SIDES: usize = 18;
/// How much slower light is in the stone.
const GLASS: f32 = 1.55;
/// Where we look from: `EYE` in front of the middle of the cluster.
const EYE: f32 = 5.0;

/// One stone: its flat sides (where each faces, and how far it is from the middle of the cluster)
/// and the box around it on the screen.
struct Stone {
    sides: [(V, f32); SIDES],
    /// The way from the eye to each side, along the side's own direction.
    ahead: [f32; SIDES],
    from: [f32; 2],
    to: [f32; 2],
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

fn stones(spin: f32, tip: f32, turn: f32, size: f32) -> [Stone; 8] {
    let (ss, cs) = (spin + turn).sin_cos();
    let (st, ct) = tip.sin_cos();
    let mut i = 0;
    STONES.map(|(dir, lean, len, thick)| {
        let (sd, cd) = (dir * std::f32::consts::TAU).sin_cos();
        let (sl, cl) = lean.to_radians().sin_cos();
        // leans outwards from the foot of the cluster, then turns with it
        let set = |p: V| -> V {
            let (x, y) = (p[0] * cl + p[1] * sl, p[1] * cl - p[0] * sl);
            let foot = if i == 0 { 0.0 } else { 0.12 };
            let p = [(x + foot) * cd - p[2] * sd, y - 0.98, (x + foot) * sd + p[2] * cd];
            let q = [p[0] * cs + p[2] * ss, p[1], p[2] * cs - p[0] * ss];
            [q[0], q[1] * ct - q[2] * st, q[1] * st + q[2] * ct]
        };
        let ring = |y: f32, r: f32| -> [V; 6] {
            std::array::from_fn(|k| { let (s, c) = ((k as f32 / 6.0 + i as f32 * 0.13) * std::f32::consts::TAU).sin_cos(); set([c * r, y, s * r]) })
        };
        let (top, bottom) = (set([thick * 0.12, len * 1.42, 0.0]), set([0.0, if i == 0 { -0.5 } else { -0.2 }, 0.0]));
        let (up, low) = (ring(len * 0.92, thick), ring(len * 0.12, thick * 0.78));
        let mid = set([0.0, len * 0.6, 0.0]);
        let sides: [(V, f32); SIDES] = std::array::from_fn(|f| {
            let (k, l) = (f % 6, (f + 1) % 6);
            let (a, b, c) = match f / 6 { 0 => (top, up[k], up[l]), 1 => (up[k], low[k], low[l]), _ => (low[k], bottom, low[l]) };
            let n = unit(cross(add(b, a, -1.0), add(c, a, -1.0)));
            let n = if dot(n, add(a, mid, -1.0)) < 0.0 { n.map(|v| -v) } else { n };
            (n, dot(n, a))
        });
        let (mut from, mut to) = ([f32::MAX; 2], [f32::MIN; 2]);
        for p in up.iter().chain(&low).chain([&top, &bottom]) {
            let k = size * 0.335 * EYE / (EYE - p[2]);
            let at = [size / 2.0 + p[0] * k, size * 0.47 - p[1] * k];
            for c in 0..2 {
                from[c] = from[c].min(at[c] - 1.0);
                to[c] = to[c].max(at[c] + 1.0);
            }
        }
        i += 1;
        Stone { sides, ahead: sides.map(|(n, c)| c - n[2] * EYE), from, to }
    })
}

/// The sky the stones mirror: deep violet below, pale above, pink to the right, icy to the left, two bands and a lamp.
#[inline(always)]
fn sky(r: V) -> V {
    let up = (r[1] * 0.5 + 0.5).clamp(0.0, 1.0);
    let (a, b, k) = if up < 0.55 { ([0.05, 0.02, 0.24], [0.36, 0.18, 0.98], up / 0.55) } else { ([0.36, 0.18, 0.98], [0.84, 0.76, 1.0], (up - 0.55) / 0.45) };
    let (pink, ice) = (r[0].max(0.0).powi(2) * 0.8, (-r[0]).max(0.0).powi(2) * 0.8);
    let soft = |at: f32, wide: f32| (1.0 - (at / wide).powi(2)).max(0.0).powi(2);
    let band = soft(r[1] * 1.5 + r[0] * 0.8 - 0.55, 0.24) * 1.2 + soft(r[1] * 0.9 - r[0] * 1.1 + 0.62, 0.14) * 0.5;
    let lamp = (r[0] * -0.45 + r[1] * 0.62 + r[2] * 0.64).max(0.0).powi(24) * 2.4;
    let tint = [pink * 1.1 + ice * 0.15, pink * 0.25 + ice * 0.75, pink * 0.75 + ice];
    // a turquoise and a golden light low on both sides, so the stones are not only violet
    let (sea, gold) = (soft(r[1] * 1.1 + r[0] * 0.5 + 0.3, 0.3) * 0.7, soft(r[1] * 0.7 - r[0] * 0.9 - 0.75, 0.2) * 0.8);
    let more = [gold, sea * 0.9 + gold * 0.62, sea + gold * 0.2];
    [0, 1, 2].map(|c| a[c] + (b[c] - a[c]) * k + tint[c] + more[c] + band + lamp)
}

/// Where a ray from inside a stone leaves it: how far, and through which side.
#[inline(always)]
fn leave(s: &Stone, p: V, d: V) -> (f32, usize) {
    let mut best = (f32::MAX, 0);
    for (i, &(n, c)) in s.sides.iter().enumerate() {
        let along = dot(n, d);
        if along > 1e-5 {
            let t = (c - dot(n, p)) / along;
            if t < best.0 {
                best = (t, i);
            }
        }
    }
    (best.0.max(0.0), best.1)
}

/// The light that comes back along one ray, and a number for the sides it touched (0: nothing hit).
fn ray(list: &[Stone; 8], size: f32, x: f32, y: f32) -> (V, u32) {
    let k = size * 0.335 * EYE;
    let (eye, d) = ([0.0, 0.0, EYE], unit([(x - size / 2.0) / k, (size * 0.47 - y) / k, -1.0]));
    // the nearest stone: a ray is inside a stone between the last side it enters and the first one it leaves
    let mut hit: Option<(f32, usize, usize)> = None;
    for (i, s) in list.iter().enumerate() {
        if x < s.from[0] || x > s.to[0] || y < s.from[1] || y > s.to[1] {
            continue;
        }
        let (mut near, mut far, mut side) = (0.0f32, f32::MAX, 0);
        for j in 0..SIDES {
            let along = dot(s.sides[j].0, d);
            let t = s.ahead[j] / along;
            if along < 0.0 {
                if t > near { (near, side) = (t, j); }
            } else {
                far = far.min(t);
            }
        }
        if near < far && hit.is_none_or(|h| near < h.0) {
            hit = Some((near, i, side));
        }
    }
    let Some((t, i, side)) = hit else { return ([0.0; 3], 0) };
    let (s, p, n) = (&list[i], add(eye, d, t), list[i].sides[side].0);
    let face = -dot(n, d);
    let rim = 0.05 + 0.95 * (1.0 - face).powi(5);
    let mirror = sky(add(d, n, 2.0 * face));
    // into the stone, and on inside it until it gets out; each round costs a little light
    let bend = |d: V, n: V, k: f32| -> Option<V> {
        let c = -dot(n, d);
        let rest = 1.0 - k * k * (1.0 - c * c);
        (rest > 0.0).then(|| unit(add(d.map(|v| v * k), n, k * c - rest.sqrt())))
    };
    let (mut at, mut way) = (p, bend(d, n, 1.0 / GLASS).unwrap_or(d));
    let (mut id, mut inside, mut long, mut left) = ((i * SIDES + side + 1) as u32, [0.0f32; 3], 0.0, 1.0f32);
    for round in 0..3 {
        if left < 0.05 { break; }
        let (t, out) = leave(s, at, way);
        long += t;
        at = add(at, way, t);
        let m = s.sides[out].0;
        let back = m.map(|v| -v);
        // the stone is tinted: the longer the way, the deeper the violet
        let deep = (-long * 0.2).exp();
        let tint = [deep * deep, deep * deep * deep * deep, 1.0 - (1.0 - deep) * 0.4];
        let through = bend(way, back, GLASS);
        let part = if round == 2 { 1.0 } else if through.is_some() { 0.8 } else { 0.0 };
        // red, green and blue leave at slightly different angles: the fire of a cut stone
        let gone = through.unwrap_or(way);
        let light = [0, 1, 2].map(|c| sky(unit(add(gone, m, (c as f32 - 1.0) * 0.16)))[c]);
        inside = [0, 1, 2].map(|c| inside[c] + light[c] * tint[c] * left * part);
        left *= 0.92 * (1.0 - part);
        way = add(way, m, -2.0 * dot(m, way));
        if round == 0 { id = id * 32 + out as u32; }
    }
    // the cut edges catch the light
    let mut edge = f32::MAX;
    for (j, &(m, c)) in s.sides.iter().enumerate() {
        let k = dot(m, n);
        let gap = c - dot(m, p);
        // only sides close by need the exact distance
        if j != side && gap < 0.016 {
            edge = edge.min(gap / (1.0 - k * k).max(1e-4).sqrt());
        }
    }
    let line = (1.0 - edge / 0.016).max(0.0).powi(2) * 0.6;
    // deep in the middle of the cluster it gets darker, so the stones stand apart
    let deep = (0.5 + 0.5 * ((p[1] + 1.05) / 0.75)).clamp(0.42, 1.0);
    ([0, 1, 2].map(|c| (inside[c] * (1.0 - rim) * 1.15 + mirror[c] * (rim + 0.22)) * deep + line * [0.92, 0.86, 1.0][c]), id)
}

/// Draws the rows from `from` on into `out` (premultiplied colour and cover).
fn rows(list: &[Stone; 8], size: usize, from: usize, out: &mut [[f32; 4]]) {
    let high = out.len() / size;
    let edge = |c: usize, far: bool| list.iter().map(|s| if far { s.to[c] } else { -s.from[c] }).fold(f32::MIN, f32::max) * if far { 1.0 } else { -1.0 };
    let (x0, x1) = (edge(0, false).max(1.0) as usize, (edge(0, true) as usize + 1).min(size - 1));
    let one = |x: usize, y: usize| ray(list, size as f32, x as f32 + 0.5, y as f32 + 0.5);
    // the row above the first and the one below the last belong to the neighbours, but their edges matter here
    let line = |y: usize| -> Vec<(V, u32)> { (0..size).map(|x| if x < x0 || x > x1 { ([0.0; 3], 0) } else { one(x, y) }).collect() };
    let (mut above, mut here) = (line(from.saturating_sub(1)), line(from));
    for y in 0..high {
        let below = line((from + y + 1).min(size - 1));
        for x in 0..size {
            let (light, id) = here[x];
            let same = above[x].1 == id && below[x].1 == id && here[x.saturating_sub(1)].1 == id && here[(x + 1).min(size - 1)].1 == id;
            out[y * size + x] = if same {
                if id == 0 { [0.0; 4] } else { [light[0], light[1], light[2], 1.0] }
            } else {
                // where two sides meet, four rays instead of one keep the line smooth
                let mut sum = [0.0; 4];
                for (dx, dy) in [(0.125, 0.375), (0.375, 0.875), (0.625, 0.125), (0.875, 0.625)] {
                    let (l, id) = ray(list, size as f32, x as f32 + dx, (from + y) as f32 + dy);
                    if id != 0 {
                        for c in 0..3 { sum[c] += l[c].min(1.6) / 4.0; }
                        sum[3] += 0.25;
                    }
                }
                sum
            };
        }
        above = std::mem::replace(&mut here, below);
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
    let list = stones(spin.to_radians(), tip.to_radians(), turn.to_radians(), n as f32);
    let mut light = vec![[0.0f32; 4]; n * n];
    let part = n.div_ceil(8);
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
