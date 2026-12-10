import { useEffect, useRef, useState } from "react";
import { Icon } from "../../components/Icon";
import type { UiSound } from "../../lib/sound/ui";
import { playUiSound } from "../../lib/sound/ui";
import { findUpdate, type PendingUpdate } from "../../lib/updater";
import { Toggle } from "../../ui/Toggle";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { isTauri } from "../../lib/api";
import { useSession } from "../session";
import { Row } from "./AccountSections";
import mark from "../../../assets/brand/subnet-mark.png";

export const STARTUP_SOUND_KEY = "subnet.startupSound";

export function VoiceSection() {
  const s = useSession();
  const [devices, setDevices] = useState<MediaDeviceInfo[]>([]);
  const [level, setLevel] = useState(0);
  const [testing, setTesting] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const stop = useRef<() => void>(() => {});

  const [loopback, setLoopback] = useState(false);
  const [granted, setGranted] = useState(true);

  const refresh = () =>
    navigator.mediaDevices
      ?.enumerateDevices()
      .then((list) => {
        setDevices(list);
        // Without permission Windows hides the device names.
        setGranted(list.some((d) => d.kind === "audioinput" && d.label));
      })
      .catch(() => setDevices([]));
  useEffect(() => {
    void refresh();
    const md = navigator.mediaDevices;
    md?.addEventListener?.("devicechange", refresh);
    return () => {
      md?.removeEventListener?.("devicechange", refresh);
      stop.current();
    };
  }, []);

  const allow = async () => {
    setError(null);
    try {
      const st = await navigator.mediaDevices.getUserMedia({ audio: true });
      st.getTracks().forEach((t) => t.stop());
      await refresh();
    } catch {
      setError("Kein Zugriff aufs Mikrofon. Prüfe in Windows unter Einstellungen > Datenschutz und Sicherheit > Mikrofon, ob Desktop-Apps es nutzen dürfen.");
    }
  };

  const testSpeaker = async () => {
    const out = s.data.settings.outputDevice;
    const ctx = new AudioContext();
    const dest = ctx.createMediaStreamDestination();
    const now = ctx.currentTime;
    [523.25, 659.25, 783.99].forEach((f, i) => {
      const o = ctx.createOscillator();
      const g = ctx.createGain();
      o.frequency.value = f;
      g.gain.setValueAtTime(0, now + i * 0.16);
      g.gain.linearRampToValueAtTime(0.18 * s.data.settings.soundVolume, now + i * 0.16 + 0.02);
      g.gain.exponentialRampToValueAtTime(0.0001, now + i * 0.16 + 0.5);
      o.connect(g).connect(dest);
      o.start(now + i * 0.16);
      o.stop(now + i * 0.16 + 0.55);
    });
    const el = new Audio();
    el.srcObject = dest.stream;
    const sink = el as HTMLAudioElement & { setSinkId?: (id: string) => Promise<void> };
    if (out && sink.setSinkId) await sink.setSinkId(out).catch(() => {});
    await el.play().catch(() => {});
    window.setTimeout(() => {
      el.pause();
      void ctx.close();
    }, 1200);
  };

  const inputs = devices.filter((d) => d.kind === "audioinput");
  const outputs = devices.filter((d) => d.kind === "audiooutput");

  const startTest = async () => {
    setError(null);
    try {
      const stream = await navigator.mediaDevices.getUserMedia({
        audio: s.data.settings.inputDevice ? { deviceId: { exact: s.data.settings.inputDevice } } : true,
      });
      void refresh();
      const ctx = new AudioContext();
      const analyser = ctx.createAnalyser();
      analyser.fftSize = 512;
      const src = ctx.createMediaStreamSource(stream);
      src.connect(analyser);
      let echo: HTMLAudioElement | null = null;
      if (loopback) {
        const dest = ctx.createMediaStreamDestination();
        src.connect(dest);
        echo = new Audio();
        echo.srcObject = dest.stream;
        const sink = echo as HTMLAudioElement & { setSinkId?: (id: string) => Promise<void> };
        if (s.data.settings.outputDevice && sink.setSinkId) await sink.setSinkId(s.data.settings.outputDevice).catch(() => {});
        void echo.play();
      }
      const buf = new Float32Array(analyser.fftSize);
      let raf = 0;
      const tick = () => {
        analyser.getFloatTimeDomainData(buf);
        const rms = Math.sqrt(buf.reduce((a, v) => a + v * v, 0) / buf.length);
        setLevel(Math.min(1, rms * 6));
        raf = requestAnimationFrame(tick);
      };
      tick();
      setTesting(true);
      stop.current = () => {
        cancelAnimationFrame(raf);
        echo?.pause();
        stream.getTracks().forEach((t) => t.stop());
        void ctx.close();
        setTesting(false);
        setLevel(0);
      };
    } catch {
      setError("Kein Zugriff aufs Mikrofon. Prüfe in Windows unter Datenschutz > Mikrofon, ob Apps es nutzen dürfen.");
    }
  };

  const label = (d: MediaDeviceInfo, i: number) => d.label || (d.kind === "audioinput" ? `Mikrofon ${i + 1}` : `Lautsprecher ${i + 1}`);

  return (
    <div className="stack">
      {!granted && (
        <div className="voice-allow">
          <Icon name="mic" size={20} />
          <span>Damit SUBNET deine Mikrofone mit Namen zeigt, braucht es einmal deine Erlaubnis.</span>
          <button className="btn btn--primary" onClick={() => void allow()}>
            Mikrofon erlauben
          </button>
        </div>
      )}
      {s.data.settings.micMuted && (
        <div className="voice-allow voice-allow--muted">
          <Icon name="micOff" size={20} />
          <span>Du bist gerade stummgeschaltet. Der Test funktioniert trotzdem, in Anrufen hört dich aber niemand.</span>
          <button className="btn btn--ghost" onClick={() => void s.setSettings({ micMuted: false, deafened: false })}>
            Stumm aufheben
          </button>
        </div>
      )}
      <div className="panel">
        <Row title="Eingabegerät" desc="Dein Mikrofon für Anrufe und Sprachkanäle.">
          <select className="input select" value={s.data.settings.inputDevice ?? ""} onChange={(e) => void s.setSettings({ inputDevice: e.target.value || null })}>
            <option value="">Standard</option>
            {inputs.map((d, i) => (
              <option key={d.deviceId} value={d.deviceId}>
                {label(d, i)}
              </option>
            ))}
          </select>
        </Row>
        <Row title="Ausgabegerät" desc="Kopfhörer oder Lautsprecher.">
          <button className="btn btn--ghost" onClick={() => void testSpeaker()}>
            <Icon name="speaker" size={16} /> Testen
          </button>
          <select className="input select" value={s.data.settings.outputDevice ?? ""} onChange={(e) => void s.setSettings({ outputDevice: e.target.value || null })}>
            <option value="">Standard</option>
            {outputs.map((d, i) => (
              <option key={d.deviceId} value={d.deviceId}>
                {label(d, i)}
              </option>
            ))}
          </select>
        </Row>
      </div>

      <h2 className="section-title">Mikrofon testen</h2>
      <div className="panel">
        <p className="muted">Sag etwas. Der Balken zeigt, wie laut du ankommst. Nichts davon wird aufgenommen oder gesendet.</p>
        <div className="meter">
          {Array.from({ length: 32 }, (_, i) => (
            <span key={i} className={`meter__bar${i / 32 < level ? " meter__bar--on" : ""}`} />
          ))}
        </div>
        <div className="voice-test">
          <button className="btn btn--primary" onClick={() => (testing ? stop.current() : void startTest())}>
            <Icon name={testing ? "pause" : "mic"} size={16} /> {testing ? "Test beenden" : "Test starten"}
          </button>
          <label className="voice-test__loop">
            <Toggle checked={loopback} onChange={(v) => !testing && setLoopback(v)} label="Mich selbst hören" />
            Mich selbst hören (mit Kopfhörern)
          </label>
        </div>
        {error && <p className="form-error">{error}</p>}
      </div>
    </div>
  );
}

