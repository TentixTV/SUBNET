import { Fragment, useEffect, useLayoutEffect, useRef, useState } from "react";
import { Icon } from "../../components/Icon";
import { errorText, isTauri, type Message, type Server } from "../../lib/api";
import { splitLinks, type LinkCheck } from "../../lib/links";
import { Avatar } from "../../ui/Avatar";
import { Modal } from "../../ui/Modal";
import { useSession } from "../session";

const time = (s: number) => new Date(s * 1000).toLocaleTimeString("de-DE", { hour: "2-digit", minute: "2-digit" });
const day = (s: number) => {
  const d = new Date(s * 1000);
  const today = new Date();
  const yesterday = new Date(Date.now() - 86400000);
  if (d.toDateString() === today.toDateString()) return "Heute";
  if (d.toDateString() === yesterday.toDateString()) return "Gestern";
  return d.toLocaleDateString("de-DE", { day: "numeric", month: "long", year: "numeric" });
};

export async function openExternal(url: string) {
  if (isTauri()) {
    const { openUrl } = await import("@tauri-apps/plugin-opener");
    await openUrl(url);
  } else window.open(url, "_blank", "noopener");
}

export function ChannelView({ server, channelId }: { server: Server; channelId: string }) {
  const s = useSession();
  const channel = server.channels.find((c) => c.id === channelId)!;
  const messages = server.messages.filter((m) => m.channelId === channelId);
  const [draft, setDraft] = useState("");
  const [editing, setEditing] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [guard, setGuard] = useState<LinkCheck | null>(null);
  const scroller = useRef<HTMLDivElement>(null);
  const input = useRef<HTMLTextAreaElement>(null);

  useLayoutEffect(() => {
    const el = scroller.current;
    if (el) el.scrollTop = el.scrollHeight;
  }, [messages.length, channelId]);

  useEffect(() => {
    setDraft("");
    setEditing(null);
    input.current?.focus();
  }, [channelId]);

  useLayoutEffect(() => {
    const el = input.current;
    if (!el) return;
    el.style.height = "0";
    el.style.height = `${Math.min(el.scrollHeight, 220)}px`;
  }, [draft]);

  const send = async () => {
    const text = draft.trim();
    if (!text) return;
    setError(null);
    const editId = editing;
    setDraft("");
    setEditing(null);
    try {
      if (editId) await s.editMessage(server.id, editId, text);
      else await s.sendMessage(server.id, channelId, text);
    } catch (err) {
      setError(errorText(err));
      setDraft(text);
      setEditing(editId);
    }
  };

  const startEdit = (m: Message) => {
    setEditing(m.id);
    setDraft(m.content);
    input.current?.focus();
  };

  const openLink = (l: LinkCheck) => {
    if (l.risk === "ok" || !s.data.settings.linkProtection) void openExternal(l.url);
    else setGuard(l);
  };

  return (
    <section className="page chat">
      <header className="page-head">
        <span className="page-head__icon">
          <Icon name="hash" />
        </span>
        <h1 className="page-head__title">{channel.name}</h1>
        <span className="page-head__sep" />
        <span className="page-head__topic">
          <Icon name="lock" size={14} /> Nur auf deinem Gerät gespeichert
        </span>
      </header>

      <div className="chat__scroll" ref={scroller}>
        <div className="chat__welcome">
          <span className="chat__welcome-icon">
            <Icon name="hash" size={34} />
          </span>
          <h2>Willkommen in #{channel.name}</h2>
          <p>Das ist der Anfang von #{channel.name} auf {server.name}.</p>
        </div>

        {messages.map((m, i) => {
          const prev = messages[i - 1];
          const newDay = !prev || day(prev.createdAt) !== day(m.createdAt);
          const grouped = !newDay && prev && prev.authorId === m.authorId && m.createdAt - prev.createdAt < 300;
          const mine = m.authorId === s.account.id;
          const name = mine ? s.account.displayName : "Unbekannt";
          return (
            <Fragment key={m.id}>
              {newDay && (
                <div className="chat__day">
                  <span>{day(m.createdAt)}</span>
                </div>
              )}
              <article className={`msg${grouped ? " msg--grouped" : ""}${editing === m.id ? " msg--editing" : ""}`}>
                <div className="msg__gutter">
                  {grouped ? (
                    <time className="msg__hover-time">{time(m.createdAt)}</time>
                  ) : (
                    <Avatar name={name} image={mine ? s.data.profile.avatar : null} accent={mine ? s.data.profile.accentColor : undefined} size={40} />
                  )}
                </div>
                <div className="msg__body">
                  {!grouped && (
                    <header className="msg__head">
                      <span className="msg__author" style={{ color: mine ? s.data.profile.accentColor : undefined }}>
                        {name}
                      </span>
                      <time className="msg__time">{time(m.createdAt)}</time>
                    </header>
                  )}
                  <div className="msg__text">
                    {splitLinks(m.content).map((part, k) =>
                      typeof part === "string" ? (
                        <Fragment key={k}>{part}</Fragment>
                      ) : (
                        <LinkPill key={k} link={part} protect={s.data.settings.linkProtection} onOpen={openLink} />
                      ),
                    )}
                    {m.editedAt && <span className="msg__edited">(bearbeitet)</span>}
                  </div>
                </div>
                {mine && (
                  <div className="msg__actions">
                    <button className="glow-icon" aria-label="Bearbeiten" onClick={() => startEdit(m)}>
                      <Icon name="edit" size={16} />
                    </button>
                    <button className="glow-icon msg__delete" aria-label="Löschen" onClick={() => void s.deleteMessage(server.id, m.id)}>
                      <Icon name="trash" size={16} />
                    </button>
                  </div>
                )}
              </article>
            </Fragment>
          );
        })}
      </div>

      <div className="composer-wrap">
        {editing && (
          <div className="composer__note">
            Nachricht bearbeiten. <button onClick={() => { setEditing(null); setDraft(""); }}>Abbrechen</button>
          </div>
        )}
        {error && <div className="composer__note composer__note--error">{error}</div>}
        <div className="composer">
          <textarea
            ref={input}
            value={draft}
            rows={1}
            maxLength={4000}
            placeholder={`Nachricht an #${channel.name}`}
            onChange={(e) => setDraft(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === "Enter" && !e.shiftKey) {
                e.preventDefault();
                void send();
              } else if (e.key === "ArrowUp" && !draft) {
                const last = [...messages].reverse().find((m) => m.authorId === s.account.id);
                if (last) {
                  e.preventDefault();
                  startEdit(last);
                }
              } else if (e.key === "Escape" && editing) {
                setEditing(null);
                setDraft("");
              }
            }}
          />
          <button className="composer__send glow-icon" onClick={() => void send()} disabled={!draft.trim()} aria-label="Senden">
            <Icon name="send" size={19} />
          </button>
        </div>
      </div>

      {guard && <LinkGuard link={guard} onClose={() => setGuard(null)} />}
    </section>
  );
}

