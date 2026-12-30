/** The sound of teaser.html: twenty deep seconds that rise out of silence and sink back into it, so the loop has no seam. node scripts/film/teaser-sound.mjs out.wav */
import { writeFileSync } from "node:fs";
import { SR, TAU, Bus, midi, cents, clamp, saw, lowpass, bandpass, rng, glass, hall, master, wav } from "../sound/dsp.mjs";

const LOOP = 20, LEN = 26, CUTS = [4.6, 7.8, 10.6], PEAK = 13.5, BLACK = 16.9;
const lin = (t, a, b) => clamp((t - a) / (b - a), 0, 1), soft = (x) => x * x * (3 - 2 * x), gate = (len, a, r) => (t) => soft(lin(t, 0, a)) * soft(clamp((len + r - t) / r, 0, 1));
const beds = new Bus(LEN), low = new Bus(LEN), near = new Bus(LEN), far = new Bus(LEN);
const noise = (seed, f, q) => bandpass(rng(Math.round(seed)), f, q);

/** Detuned saws through a filter; `drive` makes brass out of it. */
function wall(bus, t0, len, note, gain, { a = 0.02, r = 0.3, cut, wide = 12, drive = 0, bend = () => 0 }) {
  const env = gate(len, a, r);
  for (const side of [-1, 1]) {
    const v = [-1, -0.45, 0.1 * side, 0.55, 1].map((d, i) => saw((t) => midi(note + bend(t)) * cents(d * wide + side * (i - 2) * 1.4))), f = lowpass((t) => v.reduce((s, o) => s + o(t), 0) * 0.3, cut, 0.8);
    bus.add(t0, len + r, (t) => { const x = f(t); return env(t) * (drive ? Math.tanh(x * drive) / Math.sqrt(drive) : x); }, side * 0.85, gain);
  }
}
/** Voices on "oh", far away. */
function choir(t0, len, note, gain, a, r) {
  const env = gate(len, a, r);
  for (const side of [-1, 1]) {
    const v = [0, 1, 2].map((i) => saw((t) => midi(note) * cents((i - 1) * 9 + side * 4 + 9 * lin(t, 0.4, 1.4) * Math.sin(TAU * (4.6 + 0.21 * i) * t + note + i * 2 + side))));
    let last = -1, x = 0; const s = (t) => (t === last ? x : ((last = t), (x = v[0](t) + v[1](t) + v[2](t)))), m = [[480, 7, 1], [860, 9, 0.6], [2600, 11, 0.16]].map(([f, q, g]) => [bandpass(s, () => f, q), g]), body = lowpass(s, () => 380, 0.7);
    far.add(t0, len + r, (t) => env(t) * (body(t) * 0.4 + m.reduce((k, [b, g]) => k + b(t) * g, 0)), side * 0.75, gain);
  }
}
/** A section of cellos and basses: every player drifts on their own, the bow scratches, wood resonates. */
function strings(t0, len, note, gain, { a = 1.4, r = 1.6, peak = 0.5, dark = 900 } = {}) {
  const env = gate(len, a, r), swell = (t) => 0.55 + 0.45 * Math.exp(-(((t / len - peak) / 0.3) ** 2));
  for (const side of [-1, 1]) {
    const players = Array.from({ length: 5 }, (_, i) => { const h = Math.abs(rng(note * 31 + i * 7 + side + 2)()), v = 4.3 + h * 1.3; return saw((t) => midi(note) * cents((h - 0.5) * 22 + 5 * Math.sin(TAU * (0.13 + h * 0.2) * t + i * 2) + 8 * lin(t, 0.8, 2.4) * Math.sin(TAU * v * t + i * 1.7 + side))); });
    let last = -1, x = 0; const raw = (t) => (t === last ? x : ((last = t), (x = players.reduce((s, p) => s + p(t), 0) * 0.22)));
    const tone = lowpass(raw, (t) => 180 + dark * swell(t) * env(t), 0.7), wood = [[118, 6, 0.8], [235, 7, 0.7], [430, 8, 0.45]].map(([f, q, g]) => [bandpass(raw, () => f, q), g]), bow = noise(note * 53 + side, () => 1500, 0.6);
    beds.add(t0, len + r, (t) => env(t) * swell(t) * (tone(t) + wood.reduce((s, [b, g]) => s + b(t) * g, 0) + bow(t) * 0.035 * (0.6 + 0.4 * Math.sin(TAU * 0.7 * t + side))), side * 0.6, gain);
  }
}
/** Something huge breathes under the water: a growl made of slow beats, not of a synth lead. */
function growl(t0, len, note, gain, a, r) {
  const env = gate(len, a, r);
  for (const side of [-1, 1]) {
    const o = [0, 0.13, -0.17].map((d) => saw((t) => midi(note + d + 0.25 * Math.sin(TAU * 0.21 * t + side))));
    const f = lowpass((t) => o.reduce((s, v) => s + v(t), 0) * 0.4 * (0.6 + 0.4 * Math.sin(TAU * (13 + 5 * Math.sin(TAU * 0.17 * t + side)) * t / 1)), (t) => 120 + 330 * env(t), 1.1), throat = bandpass((t) => f(t), (t) => 190 + 60 * Math.sin(TAU * 0.31 * t), 3);
    low.add(t0, len + r, (t) => { const x = f(t); return env(t) * Math.tanh((x + throat(t)) * 2.2) * 0.6; }, side * 0.5, gain);
  }
}
/** Far-off impact: the ground gives way, then it rolls on for seconds like thunder over water. */
function quake(t, g, long = 1) {
  let p = 0; low.add(t, 6, (x) => { p += (TAU * (27 + 58 * Math.exp(-x / 0.11))) / SR; return Math.tanh(Math.sin(p) * 2.4) * Math.exp(-x / (1.3 * long)) * lin(x, 0, 0.004); }, 0, 0.85 * g);
  for (const s of [-1, 1]) {
    const hitN = lowpass(rng(Math.round(t * 97) + 3 + s), (x) => 2600 * Math.exp(-x / 0.12) + 90, 0.7), roll = lowpass(rng(Math.round(t * 41) + 9 + s), (x) => 95 + 130 * Math.exp(-x / 1.4), 0.8);
    far.add(t, 3, (x) => hitN(x) * Math.exp(-x / (0.6 * long)), s * 0.7, 0.75 * g);
    low.add(t + 0.05, 6, (x) => roll(x) * Math.exp(-x / (1.8 * long)) * (0.55 + 0.45 * Math.sin(TAU * 1.7 * x + 2 * Math.sin(TAU * 0.6 * x) + s)), s * 0.8, 1.5 * g);
  }
}
/** Air that is drawn in before a cut, low and dull. */
const inhale = (end, len, g) => { for (const s of [-1, 1]) { const n = noise(end * 19 + s + 2, (x) => 120 + 700 * lin(x, 0, len) ** 2, 0.8); near.add(end - len, len, (x) => n(x) * lin(x, 0, len - 0.03) ** 3 * lin(x, len, len - 0.03), s * 0.7, 0.8 * g); } };
/** The light that runs through the ring: current under load. */
function current(t0, len, g, from, to) {
  const env = (x) => Math.sin(Math.PI * clamp(x / len, 0, 1)) ** 1.5, o = saw((x) => 55 + 4 * Math.sin(TAU * 0.4 * x)), f = bandpass((x) => o(x) + 0.4 * Math.tanh(4 * Math.sin(TAU * 110.7 * x)), (x) => 260 + 520 * env(x), 2.2), r = rng(Math.round(t0 * 10) + 71); let k = 1;
  near.add(t0, len, (x) => { k += ((r() > 0.996 ? 0.2 : 1) - k) * 0.004; return f(x) * env(x) * k; }, (x) => from + (to - from) * x / len, 0.2 * g);
}
/** One deep call in the fog, as if a message arrives from far away. */
const call = (t, note, g) => { far.add(t, 5, (x) => (Math.sin(TAU * midi(note) * x + 1.4 * Math.exp(-x / 0.4) * Math.sin(TAU * midi(note) * 2.003 * x)) + 0.35 * Math.sin(TAU * midi(note + 12) * 1.002 * x) * Math.exp(-x / 0.5)) * Math.exp(-x / 1.3) * lin(x, 0, 0.012), 0, 0.42 * g); };

