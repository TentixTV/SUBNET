/** The music of the intro film: 120 bpm, every hit sits on a cut of film.html. node scripts/film/music.mjs out.wav */
import { writeFileSync } from "node:fs";
import { SR, TAU, Bus, midi, cents, clamp, env, saw, lowpass, bandpass, rng, glass, string, hall, master, wav } from "../sound/dsp.mjs";

const LEN = 38, B = 0.5, dry = new Bus(LEN), pump = new Bus(LEN), wet = new Bus(LEN), drums = new Bus(LEN);
const lin = (t, a, b) => clamp((t - a) / (b - a), 0, 1);
// one chord every two bars: Dm, Bb, F, C and home on D major
const chord = (t) => (t < 4 ? [38, 50, 57, 62, 65] : t >= 32 ? [38, 50, 57, 62, 66, 69] : [[38, 50, 57, 62, 65, 69], [34, 46, 58, 62, 65, 70], [41, 53, 57, 60, 65, 69], [36, 48, 55, 60, 64, 67]][Math.floor((t - 4) / 2) % 4]);

// --- pads: wide saws that open up with the picture
for (let t0 = 0; t0 < 38; t0 += t0 < 4 ? 4 : t0 < 32 ? 2 : 6) {
  const len = t0 < 4 ? 4 : t0 < 32 ? 2 : 6, big = t0 >= 4;
  chord(t0).slice(1).forEach((n, k) => [-11, 0, 11].forEach((c, j) => {
    const o = saw(midi(n) * cents(c + k)), cut = (t) => { const T = t0 + t; return T < 4 ? 220 + 900 * lin(T, 0, 4) ** 2 : T < 28 ? 1500 + 2400 * lin(T, 8, 28) : T < 32 ? 900 + 6500 * lin(T, 28, 32) ** 2 : 4800 * Math.exp(-(T - 32) / 3) + 500; };
    pump.add(t0, len + 0.35, ((f) => (t) => f(t) * Math.min(1, t / 0.05) * clamp((len + 0.35 - t) / 0.35, 0, 1) * (t0 >= 32 ? Math.exp(-t / 3.2) : 1))(lowpass(o, cut, 0.8)), (j - 1) * 0.8, (big ? 0.040 : 0.030));
  }));
}
// --- bass: off-beat eighths, a deep slide on the big hits
for (let t = 8; t < 28; t += B / 2) {
  const n = chord(t)[0], i = Math.round(t / (B / 2)), up = i % 8 === 7 ? 12 : 0;
  if (i % 2 === 0 && i % 8 !== 0) continue;
  const f = midi(n + up), o = saw(f), o2 = saw(f * 1.006);
  pump.add(t, 0.27, lowpass((x) => (o(x) + o2(x)) * 0.5 + Math.sin(TAU * f * x) * 0.9, (x) => 260 + 1500 * Math.exp(-x / 0.06), 1.4), 0, 0.30 * 1);
}
const boom = (t, g = 1) => { let p = 0; drums.add(t, 3.2, (x) => { p += (TAU * (33 + 95 * Math.exp(-x / 0.055))) / SR; return Math.sin(p) * Math.exp(-x / 0.95); }, 0, 0.95 * g); const n = rng(Math.round(t * 97) + 3); wet.add(t, 2.4, lowpass(n, (x) => 5200 * Math.exp(-x / 0.35) + 180, 0.6), 0, 0.42 * g); };
[[4, 1.1], [8, 0.55], [12, 0.45], [16, 0.45], [20, 0.45], [24, 0.6], [28, 0.8], [32, 1.25]].forEach(([t, g]) => boom(t, g));
// --- drums
const kick = (t, g = 1) => { let p = 0; drums.add(t, 0.34, (x) => { p += (TAU * (47 + 190 * Math.exp(-x / 0.022))) / SR; return Math.sin(p) * Math.exp(-x / 0.12) + 0.3 * Math.exp(-x / 0.003); }, 0, 0.80 * g); };
const clap = (t, g = 1) => { const n = bandpass(rng(Math.round(t * 131)), () => 1700, 0.9); const s = (x) => n(x) * ([0, 0.011, 0.023].reduce((m, d) => m + (x >= d ? Math.exp(-(x - d) / 0.007) : 0), 0) * 0.55 + Math.exp(-x / 0.10)); drums.add(t, 0.4, s, 0, 0.52 * g); wet.add(t, 0.4, bandpass(rng(Math.round(t * 57)), () => 2300, 0.8), 0, 0.12 * g); };
const hat = (t, g, open) => { const n = rng(Math.round(t * 1009)); let l = 0; drums.add(t, open ? 0.22 : 0.06, (x) => { const v = n(), h = v - l; l = v; return h * Math.exp(-x / (open ? 0.07 : 0.016)); }, Math.sin(t * 9) * 0.4, g); };
for (let t = 8; t < 28; t += B) { kick(t); if (Math.round(t / B) % 2) clap(t); hat(t + B / 2, 0.16, true); for (let i = 0; i < 4; i++) hat(t + (i * B) / 4, i % 2 ? 0.05 : 0.08); }
for (let t = 24; t < 28; t += B) kick(t + B * 0.75, 0.55);
// the heartbeat before it all starts
[0.5, 0.72, 2, 2.22, 3, 3.2].forEach((t, i) => kick(t, i % 2 ? 0.35 : 0.55));
// a drum roll that gets faster and faster towards the light
for (let t = 28.5; t < 31.75; t += t < 30 ? 0.25 : t < 31 ? 0.125 : 0.0625) { clap(t, 0.18 + 0.6 * lin(t, 28.5, 31.75) ** 2); }
for (let t = 28; t < 31.5; t += 1) kick(t, 0.8);
// --- melody: a small bell motif that everybody can hum, an octave of strings below
const tune = [[0, 74], [0.75, 77], [1.5, 81], [2, 79], [2.75, 77], [3.5, 74], [4, 77], [4.75, 81], [5.5, 84], [6, 83], [6.75, 79], [7.5, 76]];
for (const o of [8, 16, 24]) for (const [b, n] of tune) { const t = o + b * (o === 24 ? 0.5 : 1); if (o === 24 && b >= 8) continue; const g = o === 8 ? 0.7 : 1; dry.add(t, 1.6, glass(midi(n), { ring: 0.8, bright: 0.9 }), Math.sin(b * 3) * 0.4, 0.15 * g); wet.add(t, 1.6, glass(midi(n), { ring: 1.1 }), 0, 0.10 * g); wet.add(t, 1.6, string(midi(n - 12), { bright: 0.8, ring: 1.4 }), 0.2, 0.12 * g); if (o > 8) { const l = saw(midi(n)), m = saw(midi(n) * 1.005); pump.add(t, 0.42, lowpass((x) => l(x) + m(x), (x) => 900 + 3600 * Math.exp(-x / 0.12), 1), -0.2, 0.055); } }
// sixteenth arpeggio, brighter from scene to scene
for (let t = 4; t < 31.9; t += B / 4) { const c = chord(t).slice(1), i = Math.round(t / (B / 4)), n = c[[0, 2, 1, 3, 2, 4, 3, 1][i % 8] % c.length] + 12, f = midi(n), o = saw(f); const g = t < 8 ? 0.05 * lin(t, 4, 8) + 0.015 : t < 28 ? 0.055 : 0.05 + 0.04 * lin(t, 28, 32); pump.add(t, 0.2, lowpass(o, (x) => (700 + 3800 * lin(t, 4, 30)) * Math.exp(-x / 0.05) + 300, 1.6), i % 2 ? 0.65 : -0.65, g); }
// the last chord rings out in bells
[62, 69, 74, 78, 81, 86, 90].forEach((n, i) => { dry.add(33 + i * 0.09, 5, glass(midi(n), { ring: 2.4, bright: 0.8 }), (i - 3) / 4, 0.12); wet.add(33 + i * 0.09, 5, glass(midi(n), { ring: 2.4 }), 0, 0.12); });
for (let i = 0; i < 26; i++) { const r = rng(i * 77 + 5); const t = 32.4 + 4.6 * Math.abs(r()), n = [86, 90, 93, 98, 102][Math.floor(Math.abs(r()) * 5)]; wet.add(t, 1.5, glass(midi(n), { ring: 0.7, bright: 0.4 }), r(), 0.035); }
// --- air: risers into the hits and a whoosh for every pane
const rise = (a, b, g) => { const n = rng(Math.round(a * 31) + 11); wet.add(a, b - a, bandpass(n, (x) => 250 + 7500 * (x / (b - a)) ** 2.4, 1.3), (x) => Math.sin(x * 5) * 0.5, 0); const m = bandpass(rng(Math.round(b * 19)), (x) => 250 + 7500 * (x / (b - a)) ** 2.4, 1.1); dry.add(a, b - a, (x) => m(x) * (x / (b - a)) ** 2.5, (x) => Math.sin(x * 4) * 0.6, g); };
rise(1.6, 3.96, 0.8); rise(7, 7.98, 0.4); rise(11.2, 11.98, 0.35); rise(15.2, 15.98, 0.35); rise(19.2, 19.98, 0.35); rise(23, 23.98, 0.45); rise(28.6, 31.94, 1.0);
{ let p = 0; dry.add(29, 2.95, (x) => { p += midi(50 + 24 * (x / 2.95) ** 1.6) / SR; return (2 * (p % 1) - 1) * (x / 2.95) ** 2; }, 0, 0.09); }
const whoosh = (t, g, side) => { const n = bandpass(rng(Math.round(t * 211)), (x) => 500 + 3200 * Math.sin(Math.PI * clamp(x / 0.5, 0, 1)), 1.2); dry.add(t - 0.14, 0.5, (x) => n(x) * Math.sin(Math.PI * clamp(x / 0.5, 0, 1)) ** 2, (x) => side * (1 - x * 4), g); };
[4, 8, 12, 12.9, 13.9, 14.9, 16, 20, 32].forEach((t, i) => whoosh(t, 0.4, i % 2 ? 0.8 : -0.8));
for (let i = 0; i < 8; i++) whoosh(24 + i * B, 0.42, i % 2 ? 0.8 : -0.8);
// little pops for the messages and the stickers
[8.5, 9, 9.5, 10, ...Array.from({ length: 6 }, (_, i) => 20.5 + i * 0.25)].forEach((t, i) => { let p = 0; dry.add(t, 0.12, (x) => { p += (TAU * (420 + 60 * (i % 6) + 900 * x * 8)) / SR; return Math.sin(p) * Math.exp(-x / 0.03); }, i % 2 ? 0.4 : -0.4, 0.22); });

