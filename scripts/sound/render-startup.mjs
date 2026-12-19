/**
 * Renders SUBNET's startup sound: node scripts/sound/render-startup.mjs [outDir]
 * Every event sits on the timeline of ui/intro.slint. Output: startup-nova.wav
 */
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { SR, TAU, midi, cents, clamp, rng, Bus, env, saw, lowpass, bandpass, fmBell, reverb, master, wav, report } from "./dsp.mjs";

// the same numbers as in ui/intro.slint
const FLY = 0.75;
const LAND = 2.75;
const END = 3.7;
const HOME = -41.91;
/** The player hands sound to Windows in blocks of 50 ms, so everything sits a little early. */
const LEAD = 0.06;
const LENGTH = 5.4;

/** How much of its round the star has flown; it pulls back first. */
const round = (t) => {
  const k = clamp((t - FLY) / (LAND - FLY), 0, 1);
  return k < 0.5 ? (4 * k * k * (4.8 * k - 1.4)) / 2 : (4 * (k - 1) ** 2 * (4.8 * (k - 1) + 1.4) + 2) / 2;
};
const angle = (t) => ((HOME - round(t) * 360) * Math.PI) / 180;
const pan = (t) => Math.cos(angle(t)) * 0.8;
/** -1 far behind the planet, 1 right in front. */
const depth = (t) => Math.sin(angle(t));
const speed = (t) => clamp(Math.abs(round(t + 0.005) - round(t - 0.005)) / 0.01 / 1.7, 0, 1);
/** When the star has flown this much of its round, after the pull back. */
const when = (r) => {
  let t = FLY + 0.6;
  while (round(t) < r) t += 0.001;
  return t;
};

function startup() {
  const dry = new Bus(LENGTH);
  const send = new Bus(LENGTH);
  const both = (at, dur, make, p, g, wet) => {
    dry.add(at, dur, make(), p, g);
    if (wet) send.add(at, dur, make(), p, wet);
  };

  // Space: a dark open fifth from the first moment. The landing opens it, then it fades with the window.
  for (const [note, p] of [[33, 0], [40, -0.3], [45, 0.3], [52, -0.5], [57, 0.5]]) {
    both(0, LENGTH, () => {
      const v = lowpass(saw(midi(note) * cents(p * 9)), (t) => 170 + 260 * clamp(t / LAND, 0, 1) ** 2 + (t > LAND ? 1900 * Math.exp(-(t - LAND) * 1.7) : 0), 0.8);
      return (t) => v(t) * clamp(t / 0.9, 0, 1) ** 1.5 * (t > LAND + 0.5 ? Math.exp(-(t - LAND - 0.5) * 1.5) : 1);
    }, p, note < 41 ? 0.05 : 0.026, 0.016);
  }

  // Pulling back: a breath drawn in, sinking a little, gone when the star takes off.
  const go = when(0.02);
  both(FLY - 0.05, go - FLY + 0.12, () => {
    const air = bandpass(rng(3), (t) => 900 - 500 * clamp(t / (go - FLY), 0, 1), 1.1);
    return (t) => air(t) * clamp(t / (go - FLY), 0, 1) ** 2 * clamp((go - FLY + 0.1 - t) / 0.06, 0, 1);
  }, pan(FLY), 0.3, 0.1);

  // The flight: air as fast, as near and on the same side as the star. The planet swallows it on the way behind.
  both(go - 0.03, LAND - go + 0.1, () => {
    const near = (t) => clamp(0.5 + depth(t) * 0.9, 0, 1);
    const air = lowpass(bandpass(rng(17), (t) => 260 + 1500 * speed(t + go) * (0.35 + 0.65 * near(t + go)), 0.9), (t) => 420 + 4200 * near(t + go) ** 2, 0.7);
    return (t) => air(t) * speed(t + go) * (0.3 + 0.7 * near(t + go));
  }, (t) => pan(t + go), 0.95, 0.18);
  // its body: a low tone that bends down as the star goes past
  let phase = 0;
  dry.add(go, LAND - go, (t) => {
    const at = t + go;
    phase += (TAU * 110 * (1 + 0.22 * speed(at) * -Math.sin(angle(at) - Math.PI / 2))) / SR;
    return (Math.sin(phase) + 0.3 * Math.sin(phase * 2)) * speed(at) * clamp(0.45 + depth(at) * 0.6, 0.1, 1);
  }, (t) => pan(t + go) * 0.6, 0.13);

  // The ring: one struck string for every piece of it, exactly when the star draws that piece.
  [45, 52, 57, 59, 64, 69, 71, 76].forEach((note, i) => {
    const at = when(0.4 + i * 0.066);
    both(at, 1.8, () => {
      const v = fmBell(midi(note), { ratio: 1.0, index: 1.5, indexDecay: 0.12, decay: 1.5, attack: 0.004 });
      return lowpass(v, (t) => 900 + 2400 * Math.exp(-t * 7), 0.7);
    }, pan(at), 0.05 + 0.006 * i, 0.09);
  });

  // The landing: a deep hit, the chord of the ring at once, and one warm bell.
  dry.add(LAND, 1.9, (t) => Math.sin(TAU * (41.2 * t + 3.4 * (1 - Math.exp(-t * 22)))) * env(t, 0.003, 1.5), 0, 0.62);
  const thud = lowpass(rng(71), (t) => 260 + 1500 * Math.exp(-t * 40), 0.7);
  dry.add(LAND, 0.4, (t) => thud(t) * env(t, 0.002, 0.22), 0, 0.3);
  [[57, -0.35, 0.1], [64, 0.35, 0.1], [69, -0.15, 0.1], [73, 0.2, 0.075], [76, 0, 0.06], [81, 0.1, 0.045]].forEach(([note, p, g], i) => {
    both(LAND + i * 0.006, 2.5, () => fmBell(midi(note), { ratio: 2.0, index: 1.1, indexDecay: 0.16, decay: 2.7, attack: 0.003 }), p, g, g * 1.5);
  });
  // the second ring of light goes out 0.12 s later
  both(LAND + 0.12, 1.6, () => fmBell(midi(69), { ratio: 2.0, index: 0.7, indexDecay: 0.1, decay: 1.6 }), 0.5, 0.03, 0.09);

  // The window opens: one soft wave of air that breaks as it switches.
  both(END - 0.45, 1.3, () => {
    const air = lowpass(rng(91), (t) => 300 + 1500 * Math.exp(-(((t - 0.5) / 0.28) ** 2)), 0.6);
    return (t) => air(t) * (t < 0.5 ? (t / 0.5) ** 2 : Math.exp(-(t - 0.5) * 5));
  }, 0, 0.2, 0.1);

  dry.mix(reverb(send, { room: 0.88, damp: 0.45 }), 1);
  const cut = Math.round(LEAD * SR);
  const out = new Bus(LENGTH - LEAD);
  out.L = dry.L.slice(cut);
  out.R = dry.R.slice(cut);
  out.n = out.L.length;
  return out;
}

const outDir = process.argv[2] ?? "assets/sounds";
mkdirSync(outDir, { recursive: true });
const bus = master(startup(), { fade: 0.9 });
report("nova", bus);
console.log("pull back ends", when(0.02).toFixed(2), "ring from", when(0.4).toFixed(2), "to", when(0.862).toFixed(2));
writeFileSync(join(outDir, "startup-nova.wav"), wav(bus));
