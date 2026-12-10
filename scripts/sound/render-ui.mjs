/**
 * SUBNET interface sounds. Mute and unmute use the same two mallet notes,
 * mirrored, so they are told apart but clearly belong together; the same goes
 * for deafen / undeafen, a fourth lower.
 *
 * Usage: node scripts/sound/render-ui.mjs [outDir]   (default assets/sounds/ui)
 */
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { Bus, SR, TAU, fmBell, lowpass, midi, reverb, rng, master, wav, report } from "./dsp.mjs";

/*
 * Mic and sound toggles: two short, round mallet notes, like a soft marimba
 * or kalimba. Off steps down, on steps up. No pitch glides and no noise
 * sweeps, so they sound like a real instrument and stay out of the way
 * when you press them often. Deafen / undeafen use the same idea a fourth
 * lower and a little darker.
 */

/** One mallet note: fundamental plus the short, bright partials of a wooden bar. */
function mallet(freq, { decay = 0.16, bright = 1 } = {}) {
  const parts = [
    [1, 1, decay],
    [3.93, 0.22 * bright, decay * 0.16],
    [9.2, 0.05 * bright, decay * 0.06],
  ];
  const ph = parts.map(() => 0);
  return (t) => {
    let v = 0;
    parts.forEach(([r, g, d], i) => {
      ph[i] += (TAU * freq * r) / SR;
      v += Math.sin(ph[i]) * g * Math.exp(-t / d);
    });
    return v * Math.min(1, t / 0.0015);
  };
}

/** The soft felt contact at the start of a note. */
function felt(seed) {
  const noise = rng(seed);
  return lowpass((t) => noise() * Math.exp(-t / 0.003), () => 2400, 0.7);
}

function toggle({ open, low = false }) {
  const len = 0.7;
  const bus = new Bus(len);
  const send = new Bus(len);
  const [hi, lo] = low ? [587.33, 440] : [880, 659.26];
  const seq = open ? [lo, hi] : [hi, lo];
  const bright = low ? 0.55 : 1;
  seq.forEach((f, i) => {
    const at = i * 0.075;
    const gain = i === 0 ? 0.34 : 0.3;
    let v = mallet(f, { decay: i === 0 ? 0.11 : 0.17, bright });
    if (low) v = lowpass(v, () => 2600, 0.7);
    bus.add(at, len - at, v, i === 0 ? -0.08 : 0.08, gain);
    send.add(at, len - at, v, 0, gain * 0.18);
    bus.add(at, 0.02, felt(7 + i), 0, 0.05);
  });
  bus.mix(reverb(send, { room: 0.3, damp: 0.6 }), 1);
  return bus;
}

/** A short sequence of glass notes with a little room. */
function notes(seq, { length = 1.0, room = 0.7, wet = 0.5, muffle = null, ratio = 2.0 } = {}) {
  const dry = new Bus(length);
  const send = new Bus(length);
  for (const { note, at, gain = 0.2, pan = 0, decay = 0.5 } of seq) {
    let v = fmBell(midi(note), { ratio, index: 0.9, indexDecay: 0.06, decay, attack: 0.003 });
    if (muffle) v = lowpass(v, () => muffle, 0.7);
    dry.add(at, decay + 0.1, v, pan, gain);
    send.add(at, decay + 0.1, v, pan, gain * wet);
  }
  dry.mix(reverb(send, { room, damp: 0.35 }), 1);
  return dry;
}

const sounds = {
  // Incoming message: light, friendly, two notes up.
  message: () =>
    notes(
      [
        { note: 88, at: 0.0, gain: 0.18, pan: -0.15, decay: 0.45 },
        { note: 95, at: 0.085, gain: 0.16, pan: 0.15, decay: 0.6 },
      ],
      { length: 0.9 },
    ),
  // Mic off: two mallet notes stepping down.
  mute: () => toggle({ open: false }),
  // Mic on: the same two notes stepping up.
  unmute: () => toggle({ open: true }),
  // Sound off: lower and darker, stepping down.
  deafen: () => toggle({ open: false, low: true }),
  // Sound on: lower and darker, stepping up.
  undeafen: () => toggle({ open: true, low: true }),
};

const outDir = process.argv[2] ?? "assets/sounds/ui";
mkdirSync(outDir, { recursive: true });
for (const [name, make] of Object.entries(sounds)) {
  const bus = master(make(), { fade: 0.12, peakDb: -6 });
  report(name, bus);
  writeFileSync(join(outDir, `${name}.wav`), wav(bus));
}
