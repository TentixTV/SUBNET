import { useCallback, useEffect, useRef, useState } from "react";
import { Icon, type IconName } from "../components/Icon";
import { DEFAULT_BUBBLE, STATUS_FRAMES_MAX, STATUS_GRID, type Bubble, type StatusDesign } from "../lib/api";
import { Avatar } from "../ui/Avatar";
import { Modal } from "../ui/Modal";
import { DesignCanvas, designName, drawFrame, inCircle, unpack } from "../ui/StatusDot";
import { useSession } from "./session";
import "./studio.css";

const N = STATUS_GRID;
const CELLS = N * N;
const blank = () => new Array<number>(CELLS).fill(0);

const pack = (r: number, g: number, b: number, a = 255) => ((r << 24) | (g << 16) | (b << 8) | a) >>> 0;
const hexToPixel = (hex: string, a = 255) => pack(parseInt(hex.slice(1, 3), 16), parseInt(hex.slice(3, 5), 16), parseInt(hex.slice(5, 7), 16), a);
const pixelToHex = (p: number) => `#${[...unpack(p)].slice(0, 3).map((v) => v.toString(16).padStart(2, "0")).join("")}`;

const PALETTE = ["#ffffff", "#efeaff", "#9d95b9", "#4a4363", "#7c4dff", "#b44cf2", "#ff5fa2", "#ff4d6d", "#ff8a5c", "#ffc24d", "#3ddc97", "#2ec4d6", "#5b8cff", "#1b1530"];

/** Draws with a soft edge so tiny shapes still look round. */
function disc(frame: number[], cx: number, cy: number, r: number, hex: string, alpha = 1) {
  for (let y = 0; y < N; y++)
    for (let x = 0; x < N; x++) {
      const d = Math.hypot(x + 0.5 - cx, y + 0.5 - cy);
      const cover = Math.max(0, Math.min(1, r - d + 0.5));
      if (cover > 0.05) frame[y * N + x] = hexToPixel(hex, Math.round(255 * cover * alpha));
    }
}
function ring(frame: number[], cx: number, cy: number, r: number, w: number, hex: string, alpha = 1) {
  for (let y = 0; y < N; y++)
    for (let x = 0; x < N; x++) {
      const d = Math.abs(Math.hypot(x + 0.5 - cx, y + 0.5 - cy) - r);
      const cover = Math.max(0, Math.min(1, w / 2 - d + 0.5));
      if (cover > 0.05 && !frame[y * N + x]) frame[y * N + x] = hexToPixel(hex, Math.round(255 * cover * alpha));
    }
}

const PRESETS: { name: string; make: () => StatusDesign }[] = [
  {
    name: "Orbit",
    make: () => ({
      fps: 16,
      frames: Array.from({ length: 24 }, (_, i) => {
        const f = blank();
        disc(f, 8, 8, 4.4, "#7c4dff");
        for (let t = 4; t >= 0; t--) {
          const a = ((i - t * 0.9) / 24) * Math.PI * 2;
          disc(f, 8 + Math.cos(a) * 5.6, 8 + Math.sin(a) * 5.6, 2 - t * 0.25, t ? "#b44cf2" : "#ffe9fb", 1 - t * 0.2);
        }
        return f;
      }),
    }),
  },
  {
    name: "Puls",
    make: () => ({
      fps: 12,
      frames: Array.from({ length: 16 }, (_, i) => {
        const f = blank();
        const p = i / 16;
        disc(f, 8, 8, 3.8, "#3ddc97");
        ring(f, 8, 8, 4.5 + p * 3.3, 1.6, "#3ddc97", 1 - p);
        return f;
      }),
    }),
  },
  {
    name: "Funkeln",
    make: () => ({
      fps: 10,
      frames: Array.from({ length: 12 }, (_, i) => {
        const f = blank();
        const s = 0.55 + 0.45 * Math.sin((i / 12) * Math.PI * 2);
        for (let y = 0; y < N; y++)
          for (let x = 0; x < N; x++) {
            const dx = Math.abs(x + 0.5 - 8);
            const dy = Math.abs(y + 0.5 - 8);
            const v = Math.sqrt(dx) + Math.sqrt(dy);
            if (v < 2.9 * s + 0.4) f[y * N + x] = hexToPixel(v < 1.6 * s ? "#ffffff" : "#ffc24d");
          }
        return f;
      }),
    }),
  },
  {
    name: "Herz",
    make: () => ({
      fps: 8,
      frames: Array.from({ length: 8 }, (_, i) => {
        const f = blank();
        const s = i < 2 ? 1.12 : i < 4 ? 1 : i < 5 ? 1.06 : 1;
        for (let y = 0; y < N; y++)
          for (let x = 0; x < N; x++) {
            const px = ((x + 0.5 - 8) / 6.2) * (1 / s);
            const py = (-(y + 0.5 - 8.6) / 6.2) * (1 / s);
            const v = Math.pow(px * px + py * py - 0.5, 3) - px * px * py * py * py * 1.1;
            if (v <= 0) f[y * N + x] = hexToPixel("#ff5fa2");
          }
        return f;
      }),
    }),
  },
];