// --- mix: everything soft ducks under the kick
for (let i = 0; i < pump.n; i++) { const t = i / SR, d = t >= 8 && t < 28 ? 1 - 0.62 * Math.exp(-(t % B) / 0.11) : 1; pump.L[i] *= d; pump.R[i] *= d; }
const out = new Bus(LEN);
wet.mix(pump, 0.28); wet.mix(dry, 0.25); wet.mix(drums, 0.05);
const room = hall(wet, { time: 2.8, tone: 7000 });
out.mix(pump, 1); out.mix(dry, 1); out.mix(drums, 0.85); out.mix(room, 0.62);
// a breath of silence right before the two biggest hits
for (let i = 0; i < out.n; i++) { const t = i / SR; for (const h of [4, 32]) if (t > h - 0.09 && t < h) { out.L[i] *= 0.12; out.R[i] *= 0.12; } }
for (let i = 0; i < out.n; i++) { out.L[i] = Math.tanh(out.L[i] * 1.15); out.R[i] = Math.tanh(out.R[i] * 1.15); }
master(out, { fade: 2.2, peakDb: -1 });
writeFileSync(process.argv[2], wav(out));
const db = []; for (let s = 0; s < LEN; s += 2) { let e = 0; for (let i = s * SR; i < (s + 2) * SR; i++) e += out.L[i] ** 2 + out.R[i] ** 2; db.push((10 * Math.log10(e / (4 * SR) + 1e-9)).toFixed(1)); }
console.log("loudness per 2 s:", db.join(" "));
