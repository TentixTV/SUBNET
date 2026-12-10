import { useEffect, useMemo, useState, type ReactNode } from "react";
import { Icon, type IconName } from "../../components/Icon";
import { FiberMark, UplinkMark } from "../../ui/FiberMark";
import { useBadges } from "../../ui/Badge";
import { isStaff } from "../../lib/badges";
import { BadgesSection, ModerationSection } from "./BadgeSections";
import type { Nav, SettingsSection } from "../nav";
import { useSession } from "../session";
import { AboutSection, AppearanceSection, KeysSection, SoundsSection, VoiceSection } from "./AppSections";
import { AccountSection, PrivacySection, ProfileSection, StatusSection } from "./AccountSections";
import { FiberPlans } from "../views/Fiber";
import "./settings.css";

interface Entry {
  id: SettingsSection;
  label: string;
  icon: ReactNode;
  keywords: string;
  /** Category colour: lights up the icon on hover and while the section is open. */
  color: string;
}

const icon = (n: IconName) => <Icon name={n} size={18} />;

const GROUPS: { title: string; staff?: boolean; items: Entry[] }[] = [
  {
    title: "Konto",
    items: [
      { id: "account", color: "#8b6cff", label: "Mein Konto", icon: icon("user"), keywords: "name passwort löschen konto id" },
      { id: "profile", color: "#ff5fa2", label: "Profil", icon: icon("edit"), keywords: "avatar profilbild gif banner bio farbe" },
      { id: "status", color: "#c46bff", label: "Status-Studio", icon: icon("palette"), keywords: "status punkt animation frames zeichnen" },
      { id: "badges", color: "#ffc24d", label: "Abzeichen", icon: <Icon name="star" size={18} />, keywords: "badge founder supporter bug hunter code einlösen" },
      { id: "privacy", color: "#3ddc97", label: "Datenschutz & Sicherheit", icon: icon("shield"), keywords: "phishing link schutz spam filter freundschaftsanfragen dm" },
    ],
  },
  {
    title: "Fiber",
    items: [
      { id: "fiber", color: "#ff7fd6", label: "Fiber", icon: <FiberMark size={18} />, keywords: "abo unterstützen classic" },
      { id: "uplinks", color: "#2ec4d6", label: "Uplinks", icon: <UplinkMark size={18} />, keywords: "server boost" },
    ],
  },
  {
    title: "Team",
    staff: true,
    items: [{ id: "moderation", color: "#c9a0ff", label: "Moderation", icon: icon("shield"), keywords: "mod meldungen founder" }],
  },
  {
    title: "App",
    items: [
      { id: "voice", color: "#5b8cff", label: "Sprache & Video", icon: icon("mic"), keywords: "mikrofon lautsprecher gerät test" },
      { id: "sounds", color: "#ffc24d", label: "Töne & Hinweise", icon: icon("bell"), keywords: "sound lautstärke nachricht stumm" },
      { id: "appearance", color: "#ff8a5c", label: "Darstellung", icon: icon("eye"), keywords: "animation bewegung" },
      { id: "keys", color: "#a98bff", label: "Tastenkürzel", icon: icon("key"), keywords: "shortcut taste" },
      { id: "about", color: "#7fb2ff", label: "Über SUBNET", icon: icon("info"), keywords: "version update lizenz" },
    ],
  },
];

/** Full-window settings, sectioned on the left like a control room. */
export function SettingsOverlay({ nav, section, onClose }: { nav: Nav; section: SettingsSection; onClose: () => void }) {
  const s = useSession();
  const [active, setActive] = useState<SettingsSection>(section);
  const [q, setQ] = useState("");

  useEffect(() => {
    const key = (e: KeyboardEvent) => e.key === "Escape" && !document.querySelector(".modal-backdrop") && onClose();
    window.addEventListener("keydown", key);
    return () => window.removeEventListener("keydown", key);
  }, [onClose]);

  const badges = useBadges(s.data.profile.badgeCodes, s.account.id);
  const staff = isStaff(badges);
  const groups = useMemo(() => {
    const needle = q.trim().toLowerCase();
    const visible = GROUPS.filter((g) => !g.staff || staff);
    if (!needle) return visible;
    return visible.map((g) => ({ ...g, items: g.items.filter((i) => `${i.label} ${i.keywords}`.toLowerCase().includes(needle)) })).filter((g) => g.items.length);
  }, [q, staff]);

  const body: Record<SettingsSection, ReactNode> = {
    account: <AccountSection />,
    profile: <ProfileSection />,
    status: <StatusSection nav={nav} />,
    badges: <BadgesSection />,
    moderation: <ModerationSection />,
    privacy: <PrivacySection />,
    fiber: <FiberPlans />,
    uplinks: <UplinksSection />,
    voice: <VoiceSection />,
    sounds: <SoundsSection />,
    appearance: <AppearanceSection />,
    keys: <KeysSection />,
    about: <AboutSection />,
  };
  const title = GROUPS.flatMap((g) => g.items).find((i) => i.id === active)!.label;

  return (
    <div className="settings" role="dialog" aria-label="Einstellungen">
      <aside className="settings__nav">
        <label className="settings__search">
          <Icon name="search" size={16} />
          <input value={q} onChange={(e) => setQ(e.target.value)} placeholder="Suche" />
        </label>
        <div className="settings__groups">
          {groups.map((g) => (
            <div key={g.title} className="settings__group">
              <span className="settings__group-title">{g.title}</span>
              {g.items.map((i) => (
                <button
                  key={i.id}
                  className={`settings__link${active === i.id ? " settings__link--on" : ""}`}
                  style={{ "--c": i.color } as React.CSSProperties}
                  onClick={() => setActive(i.id)}
                >
                  {i.icon}
                  {i.label}
                </button>
              ))}
            </div>
          ))}
          <div className="settings__group">
            <button className="settings__link settings__link--danger" onClick={() => void s.signOut()}>
              <Icon name="logout" size={18} />
              Abmelden
            </button>
          </div>
        </div>
      </aside>
      <main className="settings__main">
        <header className="settings__head">
          <h1>{title}</h1>
          <button className="settings__close glow-icon" onClick={onClose} aria-label="Einstellungen schließen">
            <Icon name="close" size={18} />
            <kbd>Esc</kbd>
          </button>
        </header>
        <div className="settings__body" key={active}>
          {body[active]}
        </div>
      </main>
    </div>
  );
}

function UplinksSection() {
  return (
    <div className="stack">
      <div className="uplink-meter">
        {[0, 1, 2, 3].map((i) => (
          <span key={i} className="uplink-meter__slot">
            <UplinkMark size={26} />
          </span>
        ))}
      </div>
      <p className="muted">
        Du hast 0 von 4 Uplinks. Mit Fiber bekommst du 4 Stück und kannst sie beliebig auf Server verteilen, auch auf fremde. Jeder Uplink gibt dem Server mehr Emoji-Plätze, bessere Anrufqualität und ab 2 Uplinks ein eigenes
        Server-Banner.
      </p>
      <div className="tiers">
        {[
          ["1 Uplink", "50 zusätzliche Emoji-Plätze, Anrufe in 128 kbps"],
          ["2 Uplinks", "Server-Banner, animiertes Serverbild, 256 kbps"],
          ["4 Uplinks", "Eigene Einladungs-Adresse, Uploads bis 5 GB für alle Mitglieder"],
        ].map(([t, d]) => (
          <div className="tier" key={t}>
            <strong>{t}</strong>
            <span>{d}</span>
          </div>
        ))}
      </div>
    </div>
  );
}
