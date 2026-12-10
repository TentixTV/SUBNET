import { useId } from "react";
import "./marks.css";

/**
 * Fiber: three light strands bundled into one bright point. `classic` draws
 * the single-strand version for Fiber Classic. The mark comes alive (light
 * pulses run along the strands, the tip breathes) when `animated` is set or
 * when a parent nav link is hovered or active, see marks.css.
 */
export function FiberMark({
  size = 20,
  classic = false,
  mono = false,
  animated = false,
}: {
  size?: number;
  classic?: boolean;
  mono?: boolean;
  animated?: boolean;
}) {
  const id = useId();
  const stroke = mono ? "currentColor" : `url(#${id})`;
  const strands = [
    { d: "M3 20.5C9 20 13.5 15.5 17.5 6.5", w: 2, o: 1 },
    ...(classic
      ? []
      : [
          { d: "M3 14.5c5 0 9.5-2.5 14.5-8", w: 1.6, o: 0.75 },
          { d: "M9.2 21c3.2-2.6 6.2-7.4 8.3-14.5", w: 1.6, o: 0.75 },
        ]),
  ];
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none" aria-hidden="true" className={`mark fiber-mark${animated ? " mark--live" : ""}`}>
      {!mono && (
        <defs>
          <linearGradient id={id} x1="2" y1="22" x2="22" y2="2" gradientUnits="userSpaceOnUse">
            <stop stopColor="#5b8cff" />
            <stop offset="0.55" stopColor="#b44cf2" />
            <stop offset="1" stopColor="#ff8fd8" />
          </linearGradient>
        </defs>
      )}
      {strands.map((s, i) => (
        <path key={i} d={s.d} stroke={stroke} strokeWidth={s.w} strokeLinecap="round" opacity={s.o} />
      ))}
      {strands.map((s, i) => (
        <path
          key={`p${i}`}
          className="fiber-mark__pulse"
          style={{ animationDelay: `${i * 0.28}s` }}
          d={s.d}
          pathLength={1}
          stroke={mono ? "currentColor" : "#fff6fd"}
          strokeWidth={s.w}
          strokeLinecap="round"
        />
      ))}
      <circle className="fiber-mark__halo" cx="18.6" cy="5.4" r="4.6" fill={mono ? "none" : "#ff8fd8"} opacity="0.25" />
      <circle className="fiber-mark__tip" cx="18.6" cy="5.4" r="2.6" fill={mono ? "currentColor" : "#ffe9fb"} />
    </svg>
  );
}

/**
 * Uplink: a power crystal. A faceted shard with light chevrons climbing
 * inside it and two sparks beside it. At rest it glows quietly; on hover or
 * while active the chevrons run upwards and the sparks twinkle.
 */
export function UplinkMark({ size = 20, animated = false, mono = false }: { size?: number; animated?: boolean; mono?: boolean }) {
  const id = useId();
  const shard = "M12 1.8 18.2 8v7.6L12 22.2l-6.2-6.6V8z";
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none" aria-hidden="true" className={`mark uplink-mark${animated ? " mark--live" : ""}`}>
      <defs>
        <linearGradient id={`${id}g`} x1="12" y1="22" x2="12" y2="2" gradientUnits="userSpaceOnUse">
          <stop stopColor="#2ec4d6" />
          <stop offset="0.5" stopColor="#7c4dff" />
          <stop offset="1" stopColor="#ff8fd8" />
        </linearGradient>
        <clipPath id={`${id}c`}>
          <path d={shard} />
        </clipPath>
      </defs>
      <path d={shard} fill={mono ? "currentColor" : `url(#${id}g)`} />
      <path d="M12 1.8 5.8 8v7.6l6.2 6.6z" fill="#fff" opacity={mono ? 0 : 0.14} />
      <g clipPath={`url(#${id}c)`}>
        <g className="uplink-mark__chev" stroke={mono ? "var(--bg-main, #141120)" : "#fff"} strokeWidth="1.9" strokeLinecap="round" strokeLinejoin="round" fill="none" opacity="0.85">
          {[8.6, 13.6, 18.6, 23.6].map((y) => (
            <path key={y} d={`M8.4 ${y + 3.6} 12 ${y}l3.6 3.6`} />
          ))}
        </g>
      </g>
      <path className="uplink-mark__star" d="M20.6 1.4l.55 1.35 1.35.55-1.35.55-.55 1.35-.55-1.35-1.35-.55 1.35-.55z" fill={mono ? "currentColor" : "#ffe9fb"} />
      <path className="uplink-mark__star uplink-mark__star--2" d="M3.2 18.6l.45 1.05 1.05.45-1.05.45-.45 1.05-.45-1.05-1.05-.45 1.05-.45z" fill={mono ? "currentColor" : "#9ff4ff"} />
    </svg>
  );
}
