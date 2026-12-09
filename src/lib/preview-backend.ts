/**
 * Stand-in backend used ONLY when the UI runs in a normal browser
 * (`npm run dev` without Tauri) to preview the design. It keeps fake accounts
 * in memory. The real app always uses the Rust core.
 */
import type { Account } from "./api";

const accounts = new Map<string, { account: Account; password: string }>();

export async function previewInvoke<T>(cmd: string, args: Record<string, unknown> = {}): Promise<T> {
  await new Promise((r) => setTimeout(r, 350));
  switch (cmd) {
    case "app_info":
      return { version: "0.0.2", displayVersion: "v0.0.002", channel: "alpha" } as T;
    case "account_list":
      return [...accounts.values()].map((a) => a.account) as T;
    case "account_create": {
      const username = String(args.username).trim().toLowerCase();
      if (!/^[a-z0-9_.]{3,24}$/.test(username)) throw "username_invalid";
      if (accounts.has(username)) throw "username_taken";
      if (String(args.password).length < 8) throw "password_too_short";
      const account: Account = {
        id: crypto.randomUUID().replaceAll("-", ""),
        username,
        displayName: String(args.displayName).trim() || username,
        createdAt: Math.floor(Date.now() / 1000),
      };
      accounts.set(username, { account, password: String(args.password) });
      return account as T;
    }
    case "account_login": {
      const entry = accounts.get(String(args.username).trim().toLowerCase());
      if (!entry || entry.password !== args.password) throw "invalid_credentials";
      return entry.account as T;
    }
    default:
      throw new Error(`unknown command ${cmd}`);
  }
}
