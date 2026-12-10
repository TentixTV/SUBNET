import { useState } from "react";
import { Icon } from "../components/Icon";
import { mediaUrl, type Server } from "../lib/api";
import { UnreadBadge } from "../ui/UnreadBadge";
import mark from "../../assets/brand/subnet-mark.png";
import { ContextMenu } from "./ContextMenu";
import type { Nav } from "./nav";
import { useSession } from "./session";

export const serverInitials = (name: string) =>
  name
    .split(/\s+/)
    .filter(Boolean)
    .slice(0, 2)
    .map((w) => [...w][0])
    .join("")
    .toUpperCase();

/** Left rail: home, the user's servers, and the button to create one. */
export function ServerRail({ nav, unread }: { nav: Nav; unread: (s: Server) => number }) {
  const { data, account } = useSession();
  const [tip, setTip] = useState<{ label: string; y: number } | null>(null);
  const [menu, setMenu] = useState<{ x: number; y: number; server: Server } | null>(null);
  const homeActive = nav.view.kind === "home";

  const hover = (label: string) => ({
    onMouseEnter: (e: React.MouseEvent) => {
      const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
      setTip({ label, y: r.top + r.height / 2 });
    },
    onMouseLeave: () => setTip(null),
  });

  return (
    <nav className="rail" aria-label="Server">
      <div className={`rail__item${homeActive ? " rail__item--active" : ""}`}>
        <button
          className="rail__btn rail__btn--home"
          onClick={() => nav.go({ kind: "home", page: "friends" })}
          aria-label="Direktnachrichten"
          {...hover("Direktnachrichten")}
        >
          <img src={mark} alt="" draggable={false} />
        </button>
        <OrbitRing />
      </div>

      <div className="rail__sep" />

      <div className="rail__list">
        {data.servers.map((s) => {
          const active = nav.view.kind === "server" && nav.view.serverId === s.id;
          const icon = mediaUrl(s.icon);
          const count = unread(s);
          return (
            <div key={s.id} className={`rail__item${active ? " rail__item--active" : ""}`}>
              <button
                className="rail__btn"
                style={{ ["--srv" as string]: s.color }}
                aria-label={s.name}
                onClick={() => nav.go({ kind: "server", serverId: s.id, channelId: null })}
                onContextMenu={(e) => {
                  e.preventDefault();
                  setTip(null);
                  setMenu({ x: e.clientX, y: e.clientY, server: s });
                }}
                {...hover(s.name)}
              >
                {icon ? <img src={icon} alt="" draggable={false} /> : <span className="rail__initials">{serverInitials(s.name)}</span>}
              </button>
              <OrbitRing />
              <UnreadBadge count={count} />
            </div>
          );
        })}

        <div className="rail__item">
          <button
            className="rail__btn rail__btn--add"
            aria-label="Server erstellen"
            onClick={() => nav.open({ kind: "server-create" })}
            {...hover("Server erstellen")}
          >
            <Icon name="plus" size={22} />
          </button>
          <button
            className={`rail__btn rail__btn--add rail__btn--discover${nav.view.kind === "discover" ? " rail__btn--on" : ""}`}
            aria-label="Server entdecken"
            onClick={() => nav.go({ kind: "discover" })}
            {...hover("Server entdecken")}
          >
            <Icon name="compass" size={22} />
          </button>
        </div>
      </div>

      {tip && (
        <div className="rail__tip" style={{ top: tip.y }}>
          {tip.label}
        </div>
      )}

      {menu && (
        <ContextMenu
          x={menu.x}
          y={menu.y}
          onClose={() => setMenu(null)}
          items={[
            { label: "Kanal erstellen", icon: "plus", onSelect: () => nav.open({ kind: "channel-create", serverId: menu.server.id, channelKind: "text" }) },
            { label: "Server bearbeiten", icon: "edit", onSelect: () => nav.open({ kind: "server-edit", serverId: menu.server.id }) },
            {
              label: "Server löschen",
              icon: "trash",
              danger: true,
              disabled: menu.server.ownerId !== account.id,
              onSelect: () => nav.open({ kind: "server-delete", serverId: menu.server.id }),
            },
          ]}
        />
      )}
    </nav>
  );
}

/** The active marker: a thin orbit arc around the icon instead of a side pill. */
function OrbitRing() {
  return (
    <svg className="rail__orbit" viewBox="0 0 64 64" aria-hidden="true">
      <circle cx="32" cy="32" r="29" pathLength="100" />
      <circle className="rail__orbit-dot" cx="32" cy="3" r="2.6" />
    </svg>
  );
}
