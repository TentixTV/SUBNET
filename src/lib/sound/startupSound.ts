/**
 * Startup sound. The audio is rendered offline by scripts/sound/render-startup.mjs
 * (timed to the orbit intro) and shipped as a WAV asset; only the selected
 * variant is bundled into the app.
 */
import startupUrl from "../../../assets/sounds/startup-glass.wav";

const VOLUME = 0.22; // quiet on purpose: a greeting, not an alarm

export interface StartupSound {
  /** Fades out quickly (used when the intro is skipped). */
  stop: () => void;
}

export function playStartupSound(): StartupSound | null {
  if (typeof window.AudioContext !== "function") return null;
  const ctx = new AudioContext({ latencyHint: "interactive" });
  const gain = ctx.createGain();
  gain.gain.value = VOLUME;
  gain.connect(ctx.destination);
  let stopped = false;
  let source: AudioBufferSourceNode | null = null;

  void (async () => {
    try {
      await ctx.resume();
      const data = await (await fetch(startupUrl)).arrayBuffer();
      const buffer = await ctx.decodeAudioData(data);
      if (stopped) return;
      source = ctx.createBufferSource();
      source.buffer = buffer;
      source.connect(gain);
      source.onended = () => void ctx.close();
      source.start();
    } catch (err) {
      console.info("[sound] startup sound unavailable:", err);
      void ctx.close();
    }
  })();

  return {
    stop: () => {
      stopped = true;
      if (ctx.state === "closed") return;
      const now = ctx.currentTime;
      gain.gain.setValueAtTime(gain.gain.value, now);
      gain.gain.linearRampToValueAtTime(0, now + 0.25);
      window.setTimeout(() => {
        source?.stop();
        void ctx.close();
      }, 300);
    },
  };
}
