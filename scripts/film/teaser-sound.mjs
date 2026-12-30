/** The sound of teaser.html: ten seconds whose tail runs on into the start, so the loop has no seam. node scripts/film/teaser-sound.mjs out.wav */
import { writeFileSync } from "node:fs";
import { SR, TAU, Bus, midi, cents, clamp, saw, lowpass, bandpass, rng, glass, hall, master, wav } from "../sound/dsp.mjs";

const LOOP = 10, LEN = 16, CUT1 = 2, CUT2 = 3.75, HIT = 5.5;
const lin = (t, a, b) => clamp((t - a) / (b - a), 0, 1), soft = (x) => x * x * (3 - 2 * x), gate = (len, a, r) => (t) => soft(lin(t, 0, a)) * soft(clamp((len + r - t) / r, 0, 1));
const beds = new Bus(LEN), low = new Bus(LEN), near = new Bus(LEN), far = new Bus(LEN);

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
const noise = (seed, f, q) => bandpass(rng(Math.round(seed)), f, q);
/** The big hits: a falling sub, a crack, stones and air around it. */
function boom(t, g, len = 1) {
  let p = 0; low.add(t, 4, (x) => { p += (TAU * (30 + 95 * Math.exp(-x / 0.06))) / SR; return Math.tanh(Math.sin(p) * 1.8) * Math.exp(-x / (0.8 * len)); }, 0, 0.8 * g);
  for (const s of [-1, 1]) { const n = lowpass(rng(Math.round(t * 97) + 3 + s), (x) => 9000 * Math.exp(-x / 0.16) + 130, 0.6); far.add(t, 3, (x) => n(x) * Math.exp(-x / (0.55 * len)), s * 0.8, 0.5 * g); const c = noise(t * 13 + s + 2, () => 2400, 0.5); near.add(t, 0.4, (x) => c(x) * Math.exp(-x / 0.03), s * 0.4, 0.5 * g); }
}
/** Low brass that opens and closes: the threat of every trailer. */
function braam(t, note, g, len) { for (const [n, k] of [[note, 1], [note + 12, 0.55], [note + 19, 0.3]]) wall(beds, t, len, n, 0.3 * g * k, { a: 0.03, r: 1.2, drive: 3, wide: 9, cut: (x) => 160 + 1900 * Math.min(1, x / 0.09) * Math.exp(-x / 0.55), bend: (x) => -0.25 * Math.exp(-x / 0.05) }); }
/** A lamp gliding over metal: air that passes from one side to the other, with a thin singing edge. */
function glide(mid, len, side, g, note) {
  const n = noise(mid * 211, (x) => 260 + 2300 * Math.sin(Math.PI * clamp(x / len, 0, 1)), 0.9), shape = (x) => Math.sin(Math.PI * clamp(x / len, 0, 1)) ** 2, pan = (x) => side * (1 - 2 * x / len);
  near.add(mid - len / 2, len, (x) => n(x) * shape(x), pan, 0.55 * g);
  for (const [k, a] of [[1, 1], [2.76, 0.5], [5.4, 0.25]]) far.add(mid - len / 2, len, (x) => Math.sin(TAU * midi(note) * k * x + 2 * Math.sin(TAU * 0.7 * x)) * shape(x) ** 2 * a, pan, 0.12 * g);
}
const drum = (t, g, n = 38) => { let p = 0; const s = (x) => { p += (TAU * midi(n) * (1 + 0.9 * Math.exp(-x / 0.025))) / SR; return Math.tanh(Math.sin(p) * 1.8) * Math.exp(-x / 0.3); }; low.add(t, 1.2, s, 0, 0.5 * g); const c = noise(t * 77, () => 900, 0.6); far.add(t, 0.4, (x) => c(x) * Math.exp(-x / 0.05), 0, 0.5 * g); };

// the ground: a deep D that never stops, not even over the seam
for (const [n, g] of [[26, 0.34], [33, 0.12], [38, 0.13]]) wall(low, 0, LOOP - 0.8, n, g, { a: 1.2, r: 1.2, wide: 5, cut: (t) => 120 + 60 * Math.sin(TAU * t / 5) + (t > CUT2 && t < HIT ? 260 * lin(t, CUT2, HIT) : 0) });
for (const s of [-1, 1]) { const w = noise(41 + s, (t) => 420 + 160 * Math.sin(TAU * t / 5 + s), 0.5); far.add(0, LOOP + 1, (t) => w(t) * gate(LOOP - 1, 1, 1)(t), s, 0.09); }

// two close looks: light over the edges
glide(0.85, 1.3, -1, 0.9, 74); glide(1.7, 1, 1, 1.1, 81);
boom(CUT1, 0.75); braam(CUT1, 26, 0.8, 0.7); glide(2.65, 1.2, 1, 0.9, 77); glide(3.35, 0.9, -1, 0.8, 84);

