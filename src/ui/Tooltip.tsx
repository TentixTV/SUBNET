import { useEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import "./tooltip.css";

/**
 * SUBNET's own hover bubbles. Any element with `data-tip="Text"` gets one, so
 * the app never shows the system tooltip. Optional `data-tip-bg`,
 * `data-tip-fg` and `data-tip-accent` restyle the bubble (used by the
 * self-designed status), `data-tip-side="bottom|right"` moves it.
 */
interface Tip {
  text: string;
  x: number;
  y: number;
  side: "top" | "bottom" | "right";
  bg?: string;
  fg?: string;
  accent?: string;
}

export function TooltipLayer() {
  const [tip, setTip] = useState<Tip | null>(null);
  const current = useRef<HTMLElement | null>(null);
  const timer = useRef<number | undefined>(undefined);

  useEffect(() => {
    const hide = () => {
      window.clearTimeout(timer.current);
      current.current = null;
      setTip(null);
    };
    const over = (e: PointerEvent) => {
      const el = (e.target as HTMLElement | null)?.closest?.("[data-tip]") as HTMLElement | null;
      if (el === current.current) return;
      window.clearTimeout(timer.current);
      current.current = el;
      if (!el) return setTip(null);
      const text = el.dataset.tip;
      if (!text) return setTip(null);
      timer.current = window.setTimeout(() => {
        if (current.current !== el || !el.isConnected) return;
        const r = el.getBoundingClientRect();
        let side = (el.dataset.tipSide as Tip["side"]) || "top";
        if (side === "top" && r.top < 44) side = "bottom";
        const pos =
          side === "right"
            ? { x: r.right + 10, y: r.top + r.height / 2 }
            : side === "bottom"
              ? { x: r.left + r.width / 2, y: r.bottom + 8 }
              : { x: r.left + r.width / 2, y: r.top - 8 };
        setTip({ text, side, ...pos, bg: el.dataset.tipBg, fg: el.dataset.tipFg, accent: el.dataset.tipAccent });
      }, 280);
    };
    document.addEventListener("pointerover", over);
    document.addEventListener("pointerdown", hide, true);
    window.addEventListener("blur", hide);
    window.addEventListener("scroll", hide, true);
    return () => {
      document.removeEventListener("pointerover", over);
      document.removeEventListener("pointerdown", hide, true);
      window.removeEventListener("blur", hide);
      window.removeEventListener("scroll", hide, true);
    };
  }, []);

  if (!tip) return null;
  const style = {
    left: tip.x,
    top: tip.y,
    ...(tip.bg ? { ["--tip-bg" as string]: tip.bg } : {}),
    ...(tip.fg ? { ["--tip-fg" as string]: tip.fg } : {}),
    ...(tip.accent ? { ["--tip-accent" as string]: tip.accent } : {}),
  };
  return createPortal(
    <div className={`tip tip--${tip.side}${tip.accent ? " tip--custom" : ""}`} style={style} role="tooltip">
      {tip.text}
    </div>,
    document.body,
  );
}
