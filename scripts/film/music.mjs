/** The music of the intro film: 120 bpm, every hit sits on a cut of film.html. node scripts/film/music.mjs out.wav */
import { writeFileSync } from "node:fs";
import { SR, TAU, Bus, midi, cents, clamp, saw, lowpass, bandpass, rng, glass, string, hall, master, wav } from "../sound/dsp.mjs";

const LEN = 38, B = 0.5, HOME = 32;
const lin = (t, a, b) => clamp((t - a) / (b - a), 0, 1), soft = (x) => x * x * (3 - 2 * x);
const beds = new Bus(LEN), lead = new Bus(LEN), low = new Bus(LEN), drums = new Bus(LEN), near = new Bus(LEN), far = new Bus(LEN);
const kicks = [];

// F major, one chord per bar: IV V vi I/3 climbs through the film and only comes home when the logo stands
const Bb = [34, 58, 62, 65, 69, 72], C = [36, 55, 60, 64, 67, 74], Dm = [38, 57, 62, 65, 69, 76], FA = [33, 57, 60, 65, 67, 72], F = [29, 57, 60, 65, 67, 69, 72];
const chord = (t) => t < 4 ? Dm : t < 6 ? Bb : t < 8 ? C : t < 28 ? [Bb, C, Dm, FA][Math.floor((t - 8) / 2) % 4] : t < 30 ? Bb : t < HOME ? C : F;