/** Ready-made bubble looks for the hover bubble of the custom status. */
const BUBBLES: { name: string; bubble: Bubble }[] = [
  { name: "Nacht", bubble: DEFAULT_BUBBLE },
  { name: "Neon", bubble: { bg: "#0b0f1f", fg: "#7ef0ff", accent: "#2ec4d6" } },
  { name: "Bonbon", bubble: { bg: "#ff5fa2", fg: "#ffffff", accent: "#ffd1e6" } },
  { name: "Glut", bubble: { bg: "#2a1208", fg: "#ffc24d", accent: "#ff8a5c" } },
  { name: "Wald", bubble: { bg: "#0d2219", fg: "#c8ffe4", accent: "#3ddc97" } },
];

const emptyDesign = (): StatusDesign => ({ fps: 12, frames: [blank()], name: "", bubble: DEFAULT_BUBBLE });
const clip = (f: number[]) => f.map((p, i) => (inCircle(i) ? p : 0));

type Tool = "pen" | "eraser" | "fill" | "picker";
const TOOLS: [Tool, IconName, string][] = [
  ["pen", "pencil", "Stift (B)"],
  ["eraser", "eraser", "Radierer (E)"],
  ["fill", "bucket", "Füllen (G)"],
  ["picker", "eyeOff", "Farbe aufnehmen (I)"],
];

/**
 * Status-Studio: draw your own status dot pixel by pixel, still or animated
 * with up to 60 frames, then use it as your fifth status.
 */
