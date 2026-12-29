/**
 * Renders SUBNET's startup sound: node scripts/sound/render-startup.mjs [outDir]
 * A machine wakes up, the star flies, everything stops for a blink, the drop, and three notes that stay in the ear.
 * Every event sits on the timeline of ui/intro.slint. Output: startup-nova.wav
 */
import { writeFileSync, mkdirSync } from "node:fs";
import { join } from "node:path";
import { SR, TAU, midi, cents, clamp, rng, Bus, env, saw, lowpass, bandpass, hall, master, wav, report } from "./dsp.mjs";

// the same numbers as in ui/intro.slint
const FLY = 0.75;
const FLIGHT = 2;
const LAND = 2.75;
const HOME = -41.91;
/** The player hands sound to Windows in blocks of 50 ms, so everything sits a little early. */
const LEAD = 0.06;
const LENGTH = 6;
/** One sixteenth at 128 BPM, counted from the drop. */
const STEP = 60 / 128 / 4;
/** The blink of silence before the drop. */
const HUSH = 0.075;

const ease = (k) => k * k * (3 - 2 * k);
const flown = (t) => ease(clamp((t - FLY) / FLIGHT, 0, 1));
const speed = (t) => { const k = clamp((t - FLY) / FLIGHT, 0, 1); return 4 * k * (1 - k); };
const angle = (t) => ((HOME - flown(t) * 360) * Math.PI) / 180;
const pan = (t) => Math.cos(angle(t)) * 0.8;
/** 0 far behind the planet, 1 right in front. */
const near = (t) => clamp(0.5 + Math.sin(angle(t)) * 0.8, 0, 1);
/** Everything before the drop fades into the hush. */
const hush = (t) => clamp((LAND - HUSH - t) / 0.02, 0, 1);

/** A digital bell: one sine bends another; it starts bright and turns round within a moment. */
function chip(freq, { ratio = 3.5, bite = 3, ring = 0.5, slide = 0 } = {}) {
  let p = 0;
  let m = 0;
  return (t) => {
    const f = freq * cents(slide * Math.exp(-t / 0.012));
    p += (TAU * f) / SR;
    m += (TAU * f * ratio) / SR;
    return Math.sin(p + Math.sin(m) * bite * Math.exp(-t / 0.07)) * Math.min(1, t / 0.0015) * Math.exp(-t / ring);
  };
}

