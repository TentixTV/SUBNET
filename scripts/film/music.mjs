/**
 * The music of the intro film, played by recorded instruments: 120 bpm, every hit sits on a cut of film.html.
 *   SAMPLES=dir node scripts/film/music.mjs out.wav      (SAMPLES: see scripts/sound/unpack.mjs)
 */
import { writeFileSync } from "node:fs";
import { SR, TAU, Bus, midi, clamp, hall, master, wav } from "../sound/dsp.mjs";
import { note, hit, human } from "../sound/sampler.mjs";

const LEN = 38, B = 0.5, HOME = 32;
const lin = (t, a, b) => clamp((t - a) / (b - a), 0, 1);
const names = ["keys", "tune", "bed", "pulse", "voices", "horns", "bass", "kit", "big", "air"];
const stem = Object.fromEntries(names.map((n) => [n, new Bus(LEN)]));

// F major, one chord per bar: IV V vi I/3 climbs through the film and only comes home when the logo stands.
// [bass, then the voicing from low to high]
const Bb = [34, 58, 62, 65, 69], C = [36, 55, 60, 64, 67], Dm = [38, 57, 62, 65, 69], FA = [33, 57, 60, 65, 69], F = [29, 57, 60, 65, 69, 72];
const chord = (t) => t < 4 ? Dm : t < 6 ? Bb : t < 8 ? C : t < 28 ? [Bb, C, Dm, FA][Math.floor((t - 8) / 2) % 4] : t < 30 ? Bb : t < HOME ? C : F;

// ---------------------------------------------------------------- the players
const late = (t, by = 0.006) => Math.max(0, t + human(by));
const piano = (bus, t, len, n, g, o = {}) => note(stem[bus], "piano", late(t), len, n, g * (1 + human(0.1)), { r: 0.35, pan: (n - 66) / 70, dark: 3000 + 9000 * g, ...o });
/** A held section of strings; both ends breathe. */
const strings = (bus, t, len, n, g, o = {}) => note(stem[bus], "strings", late(t, 0.012), len, n, g, { a: 0.16, r: 0.45, pan: clamp((n - 64) / 32, -0.6, 0.6), cents: human(5), ...o });
/** Short bows. */
const bow = (t, n, g) => note(stem.pulse, "strings", late(t), 0.09, n, g * (1 + human(0.14)), { a: 0.006, r: 0.13, skip: 0.018, pan: clamp((n - 62) / 26, -0.55, 0.55), dark: 2500 + 9000 * g });
const sing = (kind, t, len, n, g, o = {}) => { for (const s of [-1, 1]) note(stem.voices, kind, late(t, 0.02), len, n, g, { a: 0.25, r: 0.7, pan: s * 0.45, cents: s * 6, skip: s > 0 ? 0.31 : 0, ...o }); };
const horn = (t, len, n, g, o = {}) => note(stem.horns, "brass", late(t, 0.008), len, n, g, { a: 0.02, r: 0.2, pan: (n - 60) / 50, dark: 1200 + 6500 * g, ...o });
/** A drum of the kit; the force picks one of eight recordings and a little of the loudness. */
const drum = (name, t, v, pan = 0, g = 1, dark) => hit(stem.kit, `HQ Rock Kit/${name} HQ Rock #${clamp(Math.round(v * 8 + human(0.6)), 1, 8)}.wav`, late(t, 0.004), (0.35 + 0.65 * v) * g, { pan, dark });
const kick = (t, v = 0.9) => drum("Kick 1", t, v), snare = (t, v = 0.85) => drum("Snare Hit", t, v, 0.05), side = (t, v = 0.6) => drum("Snare Side", t, v, 0.1);
// the cymbals are recorded hot and very sharp
const hat = (t, v) => drum("HH Closed", t, v, 0.35, 0.5, 9000), open = (t, v) => drum("HH Open", t, v, 0.35, 0.4, 9000), ride = (t, v) => drum("Ride", t, v, -0.4, 0.45, 10000);
const crash = (t, v = 0.9, pan = -0.45) => drum("Crash", t, v, pan);
const tom = (i, t, v) => drum(`Tom ${i}`, t, v, [0, 0.45, 0.15, -0.2, -0.5][i]);
/** The large hit under a cut: a big drum, the rumble of the hall and a cymbal. */
const boom = (t, g) => {
  hit(stem.big, "SFX/SFX Big Tom.wav", t, g, { rate: 0.84 }); hit(stem.big, "SFX/SFX Earthquake.wav", t, 0.55 * g, { dark: 900 });
  hit(stem.big, "HQ Rock Kit/Tom 4 HQ Rock #8.wav", t, 0.7 * g, { rate: 0.7, pan: -0.3 }); hit(stem.big, "HQ Rock Kit/Tom 4 HQ Rock #6.wav", t + 0.008, 0.6 * g, { rate: 0.76, pan: 0.3 });
  hit(stem.air, "SFX/SFX Cym Airy.wav", t, 0.55 * g, { wide: 1.4 });
};
/** A cymbal played backwards that ends exactly on the cut. */
const pull = (end, len, g, name = "Cymbals/Grv Crash 02.wav") => hit(stem.air, name, end - len, g, { back: true, skip: 4.49 - len, a: len * 0.6, wide: 1.5, pan: 0 });
const swell = (end, g, rate = 1) => hit(stem.air, "SFX/FX Big Reverse.wav", end - 2.43 / rate, g, { rate, len: 2.43 / rate - 0.03, r: 0.03, wide: 1.4 });