function LinkPill({ link, protect, onOpen }: { link: LinkCheck; protect: boolean; onOpen: (l: LinkCheck) => void }) {
  const risk = protect ? link.risk : "ok";
  return (
    <a
      href={link.url}
      className={`link link--${risk}`}
      onClick={(e) => {
        e.preventDefault();
        onOpen(link);
      }}
      data-tip={risk === "ok" ? link.url : `Link-Schutz: ${link.reasons[0]}`}
    >
      {risk !== "ok" && <Icon name="shield" size={14} />}
      {link.url}
    </a>
  );
}

function LinkGuard({ link, onClose }: { link: LinkCheck; onClose: () => void }) {
  const danger = link.risk === "danger";
  return (
    <Modal
      title={danger ? "Dieser Link ist gefährlich" : "Vorsicht bei diesem Link"}
      onClose={onClose}
      className={danger ? "modal--danger" : "modal--caution"}
      footer={
        <>
          <button className="btn btn--ghost" onClick={onClose}>
            Nicht öffnen
          </button>
          <button
            className="btn btn--danger-ghost"
            onClick={() => {
              void openExternal(link.url);
              onClose();
            }}
          >
            Trotzdem öffnen
          </button>
        </>
      }
    >
      <p className="guard__host">
        Ziel: <strong>{link.host}</strong>
      </p>
      <ul className="guard__reasons">
        {link.reasons.map((r) => (
          <li key={r}>{r}</li>
        ))}
      </ul>
      <p className="muted">SUBNET prüft Links nur auf deinem Gerät. Gib auf solchen Seiten nie Passwörter oder Codes ein.</p>
    </Modal>
  );
}

export function VoiceView({ server, channelId }: { server: Server; channelId: string }) {
  const s = useSession();
  const channel = server.channels.find((c) => c.id === channelId)!;
  const { micMuted, deafened } = s.data.settings;
  return (
    <section className="page voice">
      <header className="page-head">
        <span className="page-head__icon">
          <Icon name="speaker" />
        </span>
        <h1 className="page-head__title">{channel.name}</h1>
      </header>
      <div className="voice__stage">
        <div className="voice__ring">
          <Avatar name={s.account.displayName} image={s.data.profile.avatar} accent={s.data.profile.accentColor} size={96} />
        </div>
        <h2>{channel.name}</h2>
        <p className="muted">Sprachkanäle verbinden euch direkt, Gerät zu Gerät, verschlüsselt. Anrufe werden mit dem Freunde-Update freigeschaltet.</p>
        <div className="voice__state">
          <span className={micMuted || deafened ? "off" : ""}>
            <Icon name={micMuted || deafened ? "micOff" : "mic"} size={16} /> {micMuted || deafened ? "Stumm" : "Mikrofon an"}
          </span>
          <span className={deafened ? "off" : ""}>
            <Icon name={deafened ? "headphonesOff" : "headphones"} size={16} /> {deafened ? "Ton aus" : "Ton an"}
          </span>
        </div>
        <button className="btn btn--primary" disabled>
          Beitreten
        </button>
      </div>
    </section>
  );
}
