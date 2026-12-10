import { useEffect, useId, useRef } from "react";
import { DEFAULT_BUBBLE, STATUS_GRID, type PresenceKind, type StatusDesign } from "../lib/api";

export const PRESENCE_LABEL: Record<PresenceKind, string> = {
  online: "Online",
  busy: "Beschäftigt",
  dnd: "Nicht stören",
  offline: "Offline",
  custom: "Eigener Status",
};

export const PRESENCE_HINT: Record<PresenceKind, string> = {
  online: "Du bist da.",
  busy: "Nachrichten kommen an, du antwortest später.",
  dnd: "Keine Nachrichten und keine Töne.",
  offline: "Du wirkst für andere abgemeldet.",
  custom: "Dein eigener, selbst gezeichneter Punkt.",
};

/** Unpacks a 0xRRGGBBAA pixel. */
export const unpack = (p: number) => [(p >>> 24) & 255, (p >>> 16) & 255, (p >>> 8) & 255, p & 255] as const;

/** True when a grid cell lies inside the round status dot. */
export const inCircle = (i: number) => {
  const x = (i % STATUS_GRID) + 0.5 - STATUS_GRID / 2;
  const y = Math.floor(i / STATUS_GRID) + 0.5 - STATUS_GRID / 2;
  return Math.hypot(x, y) <= STATUS_GRID / 2;
};

/** Draws one frame of a status design onto a 16×16 canvas, clipped to the circle. */
export function drawFrame(canvas: HTMLCanvasElement, frame: number[]) {
  const ctx = canvas.getContext("2d");
  if (!ctx) return;
  const img = ctx.createImageData(STATUS_GRID, STATUS_GRID);
  frame.forEach((p, i) => inCircle(i) && img.data.set(unpack(p), i * 4));
  ctx.putImageData(img, 0, 0);
}

/** Name shown for a custom status. */
export const designName = (d?: StatusDesign | null) => d?.name?.trim() || PRESENCE_LABEL.custom;

/** Plays a status design (static when it has a single frame). */
export function DesignCanvas({ design, className }: { design: StatusDesign; className?: string }) {
  const ref = useRef<HTMLCanvasElement>(null);
  useEffect(() => {
    const c = ref.current;
    if (!c || design.frames.length === 0) return;
    let i = 0;
    drawFrame(c, design.frames[0]);
    if (design.frames.length < 2) return;
    const t = window.setInterval(() => {
      i = (i + 1) % design.frames.length;
      drawFrame(c, design.frames[i]);
    }, 1000 / Math.max(1, design.fps));
    return () => window.clearInterval(t);
  }, [design]);
  return <canvas ref={ref} width={STATUS_GRID} height={STATUS_GRID} className={`pixel ${className ?? ""}`} />;
}

/**
 * The status shapes: a calm solid green dot, a yellow crescent, a red dot with
 * a bar, a thick empty grey ring, or the user's own animated design.
 */
export function StatusGlyph({ kind, design, size = 12 }: { kind: PresenceKind; design?: StatusDesign | null; size?: number }) {
  const id = useId();
  if (kind === "custom" && design) {
    return (
      <span className="status-glyph status-glyph--design" style={{ width: size, height: size }}>
        <DesignCanvas design={design} />
      </span>
    );
  }
  return (
    <svg className={`status-glyph status-glyph--${kind}`} width={size} height={size} viewBox="0 0 16 16" aria-hidden="true">
      {kind === "online" && <circle cx="8" cy="8" r="8" fill="var(--st-online)" />}
      {kind === "busy" && (
        <>
          <mask id={id}>
            <rect width="16" height="16" fill="#fff" />
            <circle cx="4.2" cy="4.6" r="6.4" fill="#000" />
          </mask>
          <circle cx="8" cy="8" r="8" fill="var(--st-busy)" mask={`url(#${id})`} />
        </>
      )}
      {kind === "dnd" && (
        <>
          <mask id={id}>
            <rect width="16" height="16" fill="#fff" />
            <rect x="3.4" y="6.4" width="9.2" height="3.2" rx="1.6" fill="#000" />
          </mask>
          <circle cx="8" cy="8" r="8" fill="var(--st-dnd)" mask={`url(#${id})`} />
        </>
      )}
      {(kind === "offline" || (kind === "custom" && !design)) && (
        <circle cx="8" cy="8" r="5.5" fill="none" stroke="var(--st-offline)" strokeWidth="5" />
      )}
    </svg>
  );
}

/** Status dot with a cut-out ring in the colour of the surface behind it. */
export function StatusDot({
  kind,
  design,
  size = 12,
  title,
}: {
  kind: PresenceKind;
  design?: StatusDesign | null;
  size?: number;
  title?: string;
}) {
  return (
    <span className="status-dot" {...statusTip(kind, design, title)}>
      <StatusGlyph kind={kind} design={design} size={size} />
    </span>
  );
}

/** Hover-bubble attributes for a status: the custom one uses the user's own bubble design. */
export function statusTip(kind: PresenceKind, design?: StatusDesign | null, title?: string) {
  if (kind === "custom" && design) {
    const b = design.bubble ?? DEFAULT_BUBBLE;
    return { "data-tip": title ?? designName(design), "data-tip-bg": b.bg, "data-tip-fg": b.fg, "data-tip-accent": b.accent };
  }
  return { "data-tip": title ?? PRESENCE_LABEL[kind] };
}
