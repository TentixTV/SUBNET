// node scripts/sound/render-ui.mjs [outDir]   (default assets/sounds/ui)
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { Bus, SR, TAU, lowpass, reverb, master, wav, report } from "./dsp.mjs";

/** A soft, round tone: mostly sine, a touch of warmth, gentle onset, no click. */
function soft(freq, { decay = 0.14, attack = 0.007, warmth = 0.12 } = {}) {
  let p1 = 0, p2 = 0, p3 = 0;
  return (t) => {
    p1 += (TAU * freq) / SR;
    p2 += (TAU * freq * 2) / SR;
    p3 += (TAU * freq * 3) / SR;
    const on = t < attack ? 0.5 - 0.5 * Math.cos((Math.PI * t) / attack) : 1;
    const v = Math.sin(p1) + warmth * Math.sin(p2) * Math.exp(-t / (decay * 0.5)) + 0.025 * Math.sin(p3) * Math.exp(-t / (decay * 0.3));
    return v * on * Math.exp(-t / decay);
  };
}

/** A short run of soft tones, slightly muffled, with a small room. */
function run(freqs, { gap = 0.06, decay = 0.13, last = 0.26, cutoff = 2600, room = 0.25, wet = 0.14, length = 0.75, gain = 0.3 } = {}) {
  const bus = new Bus(length);
  const send = new Bus(length);
  freqs.forEach((f, i) => {
    const at = i * gap;
    const end = i === freqs.length - 1;
    const v = lowpass(soft(f, { decay: end ? last : decay }), () => cutoff, 0.7);
    const g = gain * (end ? 1 : 0.85);
    const pan = (i - (freqs.length - 1) / 2) * 0.06;
    bus.add(at, length - at, v, pan, g);
    send.add(at, length - at, v, pan, g * wet);
  });
  bus.mix(reverb(send, { room, damp: 0.7 }), 1);
  return bus;
}

/** A short rounded knock: the pitch drops fast, so it reads as a tap, not a note. */
function knock(from, to, { decay = 0.05, sweep = 0.022 } = {}) {
  let p = 0;
  return (t) => {
    const f = to + (from - to) * Math.exp(-t / sweep);
    p += (TAU * f) / SR;
    const on = t < 0.003 ? t / 0.003 : 1;
    return (Math.sin(p) + 0.18 * Math.sin(2 * p) * Math.exp(-t / 0.015)) * on * Math.exp(-t / decay);
  };
}

/** Two quick taps, the second a little softer: rhythm instead of a melody. */
function taps() {
  const length = 0.45;
  const bus = new Bus(length);
  const send = new Bus(length);
  [[0, 1], [0.065, 0.72]].forEach(([at, g]) => {
    const v = lowpass(knock(560, 330), () => 2400, 0.7);
    bus.add(at, length - at, v, 0, 0.42 * g);
    send.add(at, length - at, v, 0, 0.42 * g * 0.12);
  });
  bus.mix(reverb(send, { room: 0.3, damp: 0.75 }), 1);
  return bus;
}

/** A kalimba-like tine: round fundamental, a quick bright edge that fades at once. */
function tine(freq, { decay = 0.3 } = {}) {
  let p = 0;
  return (t) => {
    p += (TAU * freq) / SR;
    const on = t < 0.002 ? t / 0.002 : 1;
    const v = Math.sin(p) + 0.32 * Math.sin(2 * p) * Math.exp(-t / 0.05) + 0.1 * Math.sin(5.4 * p) * Math.exp(-t / 0.012);
    return v * on * Math.exp(-t / decay);
  };
}

/** Two warm tines rising a fifth, the second rings a little longer, in a small soft room. */
function chime() {
  const length = 0.9;
  const bus = new Bus(length);
  const send = new Bus(length);
  const notes = [[0, 783.99, 0.16, 0.8, -0.08], [0.085, 1174.66, 0.34, 1, 0.08]];
  for (const [at, f, decay, g, pan] of notes) {
    const v = lowpass(tine(f, { decay }), () => 4200, 0.7);
    bus.add(at, length - at, v, pan, 0.36 * g);
    send.add(at, length - at, v, pan, 0.36 * g * 0.22);
  }
  // a little body under the first note, felt more than heard
  bus.add(0, 0.3, lowpass(soft(392, { decay: 0.09, warmth: 0.05 }), () => 900, 0.7), 0, 0.12);
  bus.mix(reverb(send, { room: 0.45, damp: 0.6 }), 1);
  return bus;
}

/** The ringing of a call: four tines up and one answering back, plays every two seconds. */
function ring() {
  const length = 1.7;
  const bus = new Bus(length);
  const send = new Bus(length);
  const notes = [[0, 587.33, 0.22, 0.8, -0.15], [0.12, 739.99, 0.22, 0.85, -0.05], [0.24, 880, 0.24, 0.9, 0.05], [0.36, 1174.66, 0.42, 1, 0.15], [0.72, 880, 0.5, 0.7, 0]];
  for (const [at, f, decay, g, pan] of notes) {
    const v = lowpass(tine(f, { decay }), () => 3800, 0.7);
    bus.add(at, length - at, v, pan, 0.3 * g);
    send.add(at, length - at, v, pan, 0.3 * g * 0.25);
  }
  bus.mix(reverb(send, { room: 0.5, damp: 0.6 }), 1);
  return bus;
}

// Low and mellow on purpose: D minor, fourths and fifths, heavily muffled,
// so the cues sit under a conversation instead of chirping over it.
const A3 = 220, D4 = 293.66, F4 = 349.23;

const dark = { gap: 0.075, decay: 0.12, last: 0.3, cutoff: 1100, room: 0.4, wet: 0.2, length: 0.85, gain: 0.32 };
const sounds = {
  message: () => chime(),
  ring: () => ring(),
  mute: () => run([D4, A3], dark),
  unmute: () => run([A3, D4], dark),
  deafen: () => run([F4, D4, A3], { ...dark, cutoff: 900 }),
  undeafen: () => run([A3, D4, F4], { ...dark, cutoff: 900 }),
  // joining or leaving a voice channel: a little brighter, up or down
  join: () => run([A3, D4, A3 * 2], { gap: 0.085, decay: 0.12, last: 0.34, cutoff: 1800, room: 0.5, wet: 0.22, length: 1.0, gain: 0.3 }),
  leave: () => run([A3 * 2, D4, A3], { gap: 0.085, decay: 0.12, last: 0.34, cutoff: 1400, room: 0.5, wet: 0.22, length: 1.0, gain: 0.3 }),
};

const outDir = process.argv[2] ?? "assets/sounds/ui";
mkdirSync(outDir, { recursive: true });
for (const [name, make] of Object.entries(sounds)) {
  const bus = master(make(), { fade: 0.12, peakDb: name === "message" || name === "ring" ? -11 : -10 });
  report(name, bus);
  writeFileSync(join(outDir, `${name}.wav`), wav(bus));
}
