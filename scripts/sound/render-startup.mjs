/**
 * SUBNET startup sound renderer.
 *
 * Renders the startup sound variants offline into WAV files, timed to the
 * orbit intro (see src/components/OrbitIntro.css):
 *   0.25s mark appears · 0.75s–2.1s satellite orbit · 2.1s satellite bursts
 *   into sparks · 2.75s intro fades. Keep in sync with src/components/introTimeline.ts.
 *
 * Usage: node scripts/sound/render-startup.mjs [outDir]
 * Output: startup-air.wav (default), startup-bloom.wav, startup-glass.wav, startup-deep.wav
 */
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const SR = 48000;
const LENGTH = 4.6; // seconds
const ORBIT_START = 0.75;
const ORBIT_DUR = 1.35; // satellite completes the orbit and bursts at ARRIVAL
const ARRIVAL = 2.1;

// ---------------------------------------------------------------- helpers

const TAU = Math.PI * 2;
const midi = (n) => 440 * Math.pow(2, (n - 69) / 12);
const cents = (c) => Math.pow(2, c / 1200);
const clamp = (x, a, b) => Math.min(b, Math.max(a, x));
const easeInOut = (x) => (x < 0.5 ? 4 * x * x * x : 1 - Math.pow(-2 * x + 2, 3) / 2);

/** Deterministic noise so renders are reproducible. */
function rng(seed) {
  let s = seed >>> 0;
  return () => ((s = (s * 1664525 + 1013904223) >>> 0) / 4294967296) * 2 - 1;
}

class Bus {
  constructor(seconds = LENGTH) {
    this.n = Math.ceil(seconds * SR);
    this.L = new Float32Array(this.n);
    this.R = new Float32Array(this.n);
  }
  /** Adds a mono source with equal-power pan (-1..1, may be a function of time). */
  add(start, dur, sample, pan = 0, gain = 1) {
    const i0 = Math.max(0, Math.floor(start * SR));
    const i1 = Math.min(this.n, Math.floor((start + dur) * SR));
    for (let i = i0; i < i1; i++) {
      const t = i / SR - start;
      const v = sample(t) * gain;
      const p = typeof pan === "function" ? pan(t) : pan;
      const a = ((clamp(p, -1, 1) + 1) * Math.PI) / 4;
      this.L[i] += v * Math.cos(a);
      this.R[i] += v * Math.sin(a);
    }
  }
  mix(other, gain = 1) {
    for (let i = 0; i < this.n; i++) {
      this.L[i] += other.L[i] * gain;
      this.R[i] += other.R[i] * gain;
    }
  }
}

/** Attack / hold / exponential decay envelope. */
function env(t, attack, decay, hold = 0) {
  if (t < 0) return 0;
  if (t < attack) return Math.sin((t / attack) * (Math.PI / 2));
  const d = t - attack - hold;
  if (d < 0) return 1;
  return Math.exp((-d * 6.9) / decay); // -60 dB after `decay` seconds
}

let phaseSeed = 7;

/** Band-limited sawtooth via PolyBLEP (start phases are seeded, renders are reproducible). */
function saw(freqAt) {
  let phase = (phaseSeed = (phaseSeed * 9301 + 49297) % 233280) / 233280;
  return (t) => {
    const f = typeof freqAt === "function" ? freqAt(t) : freqAt;
    const dt = f / SR;
    phase += dt;
    if (phase >= 1) phase -= 1;
    let v = 2 * phase - 1;
    if (phase < dt) {
      const x = phase / dt;
      v -= x + x - x * x - 1;
    } else if (phase > 1 - dt) {
      const x = (phase - 1) / dt;
      v -= x * x + x + x + 1;
    }
    return v;
  };
}

/** Zero-delay-feedback state-variable lowpass with time-varying cutoff. */
function lowpass(source, cutoffAt, q = 0.7) {
  let ic1 = 0;
  let ic2 = 0;
  return (t) => {
    const x = source(t);
    const g = Math.tan((Math.PI * clamp(cutoffAt(t), 20, SR * 0.45)) / SR);
    const k = 1 / q;
    const a1 = 1 / (1 + g * (g + k));
    const a2 = g * a1;
    const a3 = g * a2;
    const v3 = x - ic2;
    const v1 = a1 * ic1 + a2 * v3;
    const v2 = ic2 + a2 * ic1 + a3 * v3;
    ic1 = 2 * v1 - ic1;
    ic2 = 2 * v2 - ic2;
    return v2;
  };
}

