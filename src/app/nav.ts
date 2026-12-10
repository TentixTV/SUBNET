export type HomePage = "friends" | "requests" | "fiber";

export type View = { kind: "home"; page: HomePage } | { kind: "server"; serverId: string; channelId: string | null } | { kind: "discover" };

export type SettingsSection =
  | "badges"
  | "moderation"
  | "account"
  | "profile"
  | "status"
  | "privacy"
  | "fiber"
  | "uplinks"
  | "voice"
  | "sounds"
  | "appearance"
  | "keys"
  | "about";

export type Overlay =
  | { kind: "settings"; section: SettingsSection }
  | { kind: "studio" }
  | { kind: "server-create" }
  | { kind: "server-edit"; serverId: string }
  | { kind: "server-delete"; serverId: string }
  | { kind: "channel-create"; serverId: string; channelKind: "text" | "voice" }
  | { kind: "switcher" }
  | null;

export interface Nav {
  view: View;
  go: (v: View) => void;
  open: (o: Overlay) => void;
}