export function SoundsSection() {
  const s = useSession();
  const st = s.data.settings;
  const [startup, setStartup] = useState(localStorage.getItem(STARTUP_SOUND_KEY) !== "off");
  const preview = (name: UiSound) => void playUiSound(name, st.soundVolume);
  const sounds: [UiSound, string][] = [
    ["message", "Neue Nachricht"],
    ["mute", "Stumm"],
    ["unmute", "Stumm aus"],
    ["deafen", "Ton aus"],
    ["undeafen", "Ton an"],
  ];
  return (
    <div className="stack">
      <div className="panel">
        <Row title="Lautstärke der Töne" desc={`${Math.round(st.soundVolume * 100)} %`}>
          <input
            type="range"
            min={0}
            max={1}
            step={0.05}
            value={st.soundVolume}
            onChange={(e) => void s.setSettings({ soundVolume: Number(e.target.value) })}
            onMouseUp={() => preview("message")}
            className="slider"
          />
        </Row>
        <Row title="Nachrichten-Ton" desc="Spielt, wenn eine Nachricht ankommt. Bei Nicht stören bleibt es still.">
          <Toggle checked={st.messageSounds} onChange={(v) => void s.setSettings({ messageSounds: v })} label="Nachrichten-Ton" />
        </Row>
        <Row title="Bedien-Töne" desc="Stumm, Ton aus und zurück.">
          <Toggle checked={st.uiSounds} onChange={(v) => void s.setSettings({ uiSounds: v })} label="Bedien-Töne" />
        </Row>
        <Row title="Start-Klang" desc="Der Klang zur Orbit-Animation beim Öffnen.">
          <Toggle
            checked={startup}
            onChange={(v) => {
              setStartup(v);
              localStorage.setItem(STARTUP_SOUND_KEY, v ? "on" : "off");
              void s.setSettings({ startupSound: v });
            }}
            label="Start-Klang"
          />
        </Row>
      </div>
      <h2 className="section-title">Anhören</h2>
      <div className="sound-grid">
        {sounds.map(([n, l]) => (
          <button key={n} className="sound-chip" onClick={() => preview(n)}>
            <Icon name="play" size={14} /> {l}
          </button>
        ))}
      </div>
    </div>
  );
}

