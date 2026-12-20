/**
 * Renders SUBNET's startup sound: node scripts/sound/render-startup.mjs [outDir]
 * Every event sits on the timeline of ui/intro.slint. Output: startup-nova.wav
 */
import { writeFileSync, mkdirSync } from "node:fs";
import { join } from "node:path";
import { SR, TAU, midi, cents, clamp, rng, Bus, env, saw, lowpass, bandpass, glass, string, hall, master, wav, report } from "./dsp.mjs";

// the same numbers as in ui/intro.slint
const FLY = 0.75;
const FLIGHT = 2.1;
const LAND = 2.75;
const END = 3.7;
const HOME = -41.91;
/** The player hands sound to Windows in blocks of 50 ms, so everything sits a little early. */
const LEAD = 0.06;
const LENGTH = 6;

/** How much of its round the star has flown; it pulls back first. */
const round = (t) => {
  const k = clamp((t - FLY) / FLIGHT, 0, 1);
  return k * k * (-4 + k * (22 + k * (-27 + 10 * k)));
};
const angle = (t) => ((HOME - round(t) * 360) * Math.PI) / 180;
const pan = (t) => Math.cos(angle(t)) * 0.75;
/** 0 far behind the planet, 1 right in front. */
const near = (t) => clamp(0.5 + Math.sin(angle(t)) * 0.8, 0, 1);
const speed = (t) => clamp(((round(t + 0.005) - round(t - 0.005)) / 0.01) * (FLIGHT / 2.2), 0, 1);
/** When the star has flown this much of its round. */
const when = (r) => {
  let t = FLY + 0.5;
  while (round(t) < r) t += 0.001;
  return t;
};

function startup() {
  const dry = new Bus(LENGTH);
  const send = new Bus(LENGTH);
  const both = (at, dur, make, p, g, wet) => {
    dry.add(at, dur, make(), p, g);
    send.add(at, dur, make(), p, wet);
  };

  // Strings: they rise out of nothing, open with the flight and are widest at the landing.
  const open = (t) => 160 + 750 * clamp(round(t), 0, 1) ** 1.5 + (t > LAND ? 1700 * Math.sin((clamp((t - LAND) / 0.12, 0, 1) * Math.PI) / 2) * Math.exp(-(t - LAND) * 1.3) : 0);
  for (const [note, g] of [[33, 0.05], [45, 0.045], [52, 0.035], [57, 0.03], [64, 0.018]]) {
    for (const side of [-1, 0, 1]) {
      both(0, LENGTH, () => {
        const v = lowpass(saw((t) => midi(note) * cents(side * 7 + 3 * Math.sin(TAU * (0.31 + side * 0.07) * t))), open, 0.6);
        return (t) => v(t) * clamp(t / 1.4, 0, 1) ** 1.6 * (t > END ? Math.exp(-(t - END) * 1.9) : 1);
      }, side * (note < 41 ? 0.15 : 0.7), g, g * 0.5);
    }
  }

  // The flight: a light breath of air on the side where the star is. The planet hides it on the way behind.
  both(FLY, FLIGHT, () => {
    const air = bandpass(rng(17), (t) => 420 + 1500 * speed(t + FLY) * (0.4 + 0.6 * near(t + FLY)), 0.7);
    return (t) => air(t) * speed(t + FLY) ** 1.5 * (0.2 + 0.8 * near(t + FLY));
  }, (t) => pan(t + FLY), 0.34, 0.16);

  // The ring: a harp runs up along it, every string exactly when the star passes its place.
  [57, 59, 61, 64, 66, 69, 71, 73, 76, 78].forEach((note, i) => {
    const at = when(0.34 + i * 0.062);
    both(at, 2.4, () => string(midi(note), { ring: 1.3, bright: 0.35 + i * 0.03 }), pan(at), 0.085 + 0.009 * i, 0.08 + 0.008 * i);
  });

  // The landing: a deep, soft beat, one wide chord and a glass bell on top, where the light is.
  let p = 0;
  dry.add(LAND, 1.8, (t) => Math.sin((p += (TAU * (55 + 45 * Math.exp(-t * 28))) / SR)) * env(t, 0.006, 1.5), 0, 0.5);
  [[45, 0, 0.24], [52, -0.3, 0.19], [57, 0.3, 0.17], [61, -0.45, 0.15], [64, 0.45, 0.15], [71, -0.15, 0.12], [76, 0.2, 0.11]].forEach(([note, side, g], i) => {
    both(LAND + i * 0.009, 3.2, () => string(midi(note), { ring: 2.6, bright: 0.5 }), side, g, g * 0.75);
  });
  both(LAND, 3, () => glass(midi(88), { ring: 0.9, bright: 0.35 }), 0.4, 0.085, 0.13);
  both(LAND + 0.01, 3, () => glass(midi(81), { ring: 1.1, bright: 0.35 }), 0.3, 0.07, 0.11);

  // The light runs back along the finished ring: five tiny bells that follow it.
  [93, 90, 88, 85, 81].forEach((note, i) => {
    const at = FLY + FLIGHT + 0.05 + i * 0.115;
    both(at, 1.6, () => glass(midi(note), { ring: 0.35, bright: 0.2 }), Math.cos(((HOME + 60 * (i + 1)) * Math.PI) / 180) * 0.8, 0.022, 0.05);
  });

  dry.mix(hall(send, { time: 3, tone: 7000, pre: 0.02 }));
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
console.log("harp from", when(0.34).toFixed(2), "to", when(0.34 + 9 * 0.062).toFixed(2));
writeFileSync(join(outDir, "startup-nova.wav"), wav(bus));