function startup() {
  const dry = new Bus(LENGTH);
  const send = new Bus(LENGTH);
  const both = (at, dur, make, p, g, wet) => {
    dry.add(at, dur, make(), p, g);
    send.add(at, dur, make(), p, wet);
  };

  // Waking up: a deep hum that opens, and four tiny relays that click in.
  for (const side of [-1, 1]) {
    both(0, LAND, () => {
      const v = lowpass(saw(midi(26) * cents(side * 6)), (t) => 90 + 200 * clamp(t / FLY, 0, 1) + 900 * flown(t) ** 2, 0.8);
      return (t) => v(t) * clamp(t / 0.6, 0, 1) ** 1.5 * hush(t);
    }, side * 0.35, 0.075, 0.03);
  }
  [[0.16, 86, -0.5], [0.31, 93, 0.4], [0.405, 86, 0.1], [0.56, 98, -0.2]].forEach(([at, note, side]) => both(at, 0.2, () => chip(midi(note), { ratio: 1.41, bite: 2, ring: 0.018 }), side, 0.05, 0.05));

  // The flight: a wide engine that travels with the star, cut into pulses that get faster the closer it comes.
  for (const [note, tune] of [[38, -11], [38, 9], [45, -5], [50, 7]]) {
    both(FLY, LAND - FLY, () => {
      let beat = 0;
      const v = lowpass(saw(midi(note) * cents(tune)), (t) => 180 + 2600 * flown(t + FLY) ** 1.6 * (0.35 + 0.65 * near(t + FLY)), 1.4);
      return (t) => {
        beat += (6 + 12 * flown(t + FLY) ** 2) / SR;
        const gate = 0.35 + 0.65 * clamp(1.6 * Math.exp(-(beat % 1) * 3.2), 0, 1);
        return v(t) * gate * clamp(t / 0.35, 0, 1) * (0.3 + 0.7 * flown(t + FLY)) * hush(t + FLY);
      };
    }, (t) => pan(t + FLY) * 0.8, 0.1, 0.05);
  }
  both(FLY, LAND - FLY, () => {
    const air = bandpass(rng(17), (t) => 500 + 5200 * flown(t + FLY) ** 1.4, 1.1);
    return (t) => air(t) * (0.25 * speed(t + FLY) + 0.75 * flown(t + FLY) ** 3) * hush(t + FLY);
  }, (t) => pan(t + FLY), 0.3, 0.14);
  // sparks along the ring, only open fifths, so it sounds like signals and not like a tune
  [62, 69, 76, 69, 74, 81, 76, 83, 81, 88].forEach((note, i) => {
    const at = LAND - HUSH - (10 - i) * STEP * 1.5;
    if (at > FLY) both(at, 0.6, () => chip(midi(note), { ratio: 2.01, bite: 1.2 + i * 0.12, ring: 0.07 }), pan(at), 0.035 + 0.006 * i, 0.05);
  });

  // The drop: a click, a kick that falls into the sub, and a wide chord that breathes with it.
  let p = 0;
  dry.add(LAND, 2.6, (t) => Math.tanh(1.6 * Math.sin((p += (TAU * (36.7 + 150 * Math.exp(-t * 34))) / SR))) * env(t, 0.002, 1.7, 0.06), 0, 0.42);
  const click = bandpass(rng(5), () => 3200, 0.8);
  dry.add(LAND, 0.06, (t) => click(t) * Math.exp(-t / 0.006), 0, 0.5);
  /** The chord ducks under the kick and then pulses twice, softer each time. */
  const pump = (t) => clamp(t / 0.09, 0.25, 1) * (t < 8 * STEP ? 1 - 0.55 * Math.exp(-((t % (4 * STEP)) / 0.09)) * (t > 0.1 ? 1 : 0) : 1);
  for (const [note, g] of [[38, 0.1], [50, 0.12], [57, 0.105], [62, 0.09], [64, 0.055], [69, 0.05]]) {
    for (const s of [-1, -0.45, 0.45, 1]) {
      both(LAND, LENGTH - LAND, () => {
        const v = lowpass(saw(midi(note) * cents(s * 13)), (t) => 380 + 5200 * Math.exp(-t * 2.6), 0.9);
        return (t) => v(t) * Math.min(1, t / 0.004) * pump(t) * Math.exp(-t * 0.95);
      }, s * 0.85, g * 0.62, g * 0.42);
    }
  }

  // The hook: D, A, E. Off the beat, then left hanging in the air by an echo that jumps from side to side.
  [[2, 74, 0.2], [3.5, 81, 0.19], [6, 76, 0.22]].forEach(([step, note, g]) => {
    for (let e = 0; e < 4; e++) {
      const at = LAND + (step + e * 3) * STEP;
      const side = e === 0 ? 0 : e % 2 ? -0.7 : 0.7;
      const v = g * 0.4 ** e;
      both(at, 1.6, () => chip(midi(note), { ratio: 2, bite: 1.9 - e * 0.45, ring: 0.3, slide: 240 }), side, v, v * 0.5);
      both(at, 1.6, () => chip(midi(note - 12), { ratio: 1, bite: 1.1, ring: 0.24 }), side, v * 0.5, v * 0.15);
    }
  });

  dry.mix(hall(send, { time: 2.2, tone: 6500, pre: 0.015 }));
  const cut = Math.round(LEAD * SR);
  const out = new Bus(LENGTH - LEAD);
  out.L = dry.L.slice(cut);
  out.R = dry.R.slice(cut);
  out.n = out.L.length;
  return out;
}

const outDir = process.argv[2] ?? "assets/sounds";
mkdirSync(outDir, { recursive: true });
const bus = master(startup(), { fade: 1.2, peakDb: -3 });
report("nova", bus);
writeFileSync(join(outDir, "startup-nova.wav"), wav(bus));
