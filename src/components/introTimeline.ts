/**
 * Shared timeline of the startup intro, in seconds from the intro's start.
 * scripts/sound/render-startup.mjs renders the sound against orbitStart and
 * burst; change both together.
 */
export const INTRO = {
  /** Satellite leaves and the orbit starts drawing. */
  orbitStart: 0.75,
  /** Orbit is complete: the satellite bursts into sparks (the sound's landing chord). */
  burst: 2.1,
  /** After a short calm pause the camera dives into the mark (and the window grows). */
  zoom: 3.05,
  /** Intro is gone. */
  done: 3.85,
} as const;

/** Smooth in-out curve used for the satellite (and the sound's panning). */
export const easeInOut = (x: number) => (x < 0.5 ? 4 * x * x * x : 1 - Math.pow(-2 * x + 2, 3) / 2);
