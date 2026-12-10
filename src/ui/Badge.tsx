import { useEffect, useId, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { badgeInfo, resolveBadges, type BadgeId } from "../lib/badges";
import "./badges.css";

/**
 * SUBNET badge emblems. One shared language: a solid gradient shape with a
 * light inner glyph, a soft top highlight and a thin rim, so they read at 18px
 * and look like one family next to each other.
 */
export function BadgeIcon({ id, size = 20 }: { id: BadgeId; size?: number }) {
  const uid = useId();
  const g = (a: string, b: string, c?: string) => (
    <linearGradient id={`${uid}g`} x1="4" y1="22" x2="20" y2="2" gradientUnits="userSpaceOnUse">
      <stop stopColor={a} />
      {c && <stop offset="0.5" stopColor={c} />}
      <stop offset="1" stopColor={b} />
    </linearGradient>
  );
  const fill = `url(#${uid}g)`;
  const shine = <path d="M6 6.5c3-3 9-3 12 0" stroke="#fff" strokeOpacity="0.45" strokeWidth="1.2" strokeLinecap="round" fill="none" />;
  let body: React.ReactNode;
  let defs: React.ReactNode;
  switch (id) {
    case "founder":
      // Gold crest: a planet with orbit ring and a crown star on top.
      defs = g("#ff8a5c", "#fff1a8", "#ffc24d");
      body = (
        <>
          <path d="M12 1.6l2.1 3.1 3.7.6-2.3 2.6.6 3.6L12 10l-4.1 1.5.6-3.6-2.3-2.6 3.7-.6z" fill={fill} />
          <circle cx="12" cy="15.6" r="5.2" fill={fill} />
          <ellipse cx="12" cy="15.6" rx="9.6" ry="2.6" fill="none" stroke={fill} strokeWidth="1.6" transform="rotate(-14 12 15.6)" />
          <circle cx="12" cy="15.6" r="2" fill="#fff" opacity="0.9" />
        </>
      );
      break;
    case "moderator":
      // Violet shield with a lightning check.
      defs = g("#5b8cff", "#c9a0ff", "#7c4dff");
      body = (
        <>
          <path d="M12 1.8l8 3v6.6c0 5-3.4 8.9-8 10.8-4.6-1.9-8-5.8-8-10.8V4.8z" fill={fill} />
          <path d="M7.6 12.2l3 3 5.8-6.4" stroke="#fff" strokeWidth="2.2" strokeLinecap="round" strokeLinejoin="round" fill="none" />
          {shine}
        </>
      );
      break;
    case "supporter":
      // Fiber pink heart with the Fiber spark: there from the first hour.
      defs = g("#b44cf2", "#ffd1ee", "#ff5fa2");
      body = (
        <>
          <path d="M12 21.2C6 17.3 2.4 13.8 2.4 9.4A5 5 0 0 1 12 7a5 5 0 0 1 9.6 2.4c0 4.4-3.6 7.9-9.6 11.8z" fill={fill} />
          <path d="M7.4 15.6c2.6-.4 5-2.6 6.6-6.6" stroke="#fff" strokeOpacity="0.85" strokeWidth="1.5" strokeLinecap="round" fill="none" />
          <circle cx="14.4" cy="8.4" r="1.7" fill="#fff" />
        </>
      );
      break;
    case "alpha":
      defs = g("#2ec4d6", "#b9f6ff", "#5b8cff");
      body = (
        <>
          <path d="M12 1.6l9 5.2v10.4l-9 5.2-9-5.2V6.8z" fill={fill} />
          <path d="M15.6 8.4c-.4 4.2-2 7.2-4.6 7.2-1.9 0-3-1.5-3-3.6 0-2.2 1.3-3.8 3.1-3.8 2.3 0 3 3.4 5 7.4" stroke="#fff" strokeWidth="1.8" strokeLinecap="round" fill="none" />
        </>
      );
      break;
    default: {
      // Bug Hunter tiers: green, blue, gold; more chevrons per tier.
      const tier = Number(id.slice(-1));
      defs = tier === 1 ? g("#1fa86b", "#b4ffd9", "#3ddc97") : tier === 2 ? g("#2b6dff", "#aee4ff", "#2ec4d6") : g("#ff8a5c", "#fff1a8", "#ffc24d");
      body = (
        <>
          <circle cx="12" cy="12" r="10.4" fill={fill} />
          <ellipse cx="12" cy="13.4" rx="3.4" ry="4.4" fill="#fff" />
          <circle cx="12" cy="8" r="2" fill="#fff" />
          <path d="M8.6 11.2 6 10M8.4 14H5.6M8.8 16.6 6.4 18M15.4 11.2 18 10M15.6 14h2.8M15.2 16.6l2.4 1.4" stroke="#fff" strokeWidth="1.3" strokeLinecap="round" />
          <path d="M12 10.4v7" stroke={fill} strokeWidth="1" />
          {tier >= 2 && <path d="M18.6 3.2l1.8 1.6 1.8-1.6" stroke="#fff" strokeWidth="1.3" strokeLinecap="round" strokeLinejoin="round" fill="none" />}
          {tier >= 3 && <path d="M1.8 3.2l1.8 1.6 1.8-1.6" stroke="#fff" strokeWidth="1.3" strokeLinecap="round" strokeLinejoin="round" fill="none" />}
        </>
      );
    }
  }
  return (
    <svg className={`badge-icon badge-icon--${id}`} width={size} height={size} viewBox="0 0 24 24" fill="none" aria-hidden="true">
      <defs>{defs}</defs>
      {body}
    </svg>
  );
}

/** Resolves the signed badges of an account (Alpha + verified team codes). */
export function useBadges(codes: string[] | undefined, accountId: string) {
  const [badges, setBadges] = useState<BadgeId[]>(["alpha"]);
  const key = (codes ?? []).join("|");
  useEffect(() => {
    let alive = true;
    void resolveBadges(codes, accountId).then((b) => alive && setBadges(b));
    return () => {
      alive = false;
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [key, accountId]);
  return badges;
}

/**
 * Badges on a profile: icons only, the name appears on hover. With more than
 * `max` badges the rest hides behind "+N", which opens all of them.
 */
export function BadgeRow({ badges, max = 4, size = 20 }: { badges: BadgeId[]; max?: number; size?: number }) {
  const [open, setOpen] = useState(false);
  const anchor = useRef<HTMLButtonElement>(null);
  const shown = badges.length > max ? badges.slice(0, max - 1) : badges;
  const hidden = badges.length - shown.length;
  return (
    <span className="badge-row">
      {shown.map((b) => (
        <span key={b} className="badge-chip" data-tip={badgeInfo(b).name} tabIndex={0}>
          <BadgeIcon id={b} size={size} />
        </span>
      ))}
      {hidden > 0 && (
        <button ref={anchor} className="badge-chip badge-chip--more" onClick={() => setOpen((v) => !v)} data-tip="Alle Abzeichen">
          +{hidden}
        </button>
      )}
      {open && anchor.current && <BadgePopover badges={badges} anchor={anchor.current} onClose={() => setOpen(false)} />}
    </span>
  );
}

function BadgePopover({ badges, anchor, onClose }: { badges: BadgeId[]; anchor: HTMLElement; onClose: () => void }) {
  const ref = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const down = (e: PointerEvent) => !ref.current?.contains(e.target as Node) && !anchor.contains(e.target as Node) && onClose();
    const key = (e: KeyboardEvent) => e.key === "Escape" && onClose();
    document.addEventListener("pointerdown", down);
    document.addEventListener("keydown", key);
    return () => {
      document.removeEventListener("pointerdown", down);
      document.removeEventListener("keydown", key);
    };
  }, [anchor, onClose]);
  const r = anchor.getBoundingClientRect();
  return createPortal(
    <div ref={ref} className="badge-pop" style={{ left: Math.min(r.left, window.innerWidth - 300), top: r.bottom + 8 }}>
      <span className="badge-pop__title">Abzeichen · {badges.length}</span>
      {badges.map((b) => {
        const info = badgeInfo(b);
        return (
          <div key={b} className="badge-pop__item">
            <BadgeIcon id={b} size={28} />
            <span>
              <strong>{info.name}</strong>
              <small>{info.desc}</small>
            </span>
          </div>
        );
      })}
    </div>,
    document.querySelector(".app") ?? document.body,
  );
}
