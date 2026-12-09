import { invoke } from "@tauri-apps/api/core";

export interface Account {
  id: string;
  username: string;
  displayName: string;
  createdAt: number;
}

export interface AppInfo {
  version: string;
  displayVersion: string;
  channel: string;
}

/** Stable error codes coming from the Rust core. */
export type ApiErrorCode =
  | "username_invalid"
  | "username_taken"
  | "display_name_invalid"
  | "password_too_short"
  | "invalid_credentials"
  | "storage";

export const isTauri = () => "__TAURI_INTERNALS__" in window;

export const api = {
  appInfo: () => call<AppInfo>("app_info"),
  accountList: () => call<Account[]>("account_list"),
  accountCreate: (username: string, displayName: string, password: string) =>
    call<Account>("account_create", { username, displayName, password }),
  accountLogin: (username: string, password: string) =>
    call<Account>("account_login", { username, password }),
};

async function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  if (isTauri()) return invoke<T>(cmd, args);
  // Plain browser (design preview via `npm run dev`): no backend there.
  const { previewInvoke } = await import("./preview-backend");
  return previewInvoke<T>(cmd, args);
}
