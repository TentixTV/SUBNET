// node scripts/sound/render-ui.mjs [outDir]   (default assets/sounds/ui)
// One family: small wooden bars with a touch of glass in a real room, all in A major like the startup.
// Up means on, down means off. Everything you hear during a call is short and stays below the voices.
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { Bus, clamp, midi, wood, glass, string, lowpass, hall, level, master, wav, report } from "./dsp.mjs";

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

const sounds = {
  // microphone: two quick taps, a fourth apart
  mute: () => play(0.6, [[0, A4, 0.8, 0.06], [0.07, E4, 1, -0.06]], tap(0.09, 0.08), { wet: 0.22, room: small }),
  unmute: () => play(0.6, [[0, E4, 0.75, -0.06], [0.07, A4, 1, 0.06]], tap(0.12, 0.2), { wet: 0.22, room: small }),
  // all sound off and on: three steps while the door to the room closes or opens
  deafen: () => play(0.85, [[0, CS5, 0.75, 0.15], [0.075, A4, 0.85, 0], [0.15, E4, 1, -0.15]], tap(0.15), { wet: 0.3, room: small, cut: (t) => 450 + 5000 * Math.exp(-t * 13) }),
  undeafen: () => play(0.95, [[0, E4, 0.7, -0.15], [0.075, A4, 0.85, 0], [0.15, CS5, 1, 0.15]], tap(0.18, 0.22), { wet: 0.3, room: small, cut: (t) => 600 + 7000 * clamp(t / 0.22, 0, 1) ** 2 }),
  // someone is there: an open chord that stays in the room for a moment
  join: () => play(1.5, [[0, A3, 0.5, 0], [0, E4, 0.7, -0.2], [0.085, A4, 0.85, 0.05], [0.17, E5, 1, 0.22]], tap(0.26, 0.22), { wet: 0.42, room: wide }),
  leave: () => play(1.3, [[0, E5, 0.65, 0.22], [0.085, A4, 0.8, 0.05], [0.17, E4, 0.95, -0.2], [0.17, A3, 0.5, 0]], tap(0.2, 0.08), { wet: 0.36, room: { ...wide, tone: 3800 } }),
  // a message: one clear drop of glass and its answer
  message: () => {
    const bus = play(1.3, [[0, A5, 0.7, -0.12], [0.085, E6, 0.8, 0.14]], (f) => glass(f, { ring: 0.24, bright: 0.45 }), { wet: 0.42, room: { ...wide, time: 0.9 } });
    bus.mix(play(1.3, [[0, A4, 0.5, 0]], (f) => wood(f, { ring: 0.1 }), { wet: 0.2, room: small }));
    return bus;
  },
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

const loud = { ring: -16, dial: -23, message: -19, join: -20, leave: -21 };
const outDir = process.argv[2] ?? "assets/sounds/ui";
mkdirSync(outDir, { recursive: true });
for (const [name, make] of Object.entries(sounds)) {
  const bus = make();
  master(bus, { fade: 0.15, peakDb: level(bus, loud[name] ?? -20, -5) });
  report(name, bus);
  writeFileSync(join(outDir, `${name}.wav`), wav(bus));
}