// the logo as a shadow in front of the light, everything pulls towards the hit
boom(CUT2, 0.95); braam(CUT2, 22, 1, 0.9);
[[4.25, 0.35], [4.625, 0.45], [4.75, 0.35], [5, 0.6], [5.125, 0.45], [5.25, 0.75], [5.3125, 0.55], [5.375, 0.8]].forEach(([t, g], i) => drum(t, g, i % 2 ? 36 : 38));
choir(CUT2 + 0.2, HIT - CUT2 - 0.35, 62, 0.13, 1.2, 0.08); choir(CUT2 + 0.6, HIT - CUT2 - 0.75, 69, 0.11, 0.9, 0.08);
wall(beds, CUT2 + 0.3, HIT - CUT2 - 0.42, 50, 0.1, { a: 1.2, r: 0.05, cut: (t) => 300 + 6500 * lin(t, 0, 1.4) ** 3, bend: (t) => 12 * lin(t, 0, 1.4) ** 2 });
for (const s of [-1, 1]) { const up = noise(19 + s, (x) => 300 + 8000 * lin(x, 0, 1.6) ** 2.4, 1); near.add(HIT - 1.7, 1.62, (x) => up(x) * lin(x, 0, 1.6) ** 2.6, s * 0.75, 0.85); }
// the star falls: a whistle from above that comes closer
{ let p = 0; near.add(4.5, HIT - 4.56, (x) => { const k = x / 0.94; p += (TAU * (3400 - 2300 * k * k)) / SR; return Math.sin(p + 0.6 * Math.sin(p * 2.01)) * k ** 3; }, (x) => -0.5 + x, 0.13); }

// the hit: SUBNET stands in the light, D minor opens to B flat with everything on top
boom(HIT, 1.5, 1.9); braam(HIT, 22, 1.25, 1.5);
for (const n of [46, 53, 58, 62, 65, 69, 72]) wall(beds, HIT, 1.9, n, 0.075, { a: 0.008, r: 2.2, wide: 15, cut: (t) => 7800 * Math.exp(-t / 0.9) + 420 });
[58, 65, 70, 74, 77].forEach((n) => choir(HIT, 2.2, n, 0.13, 0.05, 1.9));
[[0, 89, 1], [0.03, 94, 0.8], [0.06, 101, 0.7], [0.9, 86, 0.5], [1.15, 89, 0.5], [1.4, 93, 0.55], [1.65, 96, 0.6]].forEach(([d, n, g], i) => { near.add(HIT + d, 3, glass(midi(n), { ring: 1.3, bright: 0.8 }), i % 2 ? 0.35 : -0.25, 0.15 * g); far.add(HIT + d, 3, glass(midi(n), { ring: 1.8 }), 0, 0.2 * g); });
for (let i = 0; i < 26; i++) { const r = rng(i * 77 + 5), t = HIT + 0.05 + 1.6 * r() ** 2; far.add(t, 1, glass(midi([89, 94, 98, 101, 106][Math.floor(Math.abs(r()) * 5)]), { ring: 0.4, bright: 0.5 }), r(), 0.06); } // sparks
glide(6.9, 1.8, -1, 0.7, 82); // the bright band over the name

// lights out: the power falls, the ground stays
{ let p = 0; low.add(9.05, 1.3, (x) => { p += (TAU * (118 * Math.exp(-x / 0.45) + 30)) / SR; return Math.tanh(Math.sin(p) * 1.6) * gate(0.5, 0.03, 0.8)(x); }, 0, 0.42); const c = noise(5, (x) => 2600 * Math.exp(-x / 0.12) + 200, 0.8); near.add(9.08, 0.6, (x) => c(x) * Math.exp(-x / 0.1), 0, 0.5); }

const room = new Bus(LEN), out = new Bus(LEN);
for (const [bus, dry, send] of [[beds, 0.9, 0.35], [low, 0.85, 0.05], [near, 0.8, 0.45], [far, 0.15, 0.9]]) { out.mix(bus, dry); room.mix(bus, send); }
out.mix(hall(room, { time: 4.2, tone: 6500, pre: 0.03 }), 0.95);
// phones have no sub: the low end also speaks an octave higher
for (const ch of [out.L, out.R]) { const a = 1 - Math.exp((-TAU * 110) / SR); let s = 0; for (let i = 0; i < out.n; i++) { s += a * (ch[i] - s); ch[i] += 0.35 * Math.tanh(s * 3) * Math.abs(Math.tanh(s * 3)); } }
// a breath of silence right before the hit
for (let i = 0; i < out.n; i++) { const t = i / SR; if (t > HIT - 0.1 && t < HIT) { const k = 0.06 + 0.94 * lin(t, HIT - 0.07, HIT - 0.1); out.L[i] *= k; out.R[i] *= k; } }
// what rings on after ten seconds belongs to the start of the next round
const loop = new Bus(LOOP); for (let i = 0; i < out.n; i++) { const fade = 1 - lin(i / SR, LEN - 1.5, LEN); loop.L[i % loop.n] += out.L[i] * fade; loop.R[i % loop.n] += out.R[i] * fade; }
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
console.log("half seconds:", Array.from({ length: 20 }, (_, i) => db(i / 2, i / 2 + 0.5)).join(" ")); console.log("seam jump:", Math.abs(loop.L[0] - loop.L[loop.n - 1]).toFixed(4), "typical step:", (() => { let m = 0; for (let i = 1; i < 4800; i++) m = Math.max(m, Math.abs(loop.L[i] - loop.L[i - 1])); return m.toFixed(4); })());