// ---------------------------------------------------------------- instruments
/** Attack, full length, release. */
const gate = (len, a, r) => (t) => soft(clamp(t / a, 0, 1)) * soft(clamp((len + r - t) / r, 0, 1));
/** Seven detuned saws, different on both sides: the wide wall of a big synth. */
function wall(bus, t0, len, note, gain, { a = 0.02, r = 0.25, cut = () => 6000, wide = 14, q = 0.75, glide = 0 } = {}) {
  const env = gate(len, a, r), f = (c) => (t) => midi(note) * cents(c - glide * 100 * Math.exp(-t / 0.035));
  for (const side of [-1, 1]) {
    const v = [-1, -0.55, 0.1 * side, 0.6, 1].map((d, i) => saw(f(d * wide + side * (i - 2) * 1.3)));
    bus.add(t0, len + r, lowpass((t) => env(t) * v.reduce((s, o) => s + o(t), 0) * 0.3, cut, q), side * 0.88, gain);
  }
}
/** Voices singing "ah": a buzzing source through the resonances of a mouth, with a little vibrato. */
function choir(bus, t0, len, note, gain, { a = 0.35, r = 0.6 } = {}) {
  const env = gate(len, a, r), n = note * 7;
  for (const side of [-1, 1]) {
    const v = [0, 1, 2].map((i) => saw((t) => midi(note) * cents((i - 1) * 9 + side * 4 + 13 * lin(t, 0.15, 0.8) * Math.sin(TAU * (4.9 + 0.23 * i) * t + n + i * 2 + side))));
    const src = () => { let last = -1, x = 0; return (t) => (t === last ? x : ((last = t), (x = v[0](t) + v[1](t) + v[2](t)))); }, s = src();
    const mouth = [[740, 7, 1], [1180, 9, 0.62], [2750, 11, 0.3], [3500, 12, 0.16]].map(([f, q, g]) => [bandpass(s, () => f, q), g]), body = lowpass(s, () => 420, 0.7);
    bus.add(t0, len + r, (t) => env(t) * (body(t) * 0.35 + mouth.reduce((m, [b, g]) => m + b(t) * g, 0)), side * 0.75, gain);
  }
}
const kick = (t, g = 1) => {
  kicks.push([t, g]); let p = 0; const n = rng(Math.round(t * 71) + 9);
  drums.add(t, 0.42, (x) => { p += (TAU * (46 + 74 * Math.exp(-x / 0.045) + 260 * Math.exp(-x / 0.009))) / SR; return Math.tanh(Math.sin(p) * 1.7) * Math.exp(-x / 0.15) * 0.8 + n() * Math.exp(-x / 0.0025) * 0.16; }, 0, 0.86 * g);
};
const snare = (t, g = 1) => {
  const n = bandpass(rng(Math.round(t * 131) + 1), () => 2100, 0.55), top = rng(Math.round(t * 333) + 2); let p = 0, l = 0;
  drums.add(t, 0.38, (x) => { p += (TAU * (184 + 90 * Math.exp(-x / 0.012))) / SR; const v = top(), h = v - l; l = v; return Math.sin(p) * Math.exp(-x / 0.055) * 0.55 + n(x) * Math.exp(-x / 0.10) * 0.95 + h * Math.exp(-x / 0.045) * 0.13; }, 0, 0.62 * g);
  far.add(t, 0.3, bandpass(rng(Math.round(t * 57) + 4), () => 1900, 0.7), 0, 0.16 * g);
};
const hat = (t, g, open) => {
  const n = rng(Math.round(t * 1009) + 6), hp = bandpass(n, () => 9500, 0.8);
  drums.add(t, open ? 0.26 : 0.07, (x) => hp(x) * Math.min(1, x / 0.001) * Math.exp(-x / (open ? 0.075 : 0.017)), Math.sin(t * 9) * 0.45, g * 1.5);
};
const tom = (t, n, g, pan) => { let p = 0; const s = (x) => { p += (TAU * midi(n) * (1 + 0.6 * Math.exp(-x / 0.03))) / SR; return Math.tanh(Math.sin(p) * 1.4) * Math.exp(-x / 0.24); }; drums.add(t, 0.8, s, pan, 0.42 * g); p = 0; far.add(t, 0.8, s, pan, 0.16 * g); };
/** A big hit: a falling sub, a low crack and the air around it. */
const boom = (t, g = 1) => {
  let p = 0; low.add(t, 3.2, (x) => { p += (TAU * (31 + 70 * Math.exp(-x / 0.07))) / SR; return Math.tanh(Math.sin(p) * 1.5) * Math.exp(-x / 0.9); }, 0, 0.62 * g);
  for (const s of [-1, 1]) far.add(t, 2.6, lowpass(rng(Math.round(t * 97) + 3 + s), (x) => 7500 * Math.exp(-x / 0.28) + 160, 0.6), s * 0.8, 0.30 * g);
};
const crash = (t, g) => { for (const s of [-1, 1]) { const n = bandpass(rng(Math.round(t * 411) + 8 + s), () => 7200, 0.45); near.add(t, 2.4, (x) => n(x) * Math.exp(-x / 0.55) * Math.min(1, x / 0.002), s * 0.8, 0.20 * g); } };
const rise = (a, b, g) => {
  for (const s of [-1, 1]) { const n = bandpass(rng(Math.round(b * 19) + 20 + s), (x) => 300 + 8200 * (x / (b - a)) ** 2.2, 1.1); near.add(a, b - a, (x) => n(x) * (x / (b - a)) ** 2.4, s * 0.7, 0.42 * g); }
};
/** A cymbal played backwards, sucks into the cut. */
const suck = (b, len, g) => { for (const s of [-1, 1]) { const n = bandpass(rng(Math.round(b * 77) + s + 2), () => 5600, 0.5); near.add(b - len, len, (x) => n(x) * Math.exp((x - len) / (len * 0.2)), s * 0.8, 0.30 * g); } };
const whoosh = (t, g, side) => { const n = bandpass(rng(Math.round(t * 211)), (x) => 400 + 2600 * Math.sin(Math.PI * clamp(x / 0.5, 0, 1)), 1.1); near.add(t - 0.16, 0.5, (x) => n(x) * Math.sin(Math.PI * clamp(x / 0.5, 0, 1)) ** 2, (x) => side * (1 - x * 4), g); };
/** The bell that carries the tune: glass on top of a soft string. */
const bell = (t, n, g, ring = 1) => { near.add(t, 2.2 * ring, glass(midi(n), { ring: 0.85 * ring, bright: 0.75 }), Math.sin(n) * 0.25, 0.15 * g); far.add(t, 2.2 * ring, glass(midi(n), { ring: 1.2 * ring }), 0, 0.10 * g); near.add(t, 1.6, string(midi(n - 12), { bright: 0.6, ring: 1.3 }), -0.15, 0.13 * g); };

