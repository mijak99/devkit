// WEB-017 in a real browser: node board.mjs <port> <chrome-path>
// Needs Node 22 or newer (global WebSocket and fetch). Exits 1 on the first failed check.
import { spawn } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const [port, chromePath] = process.argv.slice(2);
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const dir = mkdtempSync(join(tmpdir(), "devkit-ui-"));
const chrome = spawn(
  chromePath,
  ["--headless=new", "--remote-debugging-port=0", `--user-data-dir=${dir}`, "--no-first-run", `http://127.0.0.1:${port}/`],
  { stdio: "ignore" },
);
const done = (code) => {
  chrome.kill();
  try { rmSync(dir, { recursive: true, force: true }); } catch {}
  process.exit(code);
};
const fail = (msg) => { console.error("FAIL: " + msg); done(1); };

let debugPort;
for (let i = 0; i < 80 && !debugPort; i++) {
  try { debugPort = readFileSync(join(dir, "DevToolsActivePort"), "utf8").split("\n")[0]; } catch { await sleep(250); }
}
if (!debugPort) fail("the browser did not start");
let page;
for (let i = 0; i < 40 && !page; i++) {
  try { page = (await (await fetch(`http://127.0.0.1:${debugPort}/json`)).json()).find((t) => t.type === "page"); } catch {}
  if (!page) await sleep(250);
}
if (!page) fail("no page to drive");
const ws = new WebSocket(page.webSocketDebuggerUrl);
await new Promise((r) => (ws.onopen = r));
let id = 0;
const pending = new Map();
ws.onmessage = (m) => { const d = JSON.parse(m.data); if (pending.has(d.id)) { pending.get(d.id)(d); pending.delete(d.id); } };
const send = (method, params) => new Promise((r) => { const i = ++id; pending.set(i, r); ws.send(JSON.stringify({ id: i, method, params })); });
await sleep(2000);

// Runs in the page: the three scenarios of WEB-017. The page's own `drop` is called with a
// synthetic event; `fetch` is wrapped so the move's answer arrives late, or is a refusal.
const scenarios = `(async () => {
  const wait = (ms) => new Promise((r) => setTimeout(r, ms));
  const real = window.fetch.bind(window);
  const col = (s) => [...document.querySelectorAll(".column")].find((c) => c.dataset.status === s);
  const ids = (s) => [...col(s).querySelectorAll(".card")].map((c) => c.dataset.id);
  const count = (s) => col(s).querySelector(".count").textContent;
  const busyHidden = () => document.getElementById("busy").hidden;
  const dropOn = (s, cid) => drop({ preventDefault() {}, clientY: 1e9,
    dataTransfer: { getData: () => JSON.stringify(["app", cid]) } }, col(s), "app", s);
  const out = [];
  const check = (ok, what) => { out.push((ok ? "ok   " : "FAIL ") + what); };

  // A quick request shows no busy indicator.
  let shown = false;
  const watch = new MutationObserver(() => { if (!busyHidden()) shown = true; });
  watch.observe(document.getElementById("busy"), { attributes: true });
  await refresh();
  check(!shown && busyHidden(), "a quick request shows no busy indicator");

  // Slow server: the card is in place at once, the busy bar shows, and both go when it answers.
  const before = ids("To Do");
  window.fetch = (u, o) => (o && o.method === "POST" ? wait(1500).then(() => real(u, o)) : real(u, o));
  const slow = dropOn("In Progress", before[0]);
  check(ids("In Progress").includes(before[0]) && !ids("To Do").includes(before[0]), "a dropped card is in its new column before the server answers");
  check(count("In Progress") === String(ids("In Progress").length), "the column counts follow the card");
  await wait(600);
  check(!busyHidden(), "the busy indicator shows while the server is slow");
  await slow;
  check(busyHidden(), "the busy indicator goes when the answer arrives");
  check(ids("In Progress").includes(before[0]), "the card stays after the answer");

  // Refused move: the card goes back to its column and place, and the reason is shown.
  const card = ids("In Progress")[0], origin = ids("In Progress"), target = ids("To Do");
  window.fetch = (u, o) => (o && o.method === "POST"
    ? wait(300).then(() => new Response(JSON.stringify({ error: "refused for the test" }), { status: 409, headers: { "Content-Type": "application/json" } }))
    : real(u, o));
  const refused = dropOn("To Do", card);
  check(ids("To Do").includes(card), "a card about to be refused is first shown in the target");
  await refused;
  check(JSON.stringify(ids("In Progress")) === JSON.stringify(origin) && JSON.stringify(ids("To Do")) === JSON.stringify(target),
    "a refused card is back in its original column and place");
  check([...document.querySelectorAll("#toast div")].some((t) => t.textContent.includes("refused for the test")), "the reason is shown");
  check(busyHidden(), "the busy indicator goes when a request fails");
  window.fetch = real;
  return out.join("\\n");
})()`;
const r = await send("Runtime.evaluate", { expression: scenarios, awaitPromise: true, returnByValue: true });
const text = r.result?.result?.value;
if (!text) fail(JSON.stringify(r.result));
console.log(text);
done(text.includes("FAIL") ? 1 : 0);
