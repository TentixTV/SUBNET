import { useCallback, useEffect, useState } from "react";
import { TitleBar } from "./components/TitleBar";
import { OrbitIntro } from "./components/OrbitIntro";
import { AuthScreen } from "./screens/AuthScreen";
import { HomeScreen } from "./screens/HomeScreen";
import { api, type Account, type AppInfo } from "./lib/api";
import { findUpdate, type PendingUpdate } from "./lib/updater";

export function App() {
  const [introDone, setIntroDone] = useState(false);
  const [info, setInfo] = useState<AppInfo | null>(null);
  const [hasAccounts, setHasAccounts] = useState<boolean | null>(null);
  const [account, setAccount] = useState<Account | null>(null);
  const [update, setUpdate] = useState<PendingUpdate | null>(null);
  const [installing, setInstalling] = useState(false);

  useEffect(() => {
    api.appInfo().then(setInfo).catch(() => setInfo(null));
    api.accountList().then((list) => setHasAccounts(list.length > 0)).catch(() => setHasAccounts(false));
    findUpdate().then(setUpdate);
  }, []);

  const finishIntro = useCallback(() => setIntroDone(true), []);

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
    <div className="app">
      <TitleBar info={info} update={update} onInstallUpdate={installUpdate} installing={installing} />
      <div className="app__body">
        {!introDone && <OrbitIntro onDone={finishIntro} />}
        {introDone && hasAccounts !== null && !account && (
          <AuthScreen
            info={info}
            initialMode={hasAccounts ? "login" : "create"}
            onSignedIn={(a) => {
              setHasAccounts(true);
              setAccount(a);
            }}
          />
        )}
        {account && <HomeScreen account={account} onSignOut={() => setAccount(null)} />}
      </div>
    </div>
  );
}
