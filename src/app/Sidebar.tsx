import { useState } from "react";
import { Icon } from "../components/Icon";
import { FiberMark } from "../ui/FiberMark";
import { UnreadBadge } from "../ui/UnreadBadge";
import { ContextMenu } from "./ContextMenu";
import type { HomePage, Nav } from "./nav";
import { useSession } from "./session";
import { DiscoverSidebar } from "./views/Discover";

export function Sidebar({ nav, unreadChannel }: { nav: Nav; unreadChannel: (serverId: string, channelId: string) => number }) {
  return (
    <aside className="sidebar">
      {nav.view.kind === "home" ? <HomeSidebar nav={nav} /> : nav.view.kind === "discover" ? <DiscoverSidebar /> : <ServerSidebar nav={nav} unreadChannel={unreadChannel} />}
    </aside>
  );
}

function HomeSidebar({ nav }: { nav: Nav }) {
  const page = nav.view.kind === "home" ? nav.view.page : null;
  const item = (p: HomePage, label: string, icon: React.ReactNode, color: string, count = 0) => (
    <button
      className={`side-link${page === p ? " side-link--active" : ""}`}
      style={{ "--c": color } as React.CSSProperties}
      onClick={() => nav.go({ kind: "home", page: p })}
    >
      <span className="side-link__icon">{icon}</span>
      <span className="side-link__label">{label}</span>
      <UnreadBadge count={count} />
    </button>
  );
  return (
    <>
      <div className="sidebar__head">
        <button className="side-search" onClick={() => nav.open({ kind: "switcher" })}>
          <span>Finde oder starte ein Gespräch</span>
        </button>
      </div>
      <div className="sidebar__scroll">
        <div className="side-links">
          {item("friends", "Freunde", <Icon name="friends" />, "#3ddc97")}
          {item("requests", "Nachrichtenanfragen", <Icon name="inbox" />, "#ffc24d")}
          {item("fiber", "Fiber", <FiberMark size={20} />, "#ff7fd6")}
        </div>

        <div className="side-section">
          <span>Direktnachrichten</span>
          <button className="side-section__add glow-icon" aria-label="Unterhaltung starten" onClick={() => nav.go({ kind: "home", page: "friends" })}>
            <Icon name="plus" size={16} />
          </button>
        </div>
        <div className="dm-empty">
          {[0, 1, 2].map((i) => (
            <div className="dm-empty__ghost" key={i} style={{ opacity: 0.5 - i * 0.14 }}>
              <span className="dm-empty__dot" />
              <span className="dm-empty__bar" style={{ width: `${62 - i * 14}%` }} />
            </div>
          ))}
          <p>Hier erscheinen deine Direktnachrichten, sobald du Freunde hast.</p>
        </div>
      </div>
    </>
  );
}

function ServerSidebar({ nav, unreadChannel }: { nav: Nav; unreadChannel: (serverId: string, channelId: string) => number }) {
  const { data, account, deleteChannel } = useSession();
  const [menu, setMenu] = useState<{ x: number; y: number } | null>(null);
  if (nav.view.kind !== "server") return null;
  const { serverId, channelId } = nav.view;
  const server = data.servers.find((s) => s.id === serverId);
  if (!server) return null;
  const owner = server.ownerId === account.id;
  const text = server.channels.filter((c) => c.kind === "text");
  const voice = server.channels.filter((c) => c.kind === "voice");
  const activeId = channelId ?? text[0]?.id;

  const group = (title: string, kind: "text" | "voice", list: typeof text) => (
    <>
      <div className="side-section">
        <span>{title}</span>
        <button
          className="side-section__add glow-icon"
          aria-label={`${title}: Kanal erstellen`}
          onClick={() => nav.open({ kind: "channel-create", serverId, channelKind: kind })}
        >
          <Icon name="plus" size={16} />
        </button>
      </div>
      {list.map((c) => (
        <div key={c.id} className={`channel${c.id === activeId ? " channel--active" : ""}`}>
          <button className="channel__main" onClick={() => nav.go({ kind: "server", serverId, channelId: c.id })}>
            <Icon name={c.kind === "text" ? "hash" : "speaker"} size={18} />
            <span className="channel__name">{c.name}</span>
            <UnreadBadge count={unreadChannel(serverId, c.id)} />
          </button>
          {owner && (
            <button
              className="channel__action glow-icon"
              aria-label={`${c.name} löschen`}
              onClick={() => {
                if (c.id === activeId) nav.go({ kind: "server", serverId, channelId: null });
                void deleteChannel(serverId, c.id);
              }}
            >
              <Icon name="trash" size={15} />
            </button>
          )}
        </div>
      ))}
      {list.length === 0 && <p className="side-hint">Noch keine Kanäle.</p>}
    </>
  );

  return (
    <>
      <div className="sidebar__head">
        <button
          className="server-head"
          onClick={(e) => {
            const r = e.currentTarget.getBoundingClientRect();
            setMenu({ x: r.left + 8, y: r.bottom + 6 });
          }}
        >
          <span className="server-head__name">{server.name}</span>
          <Icon name="chevronDown" size={18} />
        </button>
      </div>
      <div className="sidebar__scroll">
        {group("Textkanäle", "text", text)}
        {group("Sprachkanäle", "voice", voice)}
      </div>
      {menu && (
        <ContextMenu
          x={menu.x}
          y={menu.y}
          onClose={() => setMenu(null)}
          items={[
            { label: "Leute einladen", icon: "link", disabled: true, onSelect: () => {} },
            { label: "Textkanal erstellen", icon: "hash", onSelect: () => nav.open({ kind: "channel-create", serverId, channelKind: "text" }) },
            { label: "Sprachkanal erstellen", icon: "speaker", onSelect: () => nav.open({ kind: "channel-create", serverId, channelKind: "voice" }) },
            { label: "Server bearbeiten", icon: "edit", onSelect: () => nav.open({ kind: "server-edit", serverId }) },
            { label: "Server löschen", icon: "trash", danger: true, disabled: !owner, onSelect: () => nav.open({ kind: "server-delete", serverId }) },
          ]}
        />
      )}
    </>
  );
}
