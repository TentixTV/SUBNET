#!/usr/bin/env node
/**
 * Creates a signed SUBNET gift code for one account.
 *
 *   node scripts/grant-gift.mjs <SUBNET-ID> credit <euro>
 *   node scripts/grant-gift.mjs <SUBNET-ID> fiber|fiber-classic|uplink <months>
 *   node scripts/grant-gift.mjs <SUBNET-ID> item <item-id>
 *
 * Optional: --days <n> lets the code expire after n days.
 * The person pastes the code under Einstellungen > Geschenkinventar > Code einlösen.
 * Every code works once. Signed with the same key as badge codes, read from
 * %USERPROFILE%\.subnet\keys\badge-signing.key (override with SUBNET_BADGE_KEY).
 */
import { createPrivateKey, sign } from "node:crypto";
import { readFileSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";

const ITEMS = [
  "ring-aurora", "ring-sakura", "ring-ember", "ring-orbit", "ring-mono",
  "fx-stars", "fx-petals", "fx-neon", "name-candy", "name-ocean", "pack-cozy", "pack-night",
];
const args = process.argv.slice(2);
const di = args.indexOf("--days");
let days = 0;
if (di >= 0) {
  days = Number(args[di + 1]);
  args.splice(di, 2);
}
const [id, kind, value] = args;
const usage = () => {
  console.error(
    "Usage: node scripts/grant-gift.mjs <SUBNET-ID> credit <euro> | fiber|fiber-classic|uplink <months> | item <id> [--days n]\nItems: " +
      ITEMS.join(", "),
  );
  process.exit(1);
};
if (!id || !kind || value === undefined) usage();
const u = id.replace(/-/g, "").toLowerCase();
if (!/^[0-9a-f]{16}([0-9a-f]{16})?$/.test(u)) {
  console.error("That is not a SUBNET-ID (XXXX-XXXX-XXXX-XXXX) or account id.");
  process.exit(1);
}
const body = { u: u.slice(0, 16), g: kind, t: Math.floor(Date.now() / 1000) };
if (kind === "credit") {
  const cents = Math.round(Number(String(value).replace(",", ".")) * 100);
  if (!(cents > 0 && cents <= 100000)) usage();
  body.c = cents;
} else if (["fiber", "fiber-classic", "uplink"].includes(kind)) {
  const m = Number(value);
  if (!(Number.isInteger(m) && m >= 1 && m <= 120)) usage();
  body.m = m;
} else if (kind === "item") {
  if (!ITEMS.includes(value)) usage();
  body.i = value;
} else usage();
if (days > 0) body.x = body.t + Math.round(days * 86400);

const keyPath = process.env.SUBNET_BADGE_KEY ?? join(homedir(), ".subnet", "keys", "badge-signing.key");
const key = createPrivateKey(readFileSync(keyPath));
const payload = Buffer.from(JSON.stringify(body)).toString("base64url");
const sig = sign(null, Buffer.from(payload), key).toString("base64url");
console.log(`SNG1.${payload}.${sig}`);
