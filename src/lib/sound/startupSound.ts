/**
 * Startup sound, synthesised live with the Web Audio API (no audio files,
 * no licensing, ~0 KB). It is timed to the orbit intro:
 *
 *   0.75s  satellite starts its orbit  -> soft airy sweep that travels with it
 *                                         (panned left -> right -> left)
 *   2.10s  orbit closes, wordmark opens -> clean two-note chime with a short tail
 *
 * Keep these offsets in sync with OrbitIntro.css / OrbitIntro.tsx.
 */

const ORBIT_START = 0.75;
const ORBIT_DURATION = 1.5;
const CHIME_AT = 2.1;
const MASTER_VOLUME = 0.42;

export interface StartupSound {
  /** Fades out quickly (used when the intro is skipped). */
  stop: () => void;
}

export function playStartupSound(): StartupSound | null {
  const Ctx = window.AudioContext ?? (window as unknown as { webkitAudioContext?: typeof AudioContext }).webkitAudioContext;
  if (!Ctx) return null;

  let ctx: AudioContext;
  try {
    ctx = new Ctx();
  } catch {
    return null;
  }
  void ctx.resume();
  const t0 = ctx.currentTime + 0.05;

  const master = ctx.createGain();
  master.gain.value = MASTER_VOLUME;

  // Gentle room: a short filtered feedback delay gives the chime some air.
  const delay = ctx.createDelay(1);
  delay.delayTime.value = 0.19;
  const feedback = ctx.createGain();
  feedback.gain.value = 0.28;
  const damp = ctx.createBiquadFilter();
  damp.type = "lowpass";
  damp.frequency.value = 3200;
  delay.connect(damp).connect(feedback).connect(delay);
  const wet = ctx.createGain();
  wet.gain.value = 0.35;
  delay.connect(wet).connect(master);
  master.connect(ctx.destination);

  orbitSweep(ctx, master, t0 + ORBIT_START);
  chime(ctx, master, delay, t0 + CHIME_AT);

  const end = t0 + CHIME_AT + 3;
  const closeTimer = window.setTimeout(() => void ctx.close(), (end - ctx.currentTime) * 1000);

  return {
    stop: () => {
      const now = ctx.currentTime;
      master.gain.cancelScheduledValues(now);
      master.gain.setValueAtTime(master.gain.value, now);
      master.gain.linearRampToValueAtTime(0, now + 0.25);
      window.clearTimeout(closeTimer);
      window.setTimeout(() => void ctx.close(), 400);
    },
  };
}

/** Airy noise sweep plus a quiet tonal glide, moving across the stereo field like the satellite. */
function orbitSweep(ctx: BaseAudioContext, out: AudioNode, start: number) {
  const dur = ORBIT_DURATION;
  const end = start + dur;

  // Pan follows the ellipse: starts left, front-right at the half, back left.
  const panner = ctx.createStereoPanner();
  const steps = 64;
  const curve = new Float32Array(steps);
  for (let i = 0; i < steps; i++) {
    const p = easeInOut(i / (steps - 1));
    curve[i] = -Math.cos(p * Math.PI * 2) * 0.75;
  }
  panner.pan.setValueCurveAtTime(curve, start, dur);
  panner.connect(out);

  // Air: band-passed noise whose brightness rises and falls with the orbit.
  const noise = ctx.createBufferSource();
  noise.buffer = noiseBuffer(ctx, dur + 0.2);
  const band = ctx.createBiquadFilter();
  band.type = "bandpass";
  band.Q.value = 1.4;
  band.frequency.setValueAtTime(700, start);
  band.frequency.exponentialRampToValueAtTime(3800, start + dur * 0.5);
  band.frequency.exponentialRampToValueAtTime(1200, end);
  const air = ctx.createGain();
  air.gain.setValueAtTime(0, start);
  air.gain.linearRampToValueAtTime(0.55, start + dur * 0.45);
  air.gain.linearRampToValueAtTime(0, end);
  noise.connect(band).connect(air).connect(panner);
  noise.start(start);
  noise.stop(end + 0.1);

  // Tone: two slightly detuned sines gliding up, very soft, for a "clean" body.
  for (const detune of [-6, 6]) {
    const osc = ctx.createOscillator();
    osc.type = "sine";
    osc.detune.value = detune;
    osc.frequency.setValueAtTime(330, start);
    osc.frequency.exponentialRampToValueAtTime(660, end);
    const g = ctx.createGain();
    g.gain.setValueAtTime(0, start);
    g.gain.linearRampToValueAtTime(0.06, start + dur * 0.5);
    g.gain.linearRampToValueAtTime(0, end);
    osc.connect(g).connect(panner);
    osc.start(start);
    osc.stop(end + 0.05);
  }
}

/** Clean bell-like chime: E5 then B5, each a sine with a soft overtone. */
function chime(ctx: BaseAudioContext, out: AudioNode, send: AudioNode, at: number) {
  const notes: Array<[number, number, number]> = [
    // [frequency, offset (s), level]
    [659.25, 0, 0.32],
    [987.77, 0.09, 0.24],
    [1318.5, 0.09, 0.07],
  ];
  for (const [freq, offset, level] of notes) {
    const t = at + offset;
    for (const [mult, amount] of [[1, 1], [2.01, 0.18]] as const) {
      const osc = ctx.createOscillator();
      osc.type = "sine";
      osc.frequency.value = freq * mult;
      const g = ctx.createGain();
      g.gain.setValueAtTime(0, t);
      g.gain.linearRampToValueAtTime(level * amount, t + 0.012);
      g.gain.exponentialRampToValueAtTime(0.0001, t + (mult === 1 ? 2.2 : 0.8));
      osc.connect(g);
      g.connect(out);
      g.connect(send);
      osc.start(t);
      osc.stop(t + 2.3);
    }
  }
}

function noiseBuffer(ctx: BaseAudioContext, seconds: number) {
  const length = Math.ceil(ctx.sampleRate * seconds);
  const buffer = ctx.createBuffer(1, length, ctx.sampleRate);
  const data = buffer.getChannelData(0);
  for (let i = 0; i < length; i++) data[i] = Math.random() * 2 - 1;
  return buffer;
}

/** Same curve as the satellite's keySplines (0.65 0 0.35 1), close enough for panning. */
function easeInOut(x: number) {
  return x < 0.5 ? 4 * x * x * x : 1 - Math.pow(-2 * x + 2, 3) / 2;
}

/** Renders the same sound offline (for tests and level checks). */
export function scheduleStartupSound(ctx: BaseAudioContext, out: AudioNode, t0 = 0) {
  orbitSweep(ctx, out, t0 + ORBIT_START);
  chime(ctx, out, out, t0 + CHIME_AT);
}
