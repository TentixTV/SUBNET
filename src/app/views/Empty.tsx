import type { ReactNode } from "react";

/** Empty state art: a lone planet with an orbit that still waits for company. */
export function Empty({ title, children, action }: { title: string; children?: ReactNode; action?: ReactNode }) {
  return (
    <div className="empty">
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
