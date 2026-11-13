// devkit web UI (docs/design/web-ux.md). Plain DOM; all file logic is on the server.
"use strict";

const state = {
  systems: [], home: "", selected: [], boards: {}, stamp: "", open: null,
  filter: {}, view: "board",
};
const FILTERS = [["status", "Status"], ["label", "Label"], ["milestone", "Milestone"], ["assignee", "Assignee"], ["priority", "Priority"]];
const KINDS = { ticket: "Ticket", requirement: "Requirement", adr: "ADR", design: "Design", test: "Test", commit: "Commit", draft: "Draft", milestone: "Milestone" };
const $ = (id) => document.getElementById(id);
const enc = encodeURIComponent;

function el(tag, attrs, ...children) {
  const e = document.createElement(tag);
  for (const [k, v] of Object.entries(attrs || {})) {
    if (k.startsWith("on")) e.addEventListener(k.slice(2), v);
    else if (v === true) e.setAttribute(k, "");
    else if (v !== false && v != null) e.setAttribute(k, v);
  }
  for (const c of children.flat()) if (c != null) e.append(c);
  return e;
}

function remember(key, value) {
  try { if (value === undefined) return localStorage.getItem(key); localStorage.setItem(key, value); } catch { return null; }
}

async function api(method, path, body) {
  const opts = { method, headers: {} };
  if (body !== undefined) { opts.headers["Content-Type"] = "application/json"; opts.body = JSON.stringify(body); }
  const res = await fetch(path, opts);
  let data = null;
  try { data = await res.json(); } catch { data = null; }
  return { ok: res.ok, status: res.status, data };
}

function say(text, info) {
  $("message").textContent = text || "";
  $("message").className = info ? "info" : "";
}

// WEB-007: `system:ID` only when the repository has several systems, as the CLI prints it.
const label = (system, id) => (state.systems.length > 1 && system ? `${system}:${id}` : id);
const kindTag = (kind) => el("span", { class: `tag kind ${kind}` }, KINDS[kind] || kind);
const itemHref = (o) => `#/item/${enc(o.system || "-")}/${enc(o.kind)}/${enc(o.id)}`;

function filterQuery() {
  const q = new URLSearchParams();
  for (const [k] of FILTERS) if (state.filter[k]) q.set(k, state.filter[k]);
  return q;
}

// ---- routes ----

function route() {
  const hash = location.hash.slice(1) || "/board";
  const [path, query] = hash.split("?");
  const parts = path.split("/").filter(Boolean).map(decodeURIComponent);
  state.view = parts[0] === "item" ? "item" : parts[0] === "search" ? "search" : "board";
  document.body.dataset.view = state.view;
  $("nav-board").classList.toggle("current", state.view === "board");
  $("nav-search").classList.toggle("current", state.view === "search");
  if (state.view === "search") {
    const p = new URLSearchParams(query || "");
    if (document.activeElement !== $("q")) $("q").value = p.get("q") || "";
    $("kind").value = p.get("kind") || "";
  }
  state.item = state.view === "item" ? parts.slice(1) : null;
  return refresh();
}

async function refresh() {
  say("");
  if (state.view === "board") return loadBoard();
  if (state.view === "search") return loadSearch();
  return loadItem();
}

// Search box and kind: replace the search address while typing, so Back leaves search in one step.
let typing = null;
function searchNow() {
  clearTimeout(typing);
  const q = new URLSearchParams();
  if ($("q").value.trim()) q.set("q", $("q").value);
  if ($("kind").value) q.set("kind", $("kind").value);
  const hash = "#/search" + (q.toString() ? "?" + q : "");
  if (state.view === "search") { history.replaceState(null, "", hash); route(); } else location.hash = hash;
}

// ---- systems and filters ----

function renderSystems() {
  const many = state.systems.length > 1;
  $("systems").hidden = !many;
  if (!many) return;
  const all = state.selected.length === state.systems.length;
  $("systems-label").textContent = "Systems: " + (all ? "all" : state.selected.join(", "));
  const box = (value, checked, onchange, text) => el("label", {}, el("input", { type: "checkbox", value, checked, onchange }), " ", text);
  $("systems-list").replaceChildren(
    box("", all, (e) => pickSystems(e.target.checked ? state.systems : [state.home]), "All"),
    ...state.systems.map((s) => box(s, state.selected.includes(s), (e) => {
      const next = e.target.checked ? [...state.selected, s] : state.selected.filter((x) => x !== s);
      pickSystems(state.systems.filter((x) => next.includes(x)));
    }, s)));
}

