import { useState } from "react";
import { Icon } from "../../components/Icon";
import { UplinkMark } from "../../ui/FiberMark";

type Perk = { icon: Parameters<typeof Icon>[0]["name"]; label: string; values: [string, string, string, string] };

/** What a server gets per level. Values: Basis, Stufe 1, Stufe 2, Stufe 3. */
const PERKS: Perk[] = [
  { icon: "smile", label: "Eigene Emojis", values: ["50", "100", "150", "250"] },
  { icon: "image", label: "Sticker", values: ["5", "15", "30", "60"] },
  { icon: "speaker", label: "Sprachqualität", values: ["96 kbps", "128 kbps", "256 kbps", "384 kbps"] },
  { icon: "fullscreen", label: "Bildschirm teilen", values: ["720p 30", "1080p 60", "1440p 60", "4K 60"] },
  { icon: "upload", label: "Uploads für alle", values: ["25 MB", "50 MB", "100 MB", "500 MB"] },
  { icon: "spark", label: "Animiertes Serverbild", values: ["", "ja", "ja", "ja"] },
  { icon: "palette", label: "Server-Banner", values: ["", "", "animiert", "animiert"] },
  { icon: "badge", label: "Eigene Rollen-Icons", values: ["", "", "ja", "ja"] },
  { icon: "layers", label: "Kanal-Hintergründe und Server-Farben", values: ["", "", "", "ja"] },
  { icon: "link", label: "Eigene Einladung (subnet://join/name)", values: ["", "", "", "ja"] },
];

const LEVELS = [
  { name: "Basis", need: 0, color: "#8a849e", text: "Was jeder Server kostenlos hat." },
  { name: "Stufe 1", need: 2, color: "#2ec4d6", text: "Mehr Emojis, klarere Stimmen und ein animiertes Serverbild." },
  { name: "Stufe 2", need: 7, color: "#7c4dff", text: "Banner, Rollen-Icons und doppelte Upload-Größe für alle." },
  { name: "Stufe 3", need: 14, color: "#ff7fd6", text: "Alles: eigene Einladung, Server-Farben, 500 MB für alle." },
];

/** Uplinks: Fiber members power up servers. The whole server profits. */
export function UplinksSection() {
  const [level, setLevel] = useState(2);
  const L = LEVELS[level];
  return (
    <div className="stack uplinks">
      <section className="uplinks-hero">
        <div className="uplinks-hero__mark">
          <UplinkMark size={64} />
        </div>
        <div>
          <h2>Uplinks machen Server stärker</h2>
          <p>
            Ein Uplink ist ein Verstärker, den du einem Server gibst. Je mehr Uplinks ein Server von seinen Mitgliedern bekommt, desto höher
            steigt er in der Stufe, und <strong>alle</strong> auf dem Server haben etwas davon: mehr Emojis, bessere Sprachqualität, größere
            Uploads und ein eigener Look.
          </p>
        </div>
      </section>

      <div className="uplink-wallet">
        <div className="uplink-meter">
          {[0, 1, 2, 3].map((i) => (
            <span key={i} className="uplink-meter__slot" data-tip="Freier Uplink, kommt mit Fiber">
              <UplinkMark size={26} />
            </span>
          ))}
        </div>
        <div>
          <strong>0 von 4 Uplinks</strong>
          <span>Mit Fiber bekommst du 4 Uplinks. Verteile sie, wie du willst: alle auf einen Server oder einzeln auf mehrere, auch auf Server von Freunden.</span>
        </div>
      </div>

      <h3 className="section-title">So funktioniert es</h3>
      <div className="uplink-steps">
        {[
          ["Fiber holen", "Mit Fiber bekommst du jeden Monat 4 Uplinks."],
          ["Server wählen", "Rechtsklick auf einen Server und dann „Uplink geben“. Du kannst sie jederzeit umziehen, nach 7 Tagen."],
          ["Stufe steigt", "Die Uplinks aller Mitglieder zählen zusammen. Ab 2, 7 und 14 steigt der Server eine Stufe."],
        ].map(([t, d], i) => (
          <div key={t} className="uplink-step">
            <span className="uplink-step__n">{i + 1}</span>
            <strong>{t}</strong>
            <span>{d}</span>
          </div>
        ))}
      </div>

      <h3 className="section-title">Was ein Server pro Stufe bekommt</h3>
      <div className="uplink-levels" role="tablist">
        {LEVELS.map((l, i) => (
          <button
            key={l.name}
            role="tab"
            aria-selected={i === level}
            className={`uplink-level${i === level ? " uplink-level--on" : ""}`}
            style={{ ["--c" as string]: l.color }}
            onClick={() => setLevel(i)}
          >
            <span className="uplink-level__gems">
              {Array.from({ length: i + 1 }, (_, k) => (
                <UplinkMark key={k} size={14} />
              ))}
            </span>
            <strong>{l.name}</strong>
            <small>{l.need ? `ab ${l.need} Uplinks` : "kostenlos"}</small>
          </button>
        ))}
      </div>
      <div className="uplink-detail" style={{ ["--c" as string]: L.color }}>
        <p>{L.text}</p>
        <div className="uplink-bar">
          <i style={{ width: `${(L.need / 14) * 100}%` }} />
          {[2, 7, 14].map((n) => (
            <span key={n} className={`uplink-bar__tick${L.need >= n ? " uplink-bar__tick--on" : ""}`} style={{ left: `${(n / 14) * 100}%` }}>
              {n}
            </span>
          ))}
        </div>
        <div className="perk-grid">
          {PERKS.map((p) => {
            const v = p.values[level];
            const before = level > 0 ? p.values[level - 1] : v;
            return (
              <div key={p.label} className={`perk${v ? "" : " perk--locked"}${v && v !== before ? " perk--new" : ""}`}>
                <Icon name={p.icon} size={18} />
                <span className="perk__label">{p.label}</span>
                <span className="perk__value">{v || <Icon name="lock" size={14} />}</span>
              </div>
            );
          })}
        </div>
      </div>

      <h3 className="section-title">Was du selbst davon hast</h3>
      <div className="uplink-perks-self">
        <div>
          <UplinkMark size={20} />
          <span><strong>Uplink-Kristall</strong> neben deinem Namen in der Mitgliederliste des Servers.</span>
        </div>
        <div>
          <Icon name="badge" size={20} />
          <span><strong>Rolle „Uplinker“</strong>, die der Server-Besitzer mit eigenen Rechten versehen kann.</span>
        </div>
        <div>
          <Icon name="star" size={20} />
          <span><strong>Treue-Stufen:</strong> nach 1, 3, 6 und 12 Monaten wächst dein Kristall mit.</span>
        </div>
      </div>

      <p className="hint">Uplinks gibt es zusammen mit Fiber. Beides ist noch nicht kaufbar und kommt, sobald SUBNET Geräte miteinander verbindet.</p>
    </div>
  );
}
