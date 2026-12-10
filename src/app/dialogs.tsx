import { useEffect, useMemo, useState } from "react";
import { Icon } from "../components/Icon";
import { errorText, mediaUrl, type Server } from "../lib/api";
import { ImagePick } from "../ui/ImagePick";
import { TemplateIcon } from "../ui/TemplateIcon";
import { Modal } from "../ui/Modal";
import type { Nav } from "./nav";
import { serverInitials } from "./ServerRail";
import { useSession } from "./session";

export const COLORS = ["#7c4dff", "#b44cf2", "#ff5fa2", "#ff8a5c", "#ffc24d", "#3ddc97", "#2ec4d6", "#5b8cff", "#8a849e"];

/** Server templates: a starting set of channels on top of #allgemein and Lounge. */
export const TEMPLATES = [
  { id: "self", label: "Selbst erstellen", text: [] as string[], voice: [] as string[], color: "#7c4dff" },
  { id: "gaming", label: "Gaming", text: ["clips", "mitspieler-suche"], voice: ["Squad 1", "Squad 2"], color: "#5b8cff" },
  { id: "friends", label: "Freunde", text: ["memes", "pläne"], voice: ["Abhängen"], color: "#ff5fa2" },
  { id: "study", label: "Lerngruppe", text: ["aufgaben", "ressourcen", "fragen"], voice: ["Lernraum"], color: "#3ddc97" },
  { id: "school", label: "Schulklub", text: ["ankündigungen", "termine"], voice: ["Treffen"], color: "#2ec4d6" },
  { id: "creator", label: "Creator & Community", text: ["ankündigungen", "fan-art", "vorschläge"], voice: ["Bühne"], color: "#ff8a5c" },
  { id: "music", label: "Musik", text: ["empfehlungen", "eigene-tracks"], voice: ["Listening Party"], color: "#b44cf2" },
] as const;
type Template = (typeof TEMPLATES)[number];

/** "Add a server": pick a template or join with an invite, then the details. */
export function ServerDialog({ nav, server, onClose }: { nav: Nav; server?: Server; onClose: () => void }) {
  const [step, setStep] = useState<"pick" | "join" | "details">(server ? "details" : "pick");
  const [template, setTemplate] = useState<Template>(TEMPLATES[0]);
  if (step === "pick")
    return (
      <PickServerDialog
        onClose={onClose}
        onPick={(t) => {
          setTemplate(t);
          setStep("details");
        }}
        onJoin={() => setStep("join")}
      />
    );
  if (step === "join") return <JoinServerDialog nav={nav} onClose={onClose} onBack={() => setStep("pick")} />;
  return <ServerDetailsDialog nav={nav} server={server} template={template} onClose={onClose} onBack={server ? undefined : () => setStep("pick")} />;
}

function PickServerDialog({ onClose, onPick, onJoin }: { onClose: () => void; onPick: (t: Template) => void; onJoin: () => void }) {
  return (
    <Modal title="Deinen Server erstellen" lead="Dein Server ist der Ort, an dem du mit deinen Leuten abhängst. Er liegt auf deinem Gerät, kein fremder Server liest mit." onClose={onClose} className="srv-pick">
      <button className="pick-row pick-row--main" onClick={() => onPick(TEMPLATES[0])}>
        <span className="pick-row__emoji" style={{ ["--c" as string]: TEMPLATES[0].color }}><TemplateIcon id="self" color={TEMPLATES[0].color} /></span>
        {TEMPLATES[0].label}
        <Icon name="chevronRight" size={18} />
      </button>
      <span className="pick-label">Mit einer Vorlage starten</span>
      <div className="pick-list">
        {TEMPLATES.slice(1).map((t) => (
          <button key={t.id} className="pick-row" onClick={() => onPick(t)} style={{ ["--c" as string]: t.color }}>
            <span className="pick-row__emoji"><TemplateIcon id={t.id} color={t.color} /></span>
            <span className="pick-row__text">
              {t.label}
              <small>{["allgemein", ...t.text].map((c) => "#" + c).join("  ")}</small>
            </span>
            <Icon name="chevronRight" size={18} />
          </button>
        ))}
      </div>
      <div className="pick-invite">
        <strong>Hast du schon eine Einladung?</strong>
        <button className="btn btn--ghost btn--block" onClick={onJoin}>
          Einem Server beitreten
        </button>
      </div>
    </Modal>
  );
}

