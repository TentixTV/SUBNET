// node scripts/sound/render-ui.mjs [outDir]   (default assets/sounds/ui)
// The clicks and the message are low, short and stop dead: a tight thump that bends up for on and down
// for off. Only a call rings: small wooden bars with a touch of glass, in A major like the startup.
// Four more versions of each to choose from: 2 Nova (made like the startup), 3 Retro (old game console, old
// telephone), 4 dull (low, padded, no highs), 5 melodic (bells and strings, D major like the startup's hook).
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { Bus, SR, TAU, clamp, midi, wood, glass, string, chip, saw, env, lowpass, hall, level, master, wav, report } from "./dsp.mjs";

const [A2, E3, FS3, A3, CS4, E4, A4, CS5, E5, FS5, A5, E6] = [45, 52, 54, 57, 61, 64, 69, 73, 76, 78, 81, 88].map(midi);

/** Puts notes [time, frequency, loudness, side] into a room. `voice` makes the instrument for one note. */
function play(length, notes, voice, { wet = 0.3, room = {}, cut } = {}) {
  const bus = new Bus(length);
  const send = new Bus(length);
  for (const [at, f, g, pan] of notes) {
    for (const [to, gain] of [[bus, g], [send, g * wet]]) {
      const v = voice(f);
      to.add(at, length - at, cut ? lowpass(v, (t) => cut(t + at), 0.7) : v, pan, gain);
    }
  }
  bus.mix(hall(send, room));
  return bus;
}

/** Wood with a little glass on top. */
const tap = (ring, shine = 0.16) => (f) => {
  const [w, g] = [wood(f, { ring, hard: 0.55 }), glass(f * 2, { ring: ring * 1.3, bright: 0.4 })];
  return (t) => w(t) + g(t) * shine;
};
const small = { time: 0.5, tone: 5200, pre: 0.006 };
const wide = { time: 1.1, tone: 6000, pre: 0.014 };

/** A low thump from `from` to `to` Hz: warm, with a short knock in front, cut off after `len` seconds. */
const thump = (from, to, len, { drive = 2.2, knock = 0.5 } = {}) => {
  let phase = 0;
  return (t) => {
    const f = to + (from - to) * Math.exp(-t / (len * 0.22));
    phase += (TAU * f) / SR;
    const body = Math.tanh(drive * (Math.sin(phase) + 0.35 * Math.sin(2 * phase) + 0.12 * Math.sin(3 * phase)));
    const tick = Math.sin(TAU * 1900 * t) * Math.exp(-t / 0.0022) * knock;
    return (body * Math.exp((-1.6 * t) / len) + tick) * Math.min(1, t / 0.0015) * clamp((len - t) / 0.012, 0, 1);
  };
};
/** Thumps [time, from, to, length, loudness, side], dry and close. */
const thumps = (length, list, opt) => {
  const bus = new Bus(length);
  for (const [at, from, to, len, g, pan] of list) bus.add(at, len, thump(from, to, len, opt), pan, g);
  return bus;
};

const sounds = {
  // microphone: one thump, down for off, up for on
  mute: () => thumps(0.16, [[0, 196, 82, 0.13, 1, 0]]),
  unmute: () => thumps(0.16, [[0, 98, 196, 0.13, 1, 0]]),
  // all sound off and on: the same with a second step
  deafen: () => thumps(0.26, [[0, 220, 147, 0.09, 0.8, 0.15], [0.1, 147, 62, 0.14, 1, -0.15]]),
  undeafen: () => thumps(0.26, [[0, 82, 147, 0.09, 0.8, -0.15], [0.1, 147, 247, 0.14, 1, 0.15]]),
  // someone comes and goes
  join: () => thumps(0.3, [[0, 110, 165, 0.1, 0.8, -0.2], [0.11, 165, 247, 0.17, 1, 0.2]]),
  leave: () => thumps(0.3, [[0, 247, 165, 0.1, 0.8, 0.2], [0.11, 165, 73, 0.17, 1, -0.2]]),
  // a message: two dry knocks, the second one higher
  message: () => thumps(0.24, [[0, 165, 147, 0.07, 0.8, -0.12], [0.085, 262, 220, 0.13, 1, 0.12]], { drive: 1.6, knock: 0.8 }),
  // a call comes in: a small melody over a warm bass, again every 2.2 seconds
  ring: () => {
    const tune = [[0, A4, 0.7, -0.25], [0.15, CS5, 0.75, -0.1], [0.3, E5, 0.85, 0.1], [0.45, A5, 1, 0.25], [0.75, FS5, 0.8, 0.1], [0.9, E5, 0.9, -0.05], [1.2, CS5, 0.6, -0.2], [1.35, E5, 0.75, 0.15]];
    const bus = play(2.15, tune, tap(0.34, 0.3), { wet: 0.4, room: wide });
    bus.mix(play(2.15, [[0, A2, 0.55, 0], [0, E3, 0.35, 0.1], [0.75, FS3, 0.5, 0], [1.2, A2, 0.4, 0]], (f) => string(f, { ring: 1.1, bright: 0.35 }), { wet: 0.3, room: wide }));
    return bus;
  },
  // you are calling: two soft notes that wait for an answer
  dial: () => play(1.9, [[0, E4, 0.8, -0.1], [0.02, A3, 0.5, 0], [0.32, A4, 0.9, 0.1], [0.34, CS4, 0.35, 0]], (f) => string(f, { ring: 1.1, bright: 0.3, attack: 0.012 }), { wet: 0.45, room: { ...wide, tone: 3600 } }),
};

