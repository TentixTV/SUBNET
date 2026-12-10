/**
 * SUBNET interface sounds, from the same "glass" family as the startup sound.
 * Mute and unmute use the same two notes, mirrored, so they are told apart but
 * clearly belong together; the same goes for deafen / undeafen.
 *
 * Usage: node scripts/sound/render-ui.mjs [outDir]   (default assets/sounds/ui)
 */
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { Bus, SR, TAU, bandpass, env, fmBell, lowpass, midi, reverb, rng, master, wav, report } from "./dsp.mjs";

/*
 * Mic and sound toggles: tactile instead of chimes. Each is a real-feeling
 * switch: a tiny bright tick, a soft low "thock" body and a short warm glide
 * that falls when something closes and rises when it opens.
 */

/** Short noise tick, like the contact of a small physical switch. */
function tick(seed, freq = 3800, decay = 0.012) {
  const noise = rng(seed);
  const src = (t) => noise() * env(t, 0.0004, decay);
  return bandpass(src, () => freq, 1.6);
}

/** Low body of the switch: a sine that drops quickly in pitch. */
function thock(f0, f1, decay = 0.06) {
  let ph = 0;
  return (t) => {
    const f = f1 + (f0 - f1) * Math.exp(-t * 60);
    ph += (TAU * f) / SR;
    return Math.sin(ph) * env(t, 0.001, decay);
  };
}

/** A warm glide (sine plus a little second harmonic) between two pitches. */
function glide(fa, fb, dur, decay) {
  let ph = 0;
  return (t) => {
    const k = Math.min(1, t / dur);
    const e = 1 - Math.pow(1 - k, 3);
    const f = fa * Math.pow(fb / fa, e);
    ph += (TAU * f) / SR;
    return (Math.sin(ph) + 0.18 * Math.sin(2 * ph)) * env(t, 0.004, decay);
  };
}

/** Breath of air that opens (rising band) or closes (falling band). */
function air(seed, fa, fb, dur) {
  const noise = rng(seed);
  const src = (t) => noise() * env(t, dur * 0.35, dur * 0.9);
  return bandpass(src, (t) => fa * Math.pow(fb / fa, Math.min(1, t / dur)), 2.2);
}

function toggle({ open, low = false }) {
  const len = 0.5;
  const bus = new Bus(len);
  const send = new Bus(len);
  const base = low ? 0.62 : 1;
  const [fa, fb] = open ? [300 * base, 560 * base] : [560 * base, 290 * base];
  const g = glide(fa, fb, 0.09, 0.16);
  const body = low ? lowpass(g, (t) => (open ? 900 + t * 9000 : 2600 - t * 9000), 0.8) : g;
  bus.add(0, 0.05, tick(open ? 11 : 23, open ? 4200 : 3300), open ? 0.12 : -0.12, 0.5);
  bus.add(0, 0.12, thock(open ? 190 : 230, open ? 120 : 95), 0, 0.42);
  bus.add(0.012, 0.3, body, 0, 0.2);
  send.add(0.012, 0.3, body, 0, 0.05);
  bus.add(0.01, 0.2, air(open ? 5 : 9, open ? 900 : 3200, open ? 3600 : 700, 0.12), 0, 0.07);
  if (!open) bus.add(0.085, 0.04, tick(31, 2600, 0.008), 0, 0.22); // the latch
  bus.mix(reverb(send, { room: 0.35, damp: 0.5 }), 1);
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
  // Mic off: switch closes, glide falls, a soft latch.
  mute: () => toggle({ open: false }),
  // Mic on: switch opens, glide rises with a breath of air.
  unmute: () => toggle({ open: true }),
  // Sound off: the same switch, lower, and the tone gets muffled.
  deafen: () => toggle({ open: false, low: true }),
  // Sound on: lower switch, the tone opens up again.
  undeafen: () => toggle({ open: true, low: true }),
};

const outDir = process.argv[2] ?? "assets/sounds/ui";
mkdirSync(outDir, { recursive: true });
for (const [name, make] of Object.entries(sounds)) {
  const bus = master(make(), { fade: 0.12, peakDb: -6 });
  report(name, bus);
  writeFileSync(join(outDir, `${name}.wav`), wav(bus));
}
