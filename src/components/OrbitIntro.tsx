import { useEffect, useMemo, useRef, useState } from "react";
import { playStartupSound, type StartupSound } from "../lib/sound/startupSound";
import mark from "../../assets/brand/subnet-mark.png";
import "./OrbitIntro.css";

const DURATION_MS = 3000;
const LEAVE_AT_MS = 2450;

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
 * draws its orbit once around it, the wordmark opens up, then everything
 * steps back to reveal the app, with a synced sound. Click or any key skips it.
 */
export function OrbitIntro({ onDone }: { onDone: () => void }) {
  const stars = useMemo(() => makeStars(70), []);
  const [leaving, setLeaving] = useState(false);
  const sound = useRef<StartupSound | null>(null);

  const skip = () => {
    sound.current?.stop();
    sound.current = null;
    setLeaving(true);
    setTimeout(onDone, 260);
  };

  useEffect(() => {
    const reduced = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    if (!reduced) sound.current = playStartupSound();
    let finished = false;
    const leave = setTimeout(() => setLeaving(true), reduced ? 150 : LEAVE_AT_MS);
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
      className={`intro${leaving ? " intro--leaving" : ""}`}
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
        <svg className="intro__orbit" viewBox="0 0 400 400" aria-hidden="true">
          <defs>
            <linearGradient id="orbitStroke" x1="0" x2="1">
              <stop offset="0" stopColor="#7c4dff" stopOpacity="0.05" />
              <stop offset="0.6" stopColor="#7c4dff" stopOpacity="0.7" />
              <stop offset="1" stopColor="#c56bff" stopOpacity="0.9" />
            </linearGradient>
            <radialGradient id="satGlow">
              <stop offset="0" stopColor="#ffffff" />
              <stop offset="0.35" stopColor="#d9c7ff" />
              <stop offset="1" stopColor="#7c4dff" stopOpacity="0" />
            </radialGradient>
          </defs>
          <g transform="rotate(-22 200 200)">
            <path
              id="orbitPath"
              className="intro__ring"
              d="M15,200 a185,62 0 1,0 370,0 a185,62 0 1,0 -370,0"
              fill="none"
              stroke="url(#orbitStroke)"
              strokeWidth="1.4"
              pathLength={1}
            />
            <g className="intro__satellite">
              <circle r="9" fill="url(#satGlow)" />
              <circle r="2.4" fill="#fff" />
              <animateMotion dur="1.5s" begin="0.75s" fill="freeze" calcMode="spline" keyTimes="0;1" keySplines="0.65 0 0.35 1" rotate="auto">
                <mpath href="#orbitPath" />
              </animateMotion>
            </g>
          </g>
        </svg>
        <img className="intro__mark" src={mark} alt="" draggable={false} />
      </div>

      <div className="intro__word">SUBNET</div>
    </div>
  );
}
