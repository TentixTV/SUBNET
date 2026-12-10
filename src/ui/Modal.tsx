import { useEffect, type ReactNode } from "react";
import { createPortal } from "react-dom";
import { Icon } from "../components/Icon";

interface Props {
  title?: string;
  lead?: ReactNode;
  onClose: () => void;
  children: ReactNode;
  footer?: ReactNode;
  width?: number;
  className?: string;
}

/** Centered dialog. Esc or a click on the backdrop closes it. */
export function Modal({ title, lead, onClose, children, footer, width = 460, className }: Props) {
  useEffect(() => {
    const key = (e: KeyboardEvent) => e.key === "Escape" && onClose();
    window.addEventListener("keydown", key);
    return () => window.removeEventListener("keydown", key);
  }, [onClose]);

  return createPortal(
    <div className="modal-backdrop" onMouseDown={(e) => e.target === e.currentTarget && onClose()}>
      <div className={`modal ${className ?? ""}`} style={{ width }} role="dialog" aria-modal="true" aria-label={title}>
        <button className="modal__close glow-icon" onClick={onClose} aria-label="Schließen">
          <Icon name="close" size={18} />
        </button>
        {title && <h2 className="modal__title">{title}</h2>}
        {lead && <p className="modal__lead">{lead}</p>}
        <div className="modal__body">{children}</div>
        {footer && <div className="modal__footer">{footer}</div>}
      </div>
    </div>,
    document.querySelector(".app") ?? document.body,
  );
}