function pickSystems(list) {
  if (!list.length) return renderSystems(); // at least one system stays selected
  if (!closePanel()) return renderSystems();
  state.selected = list;
  remember("devkit.systems", JSON.stringify(list));
  renderSystems();
  loadFacets();
  refresh();
}

async function loadFacets() {
  const r = await api("GET", "/api/facets?systems=" + enc(state.selected.join(",")));
  if (!r.ok) return;
  $("ticket-filters").replaceChildren(...FILTERS.map(([k, name]) => {
    const values = r.data[k].slice();
    if (state.filter[k] && !values.some((v) => v.toLowerCase() === state.filter[k].toLowerCase())) values.push(state.filter[k]);
    return el("label", {}, name, " ", el("select", { "data-filter": k, onchange: setFilter },
      el("option", { value: "" }, "Any"), values.map((v) => el("option", { value: v, selected: v === state.filter[k] }, v))));
  }));
  $("clear").hidden = !Object.values(state.filter).some(Boolean);
}

function setFilter(e) {
  state.filter[e.target.dataset.filter] = e.target.value;
  remember("devkit.filter", JSON.stringify(state.filter));
  $("clear").hidden = !Object.values(state.filter).some(Boolean);
  refresh();
}

function clearFilters() {
  state.filter = {};
  remember("devkit.filter", "{}");
  for (const s of document.querySelectorAll("[data-filter]")) s.value = "";
  $("clear").hidden = true;
  refresh();
}

// ---- board ----

async function fetchBoard(system, filtered) {
  const q = filtered ? filterQuery() : new URLSearchParams();
  q.set("system", system);
  if ($("show-completed").checked) q.set("completed", "1");
  if ($("show-archived").checked) q.set("archived", "1");
  const r = await api("GET", "/api/board?" + q);
  if (!r.ok) { say(r.data ? r.data.error : "cannot load the board"); return null; }
  state.boards[system] = r.data;
  return r.data;
}

// The statuses of a system, for the edit panel on any view.
async function boardOf(system) {
  return state.boards[system] || fetchBoard(system, true);
}

async function loadBoard() {
  const boards = (await Promise.all(state.selected.map((s) => fetchBoard(s, true)))).filter(Boolean);
  if (state.view !== "board") return;
  const many = state.selected.length > 1;
  $("view").replaceChildren(...boards.map((b) => {
    const columns = el("div", { class: "board" }, b.statuses.map((status) => columnEl(b, status)));
    return many ? el("section", { class: "lane", "aria-label": b.system }, el("h2", {}, b.system), columns) : columns;
  }));
  // The toggles add tickets from backlog/completed and the archive; say so when there are none.
  const none = ["completed", "archived"].filter((l) =>
    $("show-" + l).checked && !boards.some((b) => b.tickets.some((t) => t.location === l)));
  if (none.length) say(`No ${none.join(" or ")} tickets: Done tickets stay in the Done column until \`backlog cleanup\` moves them to backlog/completed.`, true);
}

function column(board, status) {
  return board.tickets.filter((t) => (t.status || "").toLowerCase() === status.toLowerCase());
}

function columnEl(board, status) {
  const tickets = column(board, status);
  const col = el("section", { class: "column", "data-status": status },
    el("h2", {}, `${status} (${tickets.length})`), el("ul", { class: "cards" }, tickets.map(card)));
  col.addEventListener("dragover", (e) => { e.preventDefault(); col.classList.add("drop"); });
  col.addEventListener("dragleave", () => col.classList.remove("drop"));
  col.addEventListener("drop", (e) => drop(e, col, board.system, status));
  return col;
}

