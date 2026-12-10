/**
 * Interface sounds (message, mute/unmute, deafen/undeafen), rendered offline by
 * scripts/sound/render-ui.mjs. One shared AudioContext, buffers decoded once.
 */
import message from "../../../assets/sounds/ui/message.wav";
import mute from "../../../assets/sounds/ui/mute.wav";
import unmute from "../../../assets/sounds/ui/unmute.wav";
import deafen from "../../../assets/sounds/ui/deafen.wav";
import undeafen from "../../../assets/sounds/ui/undeafen.wav";

const URLS = { message, mute, unmute, deafen, undeafen } as const;
export type UiSound = keyof typeof URLS;

let ctx: AudioContext | null = null;
const buffers = new Map<UiSound, Promise<AudioBuffer>>();

function context() {
  ctx ??= new AudioContext({ latencyHint: "interactive" });
  return ctx;
}

function buffer(name: UiSound) {
  let b = buffers.get(name);
  if (!b) {
    b = fetch(URLS[name])
      .then((r) => r.arrayBuffer())
      .then((d) => context().decodeAudioData(d));
    buffers.set(name, b);
  }
  return b;
}

/** Plays a sound at `volume` (0–1). Failures are silent on purpose. */
export async function playUiSound(name: UiSound, volume = 0.6) {
  if (volume <= 0) return;
  try {
    const c = context();
    if (c.state === "suspended") await c.resume();
    const src = c.createBufferSource();
    src.buffer = await buffer(name);
    const gain = c.createGain();
    gain.gain.value = Math.min(1, volume) * 0.8;
    src.connect(gain).connect(c.destination);
    src.start();
  } catch {
    /* no audio device: stay quiet */
  }
}