// ---------------------------------------------------------------- 0 to 4 s: alone in space
strings("bed", 0.05, 3.7, 50, 0.45, { a: 1.6 }); strings("bed", 0.4, 3.4, 57, 0.35, { a: 1.8 }); strings("bed", 2.0, 1.85, 65, 0.3, { a: 1.2 });
[62, 65, 69].forEach((n, i) => sing("ooh", 0.5 + i * 0.4, 3.3 - i * 0.4, n, 0.4, { a: 1.2, r: 0.3 }));
// the closing tune of the film, still a question
[[0.6, 77], [1.1, 81], [1.6, 84], [2.35, 79]].forEach(([t, n], i) => { piano("tune", t, 1.8, n, 0.5 + i * 0.04); piano("keys", t + 0.02, 1.8, n - 24, 0.25); });
piano("tune", 3.0, 0.9, 81, 0.5); piano("tune", 3.25, 0.7, 86, 0.55);
[0.5, 2, 3, 3.5].forEach((t, i) => { hit(stem.big, "SFX/SFX Big Tom.wav", t, 0.2 + i * 0.05, { rate: 0.9, dark: 500 }); hit(stem.big, "SFX/SFX Big Tom.wav", t + 0.22, 0.12 + i * 0.04, { rate: 0.86, dark: 400 }); }); // a heartbeat
swell(3.97, 0.6); pull(3.97, 1.9, 0.5);

