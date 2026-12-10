import { useState } from "react";
import { Icon } from "../../components/Icon";
import { errorText } from "../../lib/api";
import { BADGES, badgeInfo, verifyBadgeCode, type BadgeId } from "../../lib/badges";
import { BadgeIcon, useBadges } from "../../ui/Badge";
import { useSession } from "../session";
import { subnetId } from "../views/Home";
import { Row } from "./AccountSections";

/** "Deine Abzeichen": every badge, owned ones lit, with how to get the rest. */
export function BadgesSection() {
  const s = useSession();
  const mine = useBadges(s.data.profile.badgeCodes, s.account.id);
  const [sel, setSel] = useState<BadgeId>(mine[0] ?? "alpha");
  const [code, setCode] = useState("");
  const [msg, setMsg] = useState<{ ok: boolean; text: string } | null>(null);
  const info = badgeInfo(sel);
  const owned = mine.includes(sel);

  const redeem = async () => {
    setMsg(null);
    const got = await verifyBadgeCode(code, s.account.id);
    if (got.length === 0) return setMsg({ ok: false, text: "Dieser Code ist ungültig oder gehört zu einem anderen Konto." });
    try {
      const codes = [...(s.data.profile.badgeCodes ?? []).filter((c) => c !== code.trim()), code.trim()];
      await s.setProfile({ ...s.data.profile, badgeCodes: codes });
      setMsg({ ok: true, text: `Freigeschaltet: ${got.map((b) => badgeInfo(b).name).join(", ")}` });
      setCode("");
      setSel(got[0]);
    } catch (err) {
      setMsg({ ok: false, text: errorText(err) });
    }
  };

  return (
    <div className="stack">
      <div className="badge-gallery">
        <div className="badge-gallery__grid">
          {BADGES.map((b) => (
            <button
              key={b.id}
              className={`badge-tile${sel === b.id ? " badge-tile--on" : ""}${mine.includes(b.id) ? "" : " badge-tile--locked"}`}
              onClick={() => setSel(b.id)}
              data-tip={b.name}
            >
              <BadgeIcon id={b.id} size={30} />
            </button>
          ))}
        </div>
        <div className={`badge-detail badge-detail--${sel}${owned ? "" : " badge-detail--locked"}`}>
          <div className="badge-detail__emblem">
            <BadgeIcon id={sel} size={96} />
          </div>
          <h3>{info.name}</h3>
          <div className="badge-detail__meta">
            <span>{owned ? "Freigeschaltet" : "Noch nicht freigeschaltet"}</span>
            <span className={`rarity rarity--${info.rarity.toLowerCase()}`}>{info.rarity}</span>
          </div>
          <p>{info.desc}</p>
          <div className="badge-detail__how">
            <Icon name={owned ? "check" : "key"} size={16} />
            {owned ? "Dieses Abzeichen siehst du auf deinem Profil." : info.how}
          </div>
        </div>
      </div>

      <h3 className="section-title">Code einlösen</h3>
      <p className="muted">
        Team-Abzeichen bekommst du als Code vom SUBNET-Team. Der Code ist mit dem Team-Schlüssel signiert und gilt nur für deine SUBNET-ID{" "}
        <strong>{subnetId(s.account.id)}</strong>.
      </p>
      <div className="redeem">
        <input className="input" value={code} onChange={(e) => setCode(e.target.value)} placeholder="SNB1.…" spellCheck={false} />
        <button className="btn btn--primary" disabled={!code.trim()} onClick={() => void redeem()}>
          Einlösen
        </button>
      </div>
      {msg && <p className={msg.ok ? "form-ok" : "form-error"}>{msg.text}</p>}
    </div>
  );
}

/**
 * Moderation area for Founder and Moderators. Reports and lookups go live
 * with device-to-device networking; the Founder sees the team tools on top.
 */
export function ModerationSection() {
  const s = useSession();
  const mine = useBadges(s.data.profile.badgeCodes, s.account.id);
  const founder = mine.includes("founder");
  const [lookup, setLookup] = useState("");
  return (
    <div className="stack">
      <div className="mod-hero">
        <BadgeIcon id={founder ? "founder" : "moderator"} size={44} />
        <div>
          <strong>{founder ? "Founder-Ansicht" : "Moderator-Ansicht"}</strong>
          <span>Du siehst diesen Bereich, weil dein Konto ein signiertes {founder ? "Founder" : "Moderator"}-Abzeichen hat.</span>
        </div>
      </div>

      <h3 className="section-title">Meldungen</h3>
      <div className="mod-empty">
        <Icon name="shield" size={22} />
        <span>Keine offenen Meldungen. Gemeldete Nachrichten und Profile landen hier, sobald SUBNET Geräte miteinander verbindet.</span>
      </div>

      <h3 className="section-title">Nutzer prüfen</h3>
      <div className="redeem">
        <input className="input" value={lookup} onChange={(e) => setLookup(e.target.value)} placeholder="SUBNET-ID, z. B. 1A2B-3C4D-5E6F-7A8B" />
        <button className="btn btn--ghost" disabled>
          Suchen
        </button>
      </div>
      <p className="hint">Die Suche geht live, sobald SUBNET Geräte miteinander verbindet.</p>

      {founder && (
        <>
          <h3 className="section-title">Founder-Werkzeuge</h3>
          <Row title="Abzeichen vergeben" desc="Codes erstellst du auf deinem PC mit dem Team-Schlüssel: node scripts/grant-badge.mjs <SUBNET-ID> <abzeichen>. Der Schlüssel verlässt deinen PC nie." />
          <Row title="Moderatoren ernennen" desc="Ein Moderator-Code macht jemanden zum Moderator. Er sieht dann die Moderator-Ansicht ohne Founder-Werkzeuge." />
          <Row title="Bug Hunter" desc="Drei Stufen: Bug Hunter, Elite und Legende. Gezeigt wird immer nur die höchste." />
        </>
      )}
    </div>
  );
}