const INVITE_RE = /^(?:subnet:\/\/join\/)?([A-Za-z0-9]{6,12})$/;

function JoinServerDialog({ nav, onClose, onBack }: { nav: Nav; onClose: () => void; onBack: () => void }) {
  const [value, setValue] = useState("");
  const [msg, setMsg] = useState<string | null>(null);
  const join = () => {
    const m = INVITE_RE.exec(value.trim());
    if (!m) return setMsg("Das ist keine gültige Einladung. Sie sieht aus wie in den Beispielen unten.");
    setMsg(`Einladung ${m[1]} erkannt. Beitreten über Einladungen geht live, sobald SUBNET Geräte miteinander verbindet.`);
  };
  return (
    <Modal
      title="Einem Server beitreten"
      lead="Gib unten eine Einladung ein, um einem bestehenden Server beizutreten."
      onClose={onClose}
      className="srv-join"
      footer={
        <>
          <button className="linkbtn srv-join__back" onClick={onBack}>
            Zurück
          </button>
          <button className="btn btn--primary" onClick={join} disabled={!value.trim()}>
            Server beitreten
          </button>
        </>
      }
    >
      <label className="form-label">
        <span>
          Einladung <span className="req">*</span>
        </span>
        <input className="input" value={value} onChange={(e) => { setValue(e.target.value); setMsg(null); }} placeholder="subnet://join/Orb1tCrew" autoFocus onKeyDown={(e) => e.key === "Enter" && join()} />
      </label>
      {msg && <p className={msg.startsWith("Einladung") ? "form-ok" : "form-error"}>{msg}</p>}
      <span className="pick-label">Einladungen sehen so aus</span>
      <div className="invite-examples">
        {["Orb1tCrew", "subnet://join/Orb1tCrew", "subnet://join/LofiEcke7"].map((e) => (
          <button key={e} className="invite-example" onClick={() => setValue(e)}>
            {e}
          </button>
        ))}
      </div>
      <button
        className="discover-card"
        onClick={() => {
          nav.go({ kind: "discover" });
          onClose();
        }}
      >
        <span className="discover-card__icon">
          <Icon name="compass" size={22} />
        </span>
        <span>
          <strong>Du hast keine Einladung?</strong>
          <small>Schau dir unter „Entdecken“ öffentliche Communitys an.</small>
        </span>
        <Icon name="chevronRight" size={18} />
      </button>
    </Modal>
  );
}

/** Create or edit a server: name, picture (GIF works) and colour. */
function ServerDetailsDialog({ nav, server, template, onClose, onBack }: { nav: Nav; server?: Server; template: Template; onClose: () => void; onBack?: () => void }) {
  const s = useSession();
  const [name, setName] = useState(server?.name ?? (template.id === "self" ? `${s.account.displayName}s Server` : `${s.account.displayName}s ${template.label}`));
  const [icon, setIcon] = useState<string | null>(server?.icon ?? null);
  const [color, setColor] = useState(server?.color ?? (template.id === "self" ? COLORS[Math.floor(Math.random() * 6)] : template.color));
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
        for (const c of template.text) await s.createChannel(created.id, c, "text");
        for (const c of template.voice) await s.createChannel(created.id, c, "voice");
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
          <button className="btn btn--ghost" onClick={onBack ?? onClose}>
            {onBack ? "Zurück" : "Abbrechen"}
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