/** Zero-delay-feedback state-variable bandpass (unity gain at centre). */
function bandpass(source, freqAt, q = 1) {
  let ic1 = 0;
  let ic2 = 0;
  return (t) => {
    const x = source(t);
    const g = Math.tan((Math.PI * clamp(freqAt(t), 20, SR * 0.45)) / SR);
    const k = 1 / q;
    const a1 = 1 / (1 + g * (g + k));
    const a2 = g * a1;
    const a3 = g * a2;
    const v3 = x - ic2;
    const v1 = a1 * ic1 + a2 * v3;
    const v2 = ic2 + a2 * ic1 + a3 * v3;
    ic1 = 2 * v1 - ic1;
    ic2 = 2 * v2 - ic2;
    return v1 * k;
  };
}

/** FM bell / glass voice: clean attack, inharmonic shimmer that settles. */
function fmBell(freq, { ratio = 3.5, index = 2.2, indexDecay = 0.6, decay = 2.4, attack = 0.004 } = {}) {
  let pc = 0;
  let pm = 0;
  return (t) => {
    const I = index * Math.exp(-t / indexDecay);
    pm += (freq * ratio) / SR;
    pc += freq / SR;
    const m = Math.sin(TAU * pm) * I;
    const body = Math.sin(TAU * pc + m);
    const partial = Math.sin(TAU * pc * 2.0 + m * 0.3) * 0.12;
    return (body + partial) * env(t, attack, decay);
  };
}

/** Freeverb-style stereo reverb. */
function reverb(bus, { room = 0.86, damp = 0.35, wet = 1 } = {}) {
  const combs = [1116, 1188, 1277, 1356, 1422, 1491, 1557, 1617];
  const allps = [556, 441, 341, 225];
  const scale = SR / 44100;
  const out = new Bus(bus.n / SR);
  for (const [chIn, chOut, spread] of [
    [bus.L, out.L, 0],
    [bus.R, out.R, 23],
  ]) {
    const cs = combs.map((c) => ({ buf: new Float32Array(Math.round((c + spread) * scale)), i: 0, store: 0 }));
    const as = allps.map((a) => ({ buf: new Float32Array(Math.round((a + spread) * scale)), i: 0 }));
    for (let n = 0; n < bus.n; n++) {
      const x = chIn[n] * 0.015;
      let y = 0;
      for (const c of cs) {
        const o = c.buf[c.i];
        c.store = o * (1 - damp) + c.store * damp;
        c.buf[c.i] = x + c.store * room;
        if (++c.i >= c.buf.length) c.i = 0;
        y += o;
      }
      for (const a of as) {
        const b = a.buf[a.i];
        a.buf[a.i] = y + b * 0.5;
        y = b - y;
        if (++a.i >= a.buf.length) a.i = 0;
      }
      chOut[n] = y * wet * 3; // Freeverb wet scale
    }
  }
  return out;
}

/** Satellite position along the orbit (0..1) and its pan (left, front-right, back left). */
const orbitProgress = (t) => easeInOut(clamp((t - ORBIT_START) / ORBIT_DUR, 0, 1));
const orbitPan = (t) => -Math.cos(orbitProgress(t) * TAU) * 0.7;

// ---------------------------------------------------------------- variants

