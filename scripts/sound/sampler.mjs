/** Plays recorded instruments. SAMPLES names the folder that unpack.mjs filled. */
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { SR, TAU, clamp } from "./dsp.mjs";

const root = process.env.SAMPLES;
if (!root) throw Error("SAMPLES is not set, see scripts/sound/unpack.mjs");
const notes = JSON.parse(readFileSync(join(root, "notes.json")));
const cache = new Map();
function file(name) {
  if (!cache.has(name)) {
    const d = readFileSync(join(root, name)), all = new Int16Array(d.buffer.slice(d.byteOffset + 44, d.byteOffset + d.length));
    const n = all.length >> 1, L = new Float32Array(n), R = new Float32Array(n);
    for (let i = 0; i < n; i++) { L[i] = all[2 * i] / 32768; R[i] = all[2 * i + 1] / 32768; }
    cache.set(name, { L, R, n });
  }
  return cache.get(name);
}

// where the recordings really sound: some folders carry no root note or one that is an octave off
const step = (first, by) => (_, i) => first + by * (i - 1);
const folders = {
  piano: ["Grand", (r) => r], rhodes: ["Rhodes", step(36, 6)], strings: ["Strings Section", (r) => r + 12],
  ah: ["Choir Ahh", (r, i) => r - [0.06, 0.19, 0.2, 0.18, 0.31, 0.11, 0, 0, 0, 0, 0.07, 0][i - 1]], ooh: ["Choir Ooh", (r) => r],
  brass: ["Brass Section", (r) => r], wood: ["Woodwind Section", step(36, 6)], guitar: ["Classical Acoustic", step(40, 4)],
  upright: ["Acoustic", step(28, 4)], bass: ["Ibanez", step(28, 4)],
};
const table = new Map();
function instrument(name) {
  if (!table.has(name)) {
    const [folder, tune] = folders[name];
    table.set(name, readdirSync(join(root, folder)).filter((f) => f.endsWith(".wav")).map((f) => {
      const key = `${folder}/${f}`, i = +/\((\d+)\)/.exec(f)?.[1];
      return { key, at: tune(notes[key]?.[0], i), loop: notes[key]?.slice(1) };
    }).sort((a, b) => a.at - b.at));
  }
  return table.get(name);
}

/** Small, repeatable differences: nobody plays two notes the same way. */
let seed = 11;
export const human = (by) => ((seed = (seed * 1664525 + 1013904223) >>> 0) / 4294967296 - 0.5) * 2 * by;

/**
 * One recorded sound into a bus. `rate` is its speed, `len` how long it is held, `a` and `r` its attack and release,
 * `dark` a cutoff in Hz, `skip` seconds to leave out at the start.
 */
export function hit(bus, name, at, gain, { rate = 1, len = 60, a = 0.0005, r = 0.02, pan = 0, dark, skip = 0, loop, back = false, wide = 1 } = {}) {
  const s = file(name), i0 = Math.round(at * SR), angle = ((clamp(pan, -1, 1) + 1) * Math.PI) / 4;
  const gl = gain * Math.SQRT2 * Math.cos(angle), gr = gain * Math.SQRT2 * Math.sin(angle), k = dark ? 1 - Math.exp((-TAU * dark) / SR) : 1;
  let l1 = 0, r1 = 0, l2 = 0, r2 = 0, x = skip * SR;
  for (let i = 0; i < (len + r) * SR; i++, x += rate) {
    if (loop && x >= loop[1]) x -= loop[1] - loop[0];
    if (x >= s.n - 2) break;
    const p = back ? s.n - 2 - x : x, j = p | 0, f = p - j, t = i / SR;
    // four-point curve through the samples, straight lines would dull the top
    const at4 = (c) => { const y0 = c[j - 1] ?? c[j], y1 = c[j], y2 = c[j + 1] ?? 0, y3 = c[j + 2] ?? 0; return y1 + 0.5 * f * (y2 - y0 + f * (2 * y0 - 5 * y1 + 4 * y2 - y3 + f * (3 * (y1 - y2) + y3 - y0))); };
    const e = Math.min(1, t / a) * (t > len ? 0.5 + 0.5 * Math.cos((Math.PI * (t - len)) / r) : 1);
    let L = at4(s.L), R = at4(s.R);
    if (wide !== 1) { const m = (L + R) / 2, d = ((L - R) / 2) * wide; L = m + d; R = m - d; }
    l1 += k * (L * e - l1); r1 += k * (R * e - r1); l2 += k * (l1 - l2); r2 += k * (r1 - r2);
    const o = i0 + i;
    if (o >= 0 && o < bus.n) { bus.L[o] += (dark ? l2 : L * e) * gl; bus.R[o] += (dark ? r2 : R * e) * gr; }
  }
}

const turn = new Map();
/** A note on an instrument. Repeated notes take turns between the two nearest recordings. */
export function note(bus, inst, at, len, n, gain, opt = {}) {
  const all = instrument(inst).slice().sort((x, y) => Math.abs(x.at - n) - Math.abs(y.at - n)), key = inst + n, k = turn.get(key) ?? 0;
  turn.set(key, k + 1);
  const s = k % 2 && Math.abs(all[1].at - n) <= 4 && inst !== "ah" && inst !== "ooh" ? all[1] : all[0];
  hit(bus, s.key, at, gain, { r: 0.12, ...opt, len, rate: 2 ** ((n - s.at + (opt.cents ?? 0) / 100) / 12), loop: s.loop });
}