// ---------------------------------------------------------------- 0 to 4 s: alone in space
[38, 45].forEach((n) => wall(beds, 0, 3.9, n, 0.10, { a: 1.6, r: 0.1, cut: (t) => 160 + 1500 * lin(t, 0, 4) ** 2.4, wide: 9 }));
[62, 69, 76].forEach((n, i) => choir(far, 0.6 + i * 0.35, 3.2 - i * 0.35, n, 0.07, { a: 1.4, r: 0.15 }));
[[0.7, 81], [1.45, 77], [2.1, 84], [2.85, 81], [3.35, 88]].forEach(([t, n], i) => bell(t, n, 0.55 + i * 0.08, 1.2));
[0.5, 0.72, 2, 2.22, 3, 3.2].forEach((t, i) => kick(t, i % 2 ? 0.30 : 0.48)); // a heartbeat
rise(1.8, 3.94, 0.9); suck(3.94, 1.2, 0.9);

// ---------------------------------------------------------------- 4 to 8 s: the logo is born
[[4, 1.15], [8, 0.75], [12, 0.45], [16, 0.6], [20, 0.75], [24, 0.7], [28, 0.7], [HOME, 1.3]].forEach(([t, g]) => { boom(t, g); crash(t, g); });
for (const t of [4, 6]) { const c = chord(t); c.slice(1).forEach((n) => { wall(beds, t, 1.9, n, 0.050, { a: 0.03, r: 0.3, cut: (x) => 900 + 2600 * lin(t + x, 4, 8) + 4200 * Math.exp(-x / 0.35) }); choir(far, t, 1.9, n, 0.085, { a: 0.12, r: 0.4 }); }); wall(low, t, 1.9, c[0] + (c[0] < 33 ? 12 : 0), 0.20, { a: 0.02, cut: () => 520, wide: 6 }); }
// the star runs once around the planet: a run of bells, a clear one when it takes its place
for (let i = 0; i < 16; i++) bell(4.3 + i * 0.112, [70, 74, 77, 81, 82, 86, 84, 89, 86, 88, 91, 88, 93, 91, 96, 93][i], 0.22 + i * 0.018, 0.7);
[89, 96, 101].forEach((n, i) => bell(6.3 + i * 0.03, n, 0.75, 1.8));
[7, 7.25, 7.5, 7.625, 7.75, 7.875].forEach((t, i) => tom(t, 50 - i * 2, 0.6 + i * 0.1, i % 2 ? 0.4 : -0.4));
rise(6.8, 7.96, 0.6); suck(7.96, 0.8, 0.8);

