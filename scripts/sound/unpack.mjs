/**
 * Unpacks recorded instruments into plain 48 kHz WAV files: node scripts/sound/unpack.mjs outDir [folder,folder]
 * They come from an installed FL Studio, whose licence allows them in finished music but not as single files,
 * so outDir must stay outside this repository; only the mixed sounds are kept here.
 */
import { spawn } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, basename } from "node:path";
import { Bus, wav } from "./dsp.mjs";

const packs = process.env.PACKS ?? "C:/Program Files/Image-Line/FL Studio 2026/Data/Patches/Packs";
const chrome = process.env.CHROME ?? "C:/Program Files/Google/Chrome/Application/chrome.exe";
const folders = process.argv[3]?.split(",") ?? ["Instruments/Keyboard/Grand", "Instruments/Keyboard/Rhodes", "Instruments/Orchestral/Strings Section", "Instruments/Orchestral/Choir Ahh", "Instruments/Orchestral/Choir Ooh", "Instruments/Orchestral/Brass Section", "Instruments/Orchestral/Woodwind Section", "Instruments/Guitar/Classical Acoustic", "Instruments/Bass/Acoustic", "Instruments/Bass/Ibanez", "Drums/Kicks", "Drums/Snares", "Drums/Toms", "Drums/Cymbals", "Drums/Hats", "Drums/Percussion", "Drums/Kits/HQ Rock Kit", "SFX"];
const out = process.argv[2];

const p = spawn(chrome, ["--headless=new", "--remote-debugging-port=0", `--user-data-dir=${mkdtempSync(join(tmpdir(), "snd-"))}`, "about:blank"]);
const port = await new Promise((r) => p.stderr.on("data", (d) => { const m = /127\.0\.0\.1:(\d+)/.exec(d); if (m) r(m[1]); }));
const tab = (await (await fetch(`http://127.0.0.1:${port}/json`)).json()).find((t) => t.type === "page");
const ws = new WebSocket(tab.webSocketDebuggerUrl);
await new Promise((r) => (ws.onopen = r));
let id = 0;
const wait = new Map();
ws.onmessage = (e) => { const m = JSON.parse(e.data); wait.get(m.id)?.(m.result); wait.delete(m.id); };
const run = (expression) => new Promise((r) => { wait.set(++id, r); ws.send(JSON.stringify({ id, method: "Runtime.evaluate", params: { expression, awaitPromise: true, returnByValue: true } })); });

/** The chunks of a WAV file by name. */
const chunks = (d) => {
  const all = {};
  for (let i = 12; i + 8 < d.length; i += 8 + d.readUInt32LE(i + 4) + (d.readUInt32LE(i + 4) & 1)) all[d.toString("latin1", i, i + 4)] = d.subarray(i + 8, i + 8 + d.readUInt32LE(i + 4));
  return all;
};
/** Only the pages of the first stream: the choir files carry a second one that browsers refuse. */
const pages = (d) => {
  const keep = [];
  for (let i = 0; i + 27 < d.length;) {
    let end = i + 27 + d[i + 26];
    for (let k = 0; k < d[i + 26]; k++) end += d[i + 27 + k];
    if (d.readUInt32LE(i + 14) === d.readUInt32LE(14)) keep.push(d.subarray(i, end));
    i = end;
  }
  return Buffer.concat(keep);
};
let good = 0;
const notes = {};
for (const folder of folders) {
  const to = join(out, basename(folder));
  mkdirSync(to, { recursive: true });
  for (const f of readdirSync(join(packs, folder)).filter((f) => f.toLowerCase().endsWith(".wav"))) {
    const file = readFileSync(join(packs, folder, f)), { "fmt ": fmt, data, fact, smpl } = chunks(file);
    const packed = ![1, 3, 0xfffe].includes(fmt.readUInt16LE(0)), scale = 48000 / fmt.readUInt32LE(4);
    const r = await run(`(async()=>{const b=Uint8Array.from(atob("${(packed ? pages(data) : file).toString("base64")}"),c=>c.charCodeAt(0));const a=await new OfflineAudioContext(2,1,48000).decodeAudioData(b.buffer);const o=[];for(let c=0;c<2;c++){const s=new Uint8Array(a.getChannelData(Math.min(c,a.numberOfChannels-1)).buffer);let t="";for(let i=0;i<s.length;i+=32768)t+=String.fromCharCode(...s.subarray(i,i+32768));o.push(btoa(t))}return o})()`);
    if (r.exceptionDetails) throw Error(`${folder}/${f}: ${r.exceptionDetails.exception?.description}`);
    const [L, R] = r.result.value.map((s) => { const b = Buffer.from(s, "base64"); return new Float32Array(b.buffer.slice(b.byteOffset, b.byteOffset + b.length)); });
    if (packed && fact && Math.abs(L.length - fact.readUInt32LE(0) * scale) > 200) throw Error(`${folder}/${f}: ${L.length} samples instead of ${fact.readUInt32LE(0) * scale}`);
    if (smpl?.readUInt32LE(28)) notes[`${basename(folder)}/${f}`] = [smpl.readUInt32LE(12), Math.round(smpl.readUInt32LE(44) * scale), Math.round(smpl.readUInt32LE(48) * scale)];
    const bus = new Bus(L.length / 48000);
    Object.assign(bus, { L, R, n: L.length });
    writeFileSync(join(to, f), wav(bus));
    good++;
  }
}
// root note, loop start and loop end of everything that can be held
writeFileSync(join(out, "notes.json"), JSON.stringify(notes));
console.log(`${good} sounds unpacked`);
p.kill();
process.exit();
