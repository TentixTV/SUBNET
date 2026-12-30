/** The sound of teaser.html: twenty-four deep seconds that rise out of silence and sink back into it, so the loop has no seam. node scripts/film/teaser-sound.mjs out.wav */
import { writeFileSync } from "node:fs";
import { SR, TAU, Bus, midi, cents, clamp, saw, lowpass, bandpass, rng, glass, hall, master, wav } from "../sound/dsp.mjs";

const LOOP = 24, LEN = 30, CUTS = [4.8, 8.8, 12.2, 15.6], PEAK = 18.6, BLACK = 21.6;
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
/** The ground lifts and sinks: bass that rolls in and out like a wave, without any blow. */
function wave(mid, g, note = 26, up = 1.5, down = 2.6) {
  const env = (x) => (x < up ? soft(x / up) : Math.exp(-(((x - up) / down) ** 2) * 2.2)), f = midi(note); let p = 0;
  low.add(mid - up, up + down * 2, (x) => { p += (TAU * f * (1 + 0.05 * Math.sin(TAU * 0.35 * x))) / SR; return Math.tanh((Math.sin(p) + 0.35 * Math.sin(2 * p + 0.4)) * 1.3) * env(x); }, 0, 0.5 * g);
  for (const s of [-1, 1]) { const roll = lowpass(rng(Math.round(mid * 41) + 9 + s), (x) => 70 + 150 * env(x), 0.7); low.add(mid - up, up + down * 2, (x) => roll(x) * env(x) * (0.7 + 0.3 * Math.sin(TAU * 0.9 * x + s)), s * 0.8, 1.3 * g); }
}
/** The one great moment: weight that lands softly and carries on for seconds. */
function bloom(t, g) {
  let p = 0; low.add(t - 0.05, 6, (x) => { p += (TAU * (36.7 + 30 * Math.exp(-x / 0.35))) / SR; return Math.tanh(Math.sin(p) * 1.9) * soft(lin(x, 0, 0.12)) * Math.exp(-x / 1.9); }, 0, 0.8 * g);
  for (const s of [-1, 1]) { const n = lowpass(rng(Math.round(t * 97) + 3 + s), (x) => 1500 * Math.exp(-x / 0.5) + 90, 0.6); far.add(t - 0.05, 5, (x) => n(x) * soft(lin(x, 0, 0.09)) * Math.exp(-x / 1.3), s * 0.8, 0.6 * g); }
}
/** The logo passes left and right of the camera: heavy air, first rising, then falling. */
function pass(t, g) { for (const s of [-1, 1]) { const n = noise(t * 23 + s, (x) => 130 + 620 * Math.exp(-(((x - 1.6) / 0.45) ** 2)), 0.9); near.add(t - 1.6, 3.4, (x) => n(x) * Math.exp(-(((x - 1.6) / (x < 1.6 ? 0.6 : 0.5)) ** 2)), (x) => s * (0.2 + 0.75 * lin(x, 0.9, 1.9)), 1.1 * g); } }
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
for (const [n, g] of [[26, 0.4], [38, 0.17], [33, 0.12]]) wall(low, 0, BLACK - 0.6, n, g, { a: 2.6, r: 1.6, wide: 7, cut: (t) => 130 + 45 * Math.sin(TAU * t / 9) + 210 * Math.exp(-(((t - PEAK) / 1.5) ** 2)) });
for (const s of [-1, 1]) { const w = noise(41 + s, (t) => 260 + 110 * Math.sin(TAU * t / 8 + s), 0.5); far.add(0, LOOP, (t) => w(t) * gate(BLACK, 2.4, 2)(t), s, 0.16); }
growl(1.2, 2.6, 26, 0.3, 1.6, 1.2); growl(5.4, 2.6, 22, 0.4, 1.5, 1.2); growl(9.4, 2.2, 31, 0.3, 1.3, 1.2); growl(12.8, 2.4, 21, 0.5, 2, 0.8); growl(16.2, 3.2, 26, 0.62, 2, 1.8);