// ---------------------------------------------------------------- 8 to 28 s: the song
const tune = [ // beat, note, length; one line per bar, each bar answers the one before
  [[0, 77, 0.7], [0.75, 74, 0.7], [1.5, 77, 0.45], [2, 79, 0.9], [3, 81, 0.45], [3.5, 79, 0.45]],
  [[0, 79, 0.7], [0.75, 76, 0.7], [1.5, 79, 0.45], [2, 81, 0.9], [3, 84, 0.9]],
  [[0, 81, 0.7], [0.75, 77, 0.7], [1.5, 81, 0.45], [2, 84, 0.9], [3, 86, 0.45], [3.5, 84, 0.45]],
  [[0, 84, 0.7], [0.75, 81, 0.7], [1.5, 77, 0.45], [2, 79, 1.7]],
];
for (let bar = 0; bar < 10; bar++) {
  const t0 = 8 + bar * 2, c = chord(t0), calm = t0 >= 16 && t0 < 20, full = t0 >= 20, open = 1800 + 5200 * lin(t0, 8, 26);
  // chords: held under the calm part, otherwise pushed on the off-beats
  c.slice(1).forEach((n) => {
    if (calm) { choir(far, t0, 1.85, n, 0.10, { a: 0.10, r: 0.3 }); wall(beds, t0, 1.85, n, 0.034, { a: 0.05, cut: (x) => 700 + 900 * lin(t0 + x, 16, 20) + 7000 * lin(t0 + x, 19, 20) ** 3 }); }
    else for (const [b, len] of [[0, 0.65], [0.75, 0.6], [1.5, 0.95], [2.5, 0.4], [3, 0.4], [3.5, 0.45]]) wall(beds, t0 + b * B, len * B, n, full ? 0.052 : 0.040, { a: 0.004, r: 0.09, cut: (x) => open * (0.35 + 0.9 * Math.exp(-x / 0.16)) });
    if (full) choir(far, t0, 1.9, n, 0.05, { a: 0.08, r: 0.25 });
  });
  // bass: a clean sub and a growl an octave above
  const root = c[0] + (c[0] < 33 ? 12 : 0);
  for (const [b, len, up] of calm ? [[0, 3.8, 0]] : [[0, 0.7, 0], [0.75, 0.7, 0], [1.5, 0.45, 0], [2, 0.45, 12], [2.5, 0.45, 0], [3, 0.45, 0], [3.5, 0.45, 7]]) {
    const f = midi(root + (up === 7 ? 0 : up)), env = gate(len * B, 0.006, 0.05); low.add(t0 + b * B, len * B + 0.05, (x) => env(x) * Math.sin(TAU * f * x) , 0, 0.34);
    if (!calm) wall(low, t0 + b * B, len * B, root + 12 + (up === 7 ? 0 : up), 0.085, { a: 0.004, r: 0.05, cut: (x) => 380 + open * 0.32 * Math.exp(-x / 0.07), wide: 7, q: 1.5 });
  }
  // the tune: bells first, then the whole wall sings it
  if (!calm) for (const [b, n, len] of tune[bar % 4]) { bell(t0 + b * B, n, full ? 0.8 : 0.95); if (t0 >= 12) for (const o of full ? [0, -12] : [-12]) wall(lead, t0 + b * B, len * B, n + o, full ? 0.075 : 0.05, { a: 0.006, r: 0.12, glide: 0.5, cut: (x) => 2200 + open * (0.5 + 0.5 * Math.exp(-x / 0.2)), wide: 11 }); }
  else [[0, c[4]], [1.5, c[3]], [2, c[5]], [3, c[4]], [3.5, c[5]]].forEach(([b, n]) => { choir(near, t0 + b * B, 0.16, n + 12, 0.13, { a: 0.015, r: 0.16 }); bell(t0 + b * B, n + 12, 0.45); });
  // running sixteenths, left and right
  for (let i = 0; i < 16; i++) { const n = c[1 + [0, 2, 4, 1, 3, 2, 4, 3][i % 8]] + 12, o = saw(midi(n)), at = t0 + (i * B) / 4; beds.add(at, 0.2, lowpass(o, (x) => open * 0.9 * Math.exp(-x / 0.045) + 300, 1.4), i % 2 ? 0.7 : -0.7, calm ? 0.035 : 0.05); }
  // drums
  if (calm) { kick(t0, 0.7); [1.5, 2.5, 3.5].forEach((b, i) => tom(t0 + b * B, 45 - i * 3, 0.55, i - 1)); snare(t0 + 2 * B, 0.45); for (let i = 0; i < 8; i++) hat(t0 + (i * B) / 2, 0.05 + (i % 2) * 0.04); }
  else {
    (full ? [0, 1, 2, 3] : [0, 1.5, 2, 2.75]).forEach((b, i) => kick(t0 + b * B, full || b % 2 === 0 ? 1 : 0.6));
    snare(t0 + B); snare(t0 + 3 * B); if (bar % 2) snare(t0 + 3.75 * B, 0.4);
    for (let i = 0; i < 16; i++) hat(t0 + ((i + (i % 2) * 0.12) * B) / 4, [0.11, 0.045, 0.085, 0.05][i % 4]); // a little swing
    if (t0 >= 12) for (let b = 0; b < 4; b++) hat(t0 + (b + 0.5) * B, full ? 0.17 : 0.11, true);
  }
}
for (let i = 0; i < 8; i++) { const t = 19 + i * 0.125; snare(t, 0.2 + 0.06 * i); }
[[10.9, 11.96, 0.4], [14.9, 15.96, 0.4], [18, 19.96, 0.75], [22.9, 23.96, 0.5]].forEach(([a, b, g]) => { rise(a, b, g); suck(b, 0.7, g); });
[12, 12.9, 13.9, 14.9, 16, 20, 24.5, 25, 25.5, 26, 26.5, 27, 27.5].forEach((t, i) => whoosh(t, 0.22, i % 2 ? 0.8 : -0.8));
// little pops for the messages and the stickers, in tune
[8.5, 9, 9.5, 10, ...Array.from({ length: 6 }, (_, i) => 20.5 + i * 0.25)].forEach((t, i) => near.add(t, 0.5, glass(midi([89, 93, 96, 101, 86, 89, 91, 93, 96, 101][i]), { ring: 0.2, bright: 0.3 }), i % 2 ? 0.5 : -0.5, 0.13));

