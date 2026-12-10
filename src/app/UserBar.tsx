import { useEffect, useRef, useState } from "react";
import { Icon } from "../components/Icon";
import { mediaUrl, type PresenceKind } from "../lib/api";
import { Avatar } from "../ui/Avatar";
import { Modal } from "../ui/Modal";
import { PRESENCE_HINT, PRESENCE_LABEL, StatusGlyph } from "../ui/StatusDot";
import type { Nav } from "./nav";
import { useSession } from "./session";

const DURATIONS: { label: string; secs: number | null }[] = [
  { label: "30 Minuten", secs: 30 * 60 },
  { label: "1 Stunde", secs: 3600 },
  { label: "6 Stunden", secs: 6 * 3600 },
  { label: "24 Stunden", secs: 24 * 3600 },
  { label: "3 Tage", secs: 3 * 86400 },
  { label: "7 Tage", secs: 7 * 86400 },
  { label: "Bis ich es wieder ausschalte", secs: null },
];

export function untilText(until: number | null) {
  if (!until) return null;
  const d = new Date(until * 1000);
  const sameDay = d.toDateString() === new Date().toDateString();
  const time = d.toLocaleTimeString("de-DE", { hour: "2-digit", minute: "2-digit" });
  return sameDay ? `bis ${time} Uhr` : `bis ${d.toLocaleDateString("de-DE", { weekday: "short", day: "numeric", month: "short" })}, ${time} Uhr`;
}

/** The floating profile bar at the bottom left: you, your status, mic, sound, settings. */
export function UserBar({ nav }: { nav: Nav }) {
  const s = useSession();
  const { account, data } = s;
  const [menu, setMenu] = useState(false);
  const { micMuted, deafened } = data.settings;
  const statusLine = data.profile.statusText || PRESENCE_LABEL[data.presence.kind];

  const toggleMic = () => {
    if (deafened) {
      void s.setSettings({ deafened: false, micMuted: false });
      s.sound("undeafen");
      return;
    }
    void s.setSettings({ micMuted: !micMuted });
    s.sound(micMuted ? "unmute" : "mute");
  };
  const toggleDeafen = () => {
    void s.setSettings({ deafened: !deafened });
    s.sound(deafened ? "undeafen" : "deafen");
  };

  useEffect(() => {
    const key = (e: KeyboardEvent) => {
      if (!e.ctrlKey || !e.shiftKey) return;
      if (e.key.toLowerCase() === "m") {
        e.preventDefault();
        toggleMic();
      } else if (e.key.toLowerCase() === "d") {
        e.preventDefault();
        toggleDeafen();
      }
    };
    window.addEventListener("keydown", key);
    return () => window.removeEventListener("keydown", key);
  });

  return (
    <div className="userbar">
      <button className="userbar__me" onClick={() => setMenu((v) => !v)} aria-label="Profil und Status">
        <Avatar
          name={account.displayName}
          image={data.profile.avatar}
          accent={data.profile.accentColor}
          size={38}
          presence={data.presence.kind}
          design={data.statusDesign}
        />
        <span className="userbar__text">
          <span className="userbar__name">{account.displayName}</span>
          <span className="userbar__sub">
            <span className="userbar__status">{statusLine}</span>
            <span className="userbar__handle">@{account.username}</span>
          </span>
        </span>
      </button>
      <div className="userbar__controls">
        <button
          className={`ubtn glow-icon${micMuted || deafened ? " ubtn--off" : ""}`}
          onClick={toggleMic}
          aria-label={micMuted || deafened ? "Stummschaltung aufheben" : "Stummschalten"}
          title={micMuted || deafened ? "Stummschaltung aufheben (Strg+Shift+M)" : "Stummschalten (Strg+Shift+M)"}
        >
          <Icon name={micMuted || deafened ? "micOff" : "mic"} size={19} />
        </button>
        <button
          className={`ubtn glow-icon${deafened ? " ubtn--off" : ""}`}
          onClick={toggleDeafen}
          aria-label={deafened ? "Ton an" : "Ton aus"}
          title={deafened ? "Ton an (Strg+Shift+D)" : "Ton aus (Strg+Shift+D)"}
        >
          <Icon name={deafened ? "headphonesOff" : "headphones"} size={19} />
        </button>
        <button
          className="ubtn ubtn--gear glow-icon"
          onClick={() => nav.open({ kind: "settings", section: "account" })}
          aria-label="Einstellungen"
          title="Einstellungen (Strg+,)"
        >
          <Icon name="settings" size={19} />
        </button>
      </div>
      {menu && <ProfileMenu nav={nav} onClose={() => setMenu(false)} />}
    </div>
  );
}

