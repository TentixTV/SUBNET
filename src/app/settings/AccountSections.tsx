import { useState } from "react";
import { Icon } from "../../components/Icon";
import { api, errorText, mediaUrl, type Profile, type Settings } from "../../lib/api";
import { checkLink } from "../../lib/links";
import { Avatar } from "../../ui/Avatar";
import { ImagePick } from "../../ui/ImagePick";
import { Modal } from "../../ui/Modal";
import { DesignCanvas, PRESENCE_LABEL, designName } from "../../ui/StatusDot";
import { Toggle } from "../../ui/Toggle";
import { COLORS } from "../dialogs";
import type { Nav } from "../nav";
import { useSession } from "../session";
import { ProfileBadges } from "../UserBar";
import { subnetId } from "../views/Home";

export function Row({ title, desc, children }: { title: string; desc?: React.ReactNode; children?: React.ReactNode }) {
  return (
    <div className="row">
      <div className="row__text">
        <strong>{title}</strong>
        {desc && <span>{desc}</span>}
      </div>
      {children && <div className="row__ctrl">{children}</div>}
    </div>
  );
}

function ProfileCard({ profile, name }: { profile: Profile; name: string }) {
  const { account, data } = useSession();
  const banner = mediaUrl(profile.banner);
  return (
    <div className="pcard" style={{ ["--accent" as string]: profile.accentColor }}>
      <div className="pcard__banner" style={banner ? { backgroundImage: `url(${banner})` } : undefined} />
      <div className="pcard__avatar">
        <Avatar name={name} image={profile.avatar} accent={profile.accentColor} size={84} presence={data.presence.kind} design={data.statusDesign} />
      </div>
      <div className="pcard__body">
        <div className="pcard__name">{name || account.displayName}</div>
        <div className="pcard__handle">
          @{account.username} <ProfileBadges />
        </div>
        {profile.statusText && <div className="pcard__status">{profile.statusText}</div>}
        {profile.bio && (
          <>
            <span className="pcard__label">Über mich</span>
            <p className="pcard__bio">{profile.bio}</p>
          </>
        )}
        <span className="pcard__label">Dabei seit</span>
        <p className="pcard__since">{new Date(account.createdAt * 1000).toLocaleDateString("de-DE", { day: "numeric", month: "long", year: "numeric" })}</p>
      </div>
    </div>
  );
}

export function AccountSection() {
  const s = useSession();
  const [dialog, setDialog] = useState<"name" | "password" | "delete" | null>(null);
  const [copied, setCopied] = useState(false);
  const id = subnetId(s.account.id);
  return (
    <div className="stack">
      <div className="account-hero" style={{ ["--accent" as string]: s.data.profile.accentColor }}>
        <div className="account-hero__banner" style={mediaUrl(s.data.profile.banner) ? { backgroundImage: `url(${mediaUrl(s.data.profile.banner)})` } : undefined} />
        <div className="account-hero__row">
          <Avatar name={s.account.displayName} image={s.data.profile.avatar} accent={s.data.profile.accentColor} size={80} presence={s.data.presence.kind} design={s.data.statusDesign} />
          <div>
            <div className="account-hero__name">{s.account.displayName}</div>
            <ProfileBadges />
          </div>
        </div>
        <div className="panel">
          <Row title="Anzeigename" desc={s.account.displayName}>
            <button className="btn btn--ghost" onClick={() => setDialog("name")}>
              Bearbeiten
            </button>
          </Row>
          <Row title="Benutzername" desc={`@${s.account.username} · kann nicht geändert werden`} />
          <Row title="SUBNET-ID" desc={id}>
            <button
              className="btn btn--ghost"
              onClick={() => {
                void navigator.clipboard.writeText(id);
                setCopied(true);
                setTimeout(() => setCopied(false), 1500);
              }}
            >
              {copied ? "Kopiert" : "Kopieren"}
            </button>
          </Row>
        </div>
      </div>

      <h2 className="section-title">Passwort & Sicherheit</h2>
      <div className="panel">
        <Row title="Passwort" desc="Mit Argon2id geschützt und nur auf diesem Gerät gespeichert.">
          <button className="btn btn--ghost" onClick={() => setDialog("password")}>
            Ändern
          </button>
        </Row>
        <Row title="Wo deine Daten liegen" desc="Konto, Server und Nachrichten liegen nur auf diesem PC. Es gibt keinen SUBNET-Server, der mitliest." />
      </div>

      <h2 className="section-title">Konto entfernen</h2>
      <div className="panel panel--danger">
        <Row title="Konto löschen" desc="Löscht dein Konto, deine Server und alle Nachrichten von diesem Gerät.">
          <button className="btn btn--danger" onClick={() => setDialog("delete")}>
            Konto löschen
          </button>
        </Row>
      </div>

      {dialog === "name" && <NameDialog onClose={() => setDialog(null)} />}
      {dialog === "password" && <PasswordDialog onClose={() => setDialog(null)} />}
      {dialog === "delete" && <DeleteAccountDialog onClose={() => setDialog(null)} />}
    </div>
  );
}

