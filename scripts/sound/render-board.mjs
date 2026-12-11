// node scripts/sound/render-board.mjs [outDir]   (default assets/sounds/board)
// The soundboard in voice channels: short, warm, playful, nothing harsh.
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { Bus, SR, TAU, env, rng, lowpass, bandpass, fmBell, reverb, master, wav, report, midi } from "./dsp.mjs";

function withRoom(bus, length, send, room = 0.6, wet = 0.25) {
  bus.mix(reverb(send, { room, damp: 0.5 }), wet);
  return bus;
}

/** Sine with a pitch curve. */
function tone(freqAt, decay, attack = 0.006) {
  let ph = 0;
  return (t) => {
    ph += (TAU * freqAt(t)) / SR;
    return Math.sin(ph) * env(t, attack, decay);
  };
}

const sounds = {
  // a bright bell, the one from the start-up
  pling: () => {
    const L = 2.2, bus = new Bus(L), send = new Bus(L);
    for (const [at, n, g] of [[0, 88, 0.5], [0.09, 95, 0.32]]) {
      const v = fmBell(midi(n), { ratio: 3.01, index: 1.6, decay: 1.6 });
      bus.add(at, L - at, v, at ? 0.2 : -0.1, g);
      send.add(at, L - at, v, 0, g);
    }
    return withRoom(bus, L, send, 0.75, 0.4);
  },
  // ta-daa: two quick notes and an open chord
  tada: () => {
    const L = 2.0, bus = new Bus(L), send = new Bus(L);
    const voice = (f, dec) => lowpass((() => { let a = 0, b = 0; return (t) => { a += TAU * f / SR; b += TAU * f * 2.003 / SR; return (Math.sin(a) + 0.35 * Math.sin(b) + 0.12 * Math.sin(3 * a)) * env(t, 0.01, dec); }; })(), () => 3200);
    bus.add(0, 0.3, voice(midi(67), 0.22), -0.2, 0.32); send.add(0, 0.3, voice(midi(67), 0.22), 0, 0.3);
    for (const [n, p] of [[72, -0.3], [76, 0], [79, 0.3], [84, 0.1]]) {
      bus.add(0.16, L - 0.16, voice(midi(n), 1.3), p, 0.22);
      send.add(0.16, L - 0.16, voice(midi(n), 1.3), p, 0.22);
    }
    return withRoom(bus, L, send, 0.7, 0.35);
  },
  // a soft drum roll that ends in a hit
  trommel: () => {
    const L = 2.2, bus = new Bus(L), send = new Bus(L), r = rng(5);
    const hit = (dec, f, q) => bandpass((t) => r() * env(t, 0.002, dec), () => f, q);
    for (let i = 0; i < 26; i++) {
      const at = i * 0.045 + (i % 2) * 0.006;
      const g = 0.5 + 0.7 * (i / 26);
      bus.add(at, 0.2, hit(0.09, 900, 0.8), (i % 2 ? 0.25 : -0.25), g);
    }
    const end = 26 * 0.045 + 0.05;
    bus.add(end, 1, tone((t) => 70 + 60 * Math.exp(-t * 30), 0.5), 0, 0.8);
    bus.add(end, 1, hit(0.7, 5200, 0.5), 0, 0.35);
    send.add(end, 1, hit(0.7, 5200, 0.5), 0, 0.4);
    return withRoom(bus, L, send, 0.6, 0.3);
  },
  // air rushing past, left to right
  whoosh: () => {
    const L = 1.3, bus = new Bus(L), r = rng(9);
    const n = bandpass((t) => r() * Math.sin(Math.PI * Math.min(1, t / 0.9)) ** 2, (t) => 400 + 2400 * Math.sin(Math.PI * Math.min(1, t / 0.9)), 1.4);
    bus.add(0, 0.95, n, (t) => -0.8 + 1.6 * (t / 0.9), 0.9);
    return bus;
  },
  // boing: a falling, wobbling tone
  boing: () => {
    const L = 1.0, bus = new Bus(L), send = new Bus(L);
    const v = tone((t) => (180 + 260 * Math.exp(-t * 9)) * (1 + 0.06 * Math.sin(TAU * 16 * t) * Math.exp(-t * 4)), 0.7);
    bus.add(0, L, v, 0, 0.6); send.add(0, L, v, 0, 0.4);
    return withRoom(bus, L, send, 0.4, 0.2);
  },
  // applause: lots of little claps that swell and fade
  applaus: () => {
    const L = 2.6, bus = new Bus(L), send = new Bus(L), r = rng(21);
    for (let i = 0; i < 260; i++) {
      const at = Math.abs(r()) * 2.0;
      const sw = Math.sin(Math.PI * Math.min(1, at / 2.0));
      const f = 900 + Math.abs(r()) * 1800;
      const c = bandpass((t) => r() * env(t, 0.001, 0.05), () => f, 1.2);
      const p = r() * 0.8;
      bus.add(at, 0.12, c, p, 0.22 * sw);
      send.add(at, 0.12, c, p, 0.22 * sw);
    }
    return withRoom(bus, L, send, 0.7, 0.35);
  },
};

const outDir = process.argv[2] ?? "assets/sounds/board";
mkdirSync(outDir, { recursive: true });
for (const [name, make] of Object.entries(sounds)) {
  const bus = master(make(), { fade: 0.15, peakDb: -8 });
  report(name, bus);
  writeFileSync(join(outDir, `${name}.wav`), wav(bus));
}
