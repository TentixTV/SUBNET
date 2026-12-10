/** Shared DSP building blocks for SUBNET's rendered sounds. */
export const SR = 48000;
export const LENGTH = 4.6;

// ---------------------------------------------------------------- helpers

export const TAU = Math.PI * 2;
export const midi = (n) => 440 * Math.pow(2, (n - 69) / 12);
export const cents = (c) => Math.pow(2, c / 1200);
export const clamp = (x, a, b) => Math.min(b, Math.max(a, x));
export const easeInOut = (x) => (x < 0.5 ? 4 * x * x * x : 1 - Math.pow(-2 * x + 2, 3) / 2);

/** Deterministic noise so renders are reproducible. */
export function rng(seed) {
  let s = seed >>> 0;
  return () => ((s = (s * 1664525 + 1013904223) >>> 0) / 4294967296) * 2 - 1;
}

export class Bus {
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
export function env(t, attack, decay, hold = 0) {
  if (t < 0) return 0;
  if (t < attack) return Math.sin((t / attack) * (Math.PI / 2));
  const d = t - attack - hold;
  if (d < 0) return 1;
  return Math.exp((-d * 6.9) / decay); // -60 dB after `decay` seconds
}

let phaseSeed = 7;

/** Band-limited sawtooth via PolyBLEP (start phases are seeded, renders are reproducible). */
export function saw(freqAt) {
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
export function lowpass(source, cutoffAt, q = 0.7) {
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
export function bandpass(source, freqAt, q = 1) {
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
export function fmBell(freq, { ratio = 3.5, index = 2.2, indexDecay = 0.6, decay = 2.4, attack = 0.004 } = {}) {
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
export function reverb(bus, { room = 0.86, damp = 0.35, wet = 1 } = {}) {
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

// ---------------------------------------------------------------- master + write

export function master(bus, { fade = 0.4, peakDb = -2 } = {}) {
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
  const g = Math.pow(10, peakDb / 20) / (peak || 1);
  const fadeN = Math.floor(fade * SR);
  for (let i = 0; i < bus.n; i++) {
    const f = i > bus.n - fadeN ? (bus.n - i) / fadeN : 1;
    bus.L[i] = Math.tanh(bus.L[i] * g * 1.05) * f;
    bus.R[i] = Math.tanh(bus.R[i] * g * 1.05) * f;
  }
  return bus;
}

export function wav(bus) {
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

export function report(name, bus) {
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

