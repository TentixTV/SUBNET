/**
 * SUBNET startup sound renderer.
 *
 * Renders the startup sound variants offline into WAV files, timed to the
 * orbit intro (see src/components/OrbitIntro.css):
 *   0.25s mark appears · 0.75s–2.1s satellite orbit · 2.1s satellite bursts
 *   into sparks · 2.75s intro fades. Keep in sync with src/components/introTimeline.ts.
 *
 * Usage: node scripts/sound/render-startup.mjs [outDir]
 * Output: startup-nova.wav (used), startup-comet.wav, startup-air.wav, startup-bloom.wav, startup-glass.wav, startup-deep.wav
 */
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { SR, TAU, midi, cents, clamp, easeInOut, rng, Bus, env, saw, lowpass, bandpass, fmBell, reverb, master, wav, report } from "./dsp.mjs";

const ORBIT_START = 0.75;
const ORBIT_DUR = 1.35; // satellite completes the orbit and bursts at ARRIVAL
const ARRIVAL = 2.1;

/** Satellite position along the orbit (0..1) and its pan (left, front-right, back left). */
// same curve the intro uses: slow start, fast middle, soft landing
const quint = (r) => (r < 0.5 ? 16 * r ** 5 : 1 - (-2 * r + 2) ** 5 / 2);
const orbitProgress = (t) => quint(clamp((t - ORBIT_START) / ORBIT_DUR, 0, 1));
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

/** The star as a comet: it sweeps counterclockwise from the left, fades as it
 *  slips behind the mark, then a clear crystal pling where it disappears. */
