// WEB-017 and WEB-019 in a real browser: node board.mjs <port> <chrome-path>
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
  ["--headless=new", "--remote-debugging-port=0", `--user-data-dir=${dir}`, "--no-first-run", "about:blank"],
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
// Navigated here: a start address on the command line was at times never loaded.
await send("Page.navigate", { url: `http://127.0.0.1:${port}/` });
let shown = false;
for (let i = 0; i < 80 && !shown; i++) {
  const r = await send("Runtime.evaluate", { expression: 'document.readyState === "complete" && !!document.querySelector(".column .card")', returnByValue: true });
  shown = r.result?.result?.value === true;
  if (!shown) await sleep(250);
}
if (!shown) fail("the board did not show");

// Runs in the page: the three scenarios of WEB-017, then WEB-019. The page's own `drop` is called with a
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

  // WEB-019: the ticket page's checklists.
  const until = async (f) => { for (let i = 0; i < 200 && !f(); i++) await wait(50); return !!f(); };
  const at = (id) => document.getElementById(id);
  const path = "/api/tickets/app/TASK-2";
  const load = async () => (await real(path)).json();
  await openTicket("app", "TASK-2");
  const section = document.querySelector('[aria-label="Definition of Done"]');
  for (const text of ["First", "Second"]) {
    section.querySelector(".add input").value = text;
    section.querySelector(".add button").click();
  }
  check(await until(() => at("dod2")), "Definition of Done items can be added");
  at("dod2").click();
  await state.open.queue;
  let t = await load();
  check(t.definition_of_done[1].checked && !t.definition_of_done[0].checked, "a Definition of Done box ticks");
  at("ac1").click();
  await state.open.queue;
  t = await load();
  check(t.acceptance_criteria[0].checked, "an acceptance criterion's box ticks");
  // Changed on disk (another client removes item 1): the click writes nothing and the list refreshes.
  await real(path, { method: "PUT", headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ version: t.version, edit: { remove_dod: [1] } }) });
  at("dod1").click();
  await state.open.queue;
  t = await load();
  check(t.definition_of_done.length === 1 && t.definition_of_done[0].checked, "a click on a changed ticket writes nothing");
  check(!at("dod2") && at("dod1").checked && section.textContent.includes("#1 Second")
    && section.textContent.includes("Changed on disk"), "and the list shows the current items");
  at("rm-dod1").focus();
  at("rm-dod1").click();
  await state.open.queue;
  t = await load();
  check(!t.definition_of_done.length && !at("dod1"), "an item can be removed");
  check(document.activeElement === section.querySelector(".add input"), "focus stays in the list");

  // Clicks made before the first one is answered act on the items they were made on, or not at all.
  const texts = async () => (await load()).definition_of_done.map((i) => i.text).join();
  const add = (text) => { section.querySelector(".add input").value = text; section.querySelector(".add button").click(); };
  // Adding goes by the other fields' version, which waits for the change on disk while a field has focus.
  document.activeElement.blur();
  sync(await load());
  ["A", "B", "C", "D"].forEach(add);
  await state.open.queue;
  at("dod1").click(); at("dod3").click();
  await state.open.queue;
  t = await load();
  check(t.definition_of_done.map((i) => i.checked).join() === "true,false,true,false", "two quick ticks both save");
  at("rm-dod1").click(); at("rm-dod2").click();
  await state.open.queue;
  check(await texts() === "B,C,D", "a second quick removal does not hit another item: " + await texts());
  t = await load();
  await real(path, { method: "PUT", headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ version: t.version, edit: { remove_dod: [1] } }) });
  const x = at("rm-dod1");
  x.click(); x.click();
  await state.open.queue;
  check(await texts() === "C,D", "two clicks on a list changed on disk remove nothing: " + await texts());

  // A refused tick leaves an open text on the version it was based on.
  document.querySelector('[aria-label="Description"] .md, [aria-label="Description"] .body > *').click();
  const typed = document.querySelector('textarea[aria-label="Description"]');
  typed.value = "Mine";
  t = await load();
  await real(path, { method: "PUT", headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ version: t.version, edit: { description: "Theirs", remove_dod: [1] } }) });
  typed.dispatchEvent(new Event("blur"));
  at("dod1").click();
  await state.open.queue;
  const boxes = () => [...section.querySelectorAll(".ac label")].map((l) => l.textContent).join();
  t = await load();
  check(!t.definition_of_done[0].checked && boxes() === "#1 D", "a refused tick beside an open text shows the current items: " + boxes());
  at("dod1").click();
  await state.open.queue;
  t = await load();
  check(t.definition_of_done[0].checked && boxes() === "#1 D", "and the next click acts on them");
  typed.dispatchEvent(new Event("blur"));
  await state.open.queue;
  check((await load()).description === "Theirs", "the open text is still refused, not saved over the change");

  // The same for a one-line field typed in while a tick is being refused.
  await openTicket("app", "TASK-1");
  const one = "/api/tickets/app/TASK-1";
  t = await (await real(one)).json();
  await real(one, { method: "PUT", headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ version: t.version, edit: { title: "Theirs", add_ac: ["More"] } }) });
  at("ac1").click();
  const title = document.querySelector('#panel input[aria-label="Title"]');
  title.focus();
  title.value = "Mine";
  await state.open.queue;
  title.dispatchEvent(new Event("change"));
  await state.open.queue;
  t = await (await real(one)).json();
  check(t.title === "Theirs", "a title typed during a refused tick is refused too: " + t.title);

  // WEB-012, WEB-011, REL-021: Releases opens the next planned release and keeps it; the version to
  // plan is filled in, and an emptied field shows an example.
  const heading = () => document.querySelector(".page.release h1")?.textContent;
  location.hash = "#/release/app";
  check(await until(() => heading() === "app 0.2.0 (planned)"), "Releases opens the next planned release: " + heading());
  const next = () => document.querySelector('input[aria-label="Version of the new release"]');
  check(next().value === "0.3.0" && next().placeholder === "e.g. 0.2.0", "the version to plan is filled in: " + next().value);
  await real("/api/plans/app", { method: "POST", headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ version: "0.1.5", title: "" }) });
  await refresh();
  check(heading() === "app 0.2.0 (planned)", "a lower plan made meanwhile does not replace the page: " + heading());
  await real("/api/plans/app/0.2.0", { method: "PUT", headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ rename: "0.2.5" }) });
  await refresh();
  check(await until(() => heading() === "app 0.1.5 (planned)"), "when its plan goes, the next one is shown: " + heading());
  location.hash = "#/release/app/-";
  check(await until(() => heading() === "app unreleased"), "Unreleased can still be chosen: " + heading());
  const none = (u) => real(u).then(async (r) => new Response(JSON.stringify({ ...await r.json(), planned: [] })));
  window.fetch = (u, o) => (u === "/api/release/app" ? none(u) : real(u, o));
  location.hash = "#/release/app";
  await wait(500);
  check(await until(() => heading() === "app unreleased"), "without a plan, Releases opens Unreleased: " + heading());
  window.fetch = real;
  const broken = (u) => real(u).then(async (r) => new Response(JSON.stringify({ ...await r.json(), planned: [], error: "broken" })));
  location.hash = "#/planning";
  await until(() => !heading());
  window.fetch = (u, o) => (u === "/api/release/app" ? broken(u) : real(u, o));
  location.hash = "#/release/app";
  await until(heading);
  window.fetch = real;
  await refresh();
  check(await until(() => heading() === "app 0.1.5 (planned)"), "a list that could not be read does not hold Unreleased: " + heading());
  await real("/api/milestones/app", { method: "POST", headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ title: "Later" }) });
  location.hash = "#/planning";
  const promote = () => document.querySelector('input[aria-label="Version of the release"]');
  check(await until(promote) && promote().value === "0.3.0", "Promote to release is filled in: " + promote()?.value);
  // WEB-021, WEB-022: the findings, the matrix, and a shared ID renumbered from its finding.
  location.hash = "#/check";
  const found = () => [...document.querySelectorAll(".finding")];
  check(await until(() => found().some((f) => f.textContent.includes("CHECK-003"))), "the findings of check are listed");
  check(document.getElementById("check-errors").textContent === String(checks.data.errors), "the rail shows how many are errors");
  const errors = findingsPage.querySelector("input[type=checkbox]");
  errors.click();
  check(!found().some((f) => f.textContent.includes("CHECK-003")), "errors can be hidden");
  errors.click();
  const field = document.getElementById("since");
  field.value = "nope";
  field.dispatchEvent(new Event("change"));
  check(await until(() => findingsPage.querySelector("[role=alert]").textContent.includes("nope")), "an unknown revision is told beside the field");
  field.value = "";
  field.dispatchEvent(new Event("change"));
  await until(() => found().some((f) => f.textContent.includes("CHECK-003")));
  found().find((f) => f.textContent.includes("CHECK-003")).querySelector("a").click();
  check(await until(() => document.querySelector(".page.item h1")?.textContent === "Twin"), "a finding about a shared ID opens its own item");
  document.querySelector(".page.item header button").click();
  const dialog = () => document.querySelector("dialog.renumber");
  check(await until(dialog) && dialog().textContent.includes('Renumber TASK-3 "Twin" to TASK-5'), "the dialog says what will change: " + dialog()?.textContent);
  const box = () => dialog().querySelector("input[type=checkbox]");
  check(box() && !box().checked && box().value.includes("task-1"), "a reference to the shared ID is offered, not ticked");
  box().click();
  const go = () => dialog().querySelector("button.primary");
  check(await until(() => box().checked && !go().disabled && dialog().textContent.includes("Updated: ")), "ticking it adds it to what is updated");
  window.fetch = (u, o) => (u === "/api/renumber" ? real(u, o).then((r) => wait(1200).then(() => r)) : real(u, o));
  go().click();
  check(go().disabled && box().matches(":disabled") && go().textContent === "Renumbering…", "nothing can be pressed while it is written");
  await wait(1000);
  check(!document.getElementById("toast").textContent.includes("TASK-3"), "the page behind does not look for the old ID: " + document.getElementById("toast").textContent);
  window.fetch = real;
  check(await until(() => location.hash.endsWith("/TASK-5") && !dialog()), "the item opens under its new ID: " + location.hash);
  check(await until(() => document.querySelector('#panel input[aria-label="Title"]')?.value === "Twin"), "as the ticket's page");
  location.hash = "#/check/matrix/ticket/test";
  check(await until(() => matrixPage.querySelectorAll("tbody tr").length > 2), "the matrix lists the tickets");
  check(matrixPage.textContent.includes("items reach no test item") && matrixPage.querySelector("td .missing"), "with its gaps");
  const [gapsOnly, future] = matrixPage.querySelectorAll("input[type=checkbox]");
  const lines = matrixPage.querySelectorAll("tbody tr").length;
  gapsOnly.click();
  check(matrixPage.querySelectorAll("tbody tr").length === lines, "only gaps keeps every row here, as nothing reaches a test");
  location.hash = "#/check/matrix/ticket/ticket";
  check(await until(() => matrixPage.textContent.includes("items reach no ticket item")), "another pair of kinds is shown");
  const reached = () => [...matrixPage.querySelectorAll("tbody tr")].filter((r) => !r.querySelector(".missing")).length;
  check(reached() === 0, "only gaps leaves out the rows that reach something");
  gapsOnly.click();
  check(reached() > 0, "and they are back when it is not ticked");
  let asked = "";
  window.fetch = (u, o) => { if (u.startsWith("/api/matrix")) asked = u; return real(u, o); };
  future.click();
  check(await until(() => asked.includes("future=1")), "future requirements can be asked for: " + asked);
  window.fetch = real;
  return out.join("\\n");
})()`;
const r = await send("Runtime.evaluate", { expression: scenarios, awaitPromise: true, returnByValue: true });
const text = r.result?.result?.value;
if (typeof text !== "string") fail(JSON.stringify(r.result));
console.log(text);
done(text.includes("FAIL") ? 1 : 0);