// ---------------------------------------------------------------- 4 to 8 s: the logo is born
[[4, 1], [8, 0.7], [12, 0.75], [16, 0.55], [20, 0.95], [24, 0.8], [28, 0.7], [HOME, 1.15]].forEach(([t, g]) => boom(t, g));
for (const t of [4, 6]) {
  const c = chord(t);
  c.slice(1).forEach((n) => { strings("bed", t, 1.85, n, 0.55, { a: 0.06 }); sing("ah", t, 1.8, n, 0.45, { a: 0.1 }); }); strings("bed", t, 1.85, c[0] + 12, 0.7, { a: 0.05 });
  [c[0] + 12, c[0] + 24, c[1]].forEach((n) => horn(t, 1.6, n, t === 4 ? 0.75 : 0.55, { r: 0.4 }));
  note(stem.bass, "bass", t, 1.8, c[0], 0.8);
}
// the star runs once around the planet: the piano runs with it and lands when the star does
[70, 74, 77, 81, 82, 86, 89, 93, 94, 93, 89, 88, 91, 93, 96, 98].forEach((n, i) => piano("tune", 4.3 + i * 0.112, 0.5, n, 0.38 + 0.018 * i));
[84, 91, 96].forEach((n, i) => piano("tune", 6.3 + i * 0.012, 1.6, n, 0.75)); hit(stem.air, "Percussion/FPC Triangle.wav", 6.3, 0.35, { pan: 0.3 });
for (let i = 0; i < 16; i++) bow(4 + i * 0.25, [chord(4 + i * 0.25)[1], chord(4 + i * 0.25)[3]][i % 2], 0.4 + 0.03 * i);
[[7, 1], [7.125, 1], [7.25, 2], [7.375, 2], [7.5, 3], [7.625, 3], [7.75, 4], [7.875, 4]].forEach(([t, d], i) => tom(d, t, 0.55 + i * 0.055));
swell(7.97, 0.45, 1.6); pull(7.97, 1, 0.45);