function comet() {
  const dry = new Bus();
  const send = new Bus();
  // star angle: from the left (180deg) counterclockwise to behind the mark (-90deg)
  const angle = (t) => Math.PI - orbitProgress(t) * 1.5 * Math.PI;
  const pan = (t) => Math.cos(angle(t)) * 0.85;
  // in front while sin(angle) > 0, behind afterwards: darker and quieter
  const front = (t) => clamp(0.5 + Math.sin(angle(t)) * 2, 0, 1);

  // Whoosh: noise through a moving bandpass, brightest when the star passes in front.
  const whooshRaw = bandpass(rng(21), (t) => {
    const abs = t + ORBIT_START - 0.1;
    const p = orbitProgress(abs);
    return 500 + 2400 * Math.sin(Math.min(1, p * 1.4) * Math.PI) * (0.4 + 0.6 * front(abs));
  }, 1.4);
  const whoosh = lowpass(whooshRaw, (t) => 1800 + 3600 * front(t + ORBIT_START - 0.1), 0.6);
  dry.add(ORBIT_START - 0.1, ORBIT_DUR + 0.4, (t) => {
    const abs = t + ORBIT_START - 0.1;
    const p = orbitProgress(abs);
    const swell = Math.pow(Math.sin(clamp(p * 1.25, 0, 1) * Math.PI * 0.5), 1.5);
    const gone = p > 0.72 ? Math.exp(-(p - 0.72) * 9) : 1;
    return whoosh(t) * swell * gone * (0.45 + 0.55 * front(abs));
  }, (t) => pan(t + ORBIT_START - 0.1), 0.42);

  // Stardust: tiny glass grains trailing the star.
  const dust = rng(33);
  for (let k = 0; k < 16; k++) {
    const at = ORBIT_START + 0.08 + ORBIT_DUR * 0.82 * (k / 16) + Math.abs(dust()) * 0.03;
    const note = [96, 100, 103, 107, 108, 103, 100, 105][k % 8];
    const v = fmBell(midi(note), { ratio: 2.0, index: 0.6, indexDecay: 0.04, decay: 0.28, attack: 0.001 });
    const g = 0.014 * front(at) * (0.6 + 0.4 * Math.sin((k / 15) * Math.PI));
    dry.add(at, 0.4, v, pan(at), g);
    send.add(at, 0.4, v, pan(at), g * 2.5);
  }

  // Bed: a soft open fifth that rises with the flight and stays under the pling.
  for (const [note, p] of [[52, -0.4], [59, 0.4], [64, 0]]) {
    const v = (t) => Math.sin(TAU * midi(note) * t) * Math.pow(clamp(t / 1.3, 0, 1), 2) * (t > 1.6 ? Math.exp(-(t - 1.6) * 1.4) : 1);
    dry.add(0.45, 3.6, v, p, 0.03);
    send.add(0.45, 3.6, v, p, 0.04);
  }

  // Glow: once the star slips behind the mark the light swells like a sun
  // behind a planet, a shimmering chord and bright air that grow into the pling.
  let behindAt = ORBIT_START;
  while (behindAt < ARRIVAL && Math.sin(angle(behindAt)) >= 0) behindAt += 0.005;
  const swellLen = ARRIVAL - behindAt;
  const swell = (t) => Math.pow(clamp(t / swellLen, 0, 1), 2.2) * (t > swellLen ? Math.exp(-(t - swellLen) * 5) : 1);
  for (const [note, p, det] of [[88, -0.5, -4], [95, 0.5, 3], [100, -0.2, 2], [104, 0.25, -3]]) {
    const f = midi(note) * cents(det);
    const v = (t) => (Math.sin(TAU * f * t) + 0.3 * Math.sin(TAU * f * 2.003 * t)) * swell(t) * (1 + 0.25 * Math.sin(TAU * 7 * t));
    dry.add(behindAt, swellLen + 1.0, v, p, 0.012);
    send.add(behindAt, swellLen + 1.0, v, p, 0.03);
  }
  const air = bandpass(rng(57), (t) => 3500 + 4500 * clamp(t / swellLen, 0, 1), 0.9);
  dry.add(behindAt, swellLen + 0.6, (t) => air(t) * swell(t), 0, 0.06);
  send.add(behindAt, swellLen + 0.6, (t) => air(t) * swell(t), 0, 0.08);

  // Pling: a clear crystal note with its fifth, echoed left and right.
  const at = ARRIVAL;
  const pling = fmBell(midi(100), { ratio: 3.0, index: 0.9, indexDecay: 0.12, decay: 1.6, attack: 0.0015 });
  const fifth = fmBell(midi(107), { ratio: 2.0, index: 0.5, indexDecay: 0.1, decay: 1.1, attack: 0.0015 });
  const body = fmBell(midi(88), { ratio: 1.0, index: 0.6, indexDecay: 0.4, decay: 2.2, attack: 0.003 });
  dry.add(at, 2.2, pling, 0.15, 0.2);
  send.add(at, 2.2, pling, 0.15, 0.28);
  dry.add(at + 0.018, 1.6, fifth, 0.3, 0.07);
  send.add(at + 0.018, 1.6, fifth, 0.3, 0.12);
  dry.add(at, 2.4, body, 0, 0.06);
  send.add(at, 2.4, body, 0, 0.08);
  [[0.16, -0.75, 0.07], [0.3, 0.75, 0.04], [0.45, -0.5, 0.02]].forEach(([d, p, g]) => {
    dry.add(at + d, 1.8, pling, p, g);
    send.add(at + d, 1.8, pling, p, g * 1.5);
  });

  dry.mix(reverb(send, { room: 0.9, damp: 0.22 }), 1);
  return dry;
}

/**
 * Nova, the one SUBNET plays: the star twinkles into being on the left, rushes
 * counterclockwise round the ring, and while it hides behind the mark its light
 * swells like a sun behind a planet. Then the pling with a soft deep hit,
 * sparks, and a last rush as the view dives in.
 */