// ---------------------------------------------------------------- 28 to 32 s: up to the light
for (const t of [28, 30]) chord(t).slice(1).forEach((n) => { wall(beds, t, 1.95, n, 0.045, { a: 0.02, r: 0.05, cut: (x) => 700 + 9000 * lin(t + x, 28, 32) ** 2 }); choir(far, t, 1.95, n, 0.075, { a: 0.2, r: 0.05 }); });
wall(low, 28, 3.9, 36, 0.16, { a: 0.05, r: 0.02, cut: (t) => 220 + 900 * lin(t, 0, 4) ** 2, wide: 8 });
for (let t = 28, i = 0; t < 31.7; t += 0.125, i++) { const c = chord(t); beds.add(t, 0.16, lowpass(saw(midi(c[1 + (i * 2) % 5] + 12 + (t >= 30 ? 12 : 0))), (x) => 600 + 7000 * lin(t, 28, 32) * Math.exp(-x / 0.06), 1.3), i % 2 ? 0.7 : -0.7, 0.05 + 0.03 * lin(t, 28, 32)); }
for (let t = 28.5; t < 31.7; t += t < 30 ? 0.25 : t < 31 ? 0.125 : 0.0625) snare(t, 0.14 + 0.5 * lin(t, 28.5, 31.7) ** 2);
for (let t = 28; t < 31; t += t < 30 ? 1 : 0.5) kick(t, 0.8);
rise(28.4, 31.9, 1.2); suck(31.9, 1.6, 1.2);

// ---------------------------------------------------------------- 32 s: home. SUBNET stands
F.slice(1).forEach((n) => { wall(beds, HOME, 3.6, n, 0.052, { a: 0.01, r: 2, cut: (t) => 7500 * Math.exp(-t / 1.5) + 500 }); choir(far, HOME, 3.2, n, 0.10, { a: 0.05, r: 2.2 }); });
wall(low, HOME, 3.2, 41, 0.17, { a: 0.01, r: 1.8, cut: (t) => 900 * Math.exp(-t / 1.2) + 140, wide: 6 });
low.add(HOME, 5, (t) => Math.sin(TAU * midi(29) * t) * Math.exp(-t / 2.2) * Math.min(1, t / 0.01), 0, 0.30);
// the signature of the film, one note per letter group: F, A, C, G, F
[[33, 77], [33.25, 81], [33.5, 84], [33.75, 91], [34.25, 89]].forEach(([t, n], i) => { bell(t, n, i === 4 ? 1.5 : 1.15, 2); far.add(t, 3, string(midi(n - 24), { bright: 0.7, ring: 2.4 }), 0.1, 0.14); });
for (let i = 0; i < 20; i++) { const r = rng(i * 77 + 5), t = 34.6 + 2.2 * Math.abs(r()); far.add(t, 1.5, glass(midi([89, 93, 96, 101, 105][Math.floor(Math.abs(r()) * 5)]), { ring: 0.7, bright: 0.4 }), r(), 0.03); }

