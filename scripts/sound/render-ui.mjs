// SAMPLES=dir node scripts/sound/render-ui.mjs [outDir]   (default assets/sounds/ui)
// Played, not calculated: felt piano, Rhodes, nylon guitar and a knock on wood. All in F, the key of the film,
// and all made of its five closing notes F A C G F, so every sound of SUBNET belongs to the same family.
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { Bus, SR, hall, level, master, wav, report } from "./dsp.mjs";
import { note, hit } from "./sampler.mjs";

const [F2, C3, F3, A3, C4, F4, G4, A4, C5, F5, G5, A5, C6] = [41, 48, 53, 57, 60, 65, 67, 69, 72, 77, 79, 81, 84];

/** `play` gets a close and a far microphone; the far one hears the room. */
function take(length, wet, room, play) {
  const dry = new Bus(length), send = new Bus(length);
  play(dry, send);
  send.mix(dry, wet);
  dry.mix(hall(send, room));
  return dry;
}
const close = { time: 0.45, tone: 7000, pre: 0.008 }, wide = { time: 1.4, tone: 7000, pre: 0.018 };
/** The voice of SUBNET: a soft Rhodes with felt piano around it. `ring` is how long it may sound. */
const key = (bus, at, n, gain, ring, pan = 0) => {
  note(bus, "rhodes", at, ring, n, gain * 0.55, { r: 0.16, pan, dark: 7500 });
  note(bus, "piano", at + 0.004, ring, n, gain * 0.5, { r: 0.2, pan: pan * 0.6, dark: 6500, a: 0.002 });
};
const knock = (bus, at, gain, rate = 1) => hit(bus, "Percussion/FPC Wood Hit 2.wav", at, gain, { rate, dark: 5200, len: 0.05, r: 0.05 });
const pluck = (bus, at, n, gain, ring, pan = 0) => note(bus, "guitar", at, ring, n, gain, { r: 0.25, pan, dark: 9000 });

const sounds = {
  // microphone: one short key with a knock, low for off, high for on
  mute: () => take(0.34, 0.12, close, (b) => { knock(b, 0, 0.5, 0.8); key(b, 0.004, F3, 0.9, 0.09); }),
  unmute: () => take(0.34, 0.12, close, (b) => { knock(b, 0, 0.45, 1.1); key(b, 0.004, C4, 0.9, 0.09); }),
  // all sound off and on: the same with a second step
  deafen: () => take(0.46, 0.14, close, (b) => { knock(b, 0, 0.4, 0.9); key(b, 0.004, C4, 0.75, 0.07, 0.15); key(b, 0.1, F3, 0.95, 0.11, -0.15); }),
  undeafen: () => take(0.46, 0.14, close, (b) => { knock(b, 0, 0.4, 1); key(b, 0.004, F3, 0.75, 0.07, -0.15); key(b, 0.1, C4, 0.95, 0.11, 0.15); }),
  // someone comes and goes: two plucked strings, up and down
  join: () => take(0.8, 0.22, close, (b) => { pluck(b, 0, F4, 0.6, 0.3, -0.25); pluck(b, 0.105, C5, 0.75, 0.4, 0.25); key(b, 0.105, F3, 0.3, 0.25); }),
  leave: () => take(0.8, 0.22, close, (b) => { pluck(b, 0, C5, 0.55, 0.25, 0.25); pluck(b, 0.105, F4, 0.7, 0.4, -0.25); key(b, 0.105, C3, 0.35, 0.25); }),
  // a message: C and F, soft and warm, the second one rings on for a moment
  message: () => take(0.95, 0.2, close, (b) => { knock(b, 0, 0.22, 1.3); key(b, 0, C5, 0.7, 0.13, -0.12); key(b, 0.095, F5, 1, 0.34, 0.12); pluck(b, 0.095, F4, 0.22, 0.35); }),
  // a call comes in: the closing tune of the film on guitar and keys, over a warm bass
  ring: () => take(2.7, 0.35, wide, (b) => {
    [[0, F4], [0.2, A4], [0.4, C5], [0.6, G5], [1.0, F5], [1.4, C5], [1.6, A4]].forEach(([t, n], i) => { pluck(b, t, n, 0.62, 0.7, i % 2 ? 0.3 : -0.3); key(b, t, n, 0.6, 0.5, i % 2 ? 0.15 : -0.15); });
    [[0, F2], [1.0, C3]].forEach(([t, n]) => note(b, "upright", t, 0.8, n, 0.5, { r: 0.3 }));
    [[0, A3], [0, C4], [1.0, A3], [1.0, F4]].forEach(([t, n]) => pluck(b, t + 0.012, n, 0.22, 0.7));
  }),
  // you are calling: two soft chords that wait for an answer
  dial: () => take(2.4, 0.4, wide, (b) => { [F3, C4].forEach((n) => key(b, 0, n, 0.5, 0.45, -0.1)); [A3, F4].forEach((n) => key(b, 0.42, n, 0.55, 0.7, 0.1)); }),
};
// other ideas for the message, only made on request: node render-ui.mjs dir ideas
const ideas = {
  message: sounds.message,
  gitarre: () => take(1.1, 0.24, close, (b) => { pluck(b, 0, A4, 0.6, 0.2, -0.2); pluck(b, 0.08, C5, 0.65, 0.2, 0.1); pluck(b, 0.16, F5, 0.8, 0.5, 0.2); }),
  tief: () => take(0.7, 0.12, close, (b) => { knock(b, 0, 0.6, 0.9); key(b, 0, F4, 1, 0.1); knock(b, 0.09, 0.3, 1.2); key(b, 0.09, C5, 0.8, 0.2); }),
};

const loud = { ring: -16, dial: -23, message: -17, join: -18, leave: -19 };
const outDir = process.argv[2] ?? "assets/sounds/ui";
mkdirSync(outDir, { recursive: true });
for (const [name, make] of Object.entries(process.argv[3] === "ideas" ? ideas : sounds)) {
  const bus = make();
  master(bus, { fade: name === "ring" || name === "dial" ? 0.25 : 0.06, peakDb: level(bus, loud[name] ?? -18, -4) });
  report(name, bus);
  writeFileSync(join(outDir, `${name}.wav`), wav(bus));
}
