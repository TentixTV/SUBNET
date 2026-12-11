#!/usr/bin/env node
/**
 * Signs a SUBNET.exe for the self update and writes latest.json next to it.
 *
 *   node scripts/sign-update.mjs <path to SUBNET.exe> <version> <download url>
 *
 * Upload SUBNET.exe and latest.json to the update server. The app only
 * installs a file whose signature matches the team key.
 * The private key is read from %USERPROFILE%\.subnet\keys\badge-signing.key
 * (override with SUBNET_BADGE_KEY).
 */
import { createPrivateKey, sign } from "node:crypto";
import { readFileSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join } from "node:path";

const [exe, version, url] = process.argv.slice(2);
if (!exe || !version || !url || !url.startsWith("https://")) {
  console.error("Usage: node scripts/sign-update.mjs <SUBNET.exe> <version> <https download url>");
  process.exit(1);
}
const keyPath = process.env.SUBNET_BADGE_KEY ?? join(homedir(), ".subnet", "keys", "badge-signing.key");
const key = createPrivateKey(readFileSync(keyPath));
const bytes = readFileSync(exe);
const msg = Buffer.concat([Buffer.from("subnet-update\0"), Buffer.from(version), Buffer.from([0]), bytes]);
const sig = sign(null, msg, key).toString("base64url");
const out = join(dirname(exe), "latest.json");
writeFileSync(out, JSON.stringify({ version, url, size: bytes.length, sig }, null, 2) + "\n");
console.log("Wrote " + out);