const ZOOM = 3.05;
function nova() {
  const L = 4.6;
  const dry = new Bus(L);
  const send = new Bus(L);
  const angle = (t) => Math.PI - orbitProgress(t) * 1.5 * Math.PI;
  const pan = (t) => Math.cos(angle(t)) * 0.8;
  const front = (t) => clamp(0.5 + Math.sin(angle(t)) * 2, 0, 1);
  const speed = (t) => (orbitProgress(t + 0.01) - orbitProgress(t)) / 0.01 / 2.2; // 0..~1
  let behindAt = ORBIT_START;
  while (behindAt < ARRIVAL && Math.sin(angle(behindAt)) >= 0) behindAt += 0.005;

  // 1. Night: a low, open chord that fades in with the mark.
  for (const [note, p] of [[38, 0], [50, -0.3], [57, 0.3], [64, -0.15], [69, 0.2]]) {
    const osc = saw(midi(note) * cents(p * 6));
    const v = lowpass(osc, (t) => 300 + 900 * clamp(t / 2.0, 0, 1) + (t > ARRIVAL ? 1400 * Math.exp(-(t - ARRIVAL) * 2) : 0), 0.8);
    const amp = (t) => Math.pow(clamp(t / 1.4, 0, 1), 2) * (t > ARRIVAL + 0.3 ? Math.exp(-(t - ARRIVAL - 0.3) * 1.3) : 1);
    dry.add(0, L, (t) => v(t) * amp(t), p, note < 45 ? 0.05 : 0.012);
    send.add(0, L, (t) => v(t) * amp(t), p, 0.014);
  }

  // 2. Twinkle in: a bell played backwards that blooms into a tiny ping.
  const tw = fmBell(midi(96), { ratio: 2.0, index: 1.0, indexDecay: 0.2, decay: 0.5, attack: 0.001 });
  const revLen = 0.35;
  dry.add(ORBIT_START - revLen, revLen, (t) => tw(revLen - t) * Math.pow(t / revLen, 2), -0.75, 0.045);
  send.add(ORBIT_START - revLen, revLen, (t) => tw(revLen - t) * Math.pow(t / revLen, 2), -0.75, 0.1);
  for (const [n, d, g] of [[100, 0, 0.035], [107, 0.05, 0.02], [112, 0.1, 0.01]]) {
    const v = fmBell(midi(n), { ratio: 2.0, index: 0.7, indexDecay: 0.06, decay: 0.5, attack: 0.001 });
    dry.add(ORBIT_START + d, 0.7, v, -0.7, g);
    send.add(ORBIT_START + d, 0.7, v, -0.7, g * 2.5);
  }
  const flash = bandpass(rng(3), () => 7000, 0.8);
  dry.add(ORBIT_START - 0.05, 0.4, (t) => flash(t) * env(t, 0.05, 0.3), -0.7, 0.05);

  // 3. Flight: air that follows the star's speed and side, and a faint singing tone.
  const rush = bandpass(rng(17), (t) => 600 + 3400 * speed(t + ORBIT_START) * (0.5 + 0.5 * front(t + ORBIT_START)), 1.2);
  const rushLp = lowpass(rush, (t) => 2000 + 4000 * front(t + ORBIT_START), 0.7);
  dry.add(ORBIT_START, ORBIT_DUR + 0.2, (t) => rushLp(t) * Math.min(1, speed(t + ORBIT_START) * 1.3) * (0.35 + 0.65 * front(t + ORBIT_START)), (t) => pan(t + ORBIT_START), 0.5);
  let ph = 0;
  dry.add(ORBIT_START, ORBIT_DUR, (t) => {
    const a = t + ORBIT_START;
    ph += (TAU * (880 * (1 + 0.5 * speed(a)) * (1 - 0.06 * (1 - front(a))))) / SR;
    return Math.sin(ph) * Math.min(1, speed(a)) * front(a);
  }, (t) => pan(t + ORBIT_START), 0.012);
  const dust = rng(33);
  for (let k = 0; k < 22; k++) {
    const at = ORBIT_START + 0.15 + (behindAt - ORBIT_START - 0.15) * (k / 22) + Math.abs(dust()) * 0.02;
    const v = fmBell(midi([96, 100, 103, 107, 108, 103, 100, 105][k % 8]), { ratio: 2.0, index: 0.6, indexDecay: 0.04, decay: 0.25, attack: 0.001 });
    const g = 0.012 * front(at) * (0.5 + speed(at));
    dry.add(at, 0.35, v, pan(at), g);
    send.add(at, 0.35, v, pan(at), g * 2.5);
  }

  // 4. Behind the mark: the light swells, a shimmering chord and rising air.
  const swellLen = ARRIVAL - behindAt;
  const swell = (t) => Math.pow(clamp(t / swellLen, 0, 1), 2.4) * (t > swellLen ? Math.exp(-(t - swellLen) * 9) : 1);
  for (const [note, p, det] of [[74, -0.6, -5], [81, 0.6, 4], [86, -0.3, 3], [88, 0.3, -4], [93, 0, 2]]) {
    const f = midi(note) * cents(det);
    const v = (t) => (Math.sin(TAU * f * t) + 0.25 * Math.sin(TAU * f * 2.002 * t)) * swell(t) * (1 + 0.3 * Math.sin(TAU * (6 + p * 2) * t));
    dry.add(behindAt, swellLen + 0.5, v, p, 0.016);
    send.add(behindAt, swellLen + 0.5, v, p, 0.04);
  }
  const riser = bandpass(rng(57), (t) => 1500 + 7000 * Math.pow(clamp(t / swellLen, 0, 1), 1.5), 1.1);
  dry.add(behindAt - 0.1, swellLen + 0.3, (t) => riser(t) * swell(t - 0.1), 0, 0.13);
  send.add(behindAt - 0.1, swellLen + 0.3, (t) => riser(t) * swell(t - 0.1), 0, 0.12);
  dry.add(behindAt, swellLen + 0.2, (t) => Math.sin(TAU * 55 * t) * swell(t), 0, 0.12);

  // 5. Pling: crystal chord, a soft deep hit under it, sparks flying out.
  const at = ARRIVAL;
  for (const [n, d, g, p] of [[98, 0, 0.17, 0.25], [105, 0.012, 0.08, 0.4], [86, 0, 0.09, 0], [110, 0.03, 0.03, 0.5]]) {
    const v = fmBell(midi(n), { ratio: 3.0, index: 0.9, indexDecay: 0.12, decay: n < 90 ? 2.6 : 1.8, attack: 0.0015 });
    dry.add(at + d, 2.4, v, p, g);
    send.add(at + d, 2.4, v, p, g * 1.5);
  }
  dry.add(at, 1.4, (t) => Math.sin(TAU * (45 + 70 * Math.exp(-t * 18)) * t) * env(t, 0.004, 1.1), 0, 0.42);
  const hit = lowpass(rng(71), () => 900, 0.7);
  dry.add(at, 0.5, (t) => hit(t) * env(t, 0.002, 0.25), 0, 0.12);
  const sc = rng(5);
  [103, 107, 100, 110, 105, 108, 102, 112, 104, 109].forEach((n, k) => {
    const t0 = at + 0.03 + k * 0.035 + Math.abs(sc()) * 0.02;
    const v = fmBell(midi(n), { ratio: 2.0, index: 0.7, indexDecay: 0.05, decay: 0.4, attack: 0.001 });
    const p = 0.25 + sc() * 0.7, g = 0.025 * Math.exp(-k * 0.2);
    dry.add(t0, 0.5, v, p, g);
    send.add(t0, 0.5, v, p, g * 2.2);
  });
  [[0.18, -0.7, 0.05], [0.34, 0.7, 0.03], [0.5, -0.4, 0.015]].forEach(([d, p, g]) => {
    const v = fmBell(midi(98), { ratio: 3.0, index: 0.9, indexDecay: 0.12, decay: 1.6, attack: 0.0015 });
    dry.add(at + d, 1.8, v, p, g);
    send.add(at + d, 1.8, v, p, g * 1.5);
  });

  // 6. Dive: one last rush that rises as the view flies into the mark.
  const dive = bandpass(rng(91), (t) => 400 + 3000 * clamp(t / 0.8, 0, 1), 1.0);
  dry.add(ZOOM - 0.1, 1.0, (t) => dive(t) * Math.pow(clamp(t / 0.9, 0, 1), 2) * (t > 0.9 ? Math.exp(-(t - 0.9) * 20) : 1), 0, 0.22);

  dry.mix(reverb(send, { room: 0.9, damp: 0.22 }), 1);
  return dry;
}

const outDir = process.argv[2] ?? "assets/sounds";
mkdirSync(outDir, { recursive: true });
for (const [name, fn] of [["nova", nova], ["comet", comet], ["air", air], ["bloom", bloom], ["glass", glass], ["deep", deep]]) {
  const bus = master(fn());
  report(name, bus);
  writeFileSync(join(outDir, `startup-${name}.wav`), wav(bus));
}