function NameDialog({ onClose }: { onClose: () => void }) {
  const s = useSession();
  const [name, setName] = useState(s.account.displayName);
  const [error, setError] = useState<string | null>(null);
  const save = async () => {
    try {
      await s.setDisplayName(name);
      onClose();
    } catch (e) {
      setError(errorText(e));
    }
  };
  return (
    <Modal
      title="Anzeigename ändern"
      onClose={onClose}
      footer={
        <>
          <button className="btn btn--ghost" onClick={onClose}>
            Abbrechen
          </button>
          <button className="btn btn--primary" onClick={() => void save()} disabled={!name.trim()}>
            Speichern
          </button>
        </>
      }
    >
      <label className="form-label">
        Anzeigename
        <input className="input" value={name} maxLength={32} autoFocus onChange={(e) => setName(e.target.value)} onKeyDown={(e) => e.key === "Enter" && void save()} />
      </label>
      {error && <p className="form-error">{error}</p>}
    </Modal>
  );
}

function PasswordDialog({ onClose }: { onClose: () => void }) {
  const [current, setCurrent] = useState("");
  const [next, setNext] = useState("");
  const [confirm, setConfirm] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const save = async () => {
    if (next !== confirm) return setError(errorText("password_mismatch"));
    setBusy(true);
    try {
      await api.accountChangePassword(current, next);
      onClose();
    } catch (e) {
      setError(errorText(e));
      setBusy(false);
    }
  };
  return (
    <Modal
      title="Passwort ändern"
      onClose={onClose}
      footer={
        <>
          <button className="btn btn--ghost" onClick={onClose}>
            Abbrechen
          </button>
          <button className="btn btn--primary" onClick={() => void save()} disabled={busy || !current || !next}>
            Passwort ändern
          </button>
        </>
      }
    >
      <label className="form-label">
        Aktuelles Passwort
        <input className="input" type="password" value={current} autoFocus onChange={(e) => setCurrent(e.target.value)} />
      </label>
      <label className="form-label">
        Neues Passwort
        <input className="input" type="password" value={next} placeholder="Mindestens 8 Zeichen" onChange={(e) => setNext(e.target.value)} />
      </label>
      <label className="form-label">
        Neues Passwort bestätigen
        <input className="input" type="password" value={confirm} onChange={(e) => setConfirm(e.target.value)} onKeyDown={(e) => e.key === "Enter" && void save()} />
      </label>
      {error && <p className="form-error">{error}</p>}
    </Modal>
  );
}

function DeleteAccountDialog({ onClose }: { onClose: () => void }) {
  const s = useSession();
  const [password, setPassword] = useState("");
  const [error, setError] = useState<string | null>(null);
  return (
    <Modal
      title="Konto löschen"
      lead={`Das löscht @${s.account.username}, ${s.data.servers.length} Server und alle Nachrichten von diesem Gerät. Das kann nicht rückgängig gemacht werden.`}
      onClose={onClose}
      className="modal--danger"
      footer={
        <>
          <button className="btn btn--ghost" onClick={onClose}>
            Abbrechen
          </button>
          <button
            className="btn btn--danger"
            disabled={!password}
            onClick={async () => {
              try {
                await s.deleteAccount(password);
              } catch (e) {
                setError(errorText(e));
              }
            }}
          >
            Endgültig löschen
          </button>
        </>
      }
    >
      <label className="form-label">
        Passwort zur Bestätigung
        <input className="input" type="password" value={password} autoFocus onChange={(e) => setPassword(e.target.value)} />
      </label>
      {error && <p className="form-error">{error}</p>}
    </Modal>
  );
}

