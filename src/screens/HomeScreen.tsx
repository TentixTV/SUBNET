import type { Account } from "../lib/api";
import { Icon } from "../components/Icon";
import "./HomeScreen.css";

/** Placeholder until servers, channels and friends arrive in later versions. */
export function HomeScreen({ account, onSignOut }: { account: Account; onSignOut: () => void }) {
  return (
    <main className="home">
      <div className="home__avatar" aria-hidden="true">
        {account.displayName.slice(0, 1).toUpperCase()}
      </div>
      <h1 className="home__title">Hallo, {account.displayName}</h1>
      <p className="home__lead">
        Hier entsteht dein SUBNET. Server, Kanäle und Freunde kommen in den nächsten Versionen.
      </p>
      <button className="ghost glow-icon" onClick={onSignOut}>
        <Icon name="logout" size={18} />
        Abmelden
      </button>
    </main>
  );
}