/** Warm pad that blooms with the orbit, glass notes riding along, a bell when it closes. */
function bloom() {
  const dry = new Bus();
  const send = new Bus();

  // Dmaj9 voicing: warm, open, a little dreamy.
  const chord = [50, 57, 64, 66, 73];
  chord.forEach((note, i) => {
    for (const [det, pan] of [[-7, -0.6], [0, 0], [7, 0.6]]) {
      const osc = saw(midi(note) * cents(det + (i - 2) * 1.5));
      const cutoff = (t) => {
        const abs = t + 0.2;
        if (abs < ARRIVAL) return 260 + 2600 * Math.pow(clamp((abs - 0.2) / (ARRIVAL - 0.2), 0, 1), 2);
        return 2860 - 1900 * clamp((abs - ARRIVAL) / 1.6, 0, 1);
      };
      const src = lowpass(osc, cutoff, 0.9);
      const amp = (t) => {
        const abs = t + 0.2;
        const rise = clamp((abs - 0.2) / 1.5, 0, 1);
        const fall = abs > 2.35 ? Math.exp(-(abs - 2.35) * 2.4) : 1;
        return Math.pow(Math.sin((rise * Math.PI) / 2), 2) * fall;
      };
      const voice = (t) => src(t) * amp(t);
      dry.add(0.2, 4.3, voice, pan * (0.5 + i * 0.1), 0.018);
      send.add(0.2, 4.3, voice, pan, 0.02);
    }
  });

  // Sub: felt more than heard.
  dry.add(0.5, 3.0, (t) => Math.sin(TAU * midi(38) * t) * env(t, 1.2, 1.6, 0.4) * 0.9, 0, 0.11);

  // Glass notes riding the satellite.
  const arp = [81, 85, 88, 90, 93, 90, 88, 85];
  arp.forEach((note, k) => {
    const at = ORBIT_START + ORBIT_DUR * (k / arp.length) * 0.95;
    const v = fmBell(midi(note), { ratio: 3.5, index: 1.4, indexDecay: 0.15, decay: 0.9 });
    const gain = 0.05 + 0.03 * Math.sin((k / (arp.length - 1)) * Math.PI);
    dry.add(at, 1.2, v, orbitPan(at), gain);
    send.add(at, 1.2, v, orbitPan(at), gain * 1.6);
  });

  // Arrival bell: D5, A5, F#6, slightly rolled.
  [[74, 0, 0.16, -0.2], [81, 0.035, 0.12, 0.25], [90, 0.07, 0.06, 0]].forEach(([note, off, g, pan]) => {
    const v = fmBell(midi(note), { ratio: 1.4, index: 2.6, indexDecay: 0.35, decay: 2.6 });
    dry.add(ARRIVAL + off, 2.5, v, pan, g);
    send.add(ARRIVAL + off, 2.5, v, pan, g * 1.4);
  });

  dry.mix(reverb(send, { room: 0.88, damp: 0.3 }), 1);
  return dry;
}

/** Minimal and crisp: a glass arpeggio that climbs around the orbit and lands on a clear chord. */
function glass() {
  const dry = new Bus();
  const send = new Bus();

  const notes = [76, 79, 83, 86, 88, 91, 95, 98, 100, 103];
  notes.forEach((note, k) => {
    const p = k / (notes.length - 1);
    const at = ORBIT_START + ORBIT_DUR * easeInOut(p) * 0.92;
    const v = fmBell(midi(note), { ratio: 2.0, index: 1.1, indexDecay: 0.08, decay: 0.7, attack: 0.002 });
    const g = 0.07 * (0.65 + 0.35 * Math.sin(p * Math.PI));
    dry.add(at, 0.9, v, orbitPan(at), g);
    send.add(at, 0.9, v, orbitPan(at), g * 2.2);
  });

  // Soft sine bed under the orbit so it does not feel empty.
  for (const [note, pan] of [[64, -0.4], [71, 0.4]]) {
    const v = (t) => Math.sin(TAU * midi(note) * t) * env(t, 0.9, 1.4, 0.5);
    dry.add(ORBIT_START, 3, v, pan, 0.035);
    send.add(ORBIT_START, 3, v, pan, 0.05);
  }

  // Sparks: tiny high glass plings scattering right after the burst.
  const scatter = rng(5);
  [100, 103, 98, 107, 105, 102, 110, 104, 108].forEach((note, k) => {
    const at = ARRIVAL + 0.015 + k * 0.032 + Math.abs(scatter()) * 0.02;
    const v = fmBell(midi(note), { ratio: 2.0, index: 0.8, indexDecay: 0.05, decay: 0.35, attack: 0.001 });
    const pan = scatter() * 0.9;
    const g = 0.03 * Math.exp(-k * 0.18);
    dry.add(at, 0.5, v, pan, g);
    send.add(at, 0.5, v, pan, g * 2);
  });

  // Landing: E5 + B5 + E6 bell, rolled up.
  [[76, 0, 0.15, -0.25], [83, 0.05, 0.12, 0.25], [88, 0.1, 0.08, 0]].forEach(([note, off, g, pan]) => {
    const v = fmBell(midi(note), { ratio: 3.01, index: 1.8, indexDecay: 0.25, decay: 2.8 });
    dry.add(ARRIVAL + off, 2.6, v, pan, g);
    send.add(ARRIVAL + off, 2.6, v, pan, g * 1.8);
  });

  dry.mix(reverb(send, { room: 0.9, damp: 0.25 }), 1);
  return dry;
}

