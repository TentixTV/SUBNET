import { convertFileSrc, invoke } from "@tauri-apps/api/core";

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
  mediaDir: string;
}

export type PresenceKind = "online" | "busy" | "dnd" | "offline" | "custom";

export interface Presence {
  kind: PresenceKind;
  /** Unix seconds when it falls back to online; null = until changed. */
  until: number | null;
}

export interface Profile {
  bio: string;
  accentColor: string;
  avatar: string | null;
  banner: string | null;
  statusText: string;
  /** Signed badge codes from the SUBNET team. */
  badgeCodes?: string[];
}

/** Up to 60 frames of a 16×16 grid, each pixel packed RGBA (0 = empty). */
export interface StatusDesign {
  fps: number;
  frames: number[][];
  /** Name in the hover bubble; empty = "Eigener Status". */
  name?: string;
  /** Colours of the self-designed hover bubble. */
  bubble?: Bubble;
}

export interface Bubble {
  bg: string;
  fg: string;
  accent: string;
}

export const DEFAULT_BUBBLE: Bubble = { bg: "#1b1530", fg: "#ffffff", accent: "#7c4dff" };

export interface Settings {
  uiSounds: boolean;
  messageSounds: boolean;
  startupSound: boolean;
  soundVolume: number;
  micMuted: boolean;
  deafened: boolean;
  inputDevice: string | null;
  outputDevice: string | null;
  reduceMotion: boolean;
  linkProtection: boolean;
  allowDms: boolean;
  messageRequests: boolean;
  frEveryone: boolean;
  frFriendsOfFriends: boolean;
  frServerMembers: boolean;
  spamFilter: "all" | "strangers" | "off";
}

export type ChannelKind = "text" | "voice";

export interface Channel {
  id: string;
  name: string;
  kind: ChannelKind;
}

export interface Message {
  id: string;
  channelId: string;
  authorId: string;
  content: string;
  createdAt: number;
  editedAt: number | null;
}

export interface Server {
  id: string;
  name: string;
  icon: string | null;
  color: string;
  ownerId: string;
  createdAt: number;
  channels: Channel[];
  messages: Message[];
}

export interface UserData {
  version: number;
  profile: Profile;
  presence: Presence;
  statusDesign: StatusDesign | null;
  settings: Settings;
  servers: Server[];
}

export const STATUS_GRID = 16;
export const STATUS_FRAMES_MAX = 60;

export const isTauri = () => "__TAURI_INTERNALS__" in window;

let mediaDir = "";

export const api = {
  appInfo: async () => {
    const info = await call<AppInfo>("app_info");
    mediaDir = info.mediaDir;
    return info;
  },
  accountList: () => call<Account[]>("account_list"),
  sessionRestore: () => call<Account | null>("session_restore"),
  accountCreate: (username: string, displayName: string, password: string, remember: boolean) =>
    call<Account>("account_create", { username, displayName, password, remember }),
  accountLogin: (username: string, password: string, remember: boolean) =>
    call<Account>("account_login", { username, password, remember }),
  accountLogout: () => call<void>("account_logout"),
  accountSetDisplayName: (displayName: string) => call<Account>("account_set_display_name", { displayName }),
  accountChangePassword: (current: string, next: string) => call<void>("account_change_password", { current, next }),
  accountDelete: (password: string) => call<void>("account_delete", { password }),

  dataGet: () => call<UserData>("data_get"),
  profileSet: (profile: Profile) => call<void>("profile_set", { profile }),
  presenceSet: (kind: PresenceKind, durationSecs: number | null) =>
    call<UserData>("presence_set", { kind, durationSecs }),
  statusDesignSet: (design: StatusDesign) => call<void>("status_design_set", { design }),
  settingsSet: (settings: Settings) => call<void>("settings_set", { settings }),

  serverCreate: (name: string, icon: string | null, color: string) => call<Server>("server_create", { name, icon, color }),
  serverUpdate: (id: string, name: string, icon: string | null, color: string) =>
    call<Server>("server_update", { id, name, icon, color }),
  serverDelete: (id: string) => call<void>("server_delete", { id }),
  channelCreate: (serverId: string, name: string, kind: ChannelKind) =>
    call<Channel>("channel_create", { serverId, name, kind }),
  channelDelete: (serverId: string, channelId: string) => call<void>("channel_delete", { serverId, channelId }),
  messageSend: (serverId: string, channelId: string, content: string) =>
    call<Message>("message_send", { serverId, channelId, content }),
  messageEdit: (serverId: string, messageId: string, content: string) =>
    call<Message>("message_edit", { serverId, messageId, content }),
  messageDelete: (serverId: string, messageId: string) => call<void>("message_delete", { serverId, messageId }),

  windowMorph: (width: number, height: number, minWidth: number, minHeight: number) =>
    isTauri() ? invoke<void>("window_morph", { width, height, minWidth, minHeight }) : Promise.resolve(),

  /** Stores an image (png, jpg, webp or animated gif) and returns its file name. */
  mediaSave: async (file: Blob): Promise<string> => {
    const bytes = new Uint8Array(await file.arrayBuffer());
    if (isTauri()) return invoke<string>("media_save", bytes);
    const { previewMediaSave } = await import("./preview-backend");
    return previewMediaSave(file);
  },
};

const previewMedia = new Map<string, string>();
export const registerPreviewMedia = (name: string, url: string) => previewMedia.set(name, url);

/** URL the webview can load for a stored media file. */
export function mediaUrl(name: string | null | undefined): string | null {
  if (!name) return null;
  if (!isTauri()) return previewMedia.get(name) ?? null;
  return convertFileSrc(`${mediaDir}\\${name}`);
}

async function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  if (isTauri()) return invoke<T>(cmd, args);
  // Plain browser (design preview via `npm run dev`): no backend there.
  const { previewInvoke } = await import("./preview-backend");
  return previewInvoke<T>(cmd, args);
}

/** Error codes from the core as readable German sentences. */
export const ERROR_TEXT: Record<string, string> = {
  username_invalid: "Benutzername: 3 bis 24 Zeichen, nur a–z, 0–9, Punkt und Unterstrich.",
  username_taken: "Diesen Benutzernamen gibt es auf diesem Gerät schon.",
  display_name_invalid: "Der Anzeigename braucht 1 bis 32 Zeichen.",
  password_too_short: "Das Passwort braucht mindestens 8 Zeichen.",
  password_mismatch: "Die Passwörter stimmen nicht überein.",
  invalid_credentials: "Das Passwort stimmt nicht.",
  invalid_name: "Der Name braucht 1 bis 48 Zeichen.",
  invalid_bio: "Die Bio darf höchstens 190 Zeichen haben.",
  invalid_status_text: "Der Statustext darf höchstens 64 Zeichen haben.",
  invalid_content: "Nachrichten dürfen höchstens 4000 Zeichen haben.",
  unsupported_type: "Nur PNG, JPG, WEBP oder GIF.",
  too_large: "Das Bild ist größer als 10 MB.",
  storage: "Speichern ging nicht. Prüfe den Speicherplatz und versuche es erneut.",
};

export const errorText = (err: unknown) => (typeof err === "string" && ERROR_TEXT[err]) || ERROR_TEXT.storage;