// ---------------------------------------------------------------- 8 to 28 s: the song
const tune = [ // beat, note, length; one line per bar
  [[0, 77, 1], [1, 81, 0.5], [1.5, 84, 1.5], [3, 81, 1]],
  [[0, 79, 2.4], [2.5, 76, 0.5], [3, 79, 1]],
  [[0, 81, 1], [1, 84, 0.5], [1.5, 86, 1.5], [3, 84, 1]],
  [[0, 81, 1.5], [1.5, 79, 0.5], [2, 77, 2]],
];
for (let bar = 0; bar < 10; bar++) {
  const t0 = 8 + bar * 2, c = chord(t0), calm = t0 >= 16 && t0 < 20, first = t0 < 12, full = t0 >= 20, low = c[0] < 33 ? c[0] + 12 : c[0];
  // piano: broken chords underneath, the tune on top
  for (let i = 0; i < 8; i++) piano("keys", t0 + i * 0.25, 0.4, [low + 12, c[1], c[2], c[3], c[4], c[3], c[2], c[1]][i], (i % 4 ? 0.36 : 0.5) + (full ? 0.12 : 0));
  for (const [b, n, len] of tune[bar % 4]) {
    const t = t0 + b * B, l = len * B;
    piano("tune", t, l + 0.2, n, calm ? 0.45 : 0.68); if (full) piano("tune", t, l + 0.1, n - 12, 0.6);
    if (!first && !calm) { strings("tune", t, l - 0.02, n, full ? 0.75 : 0.5, { a: 0.05, r: 0.16 }); if (full) strings("tune", t, l - 0.02, n - 12, 0.7, { a: 0.05, r: 0.16 }); }
    if (calm) sing("ooh", t, l, n - 12, 0.7, { a: 0.09, r: 0.35 });
    if (full) horn(t, l - 0.04, n - 24, 0.6, { a: 0.03 });
  }
  // strings and voices hold the chord
  c.slice(1).forEach((n) => { strings("bed", t0, 1.95, n, first ? 0.3 : calm ? 0.4 : 0.5, { a: 0.12 }); if (full) sing("ah", t0, 1.85, n, 0.5, { a: 0.1 }); if (calm) sing("ah", t0, 1.85, n, 0.28); });
  // short bows drive it on
  if (!calm) for (let i = 0; i < 16; i++) { if (first && i % 2) continue; bow(t0 + i * 0.125, [low + 24, c[2], c[3], c[2]][i % 4], (i % 4 === 0 ? 0.75 : 0.45) * (first ? 0.7 : 1)); if (full) bow(t0 + i * 0.125, [c[3], c[4], c[4], c[3]][i % 4] + 12, i % 4 === 0 ? 0.55 : 0.32); }
  // bass
  if (first || calm) note(stem.bass, "upright", late(t0), calm ? 1.8 : 0.85, low, 0.8, { r: 0.15 }), !calm && [[1, low], [1.5, low + 7]].forEach(([x, n]) => note(stem.bass, "upright", late(t0 + x), 0.4, n, 0.65));
  else for (const [i, n] of [low, low, low, low + 12, low, low, low + 7, low + 12].entries()) note(stem.bass, "bass", late(t0 + i * 0.25, 0.003), 0.2, n, i % 2 ? 0.65 : 0.85, { r: 0.04 });
  // drums: sticks first, then the whole kit, half time in the calm part
  if (first) { kick(t0, 0.6); kick(t0 + 0.75, 0.4); kick(t0 + 1.25, 0.5); side(t0 + 0.5); side(t0 + 1.5); for (let i = 0; i < 8; i++) hat(t0 + i * 0.25, i % 2 ? 0.25 : 0.42); }
  else if (calm) { kick(t0, 0.55); side(t0 + 1, 0.5); tom(3, t0 + 1.5, 0.3); tom(4, t0 + 1.75, 0.35); for (let i = 0; i < 4; i++) ride(t0 + i * 0.5, 0.25); }
  else {
    [[0, 0.95], [0.75, 0.6], [1.25, 0.85], ...(full ? [[1, 0.5]] : [])].forEach(([x, v]) => kick(t0 + x, v));
    snare(t0 + 0.5, 0.9); snare(t0 + 1.5, 0.95); [0.875, 1.125].forEach((x) => snare(t0 + x, 0.12));
    for (let i = 0; i < 8; i++) full ? ride(t0 + i * 0.25, i % 2 ? 0.4 : 0.65) : hat(t0 + i * 0.25, i % 2 ? 0.45 : 0.75);
    if (!full) open(t0 + 1.75, 0.4);
  }
}
[[12, 0.85], [20, 1], [22, 0.6], [24, 0.95], [26, 0.75]].forEach(([t, v], i) => crash(t, v, i % 2 ? 0.45 : -0.45));
[[11.5, 2], [11.625, 2], [11.75, 3], [11.875, 4]].forEach(([t, d], i) => tom(d, t, 0.5 + i * 0.1));
for (let i = 0; i < 16; i++) snare(19 + i / 16, 0.12 + 0.05 * i);
[[23.25, 1], [23.375, 1], [23.5, 2], [23.625, 3], [23.75, 3], [23.875, 4]].forEach(([t, d], i) => tom(d, t, 0.6 + i * 0.06));
// the fast cuts: one short stab of the brass on each picture
for (let i = 0; i < 8; i++) { const t = 24 + i * 0.5, c = chord(t); [c[0] + 24, c[2], c[4]].forEach((n) => horn(t, 0.14, n, 0.85, { a: 0.006, r: 0.1 })); if (i) hit(stem.big, "HQ Rock Kit/Tom 4 HQ Rock #7.wav", t, 0.45, { rate: 0.8 }); }
[[11.97, 1.2, 0.35], [15.97, 1.6, 0.4], [23.97, 1, 0.35], [27.97, 1.2, 0.4]].forEach(([t, l, g]) => pull(t, l, g)); swell(19.97, 0.6);

