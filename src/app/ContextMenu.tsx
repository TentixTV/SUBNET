import { useEffect, useRef } from "react";
import { createPortal } from "react-dom";
import { Icon, type IconName } from "../components/Icon";

export interface MenuItem {
  label: string;
  icon?: IconName;
  danger?: boolean;
  disabled?: boolean;
  onSelect: () => void;
}

/** Small floating menu at a screen position; closes on outside click or Esc. */
export function ContextMenu({ x, y, items, onClose }: { x: number; y: number; items: MenuItem[]; onClose: () => void }) {
  const ref = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const down = (e: MouseEvent) => !ref.current?.contains(e.target as Node) && onClose();
    const key = (e: KeyboardEvent) => e.key === "Escape" && onClose();
    window.addEventListener("mousedown", down);
    window.addEventListener("keydown", key);
    return () => {
      window.removeEventListener("mousedown", down);
      window.removeEventListener("keydown", key);
    };
  }, [onClose]);
  const left = Math.min(x, window.innerWidth - 220);
  const top = Math.min(y, window.innerHeight - items.length * 38 - 16);
  return createPortal(
    <div className="ctxmenu" ref={ref} style={{ left, top }} role="menu">
      {items.map((it) => (
        <button
          key={it.label}
          role="menuitem"
          className={`ctxmenu__item${it.danger ? " ctxmenu__item--danger" : ""}`}
          disabled={it.disabled}
          onClick={() => {
            onClose();
            it.onSelect();
          }}
        >
          <span>{it.label}</span>
          {it.icon && <Icon name={it.icon} size={16} />}
        </button>
      ))}
    </div>,
    document.querySelector(".app") ?? document.body,
  );
}
