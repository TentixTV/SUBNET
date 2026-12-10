/**
 * Hand-drawn SUBNET template glyphs (24px grid): a light line drawing over a
 * soft colour fill, so they read as one family instead of system emojis.
 */
const GLYPHS: Record<string, React.ReactNode> = {
  self: (
    <>
      <path className="ti-fill" d="M5 19l6.5-6.5 2 2L7 21z" />
      <path d="M5 19l6.5-6.5M7 21l6.5-6.5M11.5 12.5l2 2" />
      <path d="M14.6 3.4a4.2 4.2 0 0 0-1.3 5l-1.8 1.8 2.3 2.3 1.8-1.8a4.2 4.2 0 0 0 5-1.3l-2.6-.4-.6-2.2 1.6-1.9a4.2 4.2 0 0 0-4.4-1.5z" />
    </>
  ),
  gaming: (
    <>
      <path className="ti-fill" d="M7.2 7.5h9.6a4.4 4.4 0 0 1 4.3 3.6l.8 4.6a2.6 2.6 0 0 1-4.6 2.1L15.6 16H8.4l-1.7 1.8a2.6 2.6 0 0 1-4.6-2.1l.8-4.6a4.4 4.4 0 0 1 4.3-3.6z" />
      <path d="M7.2 7.5h9.6a4.4 4.4 0 0 1 4.3 3.6l.8 4.6a2.6 2.6 0 0 1-4.6 2.1L15.6 16H8.4l-1.7 1.8a2.6 2.6 0 0 1-4.6-2.1l.8-4.6a4.4 4.4 0 0 1 4.3-3.6z" />
      <path d="M7.5 10.2v3M6 11.7h3" />
      <circle cx="15.6" cy="10.8" r=".9" className="ti-dot" />
      <circle cx="17.4" cy="12.6" r=".9" className="ti-dot" />
    </>
  ),
  friends: (
    <>
      <path className="ti-fill" d="M12 20s-7.5-4.3-7.5-10A4.2 4.2 0 0 1 12 7.6 4.2 4.2 0 0 1 19.5 10c0 5.7-7.5 10-7.5 10z" />
      <path d="M12 20s-7.5-4.3-7.5-10A4.2 4.2 0 0 1 12 7.6 4.2 4.2 0 0 1 19.5 10c0 5.7-7.5 10-7.5 10z" />
      <path d="M18.6 2.8v2.8M17.2 4.2H20" />
    </>
  ),
  study: (
    <>
      <path className="ti-fill" d="M4 5.5c2.6-.8 5.3-.5 8 1.2v12.6c-2.7-1.7-5.4-2-8-1.2z" />
      <path d="M4 5.5c2.6-.8 5.3-.5 8 1.2 2.7-1.7 5.4-2 8-1.2v12.6c-2.6-.8-5.3-.5-8 1.2-2.7-1.7-5.4-2-8-1.2zM12 6.7v12.6" />
      <path d="M14.6 10.2c1.2-.4 2.3-.4 3.4 0M14.6 13.2c1.2-.4 2.3-.4 3.4 0" />
    </>
  ),
  school: (
    <>
      <path className="ti-fill" d="M2.5 9.5 12 5l9.5 4.5L12 14z" />
      <path d="M2.5 9.5 12 5l9.5 4.5L12 14zM6.5 11.4v4.4c3.3 2.3 7.7 2.3 11 0v-4.4M21.5 9.5v5" />
      <circle cx="21.5" cy="15.6" r=".9" className="ti-dot" />
    </>
  ),
  creator: (
    <>
      <rect className="ti-fill" x="3" y="9" width="18" height="11" rx="2.2" />
      <path d="M3 9h18v8.8a2.2 2.2 0 0 1-2.2 2.2H5.2A2.2 2.2 0 0 1 3 17.8zM3.4 9 6 3.8l15 2-1 3.2" />
      <path d="M8.6 4.4 7.4 8.6M13.4 5.1l-1.1 3.9" />
      <path className="ti-dot" d="M10.6 12.2v4.6l3.8-2.3z" />
    </>
  ),
  music: (
    <>
      <circle className="ti-fill" cx="7" cy="17" r="3" />
      <circle className="ti-fill" cx="17" cy="15" r="3" />
      <path d="M10 17V5.6l10-2.2V15" />
      <circle cx="7" cy="17" r="3" />
      <circle cx="17" cy="15" r="3" />
      <path d="M10 9.2l10-2.2" />
    </>
  ),
};

export function TemplateIcon({ id, color, size = 22 }: { id: string; color: string; size?: number }) {
  return (
    <svg className="template-icon" width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.6" strokeLinecap="round" strokeLinejoin="round" style={{ ["--c" as string]: color }} aria-hidden="true">
      {GLYPHS[id]}
    </svg>
  );
}
