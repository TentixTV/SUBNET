/**
 * Animated mic and headphone icons for the profile bar. Instead of swapping
 * two pictures, a slash is drawn across when switching off (and pulled back
 * when switching on), the mic capsule dips and the ear cups press together.
 */
export function MicIcon({ off, size = 19 }: { off: boolean; size?: number }) {
  return (
    <svg className={`tgl tgl--mic${off ? " tgl--off" : ""}`} width={size} height={size} viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth="1.6" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
      <mask id="tgl-mic-cut">
        <rect width="20" height="20" fill="#fff" />
        <path className="tgl__gap" d="M3.5 3.5l13 13" stroke="#000" strokeWidth="4.2" pathLength="1" />
      </mask>
      <g mask="url(#tgl-mic-cut)">
        <rect className="tgl__capsule" x="7.3" y="2.8" width="5.4" height="9" rx="2.7" />
        <path d="M4.8 9.6a5.2 5.2 0 0010.4 0M10 14.8v2.4M7.4 17.2h5.2" />
        <path className="tgl__wave tgl__wave--l" d="M2.6 6.8c-.6 1.6-.6 3.4 0 5" />
        <path className="tgl__wave tgl__wave--r" d="M17.4 6.8c.6 1.6.6 3.4 0 5" />
      </g>
      <path className="tgl__slash" d="M3.5 3.5l13 13" pathLength="1" />
    </svg>
  );
}

export function HeadphoneIcon({ off, size = 19 }: { off: boolean; size?: number }) {
  return (
    <svg className={`tgl tgl--hp${off ? " tgl--off" : ""}`} width={size} height={size} viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth="1.6" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
      <mask id="tgl-hp-cut">
        <rect width="20" height="20" fill="#fff" />
        <path className="tgl__gap" d="M3.5 3.5l13 13" stroke="#000" strokeWidth="4.2" pathLength="1" />
      </mask>
      <g mask="url(#tgl-hp-cut)">
        <path className="tgl__band" d="M3.5 13v-2.5a6.5 6.5 0 0113 0V13" />
        <rect className="tgl__cup tgl__cup--l" x="3" y="11.5" width="3.6" height="5" rx="1.5" />
        <rect className="tgl__cup tgl__cup--r" x="13.4" y="11.5" width="3.6" height="5" rx="1.5" />
      </g>
      <path className="tgl__slash" d="M3.5 3.5l13 13" pathLength="1" />
    </svg>
  );
}
