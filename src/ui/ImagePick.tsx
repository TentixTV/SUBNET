import { useRef, useState, type ReactNode } from "react";
import { api, errorText } from "../lib/api";

/**
 * Wraps any element in a click target that picks an image (PNG, JPG, WEBP or
 * animated GIF), stores it locally and reports the stored file name.
 */
export function ImagePick({
  onPicked,
  onError,
  children,
  className,
  label,
}: {
  onPicked: (name: string) => void;
  onError?: (msg: string) => void;
  children: ReactNode;
  className?: string;
  label: string;
}) {
  const input = useRef<HTMLInputElement>(null);
  const [busy, setBusy] = useState(false);
  return (
    <button type="button" className={className} aria-label={label} onClick={() => input.current?.click()} disabled={busy}>
      {children}
      <input
        ref={input}
        type="file"
        accept="image/png,image/jpeg,image/webp,image/gif"
        hidden
        onChange={async (e) => {
          const file = e.target.files?.[0];
          e.target.value = "";
          if (!file) return;
          setBusy(true);
          try {
            onPicked(await api.mediaSave(file));
          } catch (err) {
            onError?.(errorText(err));
          } finally {
            setBusy(false);
          }
        }}
      />
    </button>
  );
}