/** Cinematic: a deep pulse when the logo appears, a tonal riser along the orbit, a wide chord hit. */
function deep() {
  const dry = new Bus();
  const send = new Bus();
  const noise = rng(42);

  // Pulse when the mark appears: pitched-down sine with a soft click.
  dry.add(0.25, 1.6, (t) => {
    const f = 44 + 60 * Math.exp(-t * 18);
    return Math.sin(TAU * f * t) * env(t, 0.006, 1.1) + noise() * Math.exp(-t * 180) * 0.15;
  }, 0, 0.34);

  // Riser: detuned saws an octave apart, filter opening with the orbit.
  for (const [note, det, pan] of [[45, -9, -0.7], [45, 9, 0.7], [57, 0, 0], [64, 4, -0.3]]) {
    const src = lowpass(saw(midi(note) * cents(det)), (t) => 200 + 3800 * Math.pow(orbitProgress(t + 0.5), 2.2), 1.1);
    const v = (t) => {
      const abs = t + 0.5;
      const rise = clamp((abs - 0.5) / (ARRIVAL - 0.5), 0, 1);
      return src(t) * Math.pow(rise, 1.6) * (abs < ARRIVAL ? 1 : Math.exp(-(abs - ARRIVAL) * 14));
    };
    dry.add(0.5, 2.2, v, pan, 0.03);
    send.add(0.5, 2.2, v, pan, 0.02);
  }

  // Air that travels with the satellite (very low).
  let lp = 0;
  dry.add(ORBIT_START, ORBIT_DUR, (t) => {
    lp += (noise() - lp) * 0.08;
    return lp * Math.sin((t / ORBIT_DUR) * Math.PI);
  }, (t) => orbitPan(t + ORBIT_START), 0.12);

  // Chord hit: A minor add9 spread wide, then a bell on top.
  for (const [note, pan] of [[45, 0], [57, -0.5], [64, 0.5], [71, -0.3], [72, 0.3]]) {
    for (const det of [-6, 6]) {
      const src = lowpass(saw(midi(note) * cents(det)), (t) => 600 + 3000 * Math.exp(-t * 2.5), 0.8);
      const v = (t) => src(t) * env(t, 0.01, 2.2);
      dry.add(ARRIVAL, 2.4, v, pan * (det > 0 ? 1 : -1) * 0.8, 0.02);
      send.add(ARRIVAL, 2.4, v, pan, 0.03);
    }
  }
  const bell = fmBell(midi(81), { ratio: 1.4, index: 2.4, indexDecay: 0.3, decay: 2.4 });
  dry.add(ARRIVAL + 0.02, 2.4, bell, 0.1, 0.1);
  send.add(ARRIVAL + 0.02, 2.4, bell, 0.1, 0.16);

  dry.mix(reverb(send, { room: 0.9, damp: 0.4 }), 1);
  return dry;
}

/** Airy: breath that travels with the satellite, air that sings in a chord, a soft high bell. */
function air() {
  const dry = new Bus();
  const send = new Bus();

  // Breath: noise through a soft bandpass that brightens with the orbit and moves with the satellite.
  const n1 = rng(7);
  const breathRaw = bandpass(n1, (t) => {
    const p = orbitProgress(t + 0.4);
    return 700 + 2600 * Math.sin(p * Math.PI) + 500 * p;
  }, 0.9);
  // Round off the top so it breathes instead of hissing.
  const breath = lowpass(lowpass(breathRaw, () => 4200, 0.6), () => 4200, 0.6);
  dry.add(0.4, 2.6, (t) => {
    const abs = t + 0.4;
    const rise = clamp((abs - 0.4) / 1.3, 0, 1);
    const fall = abs > 1.9 ? Math.exp(-(abs - 1.9) * 3.2) : 1;
    return breath(t) * Math.pow(Math.sin((rise * Math.PI) / 2), 2) * fall;
  }, (t) => orbitPan(t + 0.4), 0.3);

  // Sparkle: very quiet high air on top, wide.
  for (const [seed, pan] of [[11, -0.8], [12, 0.8]]) {
    const hi = bandpass(rng(seed), () => 6000, 0.8);
    const v = (t) => hi(t) * Math.sin(clamp(t / 2.2, 0, 1) * Math.PI);
    dry.add(0.6, 2.2, v, pan, 0.007);
    send.add(0.6, 2.2, v, pan, 0.012);
  }

  // Singing air: noise through narrow resonances tuned to Emaj9 (E5 B5 D#6 F#6 G#6).
  [[76, -0.6], [83, 0.5], [87, -0.2], [90, 0.7], [92, -0.8]].forEach(([note, pan], i) => {
    const f = midi(note);
    const tone = bandpass(rng(100 + i), (t) => f * (1 + 0.002 * Math.sin(TAU * (0.7 + i * 0.13) * t)), 45);
    const v = (t) => {
      const abs = t + 0.6;
      const rise = clamp((abs - 0.6 - i * 0.12) / 1.4, 0, 1);
      const fall = abs > ARRIVAL + 0.2 ? Math.exp(-(abs - ARRIVAL - 0.2) * 1.6) : 1;
      return tone(t) * Math.pow(Math.sin((rise * Math.PI) / 2), 2) * fall;
    };
    dry.add(0.6, 3.8, v, pan, 0.32);
    send.add(0.6, 3.8, v, pan, 0.3);
  });

  // Soft breath-bell at the arrival: slow-ish attack (no pluck), long airy tail.
  [[88, 0, 0.055, -0.3], [95, 0.06, 0.04, 0.35], [100, 0.12, 0.018, 0]].forEach(([note, off, g, pan]) => {
    const v = fmBell(midi(note), { ratio: 2.0, index: 0.5, indexDecay: 0.5, decay: 2.4, attack: 0.05 });
    dry.add(ARRIVAL + off, 2.5, v, pan, g);
    send.add(ARRIVAL + off, 2.5, v, pan, g * 2.4);
  });

  dry.mix(reverb(send, { room: 0.92, damp: 0.2 }), 1);
  return dry;
}

