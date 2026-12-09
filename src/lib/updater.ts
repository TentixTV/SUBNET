import { isTauri } from "./api";

export interface PendingUpdate {
  version: string;
  install: () => Promise<void>;
}

/**
 * Asks the update channel for a newer signed build. Any failure (offline,
 * no release yet, bad signature) means "no update": the app never blocks on it.
 */
export async function findUpdate(): Promise<PendingUpdate | null> {
  if (!isTauri()) return null;
  try {
    const { check } = await import("@tauri-apps/plugin-updater");
    const update = await check();
    if (!update) return null;
    return {
      version: update.version,
      install: async () => {
        await update.downloadAndInstall();
        const { relaunch } = await import("@tauri-apps/plugin-process");
        await relaunch();
      },
    };
  } catch (err) {
    console.info("[updater] no update:", err);
    return null;
  }
}
