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
  friends: (
    <>
      <circle cx="7.5" cy="7.5" r="2.8" />
      <path d="M2.5 16c.7-2.6 2.6-4 5-4s4.3 1.4 5 4" />
      <path d="M12.6 4.9a2.8 2.8 0 010 5.2M14.6 12.3c1.4.5 2.4 1.7 2.9 3.7" />
    </>
  ),
  inbox: (
    <>
      <path d="M3 11.5l2-6.2A1.5 1.5 0 016.4 4.3h7.2a1.5 1.5 0 011.4 1L17 11.5v3.7a1.5 1.5 0 01-1.5 1.5h-11A1.5 1.5 0 013 15.2z" />
      <path d="M3 11.5h3.8l1 2h4.4l1-2H17" />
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
  shield: (
    <>
      <path d="M10 2.8l6 2.3v4.4c0 3.7-2.5 6.5-6 7.7-3.5-1.2-6-4-6-7.7V5.1z" />
      <path d="M7.4 10l1.8 1.8 3.5-3.6" />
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
  upload: <path d="M10 13V4m-3.5 3.5L10 4l3.5 3.5M4.5 16h11" />,
  logout: <path d="M8 4.5H5.5a1.5 1.5 0 00-1.5 1.5v8a1.5 1.5 0 001.5 1.5H8M12 13.5L15.5 10 12 6.5M15.5 10H8" />,
  mic: (
    <>
      <rect x="7.3" y="2.8" width="5.4" height="9" rx="2.7" />
      <path d="M4.8 9.6a5.2 5.2 0 0010.4 0M10 14.8v2.4" />
    </>
  ),
  micOff: (
    <>
      <path d="M12.7 8.6V5.5a2.7 2.7 0 00-5.2-1M7.3 7.6v1.5a2.7 2.7 0 004.3 2.2" />
      <path d="M4.8 9.6a5.2 5.2 0 008.5 4M15.2 9.6c0 .6-.1 1.2-.3 1.7M10 14.8v2.4M3.5 3.5l13 13" />
    </>
  ),
  headphones: (
    <>
      <path d="M3.5 13v-2.5a6.5 6.5 0 0113 0V13" />
      <rect x="3" y="11.5" width="3.6" height="5" rx="1.5" />
      <rect x="13.4" y="11.5" width="3.6" height="5" rx="1.5" />
    </>
  ),
  headphonesOff: (
    <>
      <path d="M3.5 13v-2.5a6.5 6.5 0 0111.3-4.4M16.5 10.5V13" />
      <rect x="3" y="11.5" width="3.6" height="5" rx="1.5" />
      <path d="M13.4 14.6v.4a1.5 1.5 0 001.5 1.5h.6a1.5 1.5 0 001.5-1.5M3.5 3.5l13 13" />
    </>
  ),
  settings: (
    <>
      <circle cx="10" cy="10" r="2.4" />
      <path d="M10 2.6l1.3 1.9 2.2-.5.5 2.2 1.9 1.3-1.1 2 1.1 2-1.9 1.3-.5 2.2-2.2-.5L10 17.4l-1.3-1.9-2.2.5-.5-2.2-1.9-1.3 1.1-2-1.1-2 1.9-1.3.5-2.2 2.2.5z" />
    </>
  ),
  plus: <path d="M10 4.5v11M4.5 10h11" />,
  hash: <path d="M8 3.5L6.5 16.5M13.5 3.5L12 16.5M4 7.5h13M3.2 12.5h13" />,
  speaker: (
    <>
      <path d="M3.5 8v4h3l4 3.5v-11l-4 3.5z" />
      <path d="M13.3 7.4a3.6 3.6 0 010 5.2M15.4 5.3a6.6 6.6 0 010 9.4" />
    </>
  ),
  search: (
    <>
      <circle cx="8.8" cy="8.8" r="5" />
      <path d="M12.6 12.6l4 4" />
    </>
  ),
  chevronDown: <path d="M5.5 8l4.5 4.5L14.5 8" />,
  chevronRight: <path d="M8 5.5l4.5 4.5L8 14.5" />,
  chevronLeft: <path d="M12 5.5L7.5 10l4.5 4.5" />,
  trash: (
    <>
      <path d="M4 6h12M8 6V4.5h4V6M5.5 6l.8 10a1.5 1.5 0 001.5 1.4h4.4a1.5 1.5 0 001.5-1.4l.8-10" />
      <path d="M8.5 9v5M11.5 9v5" />
    </>
  ),
  edit: <path d="M12.5 4.5l3 3L7 16H4v-3zM11 6l3 3" />,
  image: (
    <>
      <rect x="3" y="4" width="14" height="12" rx="2.5" />
      <circle cx="7.5" cy="8.3" r="1.4" />
      <path d="M3.5 14.5l4-3.5 3 2.5 2.5-2 3.5 3" />
    </>
  ),
  check: <path d="M4.5 10.5l3.5 3.5 7.5-8" />,
  copy: (
    <>
      <rect x="7" y="7" width="9.5" height="9.5" rx="2" />
      <path d="M13 7V5a1.5 1.5 0 00-1.5-1.5H5A1.5 1.5 0 003.5 5v6.5A1.5 1.5 0 005 13h2" />
    </>
  ),
  bell: (
    <>
      <path d="M5 13.5V9a5 5 0 0110 0v4.5l1.3 1.5H3.7z" />
      <path d="M8.3 17a1.8 1.8 0 003.4 0" />
    </>
  ),
  link: (
    <>
      <path d="M8.5 11.5a3.2 3.2 0 004.6 0l2.6-2.6a3.2 3.2 0 00-4.6-4.6l-1 1" />
      <path d="M11.5 8.5a3.2 3.2 0 00-4.6 0l-2.6 2.6a3.2 3.2 0 004.6 4.6l1-1" />
    </>
  ),
  palette: (
    <>
      <path d="M10 3a7 7 0 100 14c1 0 1.5-.6 1.5-1.4 0-1.2-1-1.3-1-2.3 0-.9.7-1.4 1.6-1.4H14a3 3 0 003-3C17 5.7 13.9 3 10 3z" />
      <circle cx="6.5" cy="9.5" r=".9" />
      <circle cx="8.6" cy="6.4" r=".9" />
      <circle cx="12.2" cy="6.4" r=".9" />
    </>
  ),
  pencil: <path d="M4 16l1-4 8-8 3 3-8 8zM11.5 5.5l3 3" />,
  eraser: (
    <>
      <path d="M8.5 16.5H16M3.8 12.2l7.5-7.5a1.5 1.5 0 012.1 0l2.4 2.4a1.5 1.5 0 010 2.1l-6.4 6.4a3 3 0 01-2.1.9H6.1L3.8 14.3a1.5 1.5 0 010-2.1z" />
      <path d="M7.5 8.5l4.5 4.5" />
    </>
  ),
  bucket: (
    <>
      <path d="M4 9.5l5.5-5.5 6 6-5.5 5.5a1.5 1.5 0 01-2.1 0L4 12.6a1.5 1.5 0 010-2.1z" />
      <path d="M4 10h11.4M16.5 13.5s1.3 1.6 1.3 2.4a1.3 1.3 0 01-2.6 0c0-.8 1.3-2.4 1.3-2.4z" />
    </>
  ),
  play: <path d="M6.5 4.5v11l9-5.5z" />,
  pause: <path d="M7 4.5v11M13 4.5v11" />,
  layers: (
    <>
      <path d="M10 3l7 3.8-7 3.8-7-3.8z" />
      <path d="M3 10.2l7 3.8 7-3.8M3 13.6l7 3.8 7-3.8" />
    </>
  ),
  info: (
    <>
      <circle cx="10" cy="10" r="7" />
      <path d="M10 9v4.5M10 6.5v.1" />
    </>
  ),
  globe: (
    <>
      <circle cx="10" cy="10" r="7" />
      <path d="M3 10h14M10 3c2 2 2.8 4.4 2.8 7s-.8 5-2.8 7c-2-2-2.8-4.4-2.8-7S8 5 10 3z" />
    </>
  ),
  smile: (
    <>
      <circle cx="10" cy="10" r="7" />
      <path d="M7 11.8a3.6 3.6 0 006 0M7.6 8.2v.1M12.4 8.2v.1" />
    </>
  ),
  send: <path d="M3.5 10L16.5 4l-4 13-2.8-5.2zM9.7 11.8L16.5 4" />,
  fullscreen: <path d="M4 8V4h4M12 4h4v4M16 12v4h-4M8 16H4v-4" />,
  more: (
    <>
      <circle cx="5" cy="10" r=".9" />
      <circle cx="10" cy="10" r=".9" />
      <circle cx="15" cy="10" r=".9" />
    </>
  ),
  key: (
    <>
      <circle cx="7" cy="12.5" r="3.5" />
      <path d="M9.6 10l6-6M13.5 6l2 2M12 7.5l1.5 1.5" />
    </>
  ),
  star: <path d="M10 2.6l2.2 4.6 5 .7-3.6 3.5.9 5-4.5-2.4-4.5 2.4.9-5L2.8 7.9l5-.7z" />,
  compass: (
    <>
      <circle cx="10" cy="10" r="7.4" />
      <path d="M12.9 7.1l-1.6 4.2-4.2 1.6 1.6-4.2z" />
    </>
  ),
  gift: (
    <>
      <rect x="3.5" y="8" width="13" height="8.5" rx="1.5" />
      <path d="M2.8 5.5h14.4V8H2.8zM10 5.5v11M10 5.5S8.8 2.5 6.8 3.2C5 3.8 6.5 5.5 6.5 5.5M10 5.5s1.2-3 3.2-2.3c1.8.6.3 2.3.3 2.3" />
    </>
  ),
} as const;

export type IconName = keyof typeof paths;

export function Icon({ name, size = 20, stroke = 1.6 }: { name: IconName; size?: number; stroke?: number }) {
  return (
    <svg
      className="icon"
      width={size}
      height={size}
      viewBox="0 0 20 20"
      fill="none"
      stroke="currentColor"
      strokeWidth={stroke}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      {paths[name]}
    </svg>
  );
}