// ---------------------------------------------------------------- 28 to 32 s: up to the light
for (const t of [28, 30]) {
  const c = chord(t);
  c.slice(1).forEach((n) => { strings("bed", t, 1.9, n, t < 30 ? 0.35 : 0.6, { a: 0.2, r: 0.12 }); sing("ah", t, 1.85, n + (t < 30 ? 0 : 12), t < 30 ? 0.35 : 0.5, { a: 0.3, r: 0.12 }); });
  [c[0] + 12, c[0] + 24].forEach((n) => horn(t, 1.85, n, t < 30 ? 0.35 : 0.65, { a: 0.4, r: 0.08 }));
}
for (let i = 0; i < 31; i++) { const t = 28 + i * 0.125, c = chord(t), k = i / 31; bow(t, c[1 + (i % 4)] + (k > 0.5 ? 12 : 0), 0.35 + 0.6 * k); bow(t, 48, 0.4 + 0.5 * k); if (i % 2 === 0) piano("keys", t, 0.3, c[1 + ((i / 2) % 4)] + 12, 0.4 + 0.3 * k); }
[[28, 77], [28.5, 81], [29, 84], [30, 79], [30.5, 84], [31, 88], [31.5, 91]].forEach(([t, n], i) => { piano("tune", t, 0.7, n, 0.5 + i * 0.05); strings("tune", t, 0.46, n, 0.4 + i * 0.07, { a: 0.05, r: 0.1 }); });
for (let t = 28; t < 31.8;) { snare(t, 0.12 + 0.75 * lin(t, 28, 31.8) ** 1.6); t += t < 30 ? 0.25 : t < 31 ? 0.125 : 0.0625; }
for (let i = 0; i < 12; i++) hit(stem.big, "HQ Rock Kit/Tom 4 HQ Rock #6.wav", 28 + (i * 3.75) / 12, 0.2 + 0.05 * i, { rate: 0.75 });
swell(31.9, 0.9); pull(31.9, 3, 0.6);

// ---------------------------------------------------------------- 32 s: home. SUBNET stands
F.slice(1).forEach((n) => { strings("bed", HOME, 3.4, n, 0.65, { a: 0.03, r: 1.8 }); sing("ah", HOME, 3, n, 0.6, { a: 0.05, r: 2 }); });
[41, 53].forEach((n) => strings("bed", HOME, 3.4, n, 0.8, { a: 0.03, r: 1.8 })); [41, 53, 60, 65].forEach((n) => horn(HOME, 2.2, n, 0.8, { r: 1.2 }));
note(stem.bass, "bass", HOME, 3, 29, 0.9, { r: 1 }); [29, 41, 53, 60, 65, 69].forEach((n) => piano("keys", HOME, 3.4, n, 0.8, { r: 1.2 })); crash(HOME, 1); crash(HOME + 0.01, 0.9, 0.5);
// the closing tune, one note per letter group: F, A, C, G, F
[[33, 77], [33.25, 81], [33.5, 84], [33.75, 91], [34.25, 89]].forEach(([t, n], i) => { piano("tune", t, i === 4 ? 3 : 1.4, n, 0.8, { r: 0.8 }); piano("tune", t, i === 4 ? 3 : 1.4, n - 12, 0.6, { r: 0.8 }); note(stem.tune, "guitar", t, 1.6, n - 12, 0.3, { r: 0.8, pan: -0.3 }); });
piano("keys", 35.4, 2.2, 41, 0.4, { r: 1 }); piano("keys", 35.42, 2.2, 60, 0.35, { r: 1 }); piano("tune", 35.5, 2, 81, 0.35, { r: 1 });