export function ProfileSection() {
  const s = useSession();
  const [draft, setDraft] = useState<Profile>(s.data.profile);
  const [name, setName] = useState(s.account.displayName);
  const [error, setError] = useState<string | null>(null);
  const dirty = JSON.stringify(draft) !== JSON.stringify(s.data.profile) || name !== s.account.displayName;
  const set = (p: Partial<Profile>) => setDraft((d) => ({ ...d, ...p }));

  const save = async () => {
    setError(null);
    try {
      if (name !== s.account.displayName) await s.setDisplayName(name);
      await s.setProfile({ ...draft, bio: draft.bio.trim(), statusText: draft.statusText.trim() });
    } catch (e) {
      setError(errorText(e));
    }
  };

  return (
    <div className="profile-editor">
      <div className="profile-editor__form">
        <label className="form-label">
          Anzeigename
          <input className="input" value={name} maxLength={32} onChange={(e) => setName(e.target.value)} />
        </label>

        <span className="form-label">Profilbild</span>
        <div className="media-row">
          <ImagePick className="btn btn--primary" label="Profilbild hochladen" onPicked={(n) => set({ avatar: n })} onError={setError}>
            <Icon name="upload" size={16} /> Bild oder GIF hochladen
          </ImagePick>
          {draft.avatar && (
            <button className="btn btn--ghost" onClick={() => set({ avatar: null })}>
              Entfernen
            </button>
          )}
        </div>

        <span className="form-label">Banner</span>
        <div className="media-row">
          <ImagePick className="btn btn--ghost" label="Banner hochladen" onPicked={(n) => set({ banner: n })} onError={setError}>
            <Icon name="image" size={16} /> Banner wählen
          </ImagePick>
          {draft.banner && (
            <button className="btn btn--ghost" onClick={() => set({ banner: null })}>
              Entfernen
            </button>
          )}
        </div>
        <p className="hint">PNG, JPG, WEBP oder animiertes GIF bis 10 MB. GIFs sind für alle kostenlos.</p>

        <span className="form-label">Profilfarbe</span>
        <div className="swatches">
          {COLORS.map((c) => (
            <button key={c} className={`swatch${c === draft.accentColor ? " swatch--on" : ""}`} style={{ background: c }} onClick={() => set({ accentColor: c })} aria-label={c} />
          ))}
          <label className="swatch swatch--custom" data-tip="Eigene Farbe" style={{ background: draft.accentColor }}>
            <input type="color" value={draft.accentColor} onChange={(e) => set({ accentColor: e.target.value })} />
            <Icon name="palette" size={14} />
          </label>
        </div>

        <label className="form-label">
          Statustext
          <input className="input" value={draft.statusText} maxLength={64} placeholder="Woran arbeitest du gerade?" onChange={(e) => set({ statusText: e.target.value })} />
        </label>

        <label className="form-label">
          <span className="form-label__row">
            Über mich <small>{190 - draft.bio.length}</small>
          </span>
          <textarea className="input textarea" value={draft.bio} maxLength={190} rows={4} placeholder="Ein paar Worte über dich" onChange={(e) => set({ bio: e.target.value })} />
        </label>
        {error && <p className="form-error">{error}</p>}
      </div>

      <div className="profile-editor__preview">
        <span className="form-label">Vorschau</span>
        <ProfileCard profile={draft} name={name} />
      </div>

      {dirty && (
        <div className="savebar">
          <span>Du hast ungespeicherte Änderungen.</span>
          <button
            className="linkbtn"
            onClick={() => {
              setDraft(s.data.profile);
              setName(s.account.displayName);
            }}
          >
            Zurücksetzen
          </button>
          <button className="btn btn--primary" onClick={() => void save()}>
            Speichern
          </button>
        </div>
      )}
    </div>
  );
}

