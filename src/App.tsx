import { useCallback, useEffect, useRef, useState } from "react";
import { TitleBar } from "./components/TitleBar";
import { OrbitIntro } from "./components/OrbitIntro";
import { TooltipLayer } from "./ui/Tooltip";
import { AuthScreen } from "./screens/AuthScreen";
import { SessionProvider } from "./app/session";
import { Shell } from "./app/Shell";
import { api, isTauri, type Account, type AppInfo } from "./lib/api";
import { findUpdate, type PendingUpdate } from "./lib/updater";
import { getCurrentWindow } from "@tauri-apps/api/window";

/** Window sizes: the compact portrait sign-in and the full app. */
const AUTH_SIZE = [600, 800, 480, 640] as const;
const APP_SIZE = [1200, 850, 940, 600] as const;

type Phase = "intro" | "auth" | "entering" | "app";

export function App() {
  const [phase, setPhase] = useState<Phase>("intro");
  const [info, setInfo] = useState<AppInfo | null>(null);
  const [hasAccounts, setHasAccounts] = useState<boolean | null>(null);
  const [account, setAccount] = useState<Account | null>(null);
  const [update, setUpdate] = useState<PendingUpdate | null>(null);
  const [installing, setInstalling] = useState(false);
  const restored = useRef<Promise<Account | null> | null>(null);

  useEffect(() => {
    api.appInfo().then(setInfo).catch(() => setInfo(null));
    api.accountList().then((list) => setHasAccounts(list.length > 0)).catch(() => setHasAccounts(false));
    restored.current = api.sessionRestore().catch(() => null);
    void restored.current.then(setAccount);
    findUpdate().then(setUpdate);
  }, []);

  // F11: fullscreen anywhere.
  useEffect(() => {
    if (!isTauri()) return;
    const key = async (e: KeyboardEvent) => {
      if (e.key !== "F11") return;
      e.preventDefault();
      const w = getCurrentWindow();
      await w.setFullscreen(!(await w.isFullscreen()));
    };
    window.addEventListener("keydown", key);
    return () => window.removeEventListener("keydown", key);
  }, []);

  // The intro dives in: if a session is remembered, the window grows with it.
  const onZoom = useCallback(() => {
    void restored.current?.then((a) => a && api.windowMorph(...APP_SIZE));
  }, []);

  const finishIntro = useCallback(() => {
    void (restored.current ?? Promise.resolve(null)).then((a) => setPhase(a ? "app" : "auth"));
  }, []);

  const enter = (a: Account) => {
    setHasAccounts(true);
    setAccount(a);
    setPhase("entering");
    void api.windowMorph(...APP_SIZE);
    window.setTimeout(() => setPhase("app"), 520);
  };

  const signedOut = useCallback(() => {
    setAccount(null);
    void api.accountList().then((l) => setHasAccounts(l.length > 0));
    void api.windowMorph(...AUTH_SIZE);
    setPhase("auth");
  }, []);

  const installUpdate = async () => {
    if (!update) return;
    setInstalling(true);
    try {
      await update.install();
    } catch {
      setInstalling(false);
    }
  };

  return (
    <div className={`app app--${phase}`}>
      <TitleBar update={update} onInstallUpdate={installUpdate} installing={installing} />
      <div className="app__body">
        {phase === "intro" && <OrbitIntro onDone={finishIntro} onZoom={onZoom} />}
        {(phase === "auth" || phase === "entering") && hasAccounts !== null && (
          <div className={`auth-stage${phase === "entering" ? " auth-stage--entering" : ""}`}>
            <AuthScreen info={info} initialMode={hasAccounts ? "login" : "create"} onSignedIn={enter} />
          </div>
        )}
        {phase === "app" && account && (
          <SessionProvider info={info} account={account} onAccount={setAccount} onSignedOut={signedOut}>
            <Shell />
          </SessionProvider>
        )}
      </div>
      <TooltipLayer />
    </div>
  );
}
