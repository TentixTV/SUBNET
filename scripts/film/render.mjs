/**
 * Renders the intro film: film.html frame by frame in headless Chrome, then H.264 and AAC into one MP4.
 *   node scripts/film/render.mjs stills out.png 1,5.5,9 [de|en]
 *   node scripts/film/render.mjs film out.mp4 [de|en] [fps] [width] [mbit] [music.wav]
 */
import { spawn } from "node:child_process";
import { createServer } from "node:http";
import { readFileSync, writeFileSync, mkdtempSync, existsSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, extname, normalize } from "node:path";

const root = normalize(join(import.meta.dirname, "../.."));
const chrome = process.env.CHROME ?? "C:/Program Files/Google/Chrome/Application/chrome.exe";
const [mode, target, ...rest] = process.argv.slice(2);
const types = { ".html": "text/html", ".png": "image/png", ".webp": "image/webp", ".ttf": "font/ttf", ".wav": "audio/wav" };
const web = createServer((q, a) => {
  const f = normalize(join(root, decodeURIComponent(new URL(q.url, "http://x").pathname)));
  if (!f.startsWith(root) || !existsSync(f) || !types[extname(f)]) return a.writeHead(404).end();
  a.writeHead(200, { "content-type": types[extname(f)] }).end(readFileSync(f));
}).listen(0, "127.0.0.1");
await new Promise((r) => web.once("listening", r));
const base = `http://127.0.0.1:${web.address().port}/scripts/film/`;

/** One Chrome with its own profile; the port comes from its log. */
async function open(url) {
  const p = spawn(chrome, ["--headless=new", "--remote-debugging-port=0", `--user-data-dir=${mkdtempSync(join(tmpdir(), "film-"))}`, "--use-angle=d3d11", "--enable-gpu", "--ignore-gpu-blocklist", "--hide-scrollbars", "--force-color-profile=srgb", "--window-size=1920,1080", "about:blank"]);
  const port = await new Promise((r) => p.stderr.on("data", (d) => { const m = /127\.0\.0\.1:(\d+)/.exec(d); if (m) r(m[1]); }));
  const tab = (await (await fetch(`http://127.0.0.1:${port}/json`)).json()).find((t) => t.type === "page");
  const ws = new WebSocket(tab.webSocketDebuggerUrl);
  await new Promise((r) => (ws.onopen = r));
  let id = 0;
  const wait = new Map();
  ws.onmessage = (e) => { const m = JSON.parse(e.data); if (m.method === "Runtime.exceptionThrown") console.error(m.params.exceptionDetails.exception?.description); wait.get(m.id)?.(m); wait.delete(m.id); };
  const send = (method, params = {}) => new Promise((r, x) => { wait.set(++id, (m) => (m.error ? x(Error(m.error.message)) : r(m.result))); ws.send(JSON.stringify({ id, method, params })); });
  const run = async (expression) => { const r = await send("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true }); if (r.exceptionDetails) throw Error(r.exceptionDetails.exception?.description ?? r.exceptionDetails.text); return r.result.value; };
  await send("Runtime.enable");
  await send("Emulation.setDeviceMetricsOverride", { width: 1920, height: 1080, deviceScaleFactor: 1, mobile: false });
  await send("Page.navigate", { url });
  for (let i = 0; i < 100 && !(await run("document.readyState==='complete'").catch(() => false)); i++) await new Promise((r) => setTimeout(r, 100));
  return { run, send, close: () => p.kill() };
}
const shot = async (c, t, format = "jpeg", quality = 100) => { await c.run(`draw(${t})`); return (await c.send("Page.captureScreenshot", { format, quality, optimizeForSpeed: true })).data; };

if (mode === "stills") {
  const times = rest[0].split(",").map(Number), c = await open(`${base}film.html?lang=${rest[1] ?? "de"}`);
  await c.run("window.ready");
  const pics = [];
  for (const t of times) pics.push(await shot(c, t));
  const cols = Math.min(3, pics.length), sheet = await open(`${base}mux.html`);
  writeFileSync(target, Buffer.from(await sheet.run(`sheet(${JSON.stringify(pics)},${cols})`), "base64"));
  c.close(); sheet.close();
} else {
  const [lang = "de", fps = "60", width = "1920", mbit = "14", music] = rest, c0 = await open(`${base}film.html?lang=${lang}`);
  await c0.run("window.ready");
  const frames = Math.round((await c0.run("LENGTH")) * fps), cams = [c0, await open(`${base}film.html?lang=${lang}`)], enc = await open(`${base}mux.html`);
  await cams[1].run("window.ready");
  await enc.run(`start(${width},${fps},${mbit}e6)`);
  const step = 8, start = Date.now();
  for (let i = 0; i < frames; i += step) {
    const got = [];
    await Promise.all(cams.map(async (c, k) => { for (let j = i + k; j < Math.min(i + step, frames); j += cams.length) got[j - i] = await shot(c, j / fps); }));
    await enc.run(`push(${i},${JSON.stringify(got)})`);
    if (i % 240 === 0) console.log(`${i}/${frames} ${((Date.now() - start) / 1000).toFixed(0)}s`);
  }
  if (music) await enc.run(`sound(${JSON.stringify(readFileSync(music).toString("base64"))})`);
  const size = await enc.run("finish()"), parts = [];
  for (let o = 0; o < size; o += 6e6) parts.push(Buffer.from(await enc.run(`part(${o},6e6)`), "base64"));
  writeFileSync(target, Buffer.concat(parts));
  console.log(`${target}: ${(size / 1e6).toFixed(1)} MB, ${frames} frames`);
  cams.forEach((c) => c.close()); enc.close();
}
web.close();