// ---------------------------------------------------------------- mix
// everything that holds a note makes room for the kick
const duck = new Float32Array(beds.n).fill(1);
for (const [t, g] of kicks) for (let i = Math.floor(t * SR), k = 0; k < 0.3 * SR && i + k < duck.length; k++) { const x = k / SR; duck[i + k] = Math.min(duck[i + k], 1 - 0.68 * g * Math.min(1, x / 0.004) * Math.exp(-Math.max(0, x - 0.03) / 0.085)); }
const room = new Bus(LEN), out = new Bus(LEN);
for (const [bus, depth, dry, send] of [[beds, 1, 1.0, 0.30], [lead, 0.55, 0.9, 0.32], [low, 1, 0.66, 0.01], [near, 0.25, 1, 0.35], [far, 0.7, 0.12, 0.85], [drums, 0, 0.84, 0.05]]) {
  if (depth) for (let i = 0; i < bus.n; i++) { const d = 1 - depth * (1 - duck[i]); bus.L[i] *= d; bus.R[i] *= d; }
  out.mix(bus, dry); room.mix(bus, send);
}
out.mix(hall(room, { time: 2.6, tone: 8500, pre: 0.022 }), 0.75);
// an eighth-note echo for the tune, crossing sides
{ const n = Math.round(0.375 * SR), g = 0.26; for (let i = n; i < out.n; i++) { lead.L[i] += g * lead.R[i - n]; lead.R[i] += g * lead.L[i - n]; if (i >= n) { out.L[i] += g * lead.R[i - n]; out.R[i] += g * lead.L[i - n]; } } }
// the bass stays in the middle, so it is firm on every speaker
{ const a = 1 - Math.exp((-TAU * 130) / SR); let s = 0; for (let i = 0; i < out.n; i++) { const side = (out.L[i] - out.R[i]) / 2, mid = (out.L[i] + out.R[i]) / 2; s += a * (side - s); out.L[i] = mid + side - s; out.R[i] = mid - side + s; } }
// more air: everything above 3 kHz a little louder
for (const ch of [out.L, out.R]) { const a = 1 - Math.exp((-TAU * 3000) / SR); let s = 0; for (let i = 0; i < out.n; i++) { s += a * (ch[i] - s); ch[i] += 0.85 * (ch[i] - s); } }
// a breath of silence right before the two biggest hits
for (let i = 0; i < out.n; i++) { const t = i / SR; for (const h of [4, HOME]) if (t > h - 0.08 && t < h) { out.L[i] *= 0.1; out.R[i] *= 0.1; } }
// one level for the whole film, then a limiter that looks 4 ms ahead instead of clipping
{
  const block = 64, count = Math.ceil(out.n / block), need = new Float32Array(count + 4).fill(1);
  let e = 0; for (let i = 8 * SR; i < 28 * SR; i++) e += out.L[i] ** 2 + out.R[i] ** 2;
  const gain = 10 ** (-11.5 / 20) / Math.sqrt(e / (40 * SR)), ceil = 0.93;
  for (let i = 0; i < out.n; i++) { out.L[i] *= gain; out.R[i] *= gain; const p = Math.max(Math.abs(out.L[i]), Math.abs(out.R[i])), k = (i / block) | 0; if (p > ceil) need[k] = Math.min(need[k], ceil / p); }
  let g = 1; const curve = new Float32Array(count + 1);
  for (let k = 0; k <= count; k++) { const want = Math.min(need[Math.max(0, k - 1)], need[k] ?? 1, need[k + 1] ?? 1, need[k + 2] ?? 1); g = want < g ? want : g + (want - g) * 0.018; curve[k] = g; }
  for (let i = 0; i < out.n; i++) { const k = (i / block) | 0, f = (i % block) / block, v = Math.min(curve[k] + (curve[k + 1] - curve[k]) * f, curve[k]); out.L[i] *= v; out.R[i] *= v; }
}
master(out, { fade: 1.6, peakDb: -1 });
writeFileSync(process.argv[2], wav(out));
const db = []; for (let s = 0; s < LEN; s += 2) { let e = 0; for (let i = s * SR; i < (s + 2) * SR; i++) e += out.L[i] ** 2 + out.R[i] ** 2; db.push((10 * Math.log10(e / (4 * SR) + 1e-9)).toFixed(1)); }
console.log("loudness per 2 s:", db.join(" "));
