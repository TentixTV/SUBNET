import type { ReactNode } from "react";

/** Empty state art: a lone planet with an orbit that still waits for company. */
export function Empty({ title, children, action }: { title: string; children?: ReactNode; action?: ReactNode }) {
  return (
    <div className="empty">
      <svg className="empty__art" viewBox="0 0 220 150" aria-hidden="true">
        <defs>
          <radialGradient id="empty-planet" cx="38%" cy="32%" r="70%">
            <stop offset="0" stopColor="#b9a2ff" />
            <stop offset="0.55" stopColor="#6c43e0" />
            <stop offset="1" stopColor="#2a1a5e" />
          </radialGradient>
        </defs>
        <ellipse cx="110" cy="78" rx="92" ry="30" className="empty__orbit" transform="rotate(-12 110 78)" />
        <circle cx="110" cy="76" r="30" fill="url(#empty-planet)" />
        <ellipse cx="110" cy="78" rx="92" ry="30" className="empty__orbit empty__orbit--front" transform="rotate(-12 110 78)" />
        <circle cx="196" cy="62" r="5" className="empty__moon" />
        <circle cx="34" cy="30" r="1.4" className="empty__star" />
        <circle cx="182" cy="22" r="1.1" className="empty__star" />
        <circle cx="58" cy="128" r="1.2" className="empty__star" />
      </svg>
      <h3>{title}</h3>
      {children && <p>{children}</p>}
      {action}
    </div>
  );
}

export function PageHead({ icon, title, children }: { icon: ReactNode; title: string; children?: ReactNode }) {
  return (
    <header className="page-head">
      <span className="page-head__icon">{icon}</span>
      <h1 className="page-head__title">{title}</h1>
      {children && <span className="page-head__sep" />}
      {children}
    </header>
  );
}
