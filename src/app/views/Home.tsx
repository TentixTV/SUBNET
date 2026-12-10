import { useState } from "react";
import { Icon } from "../../components/Icon";
import type { Nav } from "../nav";
import { useSession } from "../session";
import { Empty, PageHead } from "./Empty";

type FriendTab = "online" | "all" | "pending" | "blocked" | "add";

export function FriendsView({ nav }: { nav: Nav }) {
  const [tab, setTab] = useState<FriendTab>("online");
  const tabs: [FriendTab, string][] = [
    ["online", "Online"],
    ["all", "Alle"],
    ["pending", "Ausstehend"],
    ["blocked", "Blockiert"],
  ];
  return (
    <section className="page">
      <PageHead icon={<Icon name="friends" />} title="Freunde">
        <div className="tabs" role="tablist">
          {tabs.map(([id, label]) => (
            <button key={id} role="tab" aria-selected={tab === id} className="tab" onClick={() => setTab(id)}>
              {label}
            </button>
          ))}
          <button role="tab" aria-selected={tab === "add"} className="tab tab--add" onClick={() => setTab("add")}>
            Freund hinzufügen
          </button>
        </div>
      </PageHead>
      <div className="page__split">
        <div className="page__main">{tab === "add" ? <AddFriend /> : <FriendList tab={tab} onAdd={() => setTab("add")} />}</div>
        <ActivityColumn nav={nav} />
      </div>
    </section>
  );
}

function FriendList({ tab, onAdd }: { tab: Exclude<FriendTab, "add">; onAdd: () => void }) {
  const text: Record<typeof tab, [string, string]> = {
    online: ["Noch niemand online", "Sobald du Freunde hast, siehst du hier, wer gerade da ist."],
    all: ["Noch keine Freunde", "Füge Leute über ihre SUBNET-ID hinzu. Du brauchst dafür keinen Server, nur ihre ID."],
    pending: ["Keine offenen Anfragen", "Anfragen, die du sendest oder bekommst, warten hier."],
    blocked: ["Niemand blockiert", "Blockierte Personen können dir nicht schreiben und dich nicht anrufen."],
  };
  const [title, body] = text[tab];
  return (
    <Empty
      title={title}
      action={
        tab !== "blocked" && (
          <button className="btn btn--primary" onClick={onAdd}>
            Freund hinzufügen
          </button>
        )
      }
    >
      {body}
    </Empty>
  );
}

/** Your SUBNET-ID: the account id in readable groups, what a friend types in. */
export const subnetId = (id: string) => id.slice(0, 16).toUpperCase().match(/.{4}/g)!.join("-");

function AddFriend() {
  const { account } = useSession();
  const [value, setValue] = useState("");
  const [copied, setCopied] = useState(false);
  const id = subnetId(account.id);
  return (
    <div className="addfriend">
      <h2>Freund hinzufügen</h2>
      <p className="muted">Gib die SUBNET-ID der Person ein. Die Verbindung läuft direkt von Gerät zu Gerät, ohne Server dazwischen.</p>
      <form className="addfriend__box" onSubmit={(e) => e.preventDefault()}>
        <input value={value} onChange={(e) => setValue(e.target.value)} placeholder="z. B. 4F2A-91C0-77BE-0D13" spellCheck={false} />
        <button className="btn btn--primary" disabled>
          Anfrage senden
        </button>
      </form>
      <p className="addfriend__note">
        <Icon name="info" size={16} />
        Anfragen zwischen zwei Geräten werden mit dem nächsten Update freigeschaltet. Deine ID steht schon fest.
      </p>

      <div className="idcard">
        <div>
          <span className="idcard__label">Deine SUBNET-ID</span>
          <span className="idcard__id">{id}</span>
        </div>
        <button
          className="btn btn--ghost"
          onClick={() => {
            void navigator.clipboard.writeText(id);
            setCopied(true);
            setTimeout(() => setCopied(false), 1600);
          }}
        >
          <Icon name={copied ? "check" : "copy"} size={16} />
          {copied ? "Kopiert" : "Kopieren"}
        </button>
      </div>
    </div>
  );
}

/** What a friend is doing right now. Filled by device-to-device presence. */
export type Activity =
  | { kind: "game"; who: string[]; title: string; detail: string; since: number }
  | { kind: "voice"; who: string[]; server: string; channel: string }
  | { kind: "music"; who: string[]; track: string; artist: string; progress: number };

const SAMPLE: Activity[] = [
  { kind: "game", who: ["Nova", "Kai"], title: "Rocket-Liga", detail: "Ranked 2v2", since: Date.now() - 54 * 60000 },
  { kind: "voice", who: ["Mila", "Jonas", "Ari"], server: "Orbit Crew", channel: "Lounge" },
  { kind: "music", who: ["Lea"], track: "Neon Nights", artist: "Lofi Ecke", progress: 0.42 },
];

