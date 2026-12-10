/**
 * Badges and how they are earned. Team badges (Founder, Moderator, Supporter,
 * Bug Hunter) come as codes signed with the SUBNET team key; the app checks
 * the signature with the public key below, so a code cannot be forged or
 * moved to another account. The Alpha badge is given to every account made
 * before v1.0.
 */
export type BadgeId = "founder" | "moderator" | "supporter" | "alpha" | "bughunter1" | "bughunter2" | "bughunter3";

export interface BadgeInfo {
  id: BadgeId;
  name: string;
  desc: string;
  /** How to get it, shown in the badge gallery. */
  how: string;
  rarity: "Legendär" | "Episch" | "Selten" | "Besonders";
}

export const BADGES: BadgeInfo[] = [
  { id: "founder", name: "Founder", desc: "Hat SUBNET gegründet.", how: "Nur für den Gründer von SUBNET.", rarity: "Legendär" },
  { id: "moderator", name: "Moderator", desc: "Hält SUBNET sicher und freundlich.", how: "Vom SUBNET-Team vergeben.", rarity: "Episch" },
  { id: "supporter", name: "Supporter der ersten Stunde", desc: "Hat SUBNET mit Fiber unterstützt, bevor es groß wurde.", how: "Fiber in der Startphase holen.", rarity: "Episch" },
  { id: "alpha", name: "Alpha-Tester", desc: "War vor SUBNET v1.0 dabei.", how: "Ein Konto vor v1.0 anlegen.", rarity: "Selten" },
  { id: "bughunter1", name: "Bug Hunter", desc: "Hat einen Fehler in SUBNET gefunden und gemeldet.", how: "Einen bestätigten Fehler melden.", rarity: "Besonders" },
  { id: "bughunter2", name: "Bug Hunter Elite", desc: "Hat mehrere Fehler gefunden und gemeldet.", how: "Mehrere bestätigte Fehler melden.", rarity: "Selten" },
  { id: "bughunter3", name: "Bug Hunter Legende", desc: "Hat SUBNET mit vielen Funden stabiler gemacht.", how: "Viele bestätigte Fehler melden.", rarity: "Episch" },
];

export const badgeInfo = (id: BadgeId) => BADGES.find((b) => b.id === id)!;

const TEAM_KEY = "x4r_iS6RgL05ND7ekZEYce37VhPJoYL7ZpOKCS-cdZY";

const fromB64 = (s: string) => Uint8Array.from(atob(s.replace(/-/g, "+").replace(/_/g, "/").padEnd(Math.ceil(s.length / 4) * 4, "=")), (c) => c.charCodeAt(0));

let keyPromise: Promise<CryptoKey> | null = null;
const teamKey = () => (keyPromise ??= crypto.subtle.importKey("raw", fromB64(TEAM_KEY), { name: "Ed25519" }, false, ["verify"]));

/** Checks one code for this account; returns the badges it grants (empty if invalid). */
export async function verifyBadgeCode(code: string, accountId: string): Promise<BadgeId[]> {
  try {
    const [tag, payload, sig] = code.trim().split(".");
    if (tag !== "SNB1" || !payload || !sig) return [];
    const ok = await crypto.subtle.verify({ name: "Ed25519" }, await teamKey(), fromB64(sig), new TextEncoder().encode(payload));
    if (!ok) return [];
    const data = JSON.parse(new TextDecoder().decode(fromB64(payload))) as { u: string; b: string[] };
    if (data.u !== accountId.slice(0, 16).toLowerCase()) return [];
    const known = new Set(BADGES.map((b) => b.id));
    return data.b.filter((b): b is BadgeId => known.has(b as BadgeId) && b !== "alpha");
  } catch {
    return [];
  }
}

/** All badges of an account, in display order. */
export async function resolveBadges(codes: string[] | undefined, accountId: string): Promise<BadgeId[]> {
  const granted = new Set<BadgeId>(["alpha"]);
  for (const c of codes ?? []) for (const b of await verifyBadgeCode(c, accountId)) granted.add(b);
  // Only the highest Bug Hunter tier is shown.
  if (granted.has("bughunter3")) granted.delete("bughunter2");
  if (granted.has("bughunter3") || granted.has("bughunter2")) granted.delete("bughunter1");
  return BADGES.map((b) => b.id).filter((id) => granted.has(id));
}

/** Founder and Moderator see the moderation area. */
export const isStaff = (badges: BadgeId[]) => badges.includes("founder") || badges.includes("moderator");
