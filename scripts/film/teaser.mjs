/**
 * The logo loop for social media (1080 x 1920), path traced in headless Chrome.
 *   node scripts/film/teaser.mjs stills out.png 1,5.5,9 [samples]
 *   node scripts/film/teaser.mjs film out.mp4 sound.wav [samples]
 */
import { spawn } from "node:child_process";
import { createServer } from "node:http";
import { readFileSync, writeFileSync, mkdtempSync, existsSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, extname, normalize } from "node:path";

const root = normalize(join(import.meta.dirname, "../.."));
const chrome = process.env.CHROME ?? "C:/Program Files/Google/Chrome/Application/chrome.exe";
const [mode, target, arg, spp = "64"] = process.argv.slice(2);
const types = { ".html": "text/html", ".png": "image/png", ".ttf": "font/ttf" };
const web = createServer((q, a) => {
  const f = normalize(join(root, decodeURIComponent(new URL(q.url, "http://x").pathname)));
  if (!f.startsWith(root) || !existsSync(f) || !types[extname(f)]) return a.writeHead(404).end();
  a.writeHead(200, { "content-type": types[extname(f)] }).end(readFileSync(f));
}).listen(0, "127.0.0.1");
await new Promise((r) => web.once("listening", r));
const p = spawn(chrome, ["--headless=new", "--remote-debugging-port=0", `--user-data-dir=${mkdtempSync(join(tmpdir(), "film-"))}`, "--use-angle=d3d11", "--enable-gpu", "--ignore-gpu-blocklist", "--force-color-profile=srgb", "--disable-background-timer-throttling", "--disable-renderer-backgrounding", "--disable-backgrounding-occluded-windows", "about:blank"]);
const port = await new Promise((r) => p.stderr.on("data", (d) => { const m = /127\.0\.0\.1:(\d+)/.exec(d); if (m) r(m[1]); }));
async function open(page) {
  const tab = await (await fetch(`http://127.0.0.1:${port}/json/new?${encodeURIComponent(`http://127.0.0.1:${web.address().port}/scripts/film/${page}`)}`, { method: "PUT" })).json();
  const ws = new WebSocket(tab.webSocketDebuggerUrl), wait = new Map(); let id = 0;
  await new Promise((r) => (ws.onopen = r));
  ws.onmessage = (e) => { const m = JSON.parse(e.data); if (m.method === "Runtime.exceptionThrown") console.error(m.params.exceptionDetails.exception?.description); wait.get(m.id)?.(m); wait.delete(m.id); };
  const run = async (expression) => { const m = await new Promise((r) => { wait.set(++id, r); ws.send(JSON.stringify({ id, method: "Runtime.evaluate", params: { expression, awaitPromise: true, returnByValue: true } })); }); const x = m.result?.exceptionDetails; if (x || m.error) throw Error(x?.exception?.description ?? JSON.stringify(m.error ?? x)); return m.result.result.value; };
  ws.send('{"id":0,"method":"Runtime.enable"}');
  for (let i = 0; i < 100 && !(await run("location.host && document.readyState==='complete'").catch(() => false)); i++) await new Promise((r) => setTimeout(r, 100));
  return run;
}
try {
  if (mode === "stills") {
    const cam = await open(`teaser.html?w=${process.env.W ?? 540}`); await cam("window.ready");
    const times = arg.split(","), start = Date.now();
    for (const [i, t] of times.entries()) writeFileSync(target.replace(".png", `${i}.png`), Buffer.from(await cam(`grab(${t},${spp},"image/png")`), "base64"));
    console.log(`${((Date.now() - start) / 1000 / times.length).toFixed(2)} s per picture`);
  } else {
    const cam = await open("teaser.html"), enc = await open("mux.html"), start = Date.now();
    await cam("window.ready"); const FPS = await cam("FPS"), frames = Math.round(await cam("LENGTH") * FPS); await enc(`start(1080,${FPS},24e6,1920)`);
    for (let i = 0; i < frames; i++) { await enc(`push(${i},["${await cam(`grab(${i / FPS},${spp})`)}"])`); if (i % 30 === 0) console.log(`${i}/${frames} ${((Date.now() - start) / 1000).toFixed(0)}s`); }
    await enc(`sound(${JSON.stringify(readFileSync(arg).toString("base64"))})`);
    const size = await enc("finish()"), parts = [];
    for (let o = 0; o < size; o += 6e6) parts.push(Buffer.from(await enc(`part(${o},6e6)`), "base64"));
    writeFileSync(target, Buffer.concat(parts)); console.log(`${target}: ${(size / 1e6).toFixed(1)} MB`);
  }
} finally { p.kill(); web.close(); }