// ---------------------------------------------------------------- the other versions

const N = (n) => midi(n);
/** The startup's bell: a bright note with its octave below. */
const nova = (ring = 0.22, bite = 1.9) => (f) => {
  const [a, b] = [chip(f, { ratio: 2, bite, ring, slide: 240 }), chip(f / 2, { ratio: 1, bite: 1.1, ring: ring * 0.8 })];
  return (t) => a(t) + 0.5 * b(t);
};
/** A square wave out of two saws, like the sound chip of an old console, stopped after `len`. */
const pixel = (len) => (f) => {
  const [a, b] = [saw(f), saw(f)];
  let p = 0;
  return (t) => {
    p = (p + f / SR) % 1;
    return (Math.tanh(8 * Math.sin(TAU * p)) * 0.8 + 0.1 * (a(t) + b(t))) * Math.min(1, t / 0.002) * clamp((len - t) / 0.008, 0, 1) * Math.exp(-t / (len * 2.2));
  };
};
/** A padded hit: round, no click, nothing above a few hundred hertz. */
const pad = (len = 0.16) => (f) => {
  let p = 0;
  return (t) => Math.sin((p += (TAU * f * (1 + 0.5 * Math.exp(-t / 0.018))) / SR)) * Math.min(1, t / 0.004) * Math.exp((-3.2 * t) / len) * clamp((len * 1.6 - t) / 0.02, 0, 1);
};
const bell = (ring = 0.5) => (f) => glass(f, { ring, bright: 0.5 });
const tight = { time: 0.35, tone: 6500, pre: 0.004 };

/** mute, unmute, deafen and undeafen out of three notes, low to high. */
const switches = (v, voice, [a, b, c], { gap = 0.05, length = 0.34, wet = 0.15, room = tight } = {}) => {
  const run = (list) => () => play(length, list.map((n, i) => [i * gap, N(n), i ? 1 : 0.75, (i - 0.5) * 0.25]), voice, { wet, room });
  return { [`mute-${v}`]: run([b, a]), [`unmute-${v}`]: run([a, b]), [`deafen-${v}`]: run([c, b, a]), [`undeafen-${v}`]: run([a, b, c]) };
};
/** An echo that jumps from side to side. */
const echo = (notes, step, times = 3, keep = 0.4) =>
  notes.flatMap(([at, f, g, pan]) => Array.from({ length: times }, (_, e) => [at + e * step, f, g * keep ** e, e ? (e % 2 ? -0.7 : 0.7) : pan]));

