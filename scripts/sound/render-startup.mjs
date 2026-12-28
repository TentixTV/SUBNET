/**
 * Renders SUBNET's startup sound: SAMPLES=dir node scripts/sound/render-startup.mjs [outDir]
 * Every event sits on the timeline of ui/intro.slint. Output: startup-nova.wav
 */
import { writeFileSync, mkdirSync } from "node:fs";
import { join } from "node:path";
import { SR, clamp, rng, Bus, bandpass, hall, master, wav, report } from "./dsp.mjs";
import { note, hit } from "./sampler.mjs";

// the same numbers as in ui/intro.slint
const FLY = 0.75;
const FLIGHT = 2.1;
const LAND = 2.75;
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
  const dry = new Bus(LENGTH), send = new Bus(LENGTH);
  /** Close and in the room. */
  const both = (g, wet, play) => { play(dry, g); play(send, wet); };

  // Strings rise out of nothing under the flight, cellos first, and open up at the landing.
  [[41, 0], [48, 0.15], [57, 0.8], [60, 1.1], [65, 1.4]].forEach(([n, at], i) => both(0.13, 0.12, (bus, g) =>
    note(bus, "strings", at, LAND - at + 0.1, n, g, { a: 1.6 - at * 0.6, r: 0.3, pan: (i - 2) * 0.2, dark: 1800 + 900 * i })));

  // The flight: a light breath of air on the side where the star is. The planet hides it on the way behind.
  const wind = (bus, g) => {
    const air = bandpass(rng(17), (t) => 420 + 1500 * speed(t + FLY) * (0.4 + 0.6 * near(t + FLY)), 0.7);
    bus.add(FLY, FLIGHT, (t) => air(t) * speed(t + FLY) ** 1.5 * (0.2 + 0.8 * near(t + FLY)), (t) => pan(t + FLY), g);
  };
  both(0.16, 0.1, wind);

  // The ring: a guitar and a soft piano run up along it, every note exactly when the star passes its place.
  [53, 57, 60, 64, 65, 69, 72, 76, 77, 81].forEach((n, i) => {
    const at = when(0.34 + i * 0.062), o = { r: 0.6, pan: pan(at) };
    both(0.13 + 0.012 * i, 0.1 + 0.008 * i, (bus, g) => { note(bus, "guitar", at, 1.2, n, g, o); note(bus, "piano", at + 0.003, 0.9, n + 12, g * 0.4, { ...o, dark: 5000 }); });
  });

  // The landing: a deep drum, one wide chord of piano, strings and voices, and a triangle where the light is.
  hit(dry, "Cymbals/Grv Crash 02.wav", LAND - 1.1, 0.07, { back: true, skip: 3.39, a: 0.8 });
  both(0.4, 0.15, (bus, g) => { hit(bus, "SFX/SFX Big Tom.wav", LAND, g, { rate: 0.9 }); hit(bus, "HQ Rock Kit/Tom 4 HQ Rock #5.wav", LAND, g * 0.5, { rate: 0.7 }); });
  [29, 41, 53, 57, 60, 67, 72, 77].forEach((n, i) => both(0.17, 0.16, (bus, g) => note(bus, "piano", LAND + i * 0.007, 2.6, n, g, { r: 0.8, pan: (i - 3.5) * 0.12 })));
  [41, 53, 60, 65, 69].forEach((n, i) => both(0.1, 0.14, (bus, g) => note(bus, "strings", LAND, 1.5, n, g, { a: 0.05, r: 1.7, pan: (i - 2) * 0.25 })));
  [60, 65, 69, 72].forEach((n, i) => both(0.045, 0.14, (bus, g) => note(bus, "ah", LAND, 1.4, n, g, { a: 0.12, r: 1.7, pan: (i - 1.5) * 0.35 })));
  both(0.05, 0.08, (bus, g) => hit(bus, "Percussion/FPC Triangle.wav", LAND, g, { pan: 0.4 }));

  // The name comes up letter by letter: the last three notes of the tune SUBNET is known by.
  [[0.35, 84], [0.6, 91], [1.0, 89]].forEach(([at, n], i) => both(0.15 + i * 0.02, 0.17, (bus, g) => { note(bus, "piano", LAND + at, 1.8, n, g, { r: 0.7, pan: 0.15 * (i - 1) }); note(bus, "piano", LAND + at, 1.8, n - 12, g * 0.7, { r: 0.7 }); }));

  dry.mix(hall(send, { time: 2.4, tone: 7000, pre: 0.02 }));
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