export function AppearanceSection() {
  const s = useSession();
  return (
    <div className="stack">
      <div className="panel">
        <Row title="Weniger Bewegung" desc="Schaltet Animationen in SUBNET ab, auch die Start-Animation.">
          <Toggle checked={s.data.settings.reduceMotion} onChange={(v) => void s.setSettings({ reduceMotion: v })} label="Weniger Bewegung" />
        </Row>
        <Row title="Vollbild" desc="F11 schaltet jederzeit um.">
          <button
            className="btn btn--ghost"
            onClick={async () => {
              if (!isTauri()) return;
              const w = getCurrentWindow();
              await w.setFullscreen(!(await w.isFullscreen()));
            }}
          >
            <Icon name="fullscreen" size={16} /> Umschalten
          </button>
        </Row>
      </div>
    </div>
  );
}

export function KeysSection() {
  const keys: [string, string][] = [
    ["Strg K", "Suchen und springen"],
    ["Strg ,", "Einstellungen"],
    ["Strg Shift M", "Stummschalten"],
    ["Strg Shift D", "Ton aus"],
    ["F11", "Vollbild"],
    ["Pfeil hoch", "Letzte eigene Nachricht bearbeiten"],
    ["Shift Enter", "Neue Zeile in einer Nachricht"],
    ["Esc", "Fenster schließen"],
  ];
  return (
    <div className="panel">
      {keys.map(([k, d]) => (
        <Row key={k} title={d}>
          <span className="keys">
            {k.split(" ").map((p) => (
              <kbd key={p}>{p}</kbd>
            ))}
          </span>
        </Row>
      ))}
    </div>
  );
}

export function AboutSection() {
  const { info } = useSession();
  const [state, setState] = useState<"idle" | "checking" | "none" | "found">("idle");
  const [update, setUpdate] = useState<PendingUpdate | null>(null);
  return (
    <div className="stack">
      <div className="about">
        <img src={mark} alt="" />
        <div>
          <h2>SUBNET</h2>
          <p className="muted">
            {info ? `${info.displayVersion} ${info.channel}` : ""} · Lokal, ohne Server, privat.
          </p>
        </div>
      </div>
      <div className="panel">
        <Row title="Updates" desc={state === "none" ? "Du hast die neueste Version." : state === "found" && update ? `Version ${update.version} ist bereit.` : "SUBNET sucht beim Start automatisch nach Updates."}>
          {state === "found" && update ? (
            <button className="btn btn--primary" onClick={() => void update.install()}>
              Installieren
            </button>
          ) : (
            <button
              className="btn btn--ghost"
              disabled={state === "checking"}
              onClick={async () => {
                setState("checking");
                const u = await findUpdate();
                setUpdate(u);
                setState(u ? "found" : "none");
              }}
            >
              {state === "checking" ? "Suche läuft" : "Jetzt suchen"}
            </button>
          )}
        </Row>
        <Row title="Lizenz" desc="SUBNET ist proprietäre Software. Alle Rechte bei TentixTV." />
        <Row title="Deine Daten" desc="Liegen unter %APPDATA%\net.subnet.desktop auf diesem PC." />
      </div>
    </div>
  );
}
