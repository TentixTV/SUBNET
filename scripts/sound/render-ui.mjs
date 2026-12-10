// node scripts/sound/render-ui.mjs [outDir]   (default assets/sounds/ui)
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { Bus, SR, TAU, lowpass, reverb, master, wav, report } from "./dsp.mjs";

/** A soft, round tone: mostly sine, a touch of warmth, gentle onset, no click. */
function soft(freq, { decay = 0.14, attack = 0.007, warmth = 0.12 } = {}) {
  let p1 = 0, p2 = 0, p3 = 0;
  return (t) => {
    p1 += (TAU * freq) / SR;
    p2 += (TAU * freq * 2) / SR;
    p3 += (TAU * freq * 3) / SR;
    const on = t < attack ? 0.5 - 0.5 * Math.cos((Math.PI * t) / attack) : 1;
    const v = Math.sin(p1) + warmth * Math.sin(p2) * Math.exp(-t / (decay * 0.5)) + 0.025 * Math.sin(p3) * Math.exp(-t / (decay * 0.3));
    return v * on * Math.exp(-t / decay);
  };
}

/** A short run of soft tones, slightly muffled, with a small room. */
function run(freqs, { gap = 0.06, decay = 0.13, last = 0.26, cutoff = 2600, room = 0.25, wet = 0.14, length = 0.75, gain = 0.3 } = {}) {
  const bus = new Bus(length);
  const send = new Bus(length);
  freqs.forEach((f, i) => {
    const at = i * gap;
    const end = i === freqs.length - 1;
    const v = lowpass(soft(f, { decay: end ? last : decay }), () => cutoff, 0.7);
    const g = gain * (end ? 1 : 0.85);
    const pan = (i - (freqs.length - 1) / 2) * 0.06;
    bus.add(at, length - at, v, pan, g);
    send.add(at, length - at, v, pan, g * wet);
  });
  bus.mix(reverb(send, { room, damp: 0.7 }), 1);
  return bus;
}

const A3 = 220, D4 = 293.66, Fs4 = 369.99, A4 = 440, Cs5 = 554.37, E5 = 659.25, G4 = 392, D5 = 587.33;

const sounds = {
  message: () => run([G4, D5], { gap: 0.11, decay: 0.16, last: 0.32, cutoff: 2000, room: 0.35, wet: 0.2, length: 0.9 }),
  mute: () => run([E5, Cs5, A4]),
  unmute: () => run([A4, Cs5, E5]),
  deafen: () => run([Fs4, D4, A3], { cutoff: 1800 }),
  undeafen: () => run([A3, D4, Fs4], { cutoff: 1800 }),
};

const outDir = process.argv[2] ?? "assets/sounds/ui";
mkdirSync(outDir, { recursive: true });
for (const [name, make] of Object.entries(sounds)) {
  const bus = master(make(), { fade: 0.12, peakDb: name === "message" ? -13 : -10 });
  report(name, bus);
  writeFileSync(join(outDir, `${name}.wav`), wav(bus));
}
