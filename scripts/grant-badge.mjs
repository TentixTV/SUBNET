#!/usr/bin/env node
/**
 * Creates a SUBNET badge code (XXXX-XXXX-XXXX-XXXX) for one account.
 *
 *   node scripts/grant-badge.mjs <SUBNET-ID> <badge>
 *
 * Same as: node scripts/grant-gift.mjs <SUBNET-ID> badge <badge>
 */
import { spawnSync } from "node:child_process";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const [id, badge] = process.argv.slice(2);
if (!id || !badge) {
  console.error("Usage: node scripts/grant-badge.mjs <SUBNET-ID> <badge>");
  process.exit(1);
}
const here = dirname(fileURLToPath(import.meta.url));
const r = spawnSync(process.execPath, [join(here, "grant-gift.mjs"), id, "badge", badge], { stdio: "inherit" });
process.exit(r.status ?? 1);