function since(t: number) {
  const m = Math.round((Date.now() - t) / 60000);
  return m < 60 ? `${m} Min.` : `${Math.round(m / 60)} Std.`;
}

export function ActivityCard({ a, sample }: { a: Activity; sample?: boolean }) {
  const who = a.who.length > 2 ? `${a.who.slice(0, 2).join(", ")} und ${a.who.length - 2} weitere` : a.who.join(" und ");
  const icon = a.kind === "game" ? "play" : a.kind === "voice" ? "speaker" : "headphones";
  return (
    <div className={`act act--${a.kind}${sample ? " act--sample" : ""}`}>
      <div className="act__avatars">
        {a.who.slice(0, 3).map((n) => (
          <span key={n} className="act__avatar">{n[0]}</span>
        ))}
      </div>
      <div className="act__text">
        <strong>{who}</strong>
        {a.kind === "game" && <span>{a.title} · spielt seit {since(a.since)}</span>}
        {a.kind === "voice" && <span>Im Sprachkanal {a.channel} auf {a.server}</span>}
        {a.kind === "music" && (
          <>
            <span>{a.track} · {a.artist}</span>
            <span className="act__bar"><i style={{ width: `${a.progress * 100}%` }} /></span>
          </>
        )}
      </div>
      <span className="act__kind">
        <Icon name={icon} size={16} />
      </span>
    </div>
  );
}

function ActivityColumn({ nav }: { nav: Nav }) {
  const { data } = useSession();
  const activities: Activity[] = [];
  return (
    <aside className="activity">
      <h2>Gerade aktiv</h2>
      {activities.length > 0 ? (
        activities.map((a, i) => <ActivityCard key={i} a={a} />)
      ) : (
        <div className="activity__card">
          <strong>Hier ist es noch ruhig</strong>
          <p>Wenn Freunde spielen, Musik hören oder in einem Sprachkanal sind, siehst du es hier. So sieht das dann aus:</p>
          <div className="activity__samples">
            {SAMPLE.map((a, i) => (
              <ActivityCard key={i} a={a} sample />
            ))}
          </div>
        </div>
      )}
      {data.servers.length === 0 && (
        <div className="activity__card activity__card--cta">
          <strong>Dein erster Server</strong>
          <p>Ein Ort für deine Leute, gespeichert auf deinem Gerät.</p>
          <button className="btn btn--ghost" onClick={() => nav.open({ kind: "server-create" })}>
            Server erstellen
          </button>
        </div>
      )}
    </aside>
  );
}

export function RequestsView({ nav }: { nav: Nav }) {
  const [tab, setTab] = useState<"received" | "sent" | "spam">("received");
  const { data } = useSession();
  const info: Record<typeof tab, [string, string]> = {
    received: ["Keine Nachrichtenanfragen", "Wenn dir jemand schreibt, mit dem du noch nicht befreundet bist, landet die Nachricht zuerst hier. Du entscheidest, ob du sie annimmst."],
    sent: ["Keine gesendeten Anfragen", "Nachrichten an Leute, die noch keine Freunde sind, warten hier auf ihre Antwort."],
    spam: ["Kein Spam gefiltert", "Nachrichten, die nach Spam oder Phishing aussehen, sortiert SUBNET hier aus. Links darin sind gesperrt."],
  };
  const [title, body] = info[tab];
  return (
    <section className="page">
      <PageHead icon={<Icon name="inbox" />} title="Nachrichtenanfragen">
        <div className="tabs" role="tablist">
          <button role="tab" className="tab" aria-selected={tab === "received"} onClick={() => setTab("received")}>
            Erhalten
          </button>
          <button role="tab" className="tab" aria-selected={tab === "sent"} onClick={() => setTab("sent")}>
            Gesendet
          </button>
          <button role="tab" className="tab" aria-selected={tab === "spam"} onClick={() => setTab("spam")}>
            Gefiltert
          </button>
        </div>
      </PageHead>
      <div className="page__main">
        <Empty
          title={title}
          action={
            <button className="btn btn--ghost" onClick={() => nav.open({ kind: "settings", section: "privacy" })}>
              Filter einstellen
            </button>
          }
        >
          {body}
          {tab === "spam" && (
            <>
              <br />
              Spamfilter: {data.settings.spamFilter === "all" ? "alle Nachrichten" : data.settings.spamFilter === "off" ? "aus" : "Nachrichten von Fremden"}.
            </>
          )}
        </Empty>
      </div>
    </section>
  );
}
