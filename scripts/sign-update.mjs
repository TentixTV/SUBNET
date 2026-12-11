#!/usr/bin/env node
/**
 * Signs a SUBNET.exe for the self update and writes latest.json next to it.
 *
 *   node scripts/sign-update.mjs <path to SUBNET.exe> <version> [server]
 *
 * Signs the file, writes latest.json and uploads both to the update folder of
 * the SUBNET server (default https://subnet.tentix.space). The upload needs
 * %USERPROFILE%\.subnet\keys\subnet-admin.key. The app only installs a file
 * whose signature matches the team key.
 * The private key is read from %USERPROFILE%\.subnet\keys\badge-signing.key
 * (override with SUBNET_BADGE_KEY).
 */
import { createPrivateKey, sign } from "node:crypto";
import { readFileSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join } from "node:path";

const [exe, version, server = "https://subnet.tentix.space"] = process.argv.slice(2);
if (!exe || !/^\d+\.\d+\.\d+$/.test(version ?? "") || !server.startsWith("https://")) {
  console.error("Usage: node scripts/sign-update.mjs <SUBNET.exe> <version like 0.2.1> [https server]");
  process.exit(1);
}
const url = server.replace(/\/$/, "") + "/updates/SUBNET.exe";
const keyPath = process.env.SUBNET_BADGE_KEY ?? join(homedir(), ".subnet", "keys", "badge-signing.key");
const key = createPrivateKey(readFileSync(keyPath));
const bytes = readFileSync(exe);
const msg = Buffer.concat([Buffer.from("subnet-update\0"), Buffer.from(version), Buffer.from([0]), bytes]);
const sig = sign(null, msg, key).toString("base64url");
const out = join(dirname(exe), "latest.json");
writeFileSync(out, JSON.stringify({ version, url, size: bytes.length, sig }, null, 2) + "\n");
console.log("Wrote " + out);

const admin = readFileSync(join(homedir(), ".subnet", "keys", "subnet-admin.key"), "utf8").trim();
for (const [name, body] of [["SUBNET.exe", bytes], ["latest.json", readFileSync(out)]]) {
  const res = await fetch(server.replace(/\/$/, "") + "/v1/admin/updates/" + name, { method: "PUT", headers: { Authorization: "Bearer " + admin }, body });
  console.log(name + ": " + res.status + " " + (await res.text()));
  if (!res.ok) process.exit(1);
}
