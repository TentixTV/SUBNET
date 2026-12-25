/**
 * Renders the music of the welcome film: node scripts/sound/render-film.mjs [outDir]
 * Every event sits on the timeline of ui/film.slint. Output: film.wav
 */
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { SR, TAU, midi, cents, clamp, rng, Bus, env, saw, lowpass, bandpass, wood, glass, string, hall, master, wav, report } from "./dsp.mjs";

const LENGTH = 46;
// the same numbers as in ui/film.slint
const CUTS = [6, 14, 23, 30];
const HOME = 36;
const dry = new Bus(LENGTH);
const send = new Bus(LENGTH);
const both = (at, dur, make, pan, g, wet) => {
  dry.add(at, dur, make(), pan, g);
  send.add(at, dur, make(), pan, wet);
};

// The harmony: one wide chord per bar of four seconds, higher and brighter towards the end.
const CHORDS = [
  [45, 52, 57, 61, 64], [42, 49, 57, 61, 64], [38, 50, 57, 62, 66], [40, 52, 56, 59, 64],
  [45, 52, 57, 61, 64], [42, 49, 57, 61, 66], [38, 50, 57, 62, 66], [40, 52, 59, 64, 68], [38, 50, 57, 62, 69],
];
const chordAt = (t) => CHORDS[Math.min(CHORDS.length - 1, Math.floor(t / 4))];
const pad = (at, dur, notes, g, bright) => notes.forEach((n, i) => {
  for (const side of [-1, 1]) {
    both(at, dur, () => {
      const v = lowpass(saw((t) => midi(n) * cents(side * 6 + 3 * Math.sin(TAU * 0.3 * t + i))), () => bright, 0.6);
      return (t) => v(t) * clamp(t / 1.2, 0, 1) * clamp((dur - t) / 1.4, 0, 1);
    }, side * (i ? 0.6 : 0.1), g, g * 0.6);
  }
});
CHORDS.forEach((c, i) => pad(i * 4, i === 8 ? 4.4 : 5.2, c, 0.022, 420 + i * 130));
pad(HOME, 9.5, [45, 52, 57, 61, 64, 69], 0.026, 1500);

// A harp walks through the chord; it starts with the first scene and grows denser.
for (let t = 2; t < HOME - 0.1; t += t < 6 ? 0.5 : 0.25) {
  const c = chordAt(t);
  const step = Math.round(t * 4);
  const n = c[1 + ([0, 2, 1, 3, 2, 1, 3, 2][step % 8] % 4)] + 12;
  both(t, 1.6, () => string(midi(n), { ring: 0.9, bright: 0.3 + t / 90 }), Math.sin(step * 0.9) * 0.5, 0.045 + (step % 4 ? 0 : 0.02), 0.05);
}

// The beat: a soft drum and a shaker from the chat on, quiet before the end.
for (let t = CUTS[0]; t < HOME - 1; t += 0.5) {
  const beat = Math.round((t - CUTS[0]) * 2);
  if (beat % 2 === 0) {
    let p = 0;
    dry.add(t, 0.5, (x) => Math.sin((p += (TAU * (48 + 60 * Math.exp(-x * 40))) / SR)) * env(x, 0.003, 0.42), 0, 0.3);
  } else {
    both(t, 0.2, () => { const s = bandpass(rng(beat + 3), () => 1900, 0.8); return (x) => s(x) * env(x, 0.001, 0.16); }, 0.1, 0.2, 0.12);
  }
  dry.add(t + 0.25, 0.08, ((s) => (x) => s(x) * env(x, 0.004, 0.06))(bandpass(rng(beat + 90), () => 7000, 1)), -0.3, 0.09);
}

// Each cut: air that rushes past.
for (const c of [...CUTS, HOME]) {
  both(c - 1, 1.7, () => {
    const air = bandpass(rng(Math.round(c * 11)), (t) => 300 + 2600 * Math.sin(clamp(t / 1.7, 0, 1) * Math.PI) ** 2, 0.8);
    return (t) => air(t) * Math.sin(clamp(t / 1.7, 0, 1) * Math.PI) ** 2;
  }, (t) => -0.7 + t * 0.8, 0.3, 0.2);
}

// What happens in the picture: messages, the new server, channels, voices, name styles.
[7, 8.3, 9.5, 10.7, 11.9].forEach((at, i) => both(at, 0.9, () => wood(midi([81, 76, 83, 78, 85][i]), { hard: 0.5 }), i % 2 ? 0.35 : -0.35, 0.13, 0.08));
both(16, 2, () => glass(midi(81), { ring: 1.1, bright: 0.6 }), 0, 0.13, 0.12);
[17, 17.4, 17.8, 18.2, 18.6].forEach((at, i) => both(at, 0.7, () => wood(midi([69, 73, 76, 81, 85][i]), { hard: 0.7 }), -0.4 + i * 0.2, 0.11, 0.07));
[24, 24.7, 25.4, 26.1].forEach((at, i) => both(at, 1.2, () => glass(midi([73, 76, 81, 85][i]), { ring: 0.6, bright: 0.4 }), -0.6 + i * 0.4, 0.1, 0.09));
[31, 32.2, 33.4, 34.6].forEach((at, i) => both(at, 1.4, () => glass(midi([76, 81, 85, 88][i]), { ring: 0.7, bright: 0.5 }), i % 2 ? 0.4 : -0.4, 0.09, 0.1));

// Home: a deep soft beat, the chord as one, bells above it.
let p = 0;
dry.add(HOME, 1.8, (t) => Math.sin((p += (TAU * (55 + 45 * Math.exp(-t * 28))) / SR)) * env(t, 0.006, 1.5), 0, 0.5);
[45, 52, 57, 61, 64, 69, 73, 76].forEach((n, i) => both(HOME + i * 0.012, 5, () => string(midi(n), { ring: 3, bright: 0.5 }), i % 2 ? 0.4 : -0.4, 0.15, 0.13));
[88, 85, 81, 93].forEach((n, i) => both(HOME + 0.5 + i * 0.35, 3, () => glass(midi(n), { ring: 0.9, bright: 0.3 }), -0.5 + i * 0.35, 0.05, 0.08));

dry.mix(hall(send, { time: 2.6, tone: 6500, pre: 0.02 }));
const bus = master(dry, { fade: 3, peakDb: -3 });
report("film", bus);

// half the sample rate: the music has nothing above 11 kHz worth the space
const half = new Bus(1);
half.n = bus.n >> 1;
for (const c of ["L", "R"]) half[c] = Float32Array.from({ length: half.n }, (_, i) => (bus[c][2 * i] + bus[c][2 * i + 1]) / 2);
const file = wav(half);
file.writeUInt32LE(SR / 2, 24);
file.writeUInt32LE(SR * 2, 28);
writeFileSync(join(process.argv[2] ?? "assets/sounds", "film.wav"), file);
