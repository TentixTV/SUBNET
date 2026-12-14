#!/usr/bin/env node
/**
 * Creates a SUBNET gift code (XXXX-XXXX-XXXX-XXXX) on the SUBNET server.
 *
 *   node scripts/grant-gift.mjs <SUBNET-ID|any> credit <euro>
 *   node scripts/grant-gift.mjs <SUBNET-ID|any> fiber|fiber-classic|uplink <months>
 *   node scripts/grant-gift.mjs <SUBNET-ID|any> fiber-lifetime
 *   node scripts/grant-gift.mjs <SUBNET-ID|any> item <item-id>
 *   node scripts/grant-gift.mjs <SUBNET-ID|any> badge <badge-id>
 *
 * Options: --days <n> (expires after n days), --uses <n> (how many people may use it, only with "any").
 * The person types the code under Einstellungen > Geschenkinventar (or Abzeichen) > Code einlösen,
 * with or without the dashes. Uses the admin token from %USERPROFILE%\.subnet\keys\subnet-admin.key.
 */
import { readFileSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";

const ITEMS = [
  "ring-aurora", "ring-sakura", "ring-ember", "ring-orbit", "ring-mono",
  "fx-stars", "fx-petals", "fx-neon", "name-candy", "name-ocean", "pack-cozy", "pack-night",
];
const BADGES = ["founder", "moderator", "supporter", "bughunter1", "bughunter2", "bughunter3", "verified", "partner", "schwimmer"];
const args = process.argv.slice(2);
const opt = (name) => {
  const i = args.indexOf(name);
  if (i < 0) return 0;
  const v = Number(args[i + 1]);
  args.splice(i, 2);
  return v;
};
const days = opt("--days");
const uses = opt("--uses");
const [id, kind, value] = args;
const usage = () => {
  console.error("Usage: node scripts/grant-gift.mjs <SUBNET-ID|any> <kind> [value] [--days n] [--uses n]\nItems: " + ITEMS.join(", ") + "\nBadges: " + BADGES.join(", "));
  process.exit(1);
};
if (!id || !kind) usage();
const account = id === "any" ? "" : id.replace(/-/g, "").toLowerCase();
if (account && !/^[0-9a-f]{16}([0-9a-f]{16})?$/.test(account)) {
  console.error("That is not a SUBNET-ID (XXXX-XXXX-XXXX-XXXX) or account id.");
  process.exit(1);
}
const v = {};
if (kind === "credit") {
  const cents = Math.round(Number(String(value).replace(",", ".")) * 100);
  if (!(cents > 0 && cents <= 100000)) usage();
  v.c = cents;
} else if (["fiber", "fiber-classic", "uplink"].includes(kind)) {
  const m = Number(value);
  if (!(Number.isInteger(m) && m >= 1 && m <= 120)) usage();
  v.m = m;
} else if (kind === "item") {
  if (!ITEMS.includes(value)) usage();
  v.i = value;
} else if (kind === "badge") {
  if (!BADGES.includes(value)) usage();
  v.b = value;
} else if (kind !== "fiber-lifetime") usage();

const server = process.env.SUBNET_SERVER ?? "https://subnet.tentix.space";
const admin = readFileSync(join(homedir(), ".subnet", "keys", "subnet-admin.key"), "utf8").trim();
const body = { kind, value: v, account: account.slice(0, 16) };
if (days > 0) body.days = days;
if (uses > 0) body.uses = uses;
const res = await fetch(server + "/v1/admin/codes", { method: "POST", headers: { Authorization: "Bearer " + admin, "Content-Type": "application/json" }, body: JSON.stringify(body) });
const out = await res.json().catch(() => ({}));
if (!res.ok) {
  console.error(out.error ?? "Error " + res.status);
  process.exit(1);
}
console.log(out.code);