// D minor, B flat, G minor, A that wants home; when the light stands behind the logo everything opens into B flat over D and comes to rest on D
[[0.4, 4.1, [38, 45], 0.28], [4.6, 3.9, [34, 41, 50], 0.34], [8.6, 3.3, [31, 38, 46, 50], 0.36], [12, 3.5, [33, 40, 45, 52], 0.4], [15.4, 3, [26, 38, 45, 53], 0.38], [18.35, 2.1, [26, 38, 46, 50, 53, 57], 0.5], [20.3, 1.3, [26, 38, 45], 0.3]]
  .forEach(([t, len, notes, g], i) => notes.forEach((n) => strings(t, len, n, g * (n > 47 ? 0.62 : 1), { a: i === 5 ? 0.7 : 1.4, r: 1.7, peak: i === 3 ? 0.85 : i === 5 ? 0.3 : 0.5, dark: [700, 850, 900, 1300, 1000, 2100, 700][i] })));
// one cello sings above it, slow, a question and its answer
[[2.4, 2.2, 50], [4.7, 2, 53], [6.7, 1.9, 52], [8.7, 1.7, 50], [10.4, 1.7, 46], [12.2, 1.7, 49], [13.9, 1.6, 52], [15.6, 1.4, 53], [17, 1.4, 57], [18.5, 2, 62], [20.4, 1, 57]].forEach(([t, len, n], i) => strings(t, len, n, i > 6 ? 0.34 : 0.26, { a: 0.5, r: 0.8, peak: 0.45, dark: 1500 }));
[46, 50].forEach((n) => choir(5.4, 2.4, n, 0.09, 1.4, 1.4)); [45, 52, 57].forEach((n) => choir(12.8, 2.5, n, 0.13, 2, 0.8)); [38, 45, 50, 53].forEach((n) => choir(16, 2.4, n, 0.14, 1.8, 1)); [38, 46, 50, 53, 58, 62].forEach((n) => choir(PEAK - 0.35, 1.9, n, 0.19, 0.6, 2));

// bass rolls over every cut and lands softly; the great moment has the most weight
wave(CUTS[0], 0.7, 22); wave(CUTS[1], 0.7, 31); wave(CUTS[2], 0.75, 33); wave(CUTS[3] + 0.3, 0.85, 26); wave(BLACK - 0.7, 0.8, 26, 1.2, 1.5);
CUTS.forEach((c) => bloom(c, 0.55)); bloom(PEAK, 1.2); inhale(PEAK, 2.6, 0.8); pass(15.05, 0.8);
{ let p = 0; low.add(BLACK - 0.9, 3, (x) => { p += (TAU * (30 + 44 * Math.exp(-x / 0.9))) / SR; return Math.tanh(Math.sin(p) * 1.5) * gate(0.8, 0.6, 1.6)(x); }, 0, 0.4); } // the light sinks away
current(1, 3.6, 0.5, 0.6, -0.4); current(4.9, 3.8, 1, -0.7, 0.8); current(15.8, 5.2, 0.6, -0.8, 0.8);
call(1.7, 50, 0.6); call(9.9, 57, 0.6); call(22, 50, 0.6); call(22.5, 38, 0.7);

const room = new Bus(LEN), out = new Bus(LEN);
for (const [bus, dry, send] of [[beds, 0.9, 0.35], [low, 0.85, 0.05], [near, 0.8, 0.45], [far, 0.15, 0.9]]) { out.mix(bus, dry); room.mix(bus, send); }
out.mix(hall(room, { time: 5.5, tone: 2600, pre: 0.045 }), 0.95);
// phones have no sub: the low end also speaks an octave higher
for (const ch of [out.L, out.R]) { const a = 1 - Math.exp((-TAU * 110) / SR); let s = 0; for (let i = 0; i < out.n; i++) { s += a * (ch[i] - s); ch[i] += 0.35 * Math.tanh(s * 3) * Math.abs(Math.tanh(s * 3)); } }
// out of silence at the start, and in the black screen everything grows quieter until nothing is left
const loop = new Bus(LOOP); for (let i = 0; i < loop.n; i++) { const t = i / SR, k = soft(lin(t, 0, 3)) * soft(1 - lin(t, BLACK - 0.1, LOOP - 0.05)); loop.L[i] = out.L[i] * k; loop.R[i] = out.R[i] * k; }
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
