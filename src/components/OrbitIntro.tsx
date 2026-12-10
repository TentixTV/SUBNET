import { useEffect, useMemo, useRef, useState } from "react";
import { playStartupSound, type StartupSound } from "../lib/sound/startupSound";
import mark from "../../assets/brand/subnet-mark.png";
import { OrbitSystem } from "./OrbitSystem";
import { INTRO } from "./introTimeline";
import "./OrbitIntro.css";

const DURATION_MS = INTRO.done * 1000;
const ZOOM_AT_MS = INTRO.zoom * 1000;
const STARTUP_SOUND_KEY = "subnet.startupSound";

/** Deterministic star field so every start looks the same calm sky. */
function makeStars(count: number) {
  let seed = 7;
  const rand = () => ((seed = (seed * 16807) % 2147483647) / 2147483647);
  return Array.from({ length: count }, (_, i) => ({
    x: rand() * 100,
    y: rand() * 100,
    r: rand() < 0.85 ? 0.8 + rand() * 0.6 : 1.6 + rand() * 0.6,
    delay: rand() * 0.9,
    twinkle: i % 7 === 0,
  }));
}

/**
 * Startup sequence: stars appear, the SUBNET mark settles in, a satellite
 * draws its orbit once around it and bursts into sparks, the wordmark opens up,
 * waits a breath, then the camera dives into the mark while the window grows
 * into the app. Synced sound. Click or any key skips it.
 */
export function OrbitIntro({ onDone, onZoom }: { onDone: () => void; onZoom?: () => void }) {
  const stars = useMemo(() => makeStars(70), []);
  const [leaving, setLeaving] = useState(false);
  const [zooming, setZooming] = useState(false);
  const zoomed = useRef(false);
  const zoom = () => {
    if (zoomed.current) return;
    zoomed.current = true;
    setZooming(true);
    onZoom?.();
  };
  const [startedAt] = useState(() => performance.now());
  const sound = useRef<StartupSound | null>(null);

  const skip = () => {
    sound.current?.stop();
    sound.current = null;
    zoom();
    setLeaving(true);
    setTimeout(onDone, 420);
  };

  useEffect(() => {
    const reduced = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    if (!reduced && localStorage.getItem(STARTUP_SOUND_KEY) !== "off") sound.current = playStartupSound();
    let finished = false;
    const leave = setTimeout(zoom, reduced ? 150 : ZOOM_AT_MS);
    const done = setTimeout(() => {
      finished = true; // the chime tail may ring on into the app
      onDone();
    }, reduced ? 300 : DURATION_MS);
    window.addEventListener("keydown", skip, { once: true });
    return () => {
      clearTimeout(leave);
      clearTimeout(done);
      window.removeEventListener("keydown", skip);
      if (!finished) {
        sound.current?.stop();
        sound.current = null;
      }
    };
  }, [onDone]);

  return (
    <div
      className={`intro${zooming ? " intro--zooming" : ""}${leaving ? " intro--leaving" : ""}`}
      onClick={skip}
      aria-label="SUBNET startet"
      role="img"
    >
      <svg className="intro__stars" viewBox="0 0 100 100" preserveAspectRatio="xMidYMid slice" aria-hidden="true">
        {stars.map((s, i) => (
          <circle
            key={i}
            cx={s.x}
            cy={s.y}
            r={s.r / 6}
            className={s.twinkle ? "star star--twinkle" : "star"}
            style={{ animationDelay: `${s.delay}s` }}
          />
        ))}
      </svg>

      <div className="intro__stage">
        <OrbitSystem startedAt={startedAt} />
        <img className="intro__mark" src={mark} alt="" draggable={false} />
      </div>

      <div className="intro__word">SUBNET</div>
    </div>
  );
}
