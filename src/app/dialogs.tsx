import { useEffect, useMemo, useState } from "react";
import { Icon } from "../components/Icon";
import { errorText, mediaUrl, type Server } from "../lib/api";
import { ImagePick } from "../ui/ImagePick";
import { Modal } from "../ui/Modal";
import type { Nav } from "./nav";
import { serverInitials } from "./ServerRail";
import { useSession } from "./session";

export const COLORS = ["#7c4dff", "#b44cf2", "#ff5fa2", "#ff8a5c", "#ffc24d", "#3ddc97", "#2ec4d6", "#5b8cff", "#8a849e"];

/** Create or edit a server: name, picture (GIF works) and colour. */
export function ServerDialog({ nav, server, onClose }: { nav: Nav; server?: Server; onClose: () => void }) {
  const s = useSession();
  const [name, setName] = useState(server?.name ?? `${s.account.displayName}s Server`);
  const [icon, setIcon] = useState<string | null>(server?.icon ?? null);
  const [color, setColor] = useState(server?.color ?? COLORS[Math.floor(Math.random() * 6)]);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const url = mediaUrl(icon);

  const submit = async () => {
    setBusy(true);
    setError(null);
    try {
      if (server) {
        await s.updateServer(server.id, name, icon, color);
      } else {
        const created = await s.createServer(name, icon, color);
        nav.go({ kind: "server", serverId: created.id, channelId: created.channels[0]?.id ?? null });
      }
      onClose();
    } catch (err) {
      setError(errorText(err));
      setBusy(false);
    }
  };

  return (
    <Modal
      title={server ? "Server bearbeiten" : "Eigenen Server erstellen"}
      lead={server ? undefined : "Gib deinem Server einen Namen und ein Bild. Beides kannst du später ändern. Der Server liegt auf deinem Gerät."}
      onClose={onClose}
      footer={
        <>
          <button className="btn btn--ghost" onClick={onClose}>
            Abbrechen
          </button>
          <button className="btn btn--primary" onClick={() => void submit()} disabled={busy || !name.trim()}>
            {server ? "Speichern" : "Erstellen"}
          </button>
        </>
      }
    >
      <div className="srvform">
        <ImagePick className="srvform__icon" label="Serverbild wählen" onPicked={setIcon} onError={setError}>
          <span className="srvform__preview" style={{ ["--srv" as string]: color }}>
            {url ? <img src={url} alt="" /> : <span>{serverInitials(name) || <Icon name="image" size={26} />}</span>}
          </span>
          <span className="srvform__upload">
            <Icon name="upload" size={14} />
          </span>
        </ImagePick>
        <div className="srvform__hint">
          PNG, JPG, WEBP oder GIF bis 10 MB.
          {icon && (
            <button className="linkbtn" onClick={() => setIcon(null)}>
              Bild entfernen
            </button>
          )}
        </div>
      </div>

      <label className="form-label">
        Servername
        <input className="input" value={name} maxLength={48} onChange={(e) => setName(e.target.value)} autoFocus onKeyDown={(e) => e.key === "Enter" && void submit()} />
      </label>

      <span className="form-label">Farbe</span>
      <div className="swatches">
        {COLORS.map((c) => (
          <button key={c} className={`swatch${c === color ? " swatch--on" : ""}`} style={{ background: c }} onClick={() => setColor(c)} aria-label={`Farbe ${c}`} />
        ))}
      </div>
      {error && <p className="form-error">{error}</p>}
    </Modal>
  );
}

export function DeleteServerDialog({ server, onClose, onDeleted }: { server: Server; onClose: () => void; onDeleted: () => void }) {
  const s = useSession();
  const [typed, setTyped] = useState("");
  return (
    <Modal
      title={`„${server.name}“ löschen`}
      lead="Alle Kanäle und Nachrichten dieses Servers werden von deinem Gerät gelöscht. Das kann nicht rückgängig gemacht werden."
      onClose={onClose}
      className="modal--danger"
      footer={
        <>
          <button className="btn btn--ghost" onClick={onClose}>
            Abbrechen
          </button>
          <button
            className="btn btn--danger"
            disabled={typed.trim() !== server.name}
            onClick={async () => {
              await s.deleteServer(server.id);
              onDeleted();
              onClose();
            }}
          >
            Server löschen
          </button>
        </>
      }
    >
      <label className="form-label">
        Gib zur Bestätigung den Servernamen ein
        <input className="input" value={typed} onChange={(e) => setTyped(e.target.value)} placeholder={server.name} autoFocus />
      </label>
    </Modal>
  );
}