function card(t) {
  const meta = [
    t.priority && el("span", { class: "tag" }, t.priority),
    ...t.labels.map((l) => el("span", { class: "tag" }, l)),
    ...t.assignee.map((a) => el("span", {}, a)),
    t.ac_total ? el("span", {}, `${t.ac_done}/${t.ac_total}`) : null,
    t.location !== "active" ? el("span", { class: "tag" }, t.location) : null,
  ];
  const li = el("li", { class: `card ${t.location}`, draggable: "true", tabindex: "0", "data-id": t.id },
    el("div", { class: "id" }, t.id), el("div", { class: "title" }, t.title), el("div", { class: "meta" }, meta));
  li.addEventListener("dragstart", (e) => e.dataTransfer.setData("text/plain", JSON.stringify([t.system, t.id])));
  li.addEventListener("click", () => openTicket(t.system, t.id));
  li.addEventListener("keydown", (e) => { if (e.key === "Enter") openTicket(t.system, t.id); });
  return li;
}

// WEB-002: the drop position is the first card whose middle is below the pointer.
async function drop(e, col, system, status) {
  e.preventDefault();
  col.classList.remove("drop");
  let from;
  try { from = JSON.parse(e.dataTransfer.getData("text/plain")); } catch { return; }
  const [sys, id] = from;
  if (sys !== system) return say(`${label(sys, id)} belongs to ${sys}; cards move only within their own system's lane.`);
  const cards = [...col.querySelectorAll(".card")].filter((c) => c.dataset.id !== id);
  const below = cards.find((c) => { const r = c.getBoundingClientRect(); return e.clientY < r.top + r.height / 2; });
  const before = below ? below.dataset.id : null;
  const after = !below && cards.length ? cards[cards.length - 1].dataset.id : null;
  await move(system, id, status, after, before);
}

async function move(system, id, status, after, before) {
  const r = await api("POST", `/api/tickets/${enc(system)}/${enc(id)}/move`, { status, after, before });
  await refresh();
  if (!r.ok) say(r.data ? r.data.error : "the move failed");
}

// ---- search ----

async function loadSearch() {
  const q = filterQuery();
  q.set("systems", state.selected.join(","));
  if ($("q").value.trim()) q.set("q", $("q").value);
  if ($("kind").value) q.set("kind", $("kind").value);
  const r = await api("GET", "/api/search?" + q);
  if (state.view !== "search") return;
  if (!r.ok) return say(r.data ? r.data.error : "search failed");
  const { total, results } = r.data;
  const words = $("q").value.toLowerCase().split(/\s+/).filter(Boolean);
  const head = !words.length && !Object.values(state.filter).some(Boolean)
    ? "Type to search, or set a filter to list tickets."
    : total > results.length ? `Showing ${results.length} of ${total} results.` : `${total} result${total === 1 ? "" : "s"}.`;
  $("view").replaceChildren(el("div", { class: "page" }, el("p", { class: "muted" }, head),
    el("ul", { class: "results" }, results.map((h) => el("li", {},
      el("a", { href: itemHref(h) }, kindTag(h.kind), " ", el("span", { class: "id" }, label(h.system, h.id)), " ", mark(h.title, words),
        h.kind === "ticket" && h.location !== "active" ? el("span", { class: "tag" }, h.location) : null),
      h.snippet ? el("div", { class: "snippet" }, mark(h.snippet, words)) : null)))));
}

// `text` with each of `words` wrapped in <mark>, as DOM nodes (never HTML).
function mark(text, words) {
  const out = [], low = text.toLowerCase();
  let i = 0;
  while (words.length) {
    let at = -1, len = 0;
    for (const w of words) { const j = low.indexOf(w, i); if (j >= 0 && (at < 0 || j < at)) { at = j; len = w.length; } }
    if (at < 0) break;
    out.push(text.slice(i, at), el("mark", {}, text.slice(at, at + len)));
    i = at + len;
  }
  out.push(text.slice(i));
  return out;
}

// ---- item pages ----

