#!/usr/bin/env node
/**
 * Creates a signed SUBNET badge code for one account.
 *
 *   node scripts/grant-badge.mjs <SUBNET-ID or account id> <badge> [badge...]
 *
 * Badges: founder, moderator, supporter, bughunter1, bughunter2, bughunter3, verified, partner
 * The person pastes the code under Einstellungen > Abzeichen > Code einlösen.
 *
 * The private key never lives in the repository: it is read from
 * %USERPROFILE%\.subnet\keys\badge-signing.key (override with SUBNET_BADGE_KEY).
 * The app only holds the public key (src/lib/badges.ts), so a code cannot be
 * forged or moved to another account.
 */
import { createPrivateKey, sign } from "node:crypto";
import { readFileSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";

const KNOWN = ["founder", "moderator", "supporter", "bughunter1", "bughunter2", "bughunter3", "verified", "partner"];
const [id, ...badges] = process.argv.slice(2);
if (!id || badges.length === 0) {
  console.error("Usage: node scripts/grant-badge.mjs <SUBNET-ID> <badge> [badge...]\nBadges: " + KNOWN.join(", "));
  process.exit(1);
}
const bad = badges.filter((b) => !KNOWN.includes(b));
if (bad.length) {
  console.error("Unknown badge: " + bad.join(", "));
  process.exit(1);
}
// SUBNET-ID is the first 16 hex chars of the account id, grouped in fours.
const u = id.replace(/-/g, "").toLowerCase();
if (!/^[0-9a-f]{16}([0-9a-f]{16})?$/.test(u)) {
  console.error("That is not a SUBNET-ID (XXXX-XXXX-XXXX-XXXX) or account id.");
  process.exit(1);
}
const keyPath = process.env.SUBNET_BADGE_KEY ?? join(homedir(), ".subnet", "keys", "badge-signing.key");
const key = createPrivateKey(readFileSync(keyPath));
const payload = Buffer.from(JSON.stringify({ u: u.slice(0, 16), b: badges, t: Math.floor(Date.now() / 1000) })).toString("base64url");
const sig = sign(null, Buffer.from(payload), key).toString("base64url");
console.log(`SNB1.${payload}.${sig}`);