export function ChannelDialog({ nav, serverId, initialKind, onClose }: { nav: Nav; serverId: string; initialKind: "text" | "voice"; onClose: () => void }) {
  const s = useSession();
  const [kind, setKind] = useState(initialKind);
  const [name, setName] = useState("");
  const [error, setError] = useState<string | null>(null);
  const submit = async () => {
    try {
      const id = await s.createChannel(serverId, name, kind);
      nav.go({ kind: "server", serverId, channelId: id });
      onClose();
    } catch (err) {
      setError(errorText(err));
    }
  };
  return (
    <Modal
      title="Kanal erstellen"
      onClose={onClose}
      footer={
        <>
          <button className="btn btn--ghost" onClick={onClose}>
            Abbrechen
          </button>
          <button className="btn btn--primary" disabled={!name.trim()} onClick={() => void submit()}>
            Kanal erstellen
          </button>
        </>
      }
    >
      <span className="form-label">Art</span>
      <div className="kindpick">
        {(["text", "voice"] as const).map((k) => (
          <button key={k} className={`kindpick__opt${kind === k ? " kindpick__opt--on" : ""}`} onClick={() => setKind(k)}>
            <Icon name={k === "text" ? "hash" : "speaker"} size={22} />
            <span>
              <strong>{k === "text" ? "Text" : "Sprache"}</strong>
              <small>{k === "text" ? "Nachrichten, Bilder, Links" : "Reden, zusammen abhängen"}</small>
            </span>
            <span className="kindpick__radio" />
          </button>
        ))}
      </div>
      <label className="form-label">
        Kanalname
        <span className="input-icon">
          <Icon name={kind === "text" ? "hash" : "speaker"} size={16} />
          <input
            className="input"
            value={name}
            maxLength={32}
            placeholder={kind === "text" ? "neuer-kanal" : "Lounge"}
            onChange={(e) => setName(kind === "text" ? e.target.value.toLowerCase().replace(/\s/g, "-") : e.target.value)}
            onKeyDown={(e) => e.key === "Enter" && name.trim() && void submit()}
            autoFocus
          />
        </span>
      </label>
      {error && <p className="form-error">{error}</p>}
    </Modal>
  );
}

/** Ctrl+K: jump to any server or channel. */
export function Switcher({ nav, onClose }: { nav: Nav; onClose: () => void }) {
  const { data } = useSession();
  const [q, setQ] = useState("");
  const [sel, setSel] = useState(0);
  const items = useMemo(() => {
    const all = [
      { label: "Freunde", sub: "Startseite", go: () => nav.go({ kind: "home", page: "friends" }), icon: "friends" as const },
      { label: "Nachrichtenanfragen", sub: "Startseite", go: () => nav.go({ kind: "home", page: "requests" }), icon: "inbox" as const },
      ...data.servers.flatMap((s) => [
        { label: s.name, sub: "Server", go: () => nav.go({ kind: "server", serverId: s.id, channelId: null }), icon: "globe" as const },
        ...s.channels.map((c) => ({
          label: c.name,
          sub: s.name,
          go: () => nav.go({ kind: "server", serverId: s.id, channelId: c.id }),
          icon: c.kind === "text" ? ("hash" as const) : ("speaker" as const),
        })),
      ]),
    ];
    const needle = q.trim().toLowerCase();
    return needle ? all.filter((i) => i.label.toLowerCase().includes(needle) || i.sub.toLowerCase().includes(needle)) : all;
  }, [q, data.servers, nav]);
  useEffect(() => setSel(0), [q]);
  return (
    <Modal onClose={onClose} width={540} className="switcher">
      <input
        className="switcher__input"
        autoFocus
        value={q}
        placeholder="Wohin willst du?"
        onChange={(e) => setQ(e.target.value)}
        onKeyDown={(e) => {
          if (e.key === "ArrowDown") setSel((v) => Math.min(v + 1, items.length - 1));
          else if (e.key === "ArrowUp") setSel((v) => Math.max(v - 1, 0));
          else if (e.key === "Enter" && items[sel]) {
            items[sel].go();
            onClose();
          }
        }}
      />
      <div className="switcher__list">
        {items.slice(0, 40).map((it, i) => (
          <button
            key={`${it.sub}-${it.label}-${i}`}
            className={`switcher__item${i === sel ? " switcher__item--on" : ""}`}
            onMouseEnter={() => setSel(i)}
            onClick={() => {
              it.go();
              onClose();
            }}
          >
            <Icon name={it.icon} size={18} />
            <span>{it.label}</span>
            <small>{it.sub}</small>
          </button>
        ))}
        {items.length === 0 && <p className="muted switcher__none">Nichts gefunden.</p>}
      </div>
    </Modal>
  );
}