// ---------------------------------------------------------------- master + write

function master(bus) {
  // Gentle high-pass to remove DC/rumble below ~25 Hz.
  for (const ch of [bus.L, bus.R]) {
    let x1 = 0;
    let y1 = 0;
    const a = Math.exp((-TAU * 25) / SR);
    for (let i = 0; i < bus.n; i++) {
      const y = a * (y1 + ch[i] - x1);
      x1 = ch[i];
      y1 = y;
      ch[i] = y;
    }
  }
  // Normalise to -2 dBFS peak, soft-saturate the very top, fade the tail.
  let peak = 0;
  for (let i = 0; i < bus.n; i++) peak = Math.max(peak, Math.abs(bus.L[i]), Math.abs(bus.R[i]));
  const g = Math.pow(10, -2 / 20) / (peak || 1);
  const fade = Math.floor(0.4 * SR);
  for (let i = 0; i < bus.n; i++) {
    const f = i > bus.n - fade ? (bus.n - i) / fade : 1;
    bus.L[i] = Math.tanh(bus.L[i] * g * 1.05) * f;
    bus.R[i] = Math.tanh(bus.R[i] * g * 1.05) * f;
  }
  return bus;
}

function wav(bus) {
  const data = Buffer.alloc(bus.n * 4);
  for (let i = 0; i < bus.n; i++) {
    data.writeInt16LE(Math.round(clamp(bus.L[i], -1, 1) * 32767), i * 4);
    data.writeInt16LE(Math.round(clamp(bus.R[i], -1, 1) * 32767), i * 4 + 2);
  }
  const h = Buffer.alloc(44);
  h.write("RIFF", 0);
  h.writeUInt32LE(36 + data.length, 4);
  h.write("WAVEfmt ", 8);
  h.writeUInt32LE(16, 16);
  h.writeUInt16LE(1, 20);
  h.writeUInt16LE(2, 22);
  h.writeUInt32LE(SR, 24);
  h.writeUInt32LE(SR * 4, 28);
  h.writeUInt16LE(4, 32);
  h.writeUInt16LE(16, 34);
  h.write("data", 36);
  h.writeUInt32LE(data.length, 40);
  return Buffer.concat([h, data]);
}

function report(name, bus) {
  const win = Math.floor(0.25 * SR);
  const rows = [];
  for (let i = 0; i < bus.n; i += win) {
    let s = 0;
    for (let j = i; j < Math.min(i + win, bus.n); j++) s += bus.L[j] ** 2 + bus.R[j] ** 2;
    const rms = Math.sqrt(s / (2 * win));
    rows.push(rms > 0.0005 ? `${(i / SR).toFixed(2)}:${(20 * Math.log10(rms)).toFixed(0)}dB` : `${(i / SR).toFixed(2)}:-`);
  }
  console.log(name.padEnd(6), rows.join("  "));
}

const outDir = process.argv[2] ?? "assets/sounds";
mkdirSync(outDir, { recursive: true });
for (const [name, fn] of [["air", air], ["bloom", bloom], ["glass", glass], ["deep", deep]]) {
  const bus = master(fn());
  report(name, bus);
  writeFileSync(join(outDir, `startup-${name}.wav`), wav(bus));
}