function ProfileMenu({ nav, onClose }: { nav: Nav; onClose: () => void }) {
  const s = useSession();
  const { account, data } = s;
  const ref = useRef<HTMLDivElement>(null);
  const [ask, setAsk] = useState<PresenceKind | null>(null);
  const [statusText, setStatusText] = useState(data.profile.statusText);
  const banner = mediaUrl(data.profile.banner);

  useEffect(() => {
    const down = (e: MouseEvent) => {
      if (ask) return;
      const t = e.target as HTMLElement;
      if (!ref.current?.contains(t) && !t.closest(".userbar__me")) onClose();
    };
    const key = (e: KeyboardEvent) => e.key === "Escape" && !ask && onClose();
    window.addEventListener("mousedown", down);
    window.addEventListener("keydown", key);
    return () => {
      window.removeEventListener("mousedown", down);
      window.removeEventListener("keydown", key);
    };
  }, [onClose, ask]);

  const pick = (kind: PresenceKind) => {
    if (kind === "dnd" || kind === "offline") return setAsk(kind);
    if (kind === "custom") {
      onClose();
      if (data.statusDesign) void s.setPresence("custom", null);
      else nav.open({ kind: "studio" });
      return;
    }
    void s.setPresence(kind, null);
  };

  const saveStatusText = () => {
    if (statusText.trim() !== data.profile.statusText) void s.setProfile({ ...data.profile, statusText: statusText.trim().slice(0, 64) });
  };

  const kinds: PresenceKind[] = ["online", "busy", "dnd", "offline", "custom"];

  return (
    <>
      <div className="pmenu" ref={ref}>
        <div
          className="pmenu__banner"
          style={banner ? { backgroundImage: `url(${banner})` } : { ["--accent" as string]: data.profile.accentColor }}
        />
        <div className="pmenu__avatar">
          <Avatar
            name={account.displayName}
            image={data.profile.avatar}
            accent={data.profile.accentColor}
            size={76}
            presence={data.presence.kind}
            design={data.statusDesign}
          />
        </div>
        <div className="pmenu__id">
          <div className="pmenu__name">{account.displayName}</div>
          <div className="pmenu__handle">
            @{account.username}
            <ProfileBadges />
          </div>
          {data.profile.bio && <p className="pmenu__bio">{data.profile.bio}</p>}
        </div>

        <label className="pmenu__statustext">
          <Icon name="smile" size={16} />
          <input
            value={statusText}
            maxLength={64}
            placeholder="Statustext festlegen"
            onChange={(e) => setStatusText(e.target.value)}
            onBlur={saveStatusText}
            onKeyDown={(e) => e.key === "Enter" && (e.currentTarget as HTMLInputElement).blur()}
          />
        </label>

        <div className="pmenu__list" role="menu">
          {kinds.map((k) => {
            const current = data.presence.kind === k;
            return (
              <button key={k} className={`pmenu__status${current ? " pmenu__status--on" : ""}`} onClick={() => pick(k)} role="menuitemradio" aria-checked={current}>
                <StatusGlyph kind={k} design={k === "custom" ? data.statusDesign : undefined} size={14} />
                <span className="pmenu__status-text">
                  <span>{PRESENCE_LABEL[k]}</span>
                  <small>
                    {current && data.presence.until ? untilText(data.presence.until) : k === "custom" && !data.statusDesign ? "Im Status-Studio zeichnen" : PRESENCE_HINT[k]}
                  </small>
                </span>
                {(k === "dnd" || k === "offline" || k === "custom") && <Icon name="chevronRight" size={16} />}
              </button>
            );
          })}
          {data.statusDesign && (
            <button
              className="pmenu__link"
              onClick={() => {
                onClose();
                nav.open({ kind: "studio" });
              }}
            >
              <Icon name="palette" size={16} /> Eigenen Status bearbeiten
            </button>
          )}
        </div>

        <div className="pmenu__foot">
          <button
            className="pmenu__link"
            onClick={() => {
              onClose();
              nav.open({ kind: "settings", section: "profile" });
            }}
          >
            <Icon name="edit" size={16} /> Profil bearbeiten
          </button>
          <button className="pmenu__link pmenu__link--danger" onClick={() => void s.signOut()}>
            <Icon name="logout" size={16} /> Abmelden
          </button>
        </div>
      </div>

      {ask && (
        <Modal
          title={ask === "dnd" ? "Nicht stören" : "Offline erscheinen"}
          lead={
            ask === "dnd"
              ? "Solange das läuft, bekommst du keine Nachrichten-Töne und keine Hinweise. Wie lange?"
              : "Für andere wirkst du abgemeldet, du kannst SUBNET aber normal nutzen. Wie lange?"
          }
          onClose={() => setAsk(null)}
          width={420}
        >
          <div className="durations">
            {DURATIONS.map((d) => (
              <button
                key={d.label}
                className="duration"
                onClick={() => {
                  void s.setPresence(ask, d.secs);
                  setAsk(null);
                }}
              >
                <StatusGlyph kind={ask} size={14} />
                <span>{d.label}</span>
                {d.secs && <small>{untilText(Math.floor(Date.now() / 1000) + d.secs)}</small>}
              </button>
            ))}
          </div>
        </Modal>
      )}
    </>
  );
}

/** Badges on a profile. Every account made before v1.0 is an Alpha tester. */
export function ProfileBadges() {
  return (
    <span className="badges">
      <span className="pbadge pbadge--alpha" title="Alpha-Tester: dabei vor SUBNET v1.0">
        <svg viewBox="0 0 16 16" width="16" height="16" aria-hidden="true">
          <path d="M8 1.2l5.9 3.4v6.8L8 14.8 2.1 11.4V4.6z" fill="currentColor" opacity="0.18" stroke="currentColor" strokeWidth="1.1" />
          <path d="M10.6 5.6c-.3 2.8-1.4 4.8-3.2 4.8-1.3 0-2-1-2-2.4 0-1.5.9-2.6 2.1-2.6 1.6 0 2 2.3 3.4 5" fill="none" stroke="currentColor" strokeWidth="1.2" strokeLinecap="round" />
        </svg>
        Alpha
      </span>
    </span>
  );
}
