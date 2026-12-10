import { mediaUrl, type PresenceKind, type StatusDesign } from "../lib/api";
import { StatusDot } from "./StatusDot";

interface Props {
  name: string;
  image?: string | null;
  accent?: string;
  size?: number;
  presence?: PresenceKind;
  design?: StatusDesign | null;
}

/** Round profile picture (still image or animated GIF) with an optional status dot. */
export function Avatar({ name, image, accent = "#7c4dff", size = 40, presence, design }: Props) {
  const url = mediaUrl(image);
  const dot = Math.max(10, Math.round(size * 0.32));
  return (
    <span className="avatar" style={{ width: size, height: size, ["--accent" as string]: accent }}>
      {url ? (
        <img className="avatar__img" src={url} alt="" draggable={false} />
      ) : (
        <span className="avatar__initial" style={{ fontSize: size * 0.42 }}>
          {(name.trim()[0] ?? "?").toUpperCase()}
        </span>
      )}
      {presence && (
        <span className="avatar__status" style={{ ["--dot" as string]: `${dot}px` }}>
          <StatusDot kind={presence} design={design} size={dot} />
        </span>
      )}
    </span>
  );
}
