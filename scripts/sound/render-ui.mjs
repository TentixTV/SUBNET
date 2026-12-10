/**
 * SUBNET interface sounds, from the same "glass" family as the startup sound.
 * Mute and unmute use the same two notes, mirrored, so they are told apart but
 * clearly belong together; the same goes for deafen / undeafen.
 *
 * Usage: node scripts/sound/render-ui.mjs [outDir]   (default assets/sounds/ui)
 */
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { Bus, fmBell, lowpass, midi, reverb, master, wav, report } from "./dsp.mjs";

/** A short sequence of glass notes with a little room. */
function notes(seq, { length = 1.0, room = 0.7, wet = 0.5, muffle = null, ratio = 2.0 } = {}) {
  const dry = new Bus(length);
  const send = new Bus(length);
  for (const { note, at, gain = 0.2, pan = 0, decay = 0.5 } of seq) {
    let v = fmBell(midi(note), { ratio, index: 0.9, indexDecay: 0.06, decay, attack: 0.003 });
    if (muffle) v = lowpass(v, () => muffle, 0.7);
    dry.add(at, decay + 0.1, v, pan, gain);
    send.add(at, decay + 0.1, v, pan, gain * wet);
  }
  dry.mix(reverb(send, { room, damp: 0.35 }), 1);
  return dry;
}

const sounds = {
  // Incoming message: light, friendly, two notes up.
  message: () =>
    notes(
      [
        { note: 88, at: 0.0, gain: 0.18, pan: -0.15, decay: 0.45 },
        { note: 95, at: 0.085, gain: 0.16, pan: 0.15, decay: 0.6 },
      ],
      { length: 0.9 },
    ),
  // Mic off: two notes stepping down.
  mute: () =>
    notes(
      [
        { note: 81, at: 0.0, gain: 0.2, decay: 0.28 },
        { note: 76, at: 0.075, gain: 0.2, decay: 0.38 },
      ],
      { length: 0.6, wet: 0.3, room: 0.5 },
    ),
  // Mic on: the same two notes stepping up.
  unmute: () =>
    notes(
      [
        { note: 76, at: 0.0, gain: 0.2, decay: 0.28 },
        { note: 81, at: 0.075, gain: 0.2, decay: 0.38 },
      ],
      { length: 0.6, wet: 0.3, room: 0.5 },
    ),
  // Sound off: lower, muffled, three notes down.
  deafen: () =>
    notes(
      [
        { note: 74, at: 0.0, gain: 0.2, decay: 0.3 },
        { note: 69, at: 0.07, gain: 0.2, decay: 0.3 },
        { note: 62, at: 0.14, gain: 0.22, decay: 0.45 },
      ],
      { length: 0.75, wet: 0.25, room: 0.5, muffle: 2400 },
    ),
  // Sound on: the same three notes up, opening up again.
  undeafen: () =>
    notes(
      [
        { note: 62, at: 0.0, gain: 0.2, decay: 0.3 },
        { note: 69, at: 0.07, gain: 0.2, decay: 0.3 },
        { note: 74, at: 0.14, gain: 0.22, decay: 0.45 },
      ],
      { length: 0.75, wet: 0.35, room: 0.55 },
    ),
};

const outDir = process.argv[2] ?? "assets/sounds/ui";
mkdirSync(outDir, { recursive: true });
for (const [name, make] of Object.entries(sounds)) {
  const bus = master(make(), { fade: 0.12, peakDb: -6 });
  report(name, bus);
  writeFileSync(join(outDir, `${name}.wav`), wav(bus));
}
