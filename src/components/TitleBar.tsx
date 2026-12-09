import { getCurrentWindow } from "@tauri-apps/api/window";
import { isTauri, type AppInfo } from "../lib/api";
import type { PendingUpdate } from "../lib/updater";
import { Icon } from "./Icon";
import mark from "../../assets/brand/subnet-mark.png";
import "./TitleBar.css";

interface Props {
  info: AppInfo | null;
  update: PendingUpdate | null;
  onInstallUpdate: () => void;
  installing: boolean;
}

/** Custom frameless title bar: drag anywhere on it, glowing window controls. */
export function TitleBar({ info, update, onInstallUpdate, installing }: Props) {
  const win = () => getCurrentWindow();
  const tauri = isTauri();

  return (
    <header className="titlebar" data-tauri-drag-region>
      <div className="titlebar__brand" data-tauri-drag-region>
        <img src={mark} alt="" className="titlebar__mark" draggable={false} />
        <span className="titlebar__name" data-tauri-drag-region>SUBNET</span>
        {info && <span className="titlebar__channel">{info.channel === "alpha" ? "Alpha" : info.channel}</span>}
      </div>

      {update && (
        <button className="titlebar__update glow-icon" onClick={onInstallUpdate} disabled={installing}>
          <Icon name="download" size={16} />
          {installing ? "Update wird installiert" : `Update ${update.version} installieren`}
        </button>
      )}

      <div className="titlebar__controls">
        <button className="winbtn glow-icon" aria-label="Minimieren" onClick={() => tauri && win().minimize()}>
          <Icon name="minimize" size={16} />
        </button>
        <button className="winbtn glow-icon" aria-label="Maximieren" onClick={() => tauri && win().toggleMaximize()}>
          <Icon name="maximize" size={14} />
        </button>
        <button className="winbtn winbtn--close glow-icon" aria-label="Schließen" onClick={() => tauri && win().close()}>
          <Icon name="close" size={16} />
        </button>
      </div>
    </header>
  );
}