async function loadItem() {
  const [system, kind, id] = state.item;
  const r = await api("GET", `/api/items/${enc(system)}/${enc(kind)}/${enc(id)}`);
  if (state.view !== "item") return;
  if (!r.ok) { $("view").replaceChildren(); return say(r.data ? r.data.error : "cannot open the item"); }
  const it = r.data;
  const facts = [
    it.path ? `${it.path}${it.line > 1 ? ":" + it.line : ""}` : null,
    it.status, it.req_status, it.kind === "ticket" && it.location !== "active" ? it.location : null,
  ].filter(Boolean).join(" · ");
  // WEB-008: grouped by the relation's name as seen from this item, in the server's order (outgoing first).
  const groups = new Map();
  for (const rel of it.relations) (groups.get(rel.name) || groups.set(rel.name, []).get(rel.name)).push(rel.other);
  const relations = el("section", { class: "relations", "aria-label": "Relations" }, el("h2", {}, "Relations"),
    groups.size ? [...groups].map(([name, others]) => el("div", { class: "group" }, el("h3", {}, name),
      el("ul", {}, others.map((o) => el("li", {}, o.missing
        ? el("span", { class: "missing" }, `${o.missing} (not found)`)
        : el("a", { href: itemHref(o) }, kindTag(o.kind), " ", el("span", { class: "id" }, label(o.system, o.id)), " ", o.title))))))
      : el("p", { class: "muted" }, "No relations."));
  $("view").replaceChildren(el("article", { class: "page item" },
    el("header", {}, el("div", {}, kindTag(it.kind), " ", el("span", { class: "id" }, label(it.system, it.id))),
      el("h1", {}, it.title), el("div", { class: "muted" }, facts),
      it.kind === "ticket" ? el("button", { type: "button", "data-opens-panel": true, onclick: () => openTicket(it.system, it.id) }, "Edit") : null),
    el("div", { class: "split" }, relations,
      el("section", { class: "content", "aria-label": "Content" }, el("h2", {}, "Content"), el("pre", {}, it.content)))));
}

// ---- edit panel ----

async function openTicket(system, id) {
  if (!closePanel()) return;
  const [board, r] = await Promise.all([boardOf(system), api("GET", `/api/tickets/${enc(system)}/${enc(id)}`)]);
  if (!r.ok || !board) return say(r.data ? r.data.error : "cannot open the ticket");
  showPanel(r.data, false, board.statuses);
}

async function newTicket() {
  if (!closePanel()) return;
  const system = state.selected[0];
  const board = await boardOf(system);
  if (!board) return;
  showPanel({ system, title: "", status: board.default_status, labels: [], assignee: [], milestone: null, dependencies: [],
    description: null, plan: null, notes: null, final_summary: null, acceptance_criteria: [] }, true, board.statuses);
}

const text = (v) => v || "";
const list = (s) => s.split(",").map((x) => x.trim()).filter(Boolean);
const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);
const statusOptions = (statuses, current) => statuses.map((s) => el("option", { value: s, selected: s === current }, s));

function showPanel(t, isNew, statuses) {
  state.open = { orig: t, version: t.version, isNew, dirty: false, system: t.system };
  const field = (label, name, value, multi) => el("label", {}, label,
    multi ? el("textarea", { name }, value) : el("input", { type: "text", name, value }));
  const status = el("select", { name: "status" }, statusOptions(statuses, t.status));
  // A new ticket with several systems selected: its system sets the statuses offered.
  const system = isNew && state.selected.length > 1
    ? el("label", {}, "System", el("select", { name: "system", onchange: async (e) => {
      const b = await boardOf(e.target.value);
      if (!b) return;
      state.open.system = e.target.value;
      status.replaceChildren(...statusOptions(b.statuses, b.default_status));
    } }, state.selected.map((s) => el("option", { value: s, selected: s === t.system }, s))))
    : null;
  const acs = t.acceptance_criteria.map((a) => el("div", { class: "ac" },
    el("input", { type: "checkbox", name: "ac", value: a.index, checked: a.checked, id: `ac${a.index}` }),
    el("label", { for: `ac${a.index}` }, `#${a.index} ${a.text}`)));
  const form = el("form", { id: "edit", oninput: markDirty, onsubmit: (e) => { e.preventDefault(); save(); } },
    system,
    field("Title", "title", t.title),
    el("label", {}, "Status", status),
    field("Labels (comma-separated)", "labels", t.labels.join(", ")),
    field("Assignee (comma-separated)", "assignee", t.assignee.join(", ")),
    field("Milestone", "milestone", text(t.milestone)),
    field("Dependencies (comma-separated, system:ID for other systems)", "dependencies", t.dependencies.join(", ")),
    field("Description", "description", text(t.description), true),
    el("label", {}, "Acceptance criteria"), acs,
    field("Add acceptance criteria (one per line)", "add_ac", "", true),
    field("Implementation plan", "plan", text(t.plan), true),
    field("Implementation notes", "notes", text(t.notes), true),
    field("Append to notes (keeps what is there)", "append_note", "", true),
    field("Final summary", "final_summary", text(t.final_summary), true));
  // Title, unsaved mark and buttons stay in view while the form scrolls.
  const head = el("div", { class: "panel-head" },
    el("h2", { id: "panel-title" }, isNew ? "New ticket" : `${label(t.system, t.id)} · ${t.location}`),
    el("div", { class: "row" },
      el("button", { type: "submit", form: "edit", class: "primary" }, isNew ? "Create" : "Save"),
      el("button", { type: "button", onclick: () => closePanel() }, "Cancel"),
      isNew ? null : el("button", { type: "button", onclick: () => step(-1) }, "Move up"),
      isNew ? null : el("button", { type: "button", onclick: () => step(1) }, "Move down"),
      isNew ? null : el("button", { type: "button", onclick: () => archive(t.location !== "archived") },
        t.location === "archived" ? "Unarchive" : "Archive"),
      isNew ? null : el("a", { href: itemHref({ system: t.system, kind: "ticket", id: t.id }),
        onclick: (e) => { if (closePanel()) return; e.preventDefault(); } }, "Open page")),
    el("div", { class: "error", id: "panel-error", role: "alert" }));
  $("panel").replaceChildren(head, el("div", { id: "panel-notice" }), form);
  $("panel").hidden = false;
}

