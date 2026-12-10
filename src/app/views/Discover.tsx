import { useState } from "react";
import { Icon } from "../../components/Icon";
import type { Nav } from "../nav";

const CATEGORIES = ["Home", "Gaming", "Musik", "Unterhaltung", "Lernen", "Kreativ"] as const;

const IDEAS: { title: string; text: string; tag: (typeof CATEGORIES)[number]; hue: string }[] = [
  { title: "Gaming-Crews", text: "Squads, Clips und Mitspieler-Suche für dein Lieblingsspiel.", tag: "Gaming", hue: "#5b8cff" },
  { title: "Musik & Producer", text: "Listening Partys, eigene Tracks und Feedback.", tag: "Musik", hue: "#b44cf2" },
  { title: "Serien & Filme", text: "Watch-Partys und Diskussionen ohne Spoiler.", tag: "Unterhaltung", hue: "#ff5fa2" },
  { title: "Lerngruppen", text: "Aufgaben, Ressourcen und Lernräume für Schule und Uni.", tag: "Lernen", hue: "#3ddc97" },
  { title: "Art & Design", text: "Zeig deine Werke, hol dir Feedback, mach mit bei Challenges.", tag: "Kreativ", hue: "#ff8a5c" },
  { title: "Tech & Coding", text: "Projekte, Hilfe und Ideen rund um Code und Hardware.", tag: "Lernen", hue: "#2ec4d6" },
];

/** Discover public communities. Listings go live with device-to-device networking. */
export function DiscoverView({ nav }: { nav: Nav }) {
  const [cat, setCat] = useState<(typeof CATEGORIES)[number]>("Home");
  const shown = cat === "Home" ? IDEAS : IDEAS.filter((i) => i.tag === cat);
  return (
    <section className="page discover">
      <header className="discover__bar">
        <Icon name="compass" size={20} />
        {CATEGORIES.map((c) => (
          <button key={c} className={`discover__tab${c === cat ? " discover__tab--on" : ""}`} onClick={() => setCat(c)}>
            {c}
          </button>
        ))}
      </header>
      <div className="discover__scroll">
        <div className="discover__hero">
          <h1>Finde deine Community auf SUBNET</h1>
          <p>Von Games über Musik bis zu Lerngruppen: hier findest du bald öffentliche Server, die zu dir passen.</p>
        </div>
        <h2 className="discover__h2">{cat === "Home" ? "Beliebte Bereiche" : cat}</h2>
        <div className="discover__grid">
          {shown.map((i) => (
            <article key={i.title} className="discover-tile" style={{ ["--c" as string]: i.hue }}>
              <div className="discover-tile__banner" />
              <div className="discover-tile__body">
                <strong>{i.title}</strong>
                <p>{i.text}</p>
                <span className="discover-tile__soon">Öffentliche Server kommen mit dem Netzwerk-Update</span>
              </div>
            </article>
          ))}
        </div>
        <div className="discover__own">
          <div>
            <strong>Lieber selbst loslegen?</strong>
            <span>Erstell deinen eigenen Server aus einer Vorlage und lade deine Leute ein.</span>
          </div>
          <button className="btn btn--primary" onClick={() => nav.open({ kind: "server-create" })}>
            Server erstellen
          </button>
        </div>
      </div>
    </section>
  );
}

export function DiscoverSidebar() {
  return (
    <>
      <div className="sidebar__head sidebar__head--title">Entdecken</div>
      <div className="side-links side-links--plain">
        <button className="side-link side-link--active" style={{ ["--c" as string]: "#3ddc97" }}>
          <span className="side-link__icon">
            <Icon name="compass" />
          </span>
          <span className="side-link__label">Server</span>
        </button>
      </div>
    </>
  );
}
