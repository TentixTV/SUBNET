// node scripts/sound/render-board.mjs [outDir]   (default assets/sounds/board)
// The soundboard in voice channels: real instruments and things, short and playful.
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { Bus, SR, TAU, clamp, cents, midi, rng, env, saw, lowpass, bandpass, glass, wood, hall, level, master, wav, report } from "./dsp.mjs";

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
const swept = (from, to, fall, decay) => {
  let p = 0;
  return (t) => Math.sin((p += (TAU * (to + (from - to) * Math.exp(-t / fall))) / SR)) * env(t, 0.002, decay);
};

const sounds = {
  // a counter bell, hit once and once more lightly
  pling: () => take(2.2, { time: 1.6, tone: 8000 }, 0.35, (add) => {
    add(0, 2.2, () => glass(midi(88), { ring: 0.7, bright: 0.9 }), -0.1, 0.6);
    add(0.1, 2.1, () => glass(midi(93), { ring: 0.8, bright: 0.8 }), 0.15, 0.5);
    add(0, 0.2, () => wood(midi(76), { ring: 0.03, hard: 1 }), 0, 0.2);
  }),
  // ta-daa: a small brass section, a kettle drum and a cymbal
  tada: () => take(2.4, { time: 1.7, tone: 7000 }, 0.4, (add) => {
    const brass = (note, p) => () => {
      const v = lowpass(saw((t) => midi(note) * cents(p * 8 + 5 * Math.sin(TAU * 5.2 * t) * clamp(t - 0.25, 0, 1))), (t) => 500 + 3400 * clamp(t / 0.05, 0, 1) * (0.45 + 0.55 * Math.exp(-t * 2.5)), 0.8);
      return (t) => v(t) * clamp(t / 0.025, 0, 1);
    };
    const held = (make, on) => () => { const v = make(); return (t) => v(t) * clamp((on - t) / 0.08, 0, 1); };
    for (const [at, on, notes] of [[0, 0.13, [57, 64, 69]], [0.2, 1.25, [57, 64, 69, 73, 76]]]) {
      notes.forEach((n, i) => [-1, 1].forEach((p) => add(at, on + 0.1, held(brass(n, p), on), p * (0.2 + i * 0.12), 0.1)));
    }
    add(0.2, 1.5, () => swept(150, 110, 0.03, 1.1), 0, 0.4);
    add(0.2, 2, () => { const c = bandpass(rng(8), () => 7200, 0.5); return (t) => c(t) * env(t, 0.002, 1.5); }, 0.2, 0.16);
  }),
  // a snare roll that grows, then drum and cymbal together
  trommel: () => take(2.6, { time: 1.1, tone: 6500 }, 0.3, (add) => {
    const side = rng(4);
    const snare = (seed, tight) => () => {
      const wires = bandpass(rng(seed), () => 3600, 0.5);
      const skin = swept(240, 185, 0.01, 0.12);
      return (t) => wires(t) * env(t, 0.001, tight) * 0.9 + skin(t) * 0.5;
    };
    for (let i = 0; i < 34; i++) add(i * 0.042 + side() * 0.003, 0.25, snare(100 + i, 0.13), i % 2 ? 0.18 : -0.18, (0.4 + 0.75 * (i / 34) ** 1.4) * (1 + side() * 0.12));
    add(1.5, 0.9, () => swept(130, 52, 0.035, 0.8), 0, 0.95);
    add(1.5, 0.4, snare(77, 0.25), 0, 0.6);
    add(1.5, 1.1, () => { const c = bandpass(rng(8), () => 6800, 0.4); return (t) => c(t) * env(t, 0.001, 1.1); }, 0.25, 0.4);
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
  // applause: forty people, each with their own hands, place and pace
  applaus: () => take(3, { time: 1.3, tone: 6000 }, 0.5, (add) => {
    const r = rng(21);
    const any = (a, b) => a + (b - a) * (r() * 0.5 + 0.5);
    for (let who = 0; who < 40; who++) {
      const [pace, place, hands, far] = [any(0.17, 0.27), any(-0.9, 0.9), any(750, 1900), any(0.35, 1)];
      for (let at = any(0, 0.45); at < any(2.0, 2.6); at += pace * any(0.9, 1.1)) {
        const seed = Math.round(any(1, 1e6));
        add(at, 0.09, () => {
          const [low, high] = [bandpass(rng(seed), () => hands, 1.6), bandpass(rng(seed + 1), () => hands * 2.7, 1)];
          return (t) => (low(t) + high(t) * 0.5) * Math.exp(-t / 0.011) * Math.min(1, t / 0.0006);
        }, place, 0.5 * far * any(0.7, 1) * clamp((2.7 - at) / 0.7, 0.15, 1), 0.25 + 0.5 * (1 - far));
      }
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
