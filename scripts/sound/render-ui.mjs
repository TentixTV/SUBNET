// node scripts/sound/render-ui.mjs [outDir]   (default assets/sounds/ui)
// The clicks and the message are low, short and stop dead: a tight thump that bends up for on and down
// for off. Only a call rings: small wooden bars with a touch of glass, in A major like the startup.
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { Bus, SR, TAU, clamp, midi, wood, glass, string, lowpass, hall, level, master, wav, report } from "./dsp.mjs";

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

const loud = { ring: -16, dial: -23, message: -17, join: -18, leave: -19 };
const outDir = process.argv[2] ?? "assets/sounds/ui";
mkdirSync(outDir, { recursive: true });
for (const [name, make] of Object.entries(sounds)) {
  const bus = make();
  master(bus, { fade: name === "ring" || name === "dial" ? 0.15 : 0.01, peakDb: level(bus, loud[name] ?? -18, -5) });
  report(name, bus);
  writeFileSync(join(outDir, `${name}.wav`), wav(bus));
}