export function StatusStudio({ onClose }: { onClose: () => void }) {
  const s = useSession();
  const [design, setDesign] = useState<StatusDesign>(() =>
    s.data.statusDesign ? { name: "", bubble: DEFAULT_BUBBLE, ...s.data.statusDesign } : emptyDesign(),
  );
  const bubble = design.bubble ?? DEFAULT_BUBBLE;
  const setBubble = (b: Partial<Bubble>) => setDesign((d) => ({ ...d, bubble: { ...(d.bubble ?? DEFAULT_BUBBLE), ...b } }));
  const [current, setCurrent] = useState(0);
  const [tool, setTool] = useState<Tool>("pen");
  const [color, setColor] = useState("#7c4dff");
  const [onion, setOnion] = useState(true);
  const [playing, setPlaying] = useState(true);
  const [busy, setBusy] = useState(false);
  const painting = useRef<number | null>(null);
  const frame = design.frames[current] ?? design.frames[0];

  const setFrame = useCallback(
    (fn: (f: number[]) => number[]) =>
      setDesign((d) => ({ ...d, frames: d.frames.map((f, i) => (i === current ? fn([...f]) : f)) })),
    [current],
  );

  const apply = (idx: number) => {
    if (!inCircle(idx)) return;
    if (tool === "picker") {
      if (frame[idx]) setColor(pixelToHex(frame[idx]));
      setTool("pen");
      return;
    }
    const value = tool === "eraser" ? 0 : hexToPixel(color);
    if (tool === "fill") {
      setFrame((f) => {
        const target = f[idx];
        if (target === value) return f;
        const stack = [idx];
        while (stack.length) {
          const i = stack.pop()!;
          if (f[i] !== target || !inCircle(i)) continue;
          f[i] = value;
          const x = i % N;
          if (x > 0) stack.push(i - 1);
          if (x < N - 1) stack.push(i + 1);
          if (i >= N) stack.push(i - N);
          if (i < CELLS - N) stack.push(i + N);
        }
        return f;
      });
      return;
    }
    setFrame((f) => {
      f[idx] = value;
      return f;
    });
  };

  useEffect(() => {
    const up = () => (painting.current = null);
    const key = (e: KeyboardEvent) => {
      if ((e.target as HTMLElement).tagName === "INPUT") return;
      const k = e.key.toLowerCase();
      if (k === "b") setTool("pen");
      else if (k === "e") setTool("eraser");
      else if (k === "g") setTool("fill");
      else if (k === "i") setTool("picker");
      else if (k === "arrowright") setCurrent((c) => Math.min(c + 1, design.frames.length - 1));
      else if (k === "arrowleft") setCurrent((c) => Math.max(c - 1, 0));
    };
    window.addEventListener("mouseup", up);
    window.addEventListener("keydown", key);
    return () => {
      window.removeEventListener("mouseup", up);
      window.removeEventListener("keydown", key);
    };
  }, [design.frames.length]);

  const frames = design.frames;
  const addFrame = (copy: boolean) => {
    if (frames.length >= STATUS_FRAMES_MAX) return;
    setDesign((d) => ({ ...d, frames: [...d.frames.slice(0, current + 1), copy ? [...frame] : blank(), ...d.frames.slice(current + 1)] }));
    setCurrent(current + 1);
  };
  const removeFrame = () => {
    if (frames.length <= 1) return setFrame(() => blank());
    setDesign((d) => ({ ...d, frames: d.frames.filter((_, i) => i !== current) }));
    setCurrent(Math.max(0, current - 1));
  };
  const moveFrame = (dir: -1 | 1) => {
    const to = current + dir;
    if (to < 0 || to >= frames.length) return;
    setDesign((d) => {
      const list = [...d.frames];
      [list[current], list[to]] = [list[to], list[current]];
      return { ...d, frames: list };
    });
    setCurrent(to);
  };

  const save = async () => {
    setBusy(true);
    try {
      await s.setStatusDesign({ ...design, frames: design.frames.map(clip), name: (design.name ?? "").trim(), bubble });
      await s.setPresence("custom", null);
      onClose();
    } finally {
      setBusy(false);
    }
  };

  const onionFrame = onion && current > 0 ? frames[current - 1] : null;
  const preview: StatusDesign = playing && frames.length > 1 ? design : { ...design, frames: [frame] };

  return (
    <Modal
      title="Status-Studio"
      lead="Zeichne deinen eigenen runden Status-Punkt. Ein Bild für einen festen Punkt, bis zu 60 für eine Animation. Gespeichert werden genau so viele Bilder, wie du anlegst."
      onClose={onClose}
      width={900}
      className="studio-modal"
      footer={
        <>
          <span className="studio__count">
            {frames.length} / {STATUS_FRAMES_MAX} Frames
          </span>
          <button className="btn btn--ghost" onClick={onClose}>
            Abbrechen
          </button>
          <button className="btn btn--primary" onClick={() => void save()} disabled={busy}>
            Speichern und tragen
          </button>
        </>
      }
    >
      <div className="studio">
        <div className="studio__tools">
          {TOOLS.map(([t, icon, label]) => (
            <button key={t} className={`tool glow-icon${tool === t ? " tool--on" : ""}`} onClick={() => setTool(t)} data-tip={label} aria-label={label}>
              <Icon name={t === "picker" ? "eye" : icon} size={18} />
            </button>
          ))}
          <span className="studio__divider" />
          <div className="studio__palette">
            {PALETTE.map((c) => (
              <button key={c} className={`pal${c === color ? " pal--on" : ""}`} style={{ background: c }} onClick={() => { setColor(c); if (tool !== "fill") setTool("pen"); }} aria-label={c} />
            ))}
            <label className="pal pal--custom" data-tip="Eigene Farbe" style={{ background: color }}>
              <input type="color" value={color} onChange={(e) => setColor(e.target.value)} />
            </label>
          </div>
        </div>

        <div className="studio__canvas" onMouseLeave={() => (painting.current = null)}>
          <div className="grid" style={{ gridTemplateColumns: `repeat(${N}, 1fr)` }}>
            {frame.map((p, i) => {
              const [r, g, b, a] = unpack(p);
              const ghost = onionFrame?.[i];
              const gc = ghost ? unpack(ghost) : null;
              return (
                <span
                  key={i}
                  className={`cell${inCircle(i) ? "" : " cell--out"}`}
                  style={{
                    background: a ? `rgba(${r},${g},${b},${a / 255})` : gc ? `rgba(${gc[0]},${gc[1]},${gc[2]},0.18)` : undefined,
                  }}
                  onMouseDown={(e) => {
                    e.preventDefault();
                    painting.current = i;
                    apply(i);
                  }}
                  onMouseEnter={() => painting.current !== null && tool !== "fill" && tool !== "picker" && apply(i)}
                />
              );
            })}
          </div>
        </div>

        <div className="studio__side">
          <span className="form-label">Vorschau</span>
          <div className="studio__preview">
            <div className="studio__preview-big">
              <DesignCanvas design={preview} />
              <span className="bubble-preview" style={{ background: bubble.bg, color: bubble.fg, ["--accent" as string]: bubble.accent }}>
                {designName(design)}
              </span>
            </div>
            <div className="preview-controls">
              <button className="tool glow-icon" onClick={() => { setPlaying(false); setCurrent((c) => (c - 1 + frames.length) % frames.length); }} aria-label="Vorheriges Bild" data-tip="Vorheriges Bild">
                <Icon name="chevronLeft" size={16} />
              </button>
              <button className="tool tool--on glow-icon" onClick={() => setPlaying((v) => !v)} disabled={frames.length < 2} aria-label={playing ? "Vorschau anhalten" : "Vorschau abspielen"} data-tip={playing ? "Vorschau anhalten" : "Vorschau abspielen"}>
                <Icon name={playing && frames.length > 1 ? "pause" : "play"} size={16} />
              </button>
              <button className="tool glow-icon" onClick={() => { setPlaying(false); setCurrent((c) => (c + 1) % frames.length); }} aria-label="Nächstes Bild" data-tip="Nächstes Bild">
                <Icon name="chevronRight" size={16} />
              </button>
              <span className="preview-controls__count">
                {frames.length < 2 ? "Fester Punkt" : `Bild ${current + 1} / ${frames.length}`}
              </span>
            </div>
            <div className="studio__preview-row">
              {[64, 40, 28].map((size) => (
                <span key={size} className="studio__avatar">
                  <Avatar name={s.account.displayName} image={s.data.profile.avatar} accent={s.data.profile.accentColor} size={size} presence="custom" design={preview} />
                </span>
              ))}
            </div>
          </div>

          <label className="form-label">
            Tempo: {design.fps} Bilder pro Sekunde
            <input type="range" min={1} max={30} value={design.fps} onChange={(e) => setDesign((d) => ({ ...d, fps: Number(e.target.value) }))} />
          </label>

          <label className="form-label">
            Name deines Status
            <input className="input" maxLength={32} value={design.name ?? ""} placeholder="z. B. Im Flow" onChange={(e) => setDesign((d) => ({ ...d, name: e.target.value }))} />
          </label>

          <span className="form-label">Hover-Bubble</span>
          <div className="bubble-picker">
            {BUBBLES.map((b) => (
              <button
                key={b.name}
                className={`bubble-chip${bubble.bg === b.bubble.bg && bubble.fg === b.bubble.fg ? " bubble-chip--on" : ""}`}
                style={{ background: b.bubble.bg, color: b.bubble.fg, ["--accent" as string]: b.bubble.accent }}
                onClick={() => setBubble(b.bubble)}
              >
                {b.name}
              </button>
            ))}
          </div>
          <div className="bubble-colors">
            {([["bg", "Hintergrund"], ["fg", "Schrift"], ["accent", "Leuchten"]] as const).map(([k, label]) => (
              <label key={k} className="bubble-color" data-tip={label}>
                <span style={{ background: bubble[k] }}>
                  <input type="color" value={bubble[k]} onChange={(e) => setBubble({ [k]: e.target.value })} />
                </span>
                {label}
              </label>
            ))}
          </div>

          <span className="form-label">Vorlagen</span>
          <div className="presets">
            {PRESETS.map((p) => (
              <button
                key={p.name}
                className="preset"
                onClick={() => {
                  setDesign((d) => ({ ...p.make(), name: d.name, bubble: d.bubble }));
                  setCurrent(0);
                  setPlaying(true);
                }}
              >
                <DesignCanvas design={p.make()} />
                {p.name}
              </button>
            ))}
          </div>
        </div>
      </div>

      <div className="frames">
        <div className="frames__controls">
          <button className={`tool glow-icon${onion ? " tool--on" : ""}`} onClick={() => setOnion((v) => !v)} data-tip="Vorheriges Bild durchscheinen lassen">
            <Icon name="layers" size={16} />
          </button>
          <button className="tool glow-icon" onClick={() => addFrame(false)} disabled={frames.length >= STATUS_FRAMES_MAX} data-tip="Leeres Bild danach">
            <Icon name="plus" size={16} />
          </button>
          <button className="tool glow-icon" onClick={() => addFrame(true)} disabled={frames.length >= STATUS_FRAMES_MAX} data-tip="Bild duplizieren">
            <Icon name="copy" size={16} />
          </button>
          <button className="tool glow-icon" onClick={() => moveFrame(-1)} data-tip="Nach links schieben">
            <Icon name="chevronLeft" size={16} />
          </button>
          <button className="tool glow-icon" onClick={() => moveFrame(1)} data-tip="Nach rechts schieben">
            <Icon name="chevronRight" size={16} />
          </button>
          <button className="tool tool--danger glow-icon" onClick={removeFrame} data-tip="Bild löschen">
            <Icon name="trash" size={16} />
          </button>
        </div>
        <div className="frames__strip">
          {frames.map((f, i) => (
            <button key={i} className={`thumb${i === current ? " thumb--on" : ""}`} onClick={() => setCurrent(i)} aria-label={`Bild ${i + 1}`}>
              <Thumb frame={f} />
              <span>{i + 1}</span>
            </button>
          ))}
        </div>
      </div>
    </Modal>
  );
}

function Thumb({ frame }: { frame: number[] }) {
  const ref = useRef<HTMLCanvasElement>(null);
  useEffect(() => {
    if (ref.current) drawFrame(ref.current, frame);
  }, [frame]);
  return <canvas ref={ref} width={N} height={N} className="pixel" />;
}
