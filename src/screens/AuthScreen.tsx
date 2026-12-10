import { useState, type FormEvent } from "react";
import { api, type Account, type AppInfo } from "../lib/api";
import { Icon, type IconName } from "../components/Icon";
import mark from "../../assets/brand/subnet-mark.png";
import "./AuthScreen.css";

type Mode = "login" | "create";

const ERRORS: Record<string, string> = {
  username_invalid: "Benutzername: 3 bis 24 Zeichen, nur a–z, 0–9, Punkt und Unterstrich.",
  username_taken: "Diesen Benutzernamen gibt es auf diesem Gerät schon.",
  display_name_invalid: "Der Anzeigename darf höchstens 32 Zeichen haben.",
  password_too_short: "Das Passwort braucht mindestens 8 Zeichen.",
  password_mismatch: "Die Passwörter stimmen nicht überein.",
  invalid_credentials: "Benutzername oder Passwort stimmt nicht.",
  storage: "Das Konto konnte nicht gespeichert werden. Prüfe den Speicherplatz und versuche es erneut.",
};

interface Props {
  info: AppInfo | null;
  initialMode: Mode;
  onSignedIn: (account: Account) => void;
}

export function AuthScreen({ info, initialMode, onSignedIn }: Props) {
  const [mode, setMode] = useState<Mode>(initialMode);
  const [username, setUsername] = useState("");
  const [displayName, setDisplayName] = useState("");
  const [password, setPassword] = useState("");
  const [confirm, setConfirm] = useState("");
  const [showPassword, setShowPassword] = useState(false);
  const [busy, setBusy] = useState(false);
  const [remember, setRemember] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const switchMode = (next: Mode) => {
    setMode(next);
    setError(null);
    setPassword("");
    setConfirm("");
  };

  const submit = async (e: FormEvent) => {
    e.preventDefault();
    setError(null);
    if (mode === "create" && password !== confirm) {
      setError("password_mismatch");
      return;
    }
    setBusy(true);
    try {
      const account =
        mode === "login"
          ? await api.accountLogin(username, password, remember)
          : await api.accountCreate(username, displayName, password, remember);
      onSignedIn(account);
    } catch (err) {
      setError(typeof err === "string" && err in ERRORS ? err : "storage");
    } finally {
      setBusy(false);
    }
  };

  const creating = mode === "create";

  return (
    <main className="auth">
      <div className="auth__column">
        <img className="auth__mark" src={mark} alt="SUBNET" draggable={false} />

        <h1 className="auth__title">{creating ? "Konto erstellen" : "Willkommen zurück"}</h1>
        <p className="auth__lead">
          {creating
            ? "Dein Konto lebt nur auf diesem Gerät, ohne Server."
            : "Melde dich mit deinem lokalen Konto an."}
        </p>

        <div className="switch" role="tablist" data-mode={mode}>
          <span className="switch__thumb" aria-hidden="true" />
          <button role="tab" aria-selected={!creating} onClick={() => switchMode("login")} type="button">
            Anmelden
          </button>
          <button role="tab" aria-selected={creating} onClick={() => switchMode("create")} type="button">
            Konto erstellen
          </button>
        </div>

        <form className="auth__form" onSubmit={submit} noValidate>
          <Field icon="user" label="Benutzername">
            <input
              value={username}
              onChange={(e) => setUsername(e.target.value)}
              autoComplete="username"
              spellCheck={false}
              autoFocus
              placeholder="z. B. sandro"
            />
          </Field>

          {creating && (
            <Field icon="badge" label="Anzeigename" hint="optional">
              <input
                value={displayName}
                onChange={(e) => setDisplayName(e.target.value)}
                placeholder="So sehen dich andere"
                maxLength={32}
              />
            </Field>
          )}

          <Field
            icon="lock"
            label="Passwort"
            trailing={
              <button
                type="button"
                className="field__toggle glow-icon"
                onClick={() => setShowPassword((v) => !v)}
                aria-label={showPassword ? "Passwort verbergen" : "Passwort anzeigen"}
              >
                <Icon name={showPassword ? "eyeOff" : "eye"} size={18} />
              </button>
            }
          >
            <input
              type={showPassword ? "text" : "password"}
              value={password}
              onChange={(e) => setPassword(e.target.value)}
              autoComplete={creating ? "new-password" : "current-password"}
              placeholder={creating ? "Mindestens 8 Zeichen" : ""}
            />
          </Field>

          {creating && (
            <Field icon="lock" label="Passwort bestätigen">
              <input
                type={showPassword ? "text" : "password"}
                value={confirm}
                onChange={(e) => setConfirm(e.target.value)}
                autoComplete="new-password"
              />
            </Field>
          )}

          <label className="remember">
            <input type="checkbox" checked={remember} onChange={(e) => setRemember(e.target.checked)} />
            <span className="remember__box" aria-hidden="true">
              <Icon name="check" size={14} />
            </span>
            Angemeldet bleiben
          </label>

          <p className="auth__error" role="alert">
            {error ? ERRORS[error] : ""}
          </p>

          <button className="primary" type="submit" disabled={busy || !username || !password}>
            <span className="primary__label">{busy ? "Einen Moment" : creating ? "Konto erstellen" : "Anmelden"}</span>
          </button>
        </form>
      </div>

      <footer className="auth__footer">
        <span>{info ? `${info.displayVersion} ${info.channel}` : ""}</span>
      </footer>
    </main>
  );
}

function Field(props: { icon: IconName; label: string; hint?: string; trailing?: React.ReactNode; children: React.ReactNode }) {
  return (
    <label className="field">
      <span className="field__label">
        {props.label}
        {props.hint && <span className="field__hint">{props.hint}</span>}
      </span>
      <span className="field__box">
        <span className="field__icon">
          <Icon name={props.icon} size={18} />
        </span>
        {props.children}
        {props.trailing}
      </span>
    </label>
  );
}
