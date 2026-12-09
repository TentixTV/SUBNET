/**
 * SUBNET icon set: 20px grid, 1.6px round strokes, drawn in currentColor so
 * the hover glow (see .glow-icon) follows the text colour.
 */
const paths = {
  minimize: <path d="M5 10.5h10" />,
  maximize: <rect x="5" y="5" width="10" height="10" rx="2.5" />,
  close: <path d="M5.5 5.5l9 9m0-9l-9 9" />,
  user: (
    <>
      <circle cx="10" cy="7" r="3.2" />
      <path d="M3.8 16.5c.9-3 3.3-4.6 6.2-4.6s5.3 1.6 6.2 4.6" />
    </>
  ),
  badge: (
    <>
      <rect x="3" y="4.5" width="14" height="11" rx="3" />
      <path d="M6.5 12.5h4M6.5 9h7" />
    </>
  ),
  lock: (
    <>
      <rect x="4" y="9" width="12" height="8" rx="2.5" />
      <path d="M6.8 9V6.8a3.2 3.2 0 016.4 0V9" />
    </>
  ),
  eye: (
    <>
      <path d="M2.5 10s2.8-5 7.5-5 7.5 5 7.5 5-2.8 5-7.5 5-7.5-5-7.5-5z" />
      <circle cx="10" cy="10" r="2.2" />
    </>
  ),
  eyeOff: (
    <>
      <path d="M8.2 5.2A7.6 7.6 0 0110 5c4.7 0 7.5 5 7.5 5a13 13 0 01-2 2.6M5.4 6.6C3.6 7.9 2.5 10 2.5 10s2.8 5 7.5 5c1.4 0 2.6-.4 3.6-1" />
      <path d="M3.5 3.5l13 13" />
    </>
  ),
  spark: <path d="M10 2.5c.4 4.2 1.6 5.4 5.5 5.9-3.9.5-5.1 1.7-5.5 5.9-.4-4.2-1.6-5.4-5.5-5.9 3.9-.5 5.1-1.7 5.5-5.9z" />,
  download: <path d="M10 3.5v9m-3.5-3.5L10 12.5 13.5 9M4.5 16h11" />,
  logout: <path d="M8 4.5H5.5a1.5 1.5 0 00-1.5 1.5v8a1.5 1.5 0 001.5 1.5H8M12 13.5L15.5 10 12 6.5M15.5 10H8" />,
} as const;

export type IconName = keyof typeof paths;

export function Icon({ name, size = 20 }: { name: IconName; size?: number }) {
  return (
    <svg
      className="icon"
      width={size}
      height={size}
      viewBox="0 0 20 20"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.6}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      {paths[name]}
    </svg>
  );
}
