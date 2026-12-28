// SAMPLES=dir node scripts/sound/render-board.mjs [outDir]   (default assets/sounds/board)
// The soundboard in voice channels: real instruments and things, short and playful.
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { note, hit } from "./sampler.mjs";
import { Bus, SR, TAU, clamp, rng, env, bandpass, wood, hall, level, master, wav, report } from "./dsp.mjs";

/** A take with its room: `add` puts a sound in both, `make` builds it fresh for each. */
function take(length, room, wet, draw) {
  const bus = new Bus(length);
  const send = new Bus(length);
  draw((at, dur, make, pan, gain, w = wet) => {
    bus.add(at, dur, make(), pan, gain);
    send.add(at, dur, make(), pan, gain * w);
  });
  bus.mix(hall(send, room));
  return bus;
}
/** The same for recorded instruments. */
function played(length, room, wet, draw) {
  const bus = new Bus(length), send = new Bus(length);
  draw(bus);
  send.mix(bus, wet);
  bus.mix(hall(send, room));
  return bus;
}
const sounds = {
  // a triangle with two high piano keys
  pling: () => played(2.2, { time: 1.2, tone: 8000 }, 0.25, (b) => {
    hit(b, "Percussion/FPC Triangle.wav", 0, 0.35, { pan: 0.2 });
    [[0, 89, 0.7], [0.09, 96, 0.8]].forEach(([t, n, g]) => { note(b, "piano", t, 1.6, n, g, { r: 0.4 }); note(b, "rhodes", t, 0.5, n - 12, g * 0.4, { r: 0.4 }); });
  }),
  // ta-daa: a brass section with strings, a big drum and a cymbal
  tada: () => played(2.6, { time: 1.6, tone: 7000 }, 0.3, (b) => {
    for (const [at, on, notes] of [[0, 0.1, [53, 60, 65, 69]], [0.2, 1.1, [41, 53, 60, 65, 69, 72, 77]]]) {
      notes.forEach((n, i) => { note(b, "brass", at + i * 0.002, on, n, 0.3, { a: 0.008, r: 0.25, pan: (i - 3) * 0.15 }); if (on > 1) note(b, "strings", at, on, n, 0.15, { a: 0.03, r: 0.4, pan: (3 - i) * 0.15 }); });
    }
    [0, 0.2].forEach((t, i) => { hit(b, "HQ Rock Kit/Tom 4 HQ Rock #7.wav", t, 0.4 + 0.4 * i, { rate: 0.85 }); hit(b, "HQ Rock Kit/Snare Hit HQ Rock #6.wav", t, 0.3 + 0.2 * i); });
    hit(b, "HQ Rock Kit/Crash HQ Rock #7.wav", 0.2, 0.4, { pan: 0.3 });
  }),
  // a snare roll that grows, then kick and cymbal together
  trommel: () => played(3, { time: 0.9, tone: 6500 }, 0.18, (b) => {
    const r = rng(4);
    for (let i = 0; i < 38; i++) { const v = 0.2 + 0.75 * (i / 38) ** 1.5; hit(b, `HQ Rock Kit/Snare Hit HQ Rock #${Math.max(1, Math.round(v * 8))}.wav`, i * 0.04 + 0.003 * r() + 0.003, (0.25 + 0.6 * v) * (1 + 0.12 * r()), { pan: i % 2 ? 0.12 : -0.12, rate: 1 + 0.012 * r() }); }
    hit(b, "HQ Rock Kit/Kick 1 HQ Rock #8.wav", 1.56, 1); hit(b, "HQ Rock Kit/Snare Hit HQ Rock #8.wav", 1.56, 0.7); hit(b, "HQ Rock Kit/Crash HQ Rock #8.wav", 1.56, 0.8, { pan: 0.25 });
  }),
  // something fast flies past, from left to right, and its tone drops as it goes
  whoosh: () => take(1.4, { time: 0.8, tone: 5000 }, 0.25, (add) => {
    const near = (t) => Math.exp(-(((t - 0.5) / 0.17) ** 2));
    const side = (t) => clamp((t - 0.5) / 0.3, -1, 1) * 0.85;
    add(0, 1.2, () => { const a = bandpass(rng(9), (t) => 350 + 1500 * near(t), 0.8); return (t) => a(t) * near(t); }, side, 1);
    add(0, 1.2, () => { const a = bandpass(rng(19), (t) => 2600 + 2600 * near(t), 0.7); return (t) => a(t) * near(t) ** 2; }, side, 0.4);
    add(0, 1.2, () => { let p = 0; return (t) => Math.sin((p += (TAU * (150 - 55 / (1 + Math.exp(-(t - 0.5) * 22)))) / SR)) * near(t); }, side, 0.3);
  }),
  // boing: a ruler on the edge of a table
  boing: () => take(1.3, { time: 0.5, tone: 4500 }, 0.2, (add) => {
    add(0, 1.2, () => {
      let p = 0;
      return (t) => {
        const f = 95 + 130 * clamp(t / 0.8, 0, 1) ** 1.3;
        p += (TAU * f) / SR;
        const flap = 0.5 + 0.5 * Math.sin(TAU * (13 * t + 9 * t * t));
        return (Math.sin(p) + 0.6 * Math.sin(2 * p + 1) * flap + 0.4 * Math.sin(3 * p) * flap ** 2 + 0.22 * Math.sin(5 * p) * flap ** 3) * (0.35 + 0.65 * flap) * env(t, 0.002, 2.2);
      };
    }, 0, 0.6);
    add(0, 0.2, () => wood(190, { ring: 0.03, hard: 1 }), 0, 0.5);
  }),
  // applause: forty-five people, each with their own hands, place and pace
  applaus: () => played(3.4, { time: 1.3, tone: 6000 }, 0.5, (b) => {
    const r = rng(21), any = (x, y) => x + (y - x) * (r() * 0.5 + 0.5);
    const claps = ["Grv Clap 01", "Grv Clap 02", "Grv Clap 03", "Grv Clap 04", "Grv Clap 07", "DNC Clap 2", "Pap Clap", "SC Clap"];
    for (let who = 0; who < 45; who++) {
      const [pace, pan, rate, far, own] = [any(0.17, 0.28), any(-0.9, 0.9), any(0.75, 1.35), any(0.2, 1), Math.floor(any(0, 7.99))], stop = any(2.1, 2.9);
      for (let at = any(0, 0.5); at < stop; at += pace * any(0.9, 1.1)) hit(b, `Percussion/${claps[own]}.wav`, at, 0.3 * far * any(0.7, 1) * clamp((3 - at) / 0.8, 0.15, 1), { rate: rate * any(0.97, 1.03), pan, len: 0.05, r: 0.09, dark: 2500 + 7000 * far });
    }
  }),
};

const outDir = process.argv[2] ?? "assets/sounds/board";
mkdirSync(outDir, { recursive: true });
for (const [name, make] of Object.entries(sounds)) {
  const bus = make();
  master(bus, { fade: 0.2, peakDb: level(bus, -16, -4) });
  report(name, bus);
  writeFileSync(join(outDir, `${name}.wav`), wav(bus));
}