Object.assign(sounds, {
  ...switches(2, nova(0.07, 1.6), [74, 81, 88]),
  ...switches(3, pixel(0.06), [67, 74, 79], { gap: 0.055, length: 0.24, wet: 0 }),
  ...switches(4, pad(0.09), [38, 45, 50], { gap: 0.07, wet: 0 }),
  ...switches(5, bell(0.2), [74, 78, 81], { gap: 0.06, length: 0.55, wet: 0.35, room: small }),

  "message-2": () => play(0.7, echo([[0, N(74), 0.8, -0.1], [0.09, N(81), 1, 0.1]], 0.16), nova(0.12), { wet: 0.3, room: small }),
  "message-3": () => play(0.36, [[0, N(76), 0.8, 0], [0.075, N(83), 1, 0]], pixel(0.13), { wet: 0 }),
  "message-4": () => play(0.34, [[0, N(45), 1, -0.1], [0.11, N(50), 0.9, 0.1]], pad(0.12), { wet: 0.12, room: { time: 0.3, tone: 900 } }),
  "message-5": () => play(1.1, [[0, N(74), 0.7, -0.25], [0.09, N(78), 0.75, 0], [0.18, N(81), 0.9, 0.25], [0.3, N(86), 0.6, 0]], bell(0.45), { wet: 0.4, room: wide }),

  // you are calling
  "dial-2": () => play(1.9, echo([[0, N(62), 0.8, -0.15], [0.235, N(69), 0.9, 0.15]], 0.35, 4), nova(0.16, 1.2), { wet: 0.4, room: wide }),
  "dial-3": () => { const b = new Bus(1.9); b.add(0.05, 1, (t) => Math.sin(TAU * 425 * t) * Math.min(1, t / 0.01) * clamp((1 - t) / 0.02, 0, 1), 0, 1); return b; },
  "dial-4": () => play(1.9, [[0, N(38), 1, -0.1], [0.24, N(38), 0.7, 0.1], [0.95, N(38), 0.45, 0]], pad(0.2), { wet: 0.2, room: { time: 0.6, tone: 700 } }),
  "dial-5": () => play(1.9, [[0, N(50), 0.6, 0], [0, N(62), 0.7, -0.3], [0.16, N(66), 0.7, -0.1], [0.32, N(69), 0.8, 0.1], [0.48, N(74), 0.9, 0.3]], (f) => string(f, { ring: 0.9, bright: 0.4, attack: 0.006 }), { wet: 0.45, room: wide }),

  // someone calls you
  "ring-2": () => {
    const S = 60 / 128 / 4;
    const hook = [[0, 74], [1.5, 81], [4, 76], [8, 74], [9.5, 81], [12, 83], [14, 81]].map(([s, n]) => [s * S, N(n), 0.8, 0]);
    const bus = play(2.15, echo(hook, 3 * S, 2, 0.35), nova(0.2), { wet: 0.35, room: wide });
    for (const [note, g] of [[50, 0.1], [57, 0.09], [62, 0.08]]) for (const s of [-1, 1]) {
      const v = lowpass(saw(N(note) * (1 + s * 0.006)), (t) => 420 + 1500 * Math.exp(-((t % (8 * S)) * 4)), 0.9);
      bus.add(0, 2.1, (t) => v(t) * Math.min(1, (t % (4 * S)) / 0.1) * clamp((2.1 - t) / 0.25, 0, 1), s * 0.7, g);
    }
    for (let i = 0; i < 4; i++) { let p = 0; bus.add(i * 4 * S, 0.3, (t) => Math.sin((p += (TAU * (45 + 110 * Math.exp(-t * 34))) / SR)) * env(t, 0.002, 0.3), 0, 0.5); }
    return bus;
  },
  // the bell of an old telephone: a clapper between two shells, twice
  "ring-3": () => {
    const hits = [];
    for (const at of [0, 0.62]) for (let i = 0; i < 11; i++) hits.push([at + i * 0.04, i % 2 ? 1480 : 1245, 0.7 + 0.3 * Math.min(1, i / 4), i % 2 ? 0.2 : -0.2]);
    return play(2.0, hits, (f) => glass(f, { ring: 0.2, bright: 1 }), { wet: 0.2, room: small });
  },
  "ring-4": () => play(2.15, [[0, 45], [0.3, 45], [0.45, 50], [0.75, 48], [1.05, 45], [1.35, 38]].map(([t, n], i) => [t, N(n), i % 2 ? 0.8 : 1, i % 2 ? 0.15 : -0.15]), pad(0.2), { wet: 0.2, room: { time: 0.5, tone: 900 } }),
  "ring-5": () => {
    const tune = [[0, 81, 0.9], [0.2, 78, 0.7], [0.4, 74, 0.7], [0.6, 78, 0.8], [0.8, 83, 1], [1.2, 81, 0.8], [1.4, 76, 0.7]].map(([t, n, g], i) => [t, N(n), g, i % 2 ? 0.25 : -0.25]);
    const bus = play(2.15, tune, bell(0.55), { wet: 0.4, room: wide });
    bus.mix(play(2.15, [[0, 50], [0.2, 57], [0.4, 62], [0.8, 43], [1.0, 50], [1.2, 59], [1.4, 45], [1.6, 52]].map(([t, n]) => [t, N(n), 0.4, 0]), (f) => string(f, { ring: 1, bright: 0.35 }), { wet: 0.3, room: wide }));
    return bus;
  },
});

const loud = { ring: -16, dial: -23, message: -17, join: -18, leave: -19 };
const outDir = process.argv[2] ?? "assets/sounds/ui";
mkdirSync(outDir, { recursive: true });
for (const [name, make] of Object.entries(sounds)) {
  const bus = make();
  master(bus, { fade: /^(ring|dial)/.test(name) ? 0.15 : 0.01, peakDb: level(bus, loud[name.split("-")[0]] ?? -18, -5) });
  report(name, bus);
  writeFileSync(join(outDir, `${name}.wav`), wav(bus));
}
