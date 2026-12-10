/**
 * Stand-in backend used ONLY when the UI runs in a normal browser
 * (`npm run dev` without Tauri) to preview the design. It mirrors the Rust
 * core's rules roughly and keeps everything in localStorage. The real app
 * always uses the Rust core.
 */
import { registerPreviewMedia, type Account, type Server, type UserData } from "./api";

interface Db {
  accounts: { account: Account; password: string }[];
  data: Record<string, UserData>;
  session: string | null;
}

const KEY = "subnet-preview-db";
let current: string | null = null;

const load = (): Db => {
  try {
    return JSON.parse(localStorage.getItem(KEY) ?? "") as Db;
  } catch {
    return { accounts: [], data: {}, session: null };
  }
};
const save = (db: Db) => localStorage.setItem(KEY, JSON.stringify(db));
const id = () => crypto.randomUUID().replaceAll("-", "");
const now = () => Math.floor(Date.now() / 1000);

const fresh = (): UserData => ({
  version: 1,
  profile: { bio: "", accentColor: "#7c4dff", avatar: null, banner: null, statusText: "" },
  presence: { kind: "online", until: null },
  statusDesign: null,
  settings: {
    uiSounds: true,
    messageSounds: true,
    startupSound: true,
    soundVolume: 0.6,
    micMuted: false,
    deafened: false,
    inputDevice: null,
    outputDevice: null,
    reduceMotion: false,
    linkProtection: true,
    allowDms: true,
    messageRequests: true,
    frEveryone: true,
    frFriendsOfFriends: true,
    frServerMembers: true,
    spamFilter: "strangers",
  },
  servers: [],
});

export async function previewMediaSave(file: Blob): Promise<string> {
  if (!/^image\/(png|jpeg|gif|webp)$/.test(file.type)) throw "unsupported_type";
  if (file.size > 10 * 1024 * 1024) throw "too_large";
  const name = `${id()}.${file.type.split("/")[1]}`;
  registerPreviewMedia(name, URL.createObjectURL(file));
  return name;
}

