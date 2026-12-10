import { Icon } from "../../components/Icon";
import { BadgeIcon } from "../../ui/Badge";
import { FiberMark, FiberWordmark, UplinkMark } from "../../ui/FiberMark";
import { PageHead } from "./Empty";

const PLANS = [
  {
    id: "fiber",
    name: "Fiber",
    price: "7,99 €",
    year: "79,90 € im Jahr",
    tag: "Für alle, die SUBNET groß machen",
    perks: [
      ["upload", "Dateien bis 5 GB"],
      ["uplink", "4 Uplinks für Server deiner Wahl"],
      ["palette", "Profil-Themes mit zwei Farben"],
      ["spark", "Animierte Fiber-Kante am Profil"],
      ["smile", "Eigene Emojis überall"],
      ["supporter", "Supporter der ersten Stunde (nur in der Startphase)"],
    ],
  },
  {
    id: "classic",
    name: "Fiber Classic",
    price: "2,99 €",
    year: "29,90 € im Jahr",
    tag: "Der kleine Beitrag",
    perks: [
      ["upload", "Dateien bis 500 MB"],
      ["smile", "Eigene Emojis überall"],
      ["palette", "Classic-Rahmen am Profil"],
      ["supporter", "Supporter der ersten Stunde (nur in der Startphase)"],
    ],
  },
] as const;

/** The two support plans. Everything SUBNET needs to work stays free. */
export function FiberPlans() {
  return (
    <div className="fiber">
      <div className="fiber__hero">
        <FiberMark size={64} animated />
        <div>
          <h2>Unterstütze SUBNET</h2>
          <p>
            Fiber ist reine Unterstützung. Nachrichten, Anrufe, eigene Server, GIF-Profilbilder und dein eigener Status bleiben für alle
            kostenlos, für immer.
          </p>
        </div>
      </div>
      <div className="plans">
        {PLANS.map((p) => (
          <article key={p.id} className={`plan plan--${p.id}`}>
            {p.id === "fiber" && <span className="plan__flag">Beliebt</span>}
            <span className="plan__glow" aria-hidden="true" />
            <header className="plan__head">
              <FiberWordmark classic={p.id === "classic"} height={p.id === "classic" ? 30 : 34} />
            </header>
            <p className="plan__tag">{p.tag}</p>
            <div className="plan__price">
              <strong>{p.price}</strong>
              <span>/Monat</span>
            </div>
            <div className="plan__year">{p.year}</div>
            <ul>
              {p.perks.map(([icon, text]) => (
                <li key={text}>
                  {icon === "uplink" ? <UplinkMark size={18} /> : icon === "supporter" ? <BadgeIcon id="supporter" size={18} /> : <Icon name={icon} size={18} />}
                  {text}
                </li>
              ))}
            </ul>
            <button className={`btn ${p.id === "fiber" ? "btn--fiber" : "btn--ghost"}`} disabled>
              Bald verfügbar
            </button>
          </article>
        ))}
      </div>
      <div className="uplinks-info">
        <UplinkMark size={26} />
        <div>
          <strong>Uplinks</strong>
          <p>Mit Fiber bekommst du 4 Uplinks. Gib sie Servern, die dir wichtig sind: mehr Platz für Emojis, bessere Anrufqualität und ein eigenes Banner für den Server.</p>
        </div>
      </div>
    </div>
  );
}

export function FiberView() {
  return (
    <section className="page">
      <PageHead icon={<FiberMark size={20} />} title="Fiber" />
      <div className="page__main page__main--scroll">
        <FiberPlans />
      </div>
    </section>
  );
}
