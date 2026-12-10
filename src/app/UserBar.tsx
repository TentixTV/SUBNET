import { useEffect, useRef, useState } from "react";
import { Icon } from "../components/Icon";
import { mediaUrl, type PresenceKind } from "../lib/api";
import { Avatar } from "../ui/Avatar";
import { createPortal } from "react-dom";
import { BadgeRow, useBadges } from "../ui/Badge";
import { PRESENCE_LABEL, designName, StatusGlyph } from "../ui/StatusDot";
import type { Nav } from "./nav";
import { useSession } from "./session";

const DURATIONS: { label: string; secs: number | null }[] = [
  { label: "Für 15 Minuten", secs: 15 * 60 },
  { label: "Für 1 Stunde", secs: 3600 },
  { label: "Für 8 Stunden", secs: 8 * 3600 },
  { label: "Für 24 Stunden", secs: 24 * 3600 },
  { label: "Für 3 Tage", secs: 3 * 86400 },
  { label: "Für immer", secs: null },
];

const FLY_HINT: Partial<Record<PresenceKind, string>> = {
  dnd: "Du bekommst keine Töne und keine Hinweise",
  offline: "Du wirst für andere als offline angezeigt",
  custom: "Dein selbst gezeichneter Punkt",
};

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
  const statusLine = data.profile.statusText || (data.presence.kind === "custom" ? designName(data.statusDesign) : PRESENCE_LABEL[data.presence.kind]);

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
          data-tip={micMuted || deafened ? "Stummschaltung aufheben (Strg+Shift+M)" : "Stummschalten (Strg+Shift+M)"}
        >
          <Icon name={micMuted || deafened ? "micOff" : "mic"} size={19} />
        </button>
        <button
          className={`ubtn glow-icon${deafened ? " ubtn--off" : ""}`}
          onClick={toggleDeafen}
          aria-label={deafened ? "Ton an" : "Ton aus"}
          data-tip={deafened ? "Ton an (Strg+Shift+D)" : "Ton aus (Strg+Shift+D)"}
        >
          <Icon name={deafened ? "headphonesOff" : "headphones"} size={19} />
        </button>
        <button
          className="ubtn ubtn--gear glow-icon"
          onClick={() => nav.open({ kind: "settings", section: "account" })}
          aria-label="Einstellungen"
          data-tip="Einstellungen (Strg+,)"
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
  const statusRow = useRef<HTMLButtonElement>(null);
  const [fly, setFly] = useState<{ left: number; bottom: number } | null>(null);
  const [sub, setSub] = useState<{ kind: PresenceKind; left: number; top: number } | null>(null);
  const timer = useRef(0);
  const stay = () => window.clearTimeout(timer.current);
  const leave = () => {
    window.clearTimeout(timer.current);
    timer.current = window.setTimeout(() => {
      setFly(null);
      setSub(null);
    }, 260);
  };
  const openFly = () => {
    stay();
    const r = statusRow.current?.getBoundingClientRect();
    if (r) setFly({ left: r.right + 6, bottom: Math.max(8, window.innerHeight - r.bottom - 60) });
  };
  const openSub = (kind: PresenceKind, el: HTMLElement) => {
    stay();
    const r = el.getBoundingClientRect();
    setSub({ kind, left: r.right + 6, top: Math.min(r.top - 6, window.innerHeight - 290) });
  };
  const [statusText, setStatusText] = useState(data.profile.statusText);
  const banner = mediaUrl(data.profile.banner);

  useEffect(() => {
    const down = (e: MouseEvent) => {
      const t = e.target as HTMLElement;
      if (!ref.current?.contains(t) && !t.closest(".userbar__me") && !t.closest(".pmenu-fly")) onClose();
    };
    const key = (e: KeyboardEvent) => e.key === "Escape" && onClose();
    window.addEventListener("mousedown", down);
    window.addEventListener("keydown", key);
    return () => {
      window.removeEventListener("mousedown", down);
      window.removeEventListener("keydown", key);
    };
  }, [onClose]);
  useEffect(() => () => window.clearTimeout(timer.current), []);

  const pick = (kind: PresenceKind, secs: number | null) => {
    setFly(null);
    setSub(null);
    if (kind === "custom" && !data.statusDesign) {
      onClose();
      nav.open({ kind: "studio" });
      return;
    }
    void s.setPresence(kind, secs);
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

        <div className="pmenu__card" role="menu">
          <button
            className="pmenu__item"
            onClick={() => {
              onClose();
              nav.open({ kind: "settings", section: "profile" });
            }}
          >
            <Icon name="edit" size={17} /> <span>Profil bearbeiten</span>
          </button>
          <button
            ref={statusRow}
            className={`pmenu__item${fly ? " pmenu__item--open" : ""}`}
            onMouseEnter={() => openFly()}
            onMouseLeave={leave}
            onClick={() => (fly ? setFly(null) : openFly())}
            aria-haspopup="menu"
          >
            <StatusGlyph kind={data.presence.kind} design={data.presence.kind === "custom" ? data.statusDesign : undefined} size={14} />
            <span className="pmenu__item-text">
              <span>{data.presence.kind === "custom" ? designName(data.statusDesign) : PRESENCE_LABEL[data.presence.kind]}</span>
              {data.presence.until && <small>{untilText(data.presence.until)}</small>}
            </span>
            <Icon name="chevronRight" size={16} />
          </button>
          <div className="pmenu__sep" />
          <button
            className="pmenu__item"
            onClick={() => {
              onClose();
              nav.open({ kind: "settings", section: "badges" });
            }}
          >
            <Icon name="star" size={17} /> <span>Abzeichen</span>
          </button>
          <button
            className="pmenu__item"
            onClick={() => {
              onClose();
              nav.open({ kind: "studio" });
            }}
          >
            <Icon name="palette" size={17} /> <span>{data.statusDesign ? "Eigenen Status bearbeiten" : "Eigenen Status zeichnen"}</span>
          </button>
        </div>

        <div className="pmenu__foot">
          <button className="pmenu__link pmenu__link--danger" onClick={() => void s.signOut()}>
            <Icon name="logout" size={16} /> Abmelden
          </button>
        </div>
      </div>

      {fly &&
        createPortal(
          <div className="pmenu-fly" style={{ left: fly.left, bottom: fly.bottom }} onMouseEnter={stay} onMouseLeave={leave} role="menu">
            {kinds.map((k, i) => {
              const current = data.presence.kind === k;
              const hasSub = k !== "online";
              return (
                <div key={k}>
                  {(i === 1 || i === 4) && <div className="pmenu__sep" />}
                  <button
                    className={`pmenu-fly__item${current ? " pmenu-fly__item--on" : ""}${sub?.kind === k ? " pmenu-fly__item--open" : ""}`}
                    role="menuitemradio"
                    aria-checked={current}
                    onMouseEnter={(e) => (hasSub ? openSub(k, e.currentTarget) : setSub(null))}
                    onClick={() => pick(k, null)}
                  >
                    <StatusGlyph kind={k} design={k === "custom" ? data.statusDesign : undefined} size={14} />
                    <span className="pmenu__item-text">
                      <span>{k === "custom" ? (data.statusDesign ? designName(data.statusDesign) : "Eigener Status") : PRESENCE_LABEL[k]}</span>
                      {k !== "online" && k !== "busy" && <small>{k === "custom" && !data.statusDesign ? "Im Status-Studio zeichnen" : FLY_HINT[k]}</small>}
                    </span>
                    {hasSub && <Icon name="chevronRight" size={16} />}
                  </button>
                </div>
              );
            })}
          </div>,
          document.querySelector(".app") ?? document.body,
        )}

      {fly &&
        sub &&
        createPortal(
          <div className="pmenu-fly pmenu-fly--sub" style={{ left: sub.left, top: sub.top }} onMouseEnter={stay} onMouseLeave={leave} role="menu">
            {DURATIONS.map((d) => (
              <button key={d.label} className="pmenu-fly__item pmenu-fly__item--plain" onClick={() => pick(sub.kind, d.secs)}>
                <span>{d.label}</span>
              </button>
            ))}
            {sub.kind === "custom" && (
              <>
                <div className="pmenu__sep" />
                <button
                  className="pmenu-fly__item pmenu-fly__item--plain"
                  onClick={() => {
                    onClose();
                    nav.open({ kind: "studio" });
                  }}
                >
                  <span>Im Studio bearbeiten</span>
                </button>
              </>
            )}
          </div>,
          document.querySelector(".app") ?? document.body,
        )}
    </>
  );
}

/** Badges on a profile: Alpha for everyone before v1.0, plus signed team badges. */
export function ProfileBadges({ max = 4 }: { max?: number }) {
  const { account, data } = useSession();
  const badges = useBadges(data.profile.badgeCodes, account.id);
  return <BadgeRow badges={badges} max={max} />;
}