export async function previewInvoke<T>(cmd: string, a: Record<string, unknown> = {}): Promise<T> {
  await new Promise((r) => setTimeout(r, 120));
  const db = load();
  const me = () => {
    if (!current) throw "not_signed_in";
    return current;
  };
  const data = () => (db.data[me()] ??= fresh());
  const server = (sid: unknown) => {
    const s = data().servers.find((x) => x.id === sid);
    if (!s) throw "not_found";
    return s;
  };
  const done = <R>(value: R) => {
    save(db);
    return value as unknown as T;
  };

  switch (cmd) {
    case "app_info":
      return { version: "0.1.1", displayVersion: "v0.1.001", channel: "alpha", mediaDir: "" } as T;
    case "account_list":
      return db.accounts.map((x) => x.account) as T;
    case "session_restore": {
      const acc = db.accounts.find((x) => x.account.id === db.session)?.account ?? null;
      current = acc?.id ?? null;
      return acc as T;
    }
    case "account_create": {
      const username = String(a.username).trim().toLowerCase();
      if (!/^[a-z0-9_.]{3,24}$/.test(username)) throw "username_invalid";
      if (db.accounts.some((x) => x.account.username === username)) throw "username_taken";
      if (String(a.password).length < 8) throw "password_too_short";
      const account: Account = {
        id: id(),
        username,
        displayName: String(a.displayName).trim() || username,
        createdAt: now(),
      };
      db.accounts.push({ account, password: String(a.password) });
      current = account.id;
      db.session = a.remember ? account.id : null;
      return done(account);
    }
    case "account_login": {
      const entry = db.accounts.find((x) => x.account.username === String(a.username).trim().toLowerCase());
      if (!entry || entry.password !== a.password) throw "invalid_credentials";
      current = entry.account.id;
      db.session = a.remember ? entry.account.id : null;
      return done(entry.account);
    }
    case "account_logout":
      current = null;
      db.session = null;
      return done(undefined);
    case "account_set_display_name": {
      const entry = db.accounts.find((x) => x.account.id === me())!;
      const name = String(a.displayName).trim();
      if (!name || name.length > 32) throw "display_name_invalid";
      entry.account.displayName = name;
      return done(entry.account);
    }
    case "account_change_password": {
      const entry = db.accounts.find((x) => x.account.id === me())!;
      if (entry.password !== a.current) throw "invalid_credentials";
      if (String(a.next).length < 8) throw "password_too_short";
      entry.password = String(a.next);
      return done(undefined);
    }
    case "account_delete": {
      const entry = db.accounts.find((x) => x.account.id === me())!;
      if (entry.password !== a.password) throw "invalid_credentials";
      db.accounts = db.accounts.filter((x) => x !== entry);
      delete db.data[entry.account.id];
      current = null;
      db.session = null;
      return done(undefined);
    }
    case "data_get": {
      const d = data();
      if (d.presence.until && d.presence.until <= now()) d.presence = { kind: "online", until: null };
      return done(d);
    }
    case "profile_set":
      data().profile = a.profile as UserData["profile"];
      return done(undefined);
    case "presence_set": {
      const secs = a.durationSecs as number | null;
      data().presence = { kind: a.kind as UserData["presence"]["kind"], until: secs == null ? null : now() + secs };
      return done(data());
    }
    case "status_design_set":
      data().statusDesign = a.design as UserData["statusDesign"];
      return done(undefined);
    case "settings_set":
      data().settings = a.settings as UserData["settings"];
      return done(undefined);
    case "server_create": {
      const name = String(a.name).trim();
      if (!name || name.length > 48) throw "invalid_name";
      const s: Server = {
        id: id(),
        name,
        icon: (a.icon as string) ?? null,
        color: String(a.color),
        ownerId: me(),
        createdAt: now(),
        channels: [
          { id: id(), name: "allgemein", kind: "text" },
          { id: id(), name: "Lounge", kind: "voice" },
        ],
        messages: [],
      };
      data().servers.push(s);
      return done(s);
    }
    case "server_update": {
      const s = server(a.id);
      const name = String(a.name).trim();
      if (!name || name.length > 48) throw "invalid_name";
      Object.assign(s, { name, icon: a.icon ?? null, color: a.color });
      return done(s);
    }
    case "server_delete":
      data().servers = data().servers.filter((s) => s.id !== a.id);
      return done(undefined);
    case "channel_create": {
      const s = server(a.serverId);
      let name = String(a.name).trim();
      if (!name || name.length > 32) throw "invalid_name";
      if (a.kind === "text") name = name.toLowerCase().replaceAll(" ", "-");
      const c = { id: id(), name, kind: a.kind as "text" | "voice" };
      s.channels.push(c);
      return done(c);
    }
    case "channel_delete": {
      const s = server(a.serverId);
      s.channels = s.channels.filter((c) => c.id !== a.channelId);
      s.messages = s.messages.filter((m) => m.channelId !== a.channelId);
      return done(undefined);
    }
    case "message_send": {
      const content = String(a.content).trim();
      if (!content || content.length > 4000) throw "invalid_content";
      const m = { id: id(), channelId: String(a.channelId), authorId: me(), content, createdAt: now(), editedAt: null };
      server(a.serverId).messages.push(m);
      return done(m);
    }
    case "message_edit": {
      const m = server(a.serverId).messages.find((x) => x.id === a.messageId)!;
      Object.assign(m, { content: String(a.content).trim(), editedAt: now() });
      return done(m);
    }
    case "message_delete": {
      const s = server(a.serverId);
      s.messages = s.messages.filter((m) => m.id !== a.messageId);
      return done(undefined);
    }
    default:
      throw new Error(`unknown command ${cmd}`);
  }
}
