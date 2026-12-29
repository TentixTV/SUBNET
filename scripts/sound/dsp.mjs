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

/**
 * A struck or plucked body as the sum of its own vibrations. Each mode is [ratio, loudness, ring time in seconds].
 * Two copies a few cents apart beat slowly against each other, which makes it sound alive.
 */
function body(freq, modes, { attack = 0.002, spread = 2.2 } = {}) {
  const parts = modes
    .filter(([r]) => freq * r < 16000)
    .flatMap(([r, a, d], i) => [-1, 1].map((s) => ({ w: TAU * freq * r * cents(s * spread * (1 + i * 0.3)), a: a / 2, d, p: i * 1.7 + s })));
  return (t) => {
    let v = 0;
    for (const m of parts) v += Math.sin(m.w * t + m.p * 0.4) * m.a * Math.exp(-t / m.d);
    return v * (t < attack ? 0.5 - 0.5 * Math.cos((Math.PI * t) / attack) : 1);
  };
}

/** A soft wooden bar (marimba): round, with a short knock of the mallet. */
export function wood(freq, { ring = 0.32, hard = 0.5 } = {}) {
  const bar = body(freq, [[1, 1, ring], [3.98, 0.2 * hard, ring * 0.3], [9.4, 0.07 * hard, ring * 0.1]]);
  const felt = lowpass(rng(Math.round(freq * 7)), () => 500 + freq * 2.2, 0.7);
  return (t) => bar(t) + felt(t) * 0.22 * hard * Math.exp(-t / 0.006) * Math.min(1, t / 0.001);
}

/** A small glass bell (celesta): clear, never sharp. */
export const glass = (freq, { ring = 0.9, bright = 0.6 } = {}) =>
  body(freq, [[1, 1, ring], [2.002, 0.3 * bright, ring * 0.62], [3.01, 0.14 * bright, ring * 0.4], [4.17, 0.08 * bright, ring * 0.22], [6.8, 0.03 * bright, ring * 0.1]], { attack: 0.003 });

/** A digital bell: one sine bends another; it starts bright and turns round within a moment. */
export function chip(freq, { ratio = 3.5, bite = 3, ring = 0.5, slide = 0 } = {}) {
  let p = 0;
  let m = 0;
  return (t) => {
    const f = freq * cents(slide * Math.exp(-t / 0.012));
    p += (TAU * f) / SR;
    m += (TAU * f * ratio) / SR;
    return Math.sin(p + Math.sin(m) * bite * Math.exp(-t / 0.07)) * Math.min(1, t / 0.0015) * Math.exp(-t / ring);
  };
}

/** A plucked or softly struck string (harp, felt piano). */
export function string(freq, { ring = 1.6, bright = 0.5, attack = 0.003 } = {}) {
  const modes = [];
  for (let n = 1; n <= 12; n++) modes.push([n * Math.sqrt(1 + 0.00035 * n * n), n ** -1.1 * Math.exp(-(n - 1) * (0.75 - 0.55 * bright)), ring / n ** 0.75]);
  return body(freq, modes, { attack, spread: 1.4 });
}

// ---------------------------------------------------------------- room

function fft(re, im, back) {
  const n = re.length;
  for (let i = 1, j = 0; i < n; i++) {
    let bit = n >> 1;
    for (; j & bit; bit >>= 1) j ^= bit;
    j ^= bit;
    if (i < j) {
      [re[i], re[j]] = [re[j], re[i]];
      [im[i], im[j]] = [im[j], im[i]];
    }
  }
  for (let len = 2; len <= n; len <<= 1) {
    const step = ((back ? TAU : -TAU) / len);
    const half = len >> 1;
    for (let k = 0; k < half; k++) {
      const c = Math.cos(step * k);
      const s = Math.sin(step * k);
      for (let i = k; i < n; i += len) {
        const j = i + half;
        const a = re[j] * c - im[j] * s;
        const b = re[j] * s + im[j] * c;
        re[j] = re[i] - a;
        im[j] = im[i] - b;
        re[i] += a;
        im[i] += b;
      }
    }
  }
}

/**
 * The sound in a real room: folded with an echo that fades evenly, gets darker as it fades and
 * is different on both sides. `time` is how long it takes to die away, `tone` the cutoff at its start.
 */
export function hall(bus, { time = 1.2, tone = 6000, pre = 0.012, seed = 5 } = {}) {
  const len = Math.ceil((time + pre) * SR);
  let n = 1;
  while (n < bus.n + len) n <<= 1;
  const out = new Bus(bus.n / SR);
  [[bus.L, out.L, seed], [bus.R, out.R, seed + 101]].forEach(([dry, wet, s]) => {
    const noise = rng(s * 7919);
    const re = new Float64Array(n);
    const im = new Float64Array(n);
    let low = 0;
    let energy = 0;
    for (let i = Math.round(pre * SR); i < len; i++) {
      const t = i / SR - pre;
      const a = 1 - Math.exp((-TAU * tone * Math.exp((-1.8 * t) / time)) / SR);
      low += a * (noise() - low);
      re[i] = low * Math.exp((-6.9 * t) / time) * Math.min(1, t / 0.008);
      energy += re[i] ** 2;
    }
    const g = 1 / Math.sqrt(energy);
    for (let i = 0; i < len; i++) re[i] *= g;
    const xr = new Float64Array(n);
    const xi = new Float64Array(n);
    xr.set(dry);
    fft(re, im);
    fft(xr, xi);
    for (let i = 0; i < n; i++) {
      const r = re[i] * xr[i] - im[i] * xi[i];
      xi[i] = re[i] * xi[i] + im[i] * xr[i];
      xr[i] = r;
    }
    fft(xr, xi, true);
    for (let i = 0; i < bus.n; i++) wet[i] = xr[i] / n;
  });
  return out;
}

/** Brings sounds to the same loudness: the loudest 60 ms get `db`, without going over the peak. */
export function level(bus, db, peakDb = -3) {
  const win = Math.round(0.06 * SR);
  let loud = 0;
  let peak = 0;
  for (let i = 0; i < bus.n; i += win >> 1) {
    let s = 0;
    for (let j = i; j < Math.min(i + win, bus.n); j++) {
      s += bus.L[j] ** 2 + bus.R[j] ** 2;
      peak = Math.max(peak, Math.abs(bus.L[j]), Math.abs(bus.R[j]));
    }
    loud = Math.max(loud, Math.sqrt(s / (2 * win)));
  }
  const g = Math.min(10 ** (db / 20) / loud, 10 ** (peakDb / 20) / peak);
  return 20 * Math.log10(peak * g);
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