function markDirty() { state.open.dirty = true; $("panel-title").classList.add("dirty"); }
function hidePanel() { $("panel").hidden = true; state.open = null; }
function closePanel() {
  if (state.open && state.open.dirty && !confirm("Discard the unsaved changes?")) return false;
  hidePanel();
  return true;
}

// The fields that differ from what was opened, as a core TicketEdit.
function collectEdit() {
  const f = $("edit").elements, o = state.open.orig, edit = {};
  const str = (name, orig) => { const v = f[name].value; if (v.trim() !== text(orig).trim()) edit[name] = v; };
  str("title", o.title);
  if (f.status.value !== o.status) edit.status = f.status.value;
  for (const k of ["labels", "assignee", "dependencies"]) { const v = list(f[k].value); if (!same(v, o[k])) edit[k] = v; }
  str("milestone", o.milestone);
  for (const k of ["description", "plan", "notes", "final_summary"]) str(k, o[k]);
  if (f.append_note.value.trim()) edit.append_notes = [f.append_note.value];
  const add = f.add_ac.value.split("\n").map((s) => s.trim()).filter(Boolean);
  if (add.length) edit.add_ac = add;
  for (const box of [...$("edit").querySelectorAll("input[name=ac]")]) {
    const was = o.acceptance_criteria.find((a) => String(a.index) === box.value).checked;
    if (box.checked !== was) (edit[box.checked ? "check_ac" : "uncheck_ac"] ||= []).push(Number(box.value));
  }
  return edit;
}

async function save() {
  const o = state.open, edit = collectEdit();
  const r = o.isNew
    ? await api("POST", `/api/tickets/${enc(o.system)}`, edit)
    : await api("PUT", `/api/tickets/${enc(o.system)}/${enc(o.orig.id)}`, { version: o.version, edit });
  if (r.status === 409 && r.data && r.data.current) return conflict(r.data.current);
  if (!r.ok) { $("panel-error").textContent = r.data ? r.data.error : "saving failed"; return; }
  hidePanel();
  await refresh();
}

// WEB-005: the current version beside the person's edits.
function conflict(current) {
  const summary = ["title", "status", "labels", "assignee", "milestone", "dependencies", "description", "notes", "final_summary"]
    .map((k) => `${k}: ${Array.isArray(current[k]) ? current[k].join(", ") : text(current[k])}`).join("\n");
  $("panel-notice").replaceChildren(el("div", { class: "notice" },
    "This ticket changed on disk after you opened it, so it was not saved. The current version:",
    el("pre", {}, summary),
    el("div", { class: "row" },
      el("button", { type: "button", onclick: async () => {
        state.open.dirty = false;
        const b = await boardOf(current.system);
        if (b) showPanel(current, false, b.statuses);
      } }, "Use current"),
      el("button", { type: "button", onclick: () => { state.open.version = current.version; $("panel-notice").replaceChildren(); } }, "Keep editing"))));
}