// the ground: a deep D that beats slowly against itself, until the light is gone
for (const [n, g] of [[26, 0.42], [38, 0.17], [33, 0.12]]) wall(low, 0, BLACK - 0.3, n, g, { a: 2.4, r: 0.9, wide: 7, cut: (t) => 130 + 50 * Math.sin(TAU * t / 8) + 210 * Math.exp(-(((t - PEAK) / 1.1) ** 2)) });
for (const s of [-1, 1]) { const w = noise(41 + s, (t) => 260 + 110 * Math.sin(TAU * t / 8 + s), 0.5); far.add(0, LOOP, (t) => w(t) * gate(BLACK, 2.4, 2)(t), s, 0.15); }
growl(1, 2.6, 26, 0.34, 1.5, 1); growl(5.2, 2, 22, 0.42, 1.2, 0.9); growl(10.9, 3.4, 26, 0.7, 2.3, 1.4); growl(14.9, 1.7, 21, 0.45, 1.2, 0.5);

// D minor sinks step by step, stands in full at the swell and leaves an open question that falls into the black
[[0.3, 3.9, [38, 45], 0.3], [4.5, 2.9, [34, 41, 50], 0.36], [7.7, 2.6, [31, 38, 46], 0.4], [10.5, 4, [26, 38, 45, 50, 53, 57], 0.46], [14.4, 2.1, [33, 40, 45, 52], 0.3]].forEach(([t, len, notes, g], i) => notes.forEach((n) => strings(t, len, n, g * (n > 47 ? 0.6 : 1), { r: i === 4 ? 0.5 : 1.6, peak: i === 3 ? 0.74 : i === 4 ? 0.9 : 0.5, dark: i === 3 ? 1800 : 850 })));
[38, 45, 50, 53, 57].forEach((n) => choir(11.2, 3, n, 0.19, 2.1, 1.7)); [46, 50].forEach((n) => choir(5.2, 2, n, 0.1, 1.3, 1.1)); [45, 52].forEach((n) => choir(14.8, 1.7, n, 0.13, 1.2, 0.5));

