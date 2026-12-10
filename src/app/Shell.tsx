import { useCallback, useEffect, useMemo, useState } from "react";
import type { Server } from "../lib/api";
import { ChannelDialog, DeleteServerDialog, ServerDialog, Switcher } from "./dialogs";
import type { Nav, Overlay, View } from "./nav";
import { ServerRail } from "./ServerRail";
import { useSession } from "./session";
import { SettingsOverlay } from "./settings/Settings";
import { Sidebar } from "./Sidebar";
import { StatusStudio } from "./StatusStudio";
import { UserBar } from "./UserBar";
import { ChannelView, VoiceView } from "./views/Channel";
import { FiberView } from "./views/Fiber";
import { FriendsView, RequestsView } from "./views/Home";
import { DiscoverView } from "./views/Discover";
import "./shell.css";
import "./pages.css";

/** Last seen message time per channel, so unread counts survive a restart. */
function useReadMarks(accountId: string) {
  const key = `subnet.read.${accountId}`;
  const [marks, setMarks] = useState<Record<string, number>>(() => {
    try {
      return JSON.parse(localStorage.getItem(key) ?? "{}");
    } catch {
      return {};
    }
  });
  const mark = useCallback(
    (channelId: string, at: number) =>
      setMarks((m) => {
        if ((m[channelId] ?? 0) >= at) return m;
        const next = { ...m, [channelId]: at };
        localStorage.setItem(key, JSON.stringify(next));
        return next;
      }),
    [key],
  );
  return { marks, mark };
}

/** The signed-in app: server rail, sidebar, profile bar and the main view. */
export function Shell() {
  const s = useSession();
  const [view, setView] = useState<View>({ kind: "home", page: "friends" });
  const [overlay, setOverlay] = useState<Overlay>(null);
  const { marks, mark } = useReadMarks(s.account.id);

  const nav: Nav = useMemo(() => ({ view, go: setView, open: setOverlay }), [view]);
  const close = useCallback(() => setOverlay(null), []);

  // If the open server vanished (deleted), go home.
  const server = view.kind === "server" ? s.data.servers.find((x) => x.id === view.serverId) : undefined;
  useEffect(() => {
    if (view.kind === "server" && !server) setView({ kind: "home", page: "friends" });
  }, [view, server]);

  const channel = server && view.kind === "server" ? (server.channels.find((c) => c.id === view.channelId) ?? server.channels.find((c) => c.kind === "text") ?? server.channels[0]) : undefined;

  // Reading a channel marks it read.
  useEffect(() => {
    if (!server || !channel || channel.kind !== "text") return;
    const last = server.messages.filter((m) => m.channelId === channel.id).at(-1);
    if (last) mark(channel.id, last.createdAt);
  }, [server, channel, mark]);

  const unreadChannel = useCallback(
    (serverId: string, channelId: string) => {
      const srv = s.data.servers.find((x) => x.id === serverId);
      if (!srv) return 0;
      const seen = marks[channelId] ?? 0;
      return srv.messages.filter((m) => m.channelId === channelId && m.authorId !== s.account.id && m.createdAt > seen).length;
    },
    [s.data.servers, s.account.id, marks],
  );
  const unreadServer = useCallback((srv: Server) => srv.channels.reduce((n, c) => n + unreadChannel(srv.id, c.id), 0), [unreadChannel]);

  useEffect(() => {
    document.documentElement.toggleAttribute("data-reduce-motion", s.data.settings.reduceMotion);
  }, [s.data.settings.reduceMotion]);

  useEffect(() => {
    const key = async (e: KeyboardEvent) => {
      if (e.ctrlKey && e.key.toLowerCase() === "k") {
        e.preventDefault();
        setOverlay((o) => (o?.kind === "switcher" ? null : { kind: "switcher" }));
      } else if (e.ctrlKey && e.key === ",") {
        e.preventDefault();
        setOverlay({ kind: "settings", section: "account" });
      }
    };
    window.addEventListener("keydown", key);
    return () => window.removeEventListener("keydown", key);
  }, []);

  const findServer = (id: string) => s.data.servers.find((x) => x.id === id);

  let main: React.ReactNode;
  if (view.kind === "home") {
    main = view.page === "friends" ? <FriendsView nav={nav} /> : view.page === "requests" ? <RequestsView nav={nav} /> : <FiberView />;
  } else if (view.kind === "discover") {
    main = <DiscoverView nav={nav} />;
  } else if (server && channel) {
    main = channel.kind === "text" ? <ChannelView key={channel.id} server={server} channelId={channel.id} /> : <VoiceView server={server} channelId={channel.id} />;
  } else if (server) {
    main = <section className="page" />;
  }

  return (
    <div className="shell">
      <ServerRail nav={nav} unread={unreadServer} />
      <Sidebar nav={nav} unreadChannel={unreadChannel} />
      <main className="shell__main">{main}</main>
      <UserBar nav={nav} />

      {overlay?.kind === "settings" && <SettingsOverlay nav={nav} section={overlay.section} onClose={close} />}
      {overlay?.kind === "studio" && <StatusStudio onClose={close} />}
      {overlay?.kind === "server-create" && <ServerDialog nav={nav} onClose={close} />}
      {overlay?.kind === "server-edit" && findServer(overlay.serverId) && <ServerDialog nav={nav} server={findServer(overlay.serverId)} onClose={close} />}
      {overlay?.kind === "server-delete" && findServer(overlay.serverId) && (
        <DeleteServerDialog server={findServer(overlay.serverId)!} onClose={close} onDeleted={() => setView({ kind: "home", page: "friends" })} />
      )}
      {overlay?.kind === "channel-create" && <ChannelDialog nav={nav} serverId={overlay.serverId} initialKind={overlay.channelKind} onClose={close} />}
      {overlay?.kind === "switcher" && <Switcher nav={nav} onClose={close} />}
    </div>
  );
}