export function StatusSection({ nav }: { nav: Nav }) {
  const { data, setPresence } = useSession();
  return (
    <div className="stack">
      <div className="status-hero">
        <div className="status-hero__art">{data.statusDesign ? <DesignCanvas design={data.statusDesign} /> : <span className="status-hero__empty" />}</div>
        <div>
          <h2>Dein fünfter Status</h2>
          <p className="muted">
            Online, Beschäftigt, Nicht stören und Offline hat jeder. Den fünften zeichnest du selbst: Pixel für Pixel, still oder animiert mit bis zu 60 Bildern.
          </p>
          <div className="media-row">
            <button className="btn btn--primary" onClick={() => nav.open({ kind: "studio" })}>
              <Icon name="palette" size={16} /> {data.statusDesign ? "Im Studio bearbeiten" : "Status-Studio öffnen"}
            </button>
            {data.statusDesign && data.presence.kind !== "custom" && (
              <button className="btn btn--ghost" onClick={() => void setPresence("custom", null)}>
                Jetzt tragen
              </button>
            )}
          </div>
          <p className="hint">Aktuell: {data.presence.kind === "custom" ? designName(data.statusDesign) : PRESENCE_LABEL[data.presence.kind]}</p>
        </div>
      </div>
    </div>
  );
}

export function PrivacySection() {
  const s = useSession();
  const st = s.data.settings;
  const set = (p: Partial<Settings>) => void s.setSettings(p);
  const [test, setTest] = useState("");
  const result = test.trim() ? checkLink(test.trim().startsWith("http") ? test.trim() : `https://${test.trim()}`) : null;
  return (
    <div className="stack">
      <h2 className="section-title">Link-Schutz</h2>
      <div className="panel">
        <Row title="Phishing-Links erkennen" desc="Prüft jeden Link in Nachrichten auf deinem Gerät: falsche Marken-Domains, versteckte Ziele, Punycode, Lockangebote. Verdächtige Links fragen vor dem Öffnen.">
          <Toggle checked={st.linkProtection} onChange={(v) => set({ linkProtection: v })} label="Phishing-Links erkennen" />
        </Row>
        <div className="linktest">
          <input className="input" value={test} onChange={(e) => setTest(e.target.value)} placeholder="Link zum Testen einfügen, z. B. steam-gift.xyz" />
          {result && (
            <div className={`linktest__result linktest__result--${result.risk}`}>
              <Icon name="shield" size={16} />
              <span>
                <strong>{result.risk === "ok" ? "Sieht sauber aus" : result.risk === "caution" ? "Vorsicht" : "Gefährlich"}</strong>
                {result.reasons.length > 0 && <small>{result.reasons.join(" ")}</small>}
              </span>
            </div>
          )}
        </div>
      </div>

      <h2 className="section-title">Spamfilter</h2>
      <div className="panel">
        {(
          [
            ["all", "Alle Nachrichten filtern", "Auch Nachrichten von Freunden werden geprüft."],
            ["strangers", "Nachrichten von Fremden filtern", "Empfohlen. Freunde kommen direkt durch."],
            ["off", "Nichts filtern", "Alles landet ungeprüft bei dir."],
          ] as const
        ).map(([v, t, d]) => (
          <button key={v} className={`radio-row${st.spamFilter === v ? " radio-row--on" : ""}`} onClick={() => set({ spamFilter: v })}>
            <span className="radio" />
            <span>
              <strong>{t}</strong>
              <small>{d}</small>
            </span>
          </button>
        ))}
      </div>

      <h2 className="section-title">Direktnachrichten</h2>
      <div className="panel">
        <Row title="Direktnachrichten von Servermitgliedern" desc="Leute, mit denen du einen Server teilst, dürfen dir schreiben.">
          <Toggle checked={st.allowDms} onChange={(v) => set({ allowDms: v })} label="Direktnachrichten erlauben" />
        </Row>
        <Row title="Nachrichtenanfragen" desc="Nachrichten von Leuten, die keine Freunde sind, landen erst in den Anfragen.">
          <Toggle checked={st.messageRequests} onChange={(v) => set({ messageRequests: v })} label="Nachrichtenanfragen" />
        </Row>
      </div>

      <h2 className="section-title">Freundschaftsanfragen von</h2>
      <div className="panel">
        <Row title="Jedem">
          <Toggle checked={st.frEveryone} onChange={(v) => set({ frEveryone: v })} label="Jedem" />
        </Row>
        <Row title="Freunden von Freunden">
          <Toggle checked={st.frFriendsOfFriends} onChange={(v) => set({ frFriendsOfFriends: v })} label="Freunden von Freunden" />
        </Row>
        <Row title="Servermitgliedern">
          <Toggle checked={st.frServerMembers} onChange={(v) => set({ frServerMembers: v })} label="Servermitgliedern" />
        </Row>
      </div>
    </div>
  );
}
