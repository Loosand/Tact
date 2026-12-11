import { cpSync, existsSync, mkdirSync, rmSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const siteRoot = path.resolve(__dirname, "..");
const srcPacks = path.resolve(siteRoot, "..", "assets", "packs");
const dstPacks = path.resolve(siteRoot, "public", "packs");

const PACK_IDS = [
  "eg-oreo",
  "eg-crystal-purple",
  "topre-purple-hybrid-pbt",
  "cherrymx-brown-pbt",
  "cherrymx-blue-pbt",
];

if (!existsSync(srcPacks)) {
  console.warn(`[sync-packs] Missing source packs directory at ${srcPacks}`);
  process.exit(0);
}

rmSync(dstPacks, { recursive: true, force: true });
mkdirSync(dstPacks, { recursive: true });

for (const id of PACK_IDS) {
  const from = path.join(srcPacks, id);
  const to = path.join(dstPacks, id);
  if (existsSync(from)) {
    cpSync(from, to, { recursive: true });
  }
}

const licenseSrc = path.join(srcPacks, "LICENSE-CC-BY-4.0.txt");
if (existsSync(licenseSrc)) {
  cpSync(licenseSrc, path.join(dstPacks, "LICENSE-CC-BY-4.0.txt"));
}

console.log(`[sync-packs] Synced ${PACK_IDS.length} CC BY 4.0 sound packs to public/packs`);
