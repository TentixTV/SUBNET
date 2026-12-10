/**
 * Link protection: finds links in a message and rates each one with local
 * heuristics, without sending anything anywhere. Catches the usual phishing
 * tricks: look-alike brand domains, punycode, raw IP hosts, "@" tricks,
 * fake gift/nitro/steam pages, shorteners and risky TLDs.
 */

export type LinkRisk = "ok" | "caution" | "danger";

export interface LinkCheck {
  url: string;
  host: string;
  risk: LinkRisk;
  reasons: string[];
}

const URL_RE = /\bhttps?:\/\/[^\s<>"']+[^\s<>"'.,;:!?)\]]/gi;

/** Brands phishers copy most, with their real registrable domains. */
const BRANDS: Record<string, string[]> = {
  discord: ["discord.com", "discord.gg", "discordapp.com", "discord.media", "discordapp.net"],
  steam: ["steampowered.com", "steamcommunity.com", "steamstatic.com"],
  paypal: ["paypal.com", "paypal.me"],
  google: ["google.com", "google.de", "youtube.com", "youtu.be", "gmail.com"],
  microsoft: ["microsoft.com", "live.com", "outlook.com", "office.com", "xbox.com"],
  apple: ["apple.com", "icloud.com"],
  amazon: ["amazon.com", "amazon.de", "amzn.to"],
  epicgames: ["epicgames.com"],
  instagram: ["instagram.com"],
  facebook: ["facebook.com", "fb.com"],
  twitch: ["twitch.tv"],
  github: ["github.com"],
  netflix: ["netflix.com"],
  spotify: ["spotify.com"],
  roblox: ["roblox.com"],
  binance: ["binance.com"],
  coinbase: ["coinbase.com"],
  sparkasse: ["sparkasse.de"],
  dhl: ["dhl.de", "dhl.com"],
  subnet: [],
};

const SHORTENERS = new Set(["bit.ly", "tinyurl.com", "t.co", "goo.gl", "is.gd", "cutt.ly", "rb.gy", "shorturl.at", "ow.ly", "t.ly", "s.id", "v.gd"]);
const RISKY_TLDS = new Set(["zip", "mov", "xyz", "top", "click", "gq", "tk", "ml", "cf", "ga", "ru", "cn", "su", "rest", "cam", "icu", "sbs", "cfd", "buzz", "monster", "lol", "quest"]);
const BAIT = /(free|gratis|gift|giveaway|nitro|airdrop|claim|verify|verif|login|signin|secure|account|wallet|bonus|promo|reward|unlock|support|update|billing|recovery|steamgift|csgo|skins?)/i;

/** Character swaps phishers use (rn→m, 0→o, 1→l …). */
const unconfuse = (s: string) =>
  s.replace(/rn/g, "m").replace(/vv/g, "w").replace(/0/g, "o").replace(/[1|!]/g, "l").replace(/3/g, "e").replace(/5/g, "s").replace(/\$/g, "s").replace(/@/g, "a");

function distance(a: string, b: string) {
  const d = Array.from({ length: a.length + 1 }, (_, i) => [i, ...Array(b.length).fill(0)]);
  for (let j = 1; j <= b.length; j++) d[0][j] = j;
  for (let i = 1; i <= a.length; i++)
    for (let j = 1; j <= b.length; j++)
      d[i][j] = Math.min(d[i - 1][j] + 1, d[i][j - 1] + 1, d[i - 1][j - 1] + (a[i - 1] === b[j - 1] ? 0 : 1));
  return d[a.length][b.length];
}

const registrable = (host: string) => host.split(".").slice(-2).join(".");

export function checkLink(raw: string): LinkCheck {
  const reasons: string[] = [];
  let url: URL;
  try {
    url = new URL(raw);
  } catch {
    return { url: raw, host: raw, risk: "danger", reasons: ["Die Adresse ist kaputt."] };
  }
  const host = url.hostname.toLowerCase();
  const base = registrable(host);
  const label = base.split(".")[0];
  const tld = host.split(".").pop() ?? "";
  let score = 0;

  if (url.username || url.password || raw.includes("@")) {
    score += 3;
    reasons.push("Enthält ein @: das wahre Ziel steht dahinter.");
  }
  if (/^\d{1,3}(\.\d{1,3}){3}$/.test(host) || host.startsWith("[")) {
    score += 3;
    reasons.push("Führt auf eine nackte IP-Adresse statt auf eine Domain.");
  }
  if (host.split(".").some((p) => p.startsWith("xn--"))) {
    score += 3;
    reasons.push("Nutzt Sonderzeichen, die wie normale Buchstaben aussehen (Punycode).");
  }
  if (url.protocol === "http:") {
    score += 1;
    reasons.push("Unverschlüsselt (http statt https).");
  }
  if (RISKY_TLDS.has(tld)) {
    score += 1;
    reasons.push(`Die Endung .${tld} wird oft für Betrug genutzt.`);
  }
  if (SHORTENERS.has(base)) {
    score += 1;
    reasons.push("Kurzlink: das echte Ziel ist versteckt.");
  }
  if (host.split(".").length > 4) {
    score += 1;
    reasons.push("Ungewöhnlich viele Subdomains.");
  }

  const official = Object.values(BRANDS).flat();
  if (!official.includes(base)) {
    const plain = unconfuse(host.replace(/[-.]/g, ""));
    for (const [brand, domains] of Object.entries(BRANDS)) {
      if (domains.length === 0) continue;
      const near = distance(unconfuse(label), brand) <= (brand.length > 6 ? 2 : 1) && label !== brand;
      if (plain.includes(brand) || near) {
        score += 4;
        reasons.push(`Sieht aus wie ${brand}, gehört aber nicht dazu (echt wäre ${domains[0]}).`);
        break;
      }
    }
  }
  if (BAIT.test(host) || (score > 0 && BAIT.test(url.pathname))) {
    score += 2;
    reasons.push("Lockwörter wie Gratis, Gift oder Login in der Adresse.");
  }

  const risk: LinkRisk = score >= 4 ? "danger" : score >= 2 ? "caution" : "ok";
  return { url: raw, host, risk, reasons };
}

/** Splits text into plain parts and checked links. */
export function splitLinks(text: string): (string | LinkCheck)[] {
  const out: (string | LinkCheck)[] = [];
  let last = 0;
  for (const m of text.matchAll(URL_RE)) {
    if (m.index! > last) out.push(text.slice(last, m.index));
    out.push(checkLink(m[0]));
    last = m.index! + m[0].length;
  }
  if (last < text.length) out.push(text.slice(last));
  return out;
}