// CLI-007: archiving moves the file to backlog/archive/tasks; nothing is deleted.
async function archive(on) {
  const t = state.open.orig;
  if (state.open.dirty && !confirm("Discard the unsaved changes?")) return;
  const r = await api("POST", `/api/tickets/${enc(t.system)}/${enc(t.id)}/${on ? "archive" : "unarchive"}`, {});
  if (!r.ok) { $("panel-error").textContent = r.data ? r.data.error : "archiving failed"; return; }
  hidePanel();
  await refresh();
  say(on ? `Archived ${label(t.system, t.id)}; "Show archived" lists it, and Unarchive brings it back.` : `Unarchived ${label(t.system, t.id)}.`, true);
}

// Move up / down: the keyboard alternative to dragging within a column.
async function step(delta) {
  const t = state.open.orig, board = await boardOf(t.system);
  const col = column(board, t.status), i = col.findIndex((c) => c.id === t.id), j = i + delta;
  if (i < 0 || j < 0 || j >= col.length) return;
  const after = delta > 0 ? col[j].id : (j > 0 ? col[j - 1].id : null);
  const before = delta < 0 && j === 0 ? col[0].id : null;
  await move(t.system, t.id, t.status, after, before);
}

// ---- changes on disk ----

async function watch() {
  for (;;) {
    try {
      const r = await api("GET", "/api/changes?since=" + enc(state.stamp));
      if (r.ok && r.data.stamp !== state.stamp) {
        const first = !state.stamp;
        state.stamp = r.data.stamp;
        if (!first) { await refresh(); await loadFacets(); await checkOpen(); }
      }
    } catch { await new Promise((ok) => setTimeout(ok, 2000)); }
  }
}

async function checkOpen() {
  const o = state.open;
  if (!o || o.isNew) return;
  const r = await api("GET", `/api/tickets/${enc(o.system)}/${enc(o.orig.id)}`);
  if (r.ok && r.data.version !== o.version && $("panel-notice") && !$("panel-notice").childElementCount) {
    $("panel-notice").replaceChildren(el("div", { class: "notice" }, "This ticket changed on disk. Your edits are kept; saving will show both versions."));
  }
}

// ---- start ----

async function start() {
  const r = await api("GET", "/api/board");
  if (!r.ok) return say(r.data ? r.data.error : "cannot load the board");
  state.systems = r.data.systems;
  state.home = r.data.system;
  let saved = [];
  try { saved = JSON.parse(remember("devkit.systems") || "[]"); } catch { saved = []; }
  state.selected = state.systems.filter((s) => saved.includes(s));
  if (!state.selected.length) state.selected = [state.home];
  try { state.filter = JSON.parse(remember("devkit.filter") || "{}") || {}; } catch { state.filter = {}; }
  renderSystems();
  await loadFacets();
  await route();
  watch();
}

for (const [id, key] of [["show-completed", "devkit.completed"], ["show-archived", "devkit.archived"]]) {
  $(id).checked = remember(key) === "1";
  $(id).addEventListener("change", () => { remember(key, $(id).checked ? "1" : "0"); refresh(); });
}
$("new").addEventListener("click", newTicket);
$("clear").addEventListener("click", clearFilters);
$("q").addEventListener("input", () => { clearTimeout(typing); typing = setTimeout(searchNow, 200); });
$("q").addEventListener("keydown", (e) => { if (e.key === "Enter") searchNow(); });
$("kind").addEventListener("change", searchNow);
window.addEventListener("hashchange", () => { if (closePanel()) route(); });
// Clicking outside the panel or pressing Esc closes it (asking first when there are unsaved changes).
document.addEventListener("mousedown", (e) => {
  if (!$("panel").hidden && !$("panel").contains(e.target) && !e.target.closest(".card, #new, [data-opens-panel]")) closePanel();
  if (!$("systems").contains(e.target)) $("systems").open = false;
});
document.addEventListener("keydown", (e) => { if (e.key === "Escape" && !$("panel").hidden) closePanel(); });
start();