quake(CUTS[0], 0.8); quake(CUTS[1], 0.95); quake(CUTS[2], 1.15, 1.2); quake(PEAK, 1.6, 1.5); quake(BLACK, 1.5, 1);
CUTS.forEach((c, i) => inhale(c, 1.3, 0.6 + 0.15 * i)); inhale(PEAK, 1.8, 1.2); inhale(BLACK, 1.5, 1);
// a heart, slower than one's own
[11.5, 12.45].forEach((t) => [[0, 1], [0.24, 0.6]].forEach(([d, g]) => { let p = 0; low.add(t + d, 0.8, (x) => { p += (TAU * (38 + 40 * Math.exp(-x / 0.03))) / SR; return Math.tanh(Math.sin(p) * 1.8) * Math.exp(-x / 0.16); }, 0, 0.6 * g); }));
current(0.7, 3.8, 0.8, -0.7, 0.6); current(4.6, 2.4, 1, 0.2, 0.8); current(10.8, 5.6, 0.7, -0.8, 0.8);
call(2.1, 50, 0.7); call(8.9, 46, 0.7); call(15.2, 57, 0.75); call(17.35, 38, 0.8);

const room = new Bus(LEN), out = new Bus(LEN);
for (const [bus, dry, send] of [[beds, 0.9, 0.35], [low, 0.85, 0.05], [near, 0.8, 0.45], [far, 0.15, 0.9]]) { out.mix(bus, dry); room.mix(bus, send); }
out.mix(hall(room, { time: 5.5, tone: 2600, pre: 0.045 }), 0.95);
// phones have no sub: the low end also speaks an octave higher
for (const ch of [out.L, out.R]) { const a = 1 - Math.exp((-TAU * 110) / SR); let s = 0; for (let i = 0; i < out.n; i++) { s += a * (ch[i] - s); ch[i] += 0.35 * Math.tanh(s * 3) * Math.abs(Math.tanh(s * 3)); } }
// a breath of silence right before the two big hits
for (let i = 0; i < out.n; i++) { const t = i / SR; for (const h of [PEAK, BLACK]) if (t > h - 0.14 && t < h) { const k = 0.12 + 0.88 * lin(t, h - 0.08, h - 0.14); out.L[i] *= k; out.R[i] *= k; } }
// out of silence at the start, and in the black screen everything grows quieter until nothing is left
const loop = new Bus(LOOP); for (let i = 0; i < loop.n; i++) { const t = i / SR, k = soft(lin(t, 0, 2.6)) * soft(1 - lin(t, BLACK + 0.25, LOOP - 0.05)); loop.L[i] = out.L[i] * k; loop.R[i] = out.R[i] * k; }
{
  const block = 64, count = loop.n / block, need = new Float32Array(count).fill(1), ceil = 0.9; let e = 0; for (let i = 0; i < loop.n; i++) e += loop.L[i] ** 2 + loop.R[i] ** 2;
  const gain = 10 ** (-13.5 / 20) / Math.sqrt(e / (2 * loop.n));
  for (let i = 0; i < loop.n; i++) { loop.L[i] *= gain; loop.R[i] *= gain; const p = Math.max(Math.abs(loop.L[i]), Math.abs(loop.R[i])), k = (i / block) | 0; if (p > ceil) need[k] = Math.min(need[k], ceil / p); }
  let g = 1; const curve = new Float32Array(count); for (let r = 0; r < 2; r++) for (let k = 0; k < count; k++) { const want = Math.min(...[-1, 0, 1, 2, 3].map((d) => need[(k + d + count) % count])); g = want < g ? want : g + (want - g) * 0.012; curve[k] = g; }
  for (let i = 0; i < loop.n; i++) { const k = (i / block) | 0, f = (i % block) / block, n = curve[(k + 1) % count], v = Math.min(curve[k], curve[k] + (n - curve[k]) * f); loop.L[i] *= v; loop.R[i] *= v; }
}
master(loop, { fade: 0, peakDb: -1.2 });
writeFileSync(process.argv[2], wav(loop));
const db = (a, b) => { let e = 0; for (let i = a * SR | 0; i < b * SR; i++) e += loop.L[i] ** 2 + loop.R[i] ** 2; return (10 * Math.log10(e / (2 * (b - a) * SR) + 1e-9)).toFixed(1); };
console.log("half seconds:", Array.from({ length: LOOP * 2 }, (_, i) => db(i / 2, i / 2 + 0.5)).join(" ")); console.log("seam jump:", Math.abs(loop.L[0] - loop.L[loop.n - 1]).toFixed(4), "typical step:", (() => { let m = 0; for (let i = 1; i < 4800; i++) m = Math.max(m, Math.abs(loop.L[i] - loop.L[i - 1])); return m.toFixed(4); })());
