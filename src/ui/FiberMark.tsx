import { useId } from "react";

/**
 * Fiber: three light strands bundled into one bright point. `classic` draws
 * the single-strand version for Fiber Classic.
 */
export function FiberMark({ size = 20, classic = false, mono = false }: { size?: number; classic?: boolean; mono?: boolean }) {
  const id = useId();
  const stroke = mono ? "currentColor" : `url(#${id})`;
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none" aria-hidden="true" className="fiber-mark">
      {!mono && (
        <defs>
          <linearGradient id={id} x1="2" y1="22" x2="22" y2="2" gradientUnits="userSpaceOnUse">
            <stop stopColor="#5b8cff" />
            <stop offset="0.55" stopColor="#b44cf2" />
            <stop offset="1" stopColor="#ff8fd8" />
          </linearGradient>
        </defs>
      )}
      <path d="M3 20.5C9 20 13.5 15.5 17.5 6.5" stroke={stroke} strokeWidth="2" strokeLinecap="round" />
      {!classic && (
        <>
          <path d="M3 14.5c5 0 9.5-2.5 14.5-8" stroke={stroke} strokeWidth="1.6" strokeLinecap="round" opacity="0.75" />
          <path d="M9.2 21c3.2-2.6 6.2-7.4 8.3-14.5" stroke={stroke} strokeWidth="1.6" strokeLinecap="round" opacity="0.75" />
        </>
      )}
      <circle cx="18.6" cy="5.4" r="2.6" fill={mono ? "currentColor" : "#ffe9fb"} />
      <circle cx="18.6" cy="5.4" r="4.6" fill={mono ? "none" : "#ff8fd8"} opacity="0.25" />
    </svg>
  );
}

/** Uplink: a signal climbing up a mast. */
export function UplinkMark({ size = 20 }: { size?: number }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
      <path d="M12 21V9M8 13l4-4 4 4" />
      <path d="M6.5 6.5a7.8 7.8 0 0111 0M3.8 3.8a11.6 11.6 0 0116.4 0" opacity="0.7" />
    </svg>
  );
}
