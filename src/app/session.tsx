import { createContext, useCallback, useContext, useEffect, useMemo, useRef, useState, type ReactNode } from "react";
import {
  api,
  type Account,
  type AppInfo,
  type ChannelKind,
  type PresenceKind,
  type Profile,
  type Server,
  type Settings,
  type StatusDesign,
  type UserData,
} from "../lib/api";
import { playUiSound, type UiSound } from "../lib/sound/ui";

/** Everything the signed-in app needs: the account, its data and the actions on it. */
export interface Session {
  info: AppInfo | null;
  account: Account;
  data: UserData;
  sound: (name: UiSound) => void;
  setDisplayName: (name: string) => Promise<void>;
  setProfile: (profile: Profile) => Promise<void>;
  setPresence: (kind: PresenceKind, durationSecs: number | null) => Promise<void>;
  setStatusDesign: (design: StatusDesign) => Promise<void>;
  setSettings: (patch: Partial<Settings>) => Promise<void>;
  createServer: (name: string, icon: string | null, color: string) => Promise<Server>;
  updateServer: (id: string, name: string, icon: string | null, color: string) => Promise<void>;
  deleteServer: (id: string) => Promise<void>;
  createChannel: (serverId: string, name: string, kind: ChannelKind) => Promise<string>;
  deleteChannel: (serverId: string, channelId: string) => Promise<void>;
  sendMessage: (serverId: string, channelId: string, content: string) => Promise<void>;
  editMessage: (serverId: string, messageId: string, content: string) => Promise<void>;
  deleteMessage: (serverId: string, messageId: string) => Promise<void>;
  signOut: () => Promise<void>;
  deleteAccount: (password: string) => Promise<void>;
}

const Ctx = createContext<Session | null>(null);

export function useSession() {
  const s = useContext(Ctx);
  if (!s) throw new Error("useSession outside SessionProvider");
  return s;
}

interface Props {
  info: AppInfo | null;
  account: Account;
  onAccount: (a: Account) => void;
  onSignedOut: () => void;
  children: ReactNode;
}

export function SessionProvider({ info, account, onAccount, onSignedOut, children }: Props) {
  const [data, setData] = useState<UserData | null>(null);
  const dataRef = useRef<UserData | null>(null);
  dataRef.current = data;

  const reload = useCallback(() => api.dataGet().then(setData), []);
  useEffect(() => {
    void reload();
  }, [reload, account.id]);

  // A timed status (e.g. "Nicht stören für 1 Stunde") ends on its own.
  useEffect(() => {
    const until = data?.presence.until;
    if (!until) return;
    const ms = Math.max(0, until * 1000 - Date.now()) + 500;
    const t = window.setTimeout(() => void reload(), Math.min(ms, 2 ** 31 - 1));
    return () => window.clearTimeout(t);
  }, [data?.presence.until, reload]);

  const patch = (change: (d: UserData) => UserData) => setData((d) => (d ? change(d) : d));
  const servers = (fn: (list: Server[]) => Server[]) => patch((d) => ({ ...d, servers: fn(d.servers) }));
  const mapServer = (id: string, fn: (s: Server) => Server) => servers((l) => l.map((s) => (s.id === id ? fn(s) : s)));

  const session = useMemo<Session | null>(() => {
    if (!data) return null;
    return {
      info,
      account,
      data,
      sound: (name) => {
        const s = dataRef.current?.settings;
        if (!s) return;
        if (name === "message" ? !s.messageSounds || dataRef.current?.presence.kind === "dnd" : !s.uiSounds) return;
        void playUiSound(name, s.soundVolume);
      },
      setDisplayName: async (name) => onAccount(await api.accountSetDisplayName(name)),
      setProfile: async (profile) => {
        await api.profileSet(profile);
        patch((d) => ({ ...d, profile }));
      },
      setPresence: async (kind, secs) => setData(await api.presenceSet(kind, secs)),
      setStatusDesign: async (design) => {
        await api.statusDesignSet(design);
        patch((d) => ({ ...d, statusDesign: design }));
      },
      setSettings: async (p) => {
        const next = { ...dataRef.current!.settings, ...p };
        patch((d) => ({ ...d, settings: next }));
        await api.settingsSet(next);
      },
      createServer: async (name, icon, color) => {
        const s = await api.serverCreate(name, icon, color);
        servers((l) => [...l, s]);
        return s;
      },
      updateServer: async (id, name, icon, color) => {
        const s = await api.serverUpdate(id, name, icon, color);
        mapServer(id, (old) => ({ ...old, name: s.name, icon: s.icon, color: s.color }));
      },
      deleteServer: async (id) => {
        await api.serverDelete(id);
        servers((l) => l.filter((s) => s.id !== id));
      },
      createChannel: async (serverId, name, kind) => {
        const c = await api.channelCreate(serverId, name, kind);
        mapServer(serverId, (s) => ({ ...s, channels: [...s.channels, c] }));
        return c.id;
      },
      deleteChannel: async (serverId, channelId) => {
        await api.channelDelete(serverId, channelId);
        mapServer(serverId, (s) => ({
          ...s,
          channels: s.channels.filter((c) => c.id !== channelId),
          messages: s.messages.filter((m) => m.channelId !== channelId),
        }));
      },
      sendMessage: async (serverId, channelId, content) => {
        const m = await api.messageSend(serverId, channelId, content);
        mapServer(serverId, (s) => ({ ...s, messages: [...s.messages, m] }));
      },
      editMessage: async (serverId, messageId, content) => {
        const m = await api.messageEdit(serverId, messageId, content);
        mapServer(serverId, (s) => ({ ...s, messages: s.messages.map((x) => (x.id === messageId ? m : x)) }));
      },
      deleteMessage: async (serverId, messageId) => {
        await api.messageDelete(serverId, messageId);
        mapServer(serverId, (s) => ({ ...s, messages: s.messages.filter((x) => x.id !== messageId) }));
      },
      signOut: async () => {
        await api.accountLogout();
        onSignedOut();
      },
      deleteAccount: async (password) => {
        await api.accountDelete(password);
        onSignedOut();
      },
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [data, account, info]);

  if (!session) return <div className="shell-loading" />;
  return <Ctx.Provider value={session}>{children}</Ctx.Provider>;
}
