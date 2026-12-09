import { useEffect, useRef } from "react";
import { INTRO, easeInOut } from "./introTimeline";

/** The orbit ellipse (in the 400×400 stage, rotated like the logo's ring). */
const ORBIT_D = "M15,200 a185,62 0 1,0 370,0 a185,62 0 1,0 -370,0";
const SPARKS = 28;
const TAILS: Array<[length: number, opacity: number, width: number]> = [
  [0.035, 0.85, 2.2],
  [0.08, 0.4, 1.8],
  [0.16, 0.18, 1.5],
];

interface Spark {
  angle: number;
  speed: number;
  life: number;
  size: number;
}

function makeSparks(): Spark[] {
  let seed = 11;
  const rand = () => ((seed = (seed * 16807) % 2147483647) / 2147483647);
  return Array.from({ length: SPARKS }, (_, i) => ({
    angle: (i / SPARKS) * Math.PI * 2 + (rand() - 0.5) * 0.35,
    speed: 95 + rand() * 110,
    life: 0.55 + rand() * 0.5,
    size: 1.2 + rand() * 1.3,
  }));
}

/**
 * Satellite, orbit trail and spark burst, all driven by one requestAnimationFrame
 * clock so the ring, the satellite and the sound stay in lock-step.
 */
export function OrbitSystem({ startedAt }: { startedAt: number }) {
  const measure = useRef<SVGPathElement>(null);
  const ring = useRef<SVGPathElement>(null);
  const ringGlow = useRef<SVGPathElement>(null);
  const tails = useRef<Array<SVGPathElement | null>>([]);
  const satellite = useRef<SVGGElement>(null);
  const flash = useRef<SVGCircleElement>(null);
  const core = useRef<SVGGElement>(null);
  const sparkEls = useRef<Array<SVGLineElement | null>>([]);

  useEffect(() => {
    const path = measure.current;
    if (!path) return;
    const length = path.getTotalLength();
    const sparks = makeSparks();
    const origin = path.getPointAtLength(length - 0.01);
    let frame = 0;

    const tick = (now: number) => {
      const t = (now - startedAt) / 1000;
      const raw = Math.min(Math.max((t - INTRO.orbitStart) / (INTRO.burst - INTRO.orbitStart), 0), 1);
      const p = easeInOut(raw);
      const flying = t >= INTRO.orbitStart && t < INTRO.burst;

      // Ring draws itself behind the satellite.
      const offset = String(1 - p);
      ring.current?.setAttribute("stroke-dashoffset", offset);
      ringGlow.current?.setAttribute("stroke-dashoffset", offset);

      // Comet tail: three overlapping segments ending at the satellite.
      tails.current.forEach((el, i) => {
        if (!el) return;
        const [len] = TAILS[i];
        el.setAttribute("stroke-dashoffset", String(-(p - len)));
        el.style.opacity = flying ? "1" : "0";
      });

      // Satellite.
      const sat = satellite.current;
      if (sat) {
        const pt = path.getPointAtLength(Math.min(p, 0.9999) * length);
        sat.setAttribute("transform", `translate(${pt.x} ${pt.y})`);
        sat.style.opacity = flying ? String(Math.min(1, (t - INTRO.orbitStart) / 0.15)) : "0";
      }

      // Burst: a soft shock ring and sparks flying out with drag.
      const b = t - INTRO.burst;
      const f = flash.current;
      if (f) {
        const k = Math.min(Math.max(b / 0.5, 0), 1);
        f.setAttribute("cx", String(origin.x));
        f.setAttribute("cy", String(origin.y));
        f.setAttribute("r", String(3 + 34 * (1 - Math.pow(1 - k, 3))));
        f.style.opacity = b >= 0 ? String(0.6 * (1 - k)) : "0";
      }
      const c = core.current;
      if (c) {
        const k = Math.min(Math.max(b / 0.28, 0), 1);
        c.setAttribute("transform", `translate(${origin.x} ${origin.y}) scale(${1 + k * 1.4})`);
        c.style.opacity = b >= 0 ? String(1 - k) : "0";
      }
      sparks.forEach((s, i) => {
        const el = sparkEls.current[i];
        if (!el) return;
        const age = b / s.life;
        if (b < 0 || age >= 1) {
          el.style.opacity = "0";
          return;
        }
        // Distance with exponential drag: fast pop, then floats.
        const drag = 3.4;
        const dist = (s.speed / drag) * (1 - Math.exp(-drag * b));
        const v = s.speed * Math.exp(-drag * b);
        const streak = Math.min(12, v * 0.06);
        const cx = Math.cos(s.angle);
        const cy = Math.sin(s.angle);
        el.setAttribute("x1", String(origin.x + cx * dist));
        el.setAttribute("y1", String(origin.y + cy * dist));
        el.setAttribute("x2", String(origin.x + cx * (dist - streak)));
        el.setAttribute("y2", String(origin.y + cy * (dist - streak)));
        el.setAttribute("stroke-width", String(s.size * (1 - age * 0.6)));
        el.style.opacity = String(Math.pow(1 - age, 1.6));
      });

      if (t < INTRO.done) frame = requestAnimationFrame(tick);
    };
    frame = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(frame);
  }, [startedAt]);

  return (
    <svg className="intro__orbit" viewBox="0 0 400 400" aria-hidden="true">
      <defs>
        <radialGradient id="satGlow">
          <stop offset="0" stopColor="#ffffff" />
          <stop offset="0.35" stopColor="#ddd0ff" />
          <stop offset="1" stopColor="#7c4dff" stopOpacity="0" />
        </radialGradient>
        <filter id="softGlow" x="-50%" y="-50%" width="200%" height="200%">
          <feGaussianBlur stdDeviation="1.4" result="blur" />
          <feMerge>
            <feMergeNode in="blur" />
            <feMergeNode in="SourceGraphic" />
          </feMerge>
        </filter>
      </defs>
      <g transform="rotate(-22 200 200)">
        <path ref={measure} d={ORBIT_D} fill="none" stroke="none" />
        <path
          ref={ringGlow}
          d={ORBIT_D}
          pathLength={1}
          fill="none"
          stroke="#8b5cff"
          strokeOpacity="0.1"
          strokeWidth="5"
          strokeDasharray="1 1"
          strokeDashoffset="1"
        />
        <path
          ref={ring}
          d={ORBIT_D}
          pathLength={1}
          fill="none"
          stroke="#a98bff"
          strokeOpacity="0.42"
          strokeWidth="1.1"
          strokeDasharray="1 1"
          strokeDashoffset="1"
        />
        {TAILS.map(([len, opacity, width], i) => (
          <path
            key={i}
            ref={(el) => {
              tails.current[i] = el;
            }}
            d={ORBIT_D}
            pathLength={1}
            fill="none"
            stroke="#e6dcff"
            strokeOpacity={opacity}
            strokeWidth={width}
            strokeLinecap="round"
            strokeDasharray={`${len} 2`}
            strokeDashoffset={len}
            style={{ opacity: 0 }}
          />
        ))}
        <g ref={satellite} style={{ opacity: 0 }}>
          <circle r="10" fill="url(#satGlow)" />
          <circle r="2.4" fill="#fff" />
        </g>
        <circle ref={flash} r="3" fill="none" stroke="#d9c9ff" strokeWidth="1.2" style={{ opacity: 0 }} />
        <g ref={core} style={{ opacity: 0 }}>
          <circle r="12" fill="url(#satGlow)" />
        </g>
        <g filter="url(#softGlow)">
          {Array.from({ length: SPARKS }, (_, i) => (
            <line
              key={i}
              ref={(el) => {
                sparkEls.current[i] = el;
              }}
              stroke={i % 3 === 0 ? "#c9b2ff" : "#f4efff"}
              strokeLinecap="round"
              style={{ opacity: 0 }}
            />
          ))}
        </g>
      </g>
    </svg>
  );
}