// ---------------------------------------------------------------- mix
// every stem gets its loudness by measurement: the mean of the parts where it plays, without the rumble below 120 Hz
const active = (bus) => {
  const win = 4800, all = [], k = 1 - Math.exp((-TAU * 120) / SR); let lo = 0;
  for (let i = 0; i + win < bus.n; i += win) { let e = 0; for (let j = i; j < i + win; j++) { const m = bus.L[j] + bus.R[j]; lo += k * (m - lo); e += (bus === stem.bass || bus === stem.big ? m : m - lo) ** 2 / 4; } all.push(e / win); }
  const loud = Math.max(...all) * 0.03, on = all.filter((e) => e > loud);
  return Math.sqrt(on.reduce((s, e) => s + e, 0) / on.length);
};
const goal = { keys: -25, tune: -18.5, bed: -23, pulse: -23.5, voices: -24, horns: -23, bass: -20, kit: -18, big: -19, air: -26 }; // dB
const send = { keys: 0.22, tune: 0.32, bed: 0.4, pulse: 0.3, voices: 0.6, horns: 0.42, bass: 0.02, kit: 0.12, big: 0.25, air: 0.25 };
const room = new Bus(LEN), out = new Bus(LEN);
for (const n of names) { const g = 10 ** (goal[n] / 20) / active(stem[n]); out.mix(stem[n], g); room.mix(stem[n], g * send[n]); }
out.mix(hall(room, { time: 2.3, tone: 7000, pre: 0.028 }), 0.9);
// the bass stays in the middle, so it is firm on every speaker
{ const a = 1 - Math.exp((-TAU * 130) / SR); let s = 0; for (let i = 0; i < out.n; i++) { const d = (out.L[i] - out.R[i]) / 2, mid = (out.L[i] + out.R[i]) / 2; s += a * (d - s); out.L[i] = mid + d - s; out.R[i] = mid - d + s; } }
// more air: everything above 5 kHz a little louder
for (const ch of [out.L, out.R]) { const a = 1 - Math.exp((-TAU * 5000) / SR); let s = 0; for (let i = 0; i < out.n; i++) { s += a * (ch[i] - s); ch[i] += 0.5 * (ch[i] - s); } }
// a breath of silence right before the two biggest hits
for (let i = 0; i < out.n; i++) { const t = i / SR; for (const h of [4, HOME]) if (t > h - 0.07 && t < h) { const g = 0.12 + 0.88 * lin(t, h - 0.05, h - 0.07); out.L[i] *= g; out.R[i] *= g; } }
// one level for the whole film, then a limiter that looks 4 ms ahead instead of clipping
{
  const block = 64, count = Math.ceil(out.n / block), need = new Float32Array(count + 4).fill(1);
  let e = 0; for (let i = 8 * SR; i < 28 * SR; i++) e += out.L[i] ** 2 + out.R[i] ** 2;
  const gain = 10 ** (-14 / 20) / Math.sqrt(e / (40 * SR)), ceil = 0.93;
  for (let i = 0; i < out.n; i++) { out.L[i] *= gain; out.R[i] *= gain; const p = Math.max(Math.abs(out.L[i]), Math.abs(out.R[i])), k = (i / block) | 0; if (p > ceil) need[k] = Math.min(need[k], ceil / p); }
  let g = 1, worst = 1; const curve = new Float32Array(count + 1);
  for (let k = 0; k <= count; k++) { const want = Math.min(need[Math.max(0, k - 1)], need[k] ?? 1, need[k + 1] ?? 1, need[k + 2] ?? 1); g = want < g ? want : g + (want - g) * 0.012; curve[k] = g; worst = Math.min(worst, g); }
  for (let i = 0; i < out.n; i++) { const k = (i / block) | 0, f = (i % block) / block, v = Math.min(curve[k] + (curve[k + 1] - curve[k]) * f, curve[k]); out.L[i] *= v; out.R[i] *= v; }
  console.log("limiter takes at most", (20 * Math.log10(worst)).toFixed(1), "dB, below -1 dB for", ((curve.filter((v) => v < 0.89).length * block) / SR).toFixed(1), "s");
}
master(out, { fade: 1.8, peakDb: -1 });
writeFileSync(process.argv[2], wav(out));
if (process.argv[3]) for (const n of names) writeFileSync(`${process.argv[3]}/${n}.wav`, wav(stem[n]));
const db = []; for (let s = 0; s < LEN; s += 2) { let e = 0; for (let i = s * SR; i < (s + 2) * SR; i++) e += out.L[i] ** 2 + out.R[i] ** 2; db.push((10 * Math.log10(e / (4 * SR) + 1e-9)).toFixed(1)); }
console.log("loudness per 2 s:", db.join(" "));
