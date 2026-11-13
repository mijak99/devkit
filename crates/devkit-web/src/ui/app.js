// devkit board (docs/design/web-ux.md). Plain DOM; all file logic is on the server.
"use strict";

const state = { board: null, system: "", stamp: "", open: null };
const $ = (id) => document.getElementById(id);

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

// ---- board ----

async function loadBoard() {
  const q = new URLSearchParams({
    system: state.system,
    completed: $("show-completed").checked ? "1" : "",
    archived: $("show-archived").checked ? "1" : "",
  });
  const r = await api("GET", "/api/board?" + q);
  if (!r.ok) return say(r.data ? r.data.error : "cannot load the board");
  state.board = r.data;
  state.system = r.data.system;
  render();
  // The toggles add tickets from backlog/completed and the archive; say so when there are none.
  const none = ["completed", "archived"].filter((l) =>
    $("show-" + l).checked && !r.data.tickets.some((t) => t.location === l));
  if (none.length) say(`No ${none.join(" or ")} tickets: Done tickets stay in the Done column until \`backlog cleanup\` moves them to backlog/completed.`, true);
}

function column(status) {
  return state.board.tickets.filter((t) => (t.status || "").toLowerCase() === status.toLowerCase());
}

function render() {
  const b = state.board;
  const pick = $("system");
  pick.hidden = b.systems.length < 2;
  pick.replaceChildren(...b.systems.map((s) => el("option", { value: s, selected: s === b.system }, s)));
  $("board").replaceChildren(...b.statuses.map((status) => {
    const tickets = column(status);
    const list = el("ul", { class: "cards" }, tickets.map(card));
    const col = el("section", { class: "column", "data-status": status }, el("h2", {}, `${status} (${tickets.length})`), list);
    col.addEventListener("dragover", (e) => { e.preventDefault(); col.classList.add("drop"); });
    col.addEventListener("dragleave", () => col.classList.remove("drop"));
    col.addEventListener("drop", (e) => drop(e, col, status));
    return col;
  }));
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
  li.addEventListener("dragstart", (e) => e.dataTransfer.setData("text/plain", t.id));
  li.addEventListener("click", () => openTicket(t.id));
  li.addEventListener("keydown", (e) => { if (e.key === "Enter") openTicket(t.id); });
  return li;
}

// WEB-002: the drop position is the first card whose middle is below the pointer.
async function drop(e, col, status) {
  e.preventDefault();
  col.classList.remove("drop");
  const id = e.dataTransfer.getData("text/plain");
  const cards = [...col.querySelectorAll(".card")].filter((c) => c.dataset.id !== id);
  const below = cards.find((c) => { const r = c.getBoundingClientRect(); return e.clientY < r.top + r.height / 2; });
  const before = below ? below.dataset.id : null;
  const after = !below && cards.length ? cards[cards.length - 1].dataset.id : null;
  await move(id, status, after, before);
}

async function move(id, status, after, before) {
  const r = await api("POST", `/api/tickets/${enc(state.system)}/${enc(id)}/move`, { status, after, before });
  say(r.ok ? "" : (r.data ? r.data.error : "the move failed"));
  await loadBoard();
}

const enc = encodeURIComponent;

// ---- edit panel ----

async function openTicket(id) {
  if (!closePanel()) return;
  const r = await api("GET", `/api/tickets/${enc(state.system)}/${enc(id)}`);
  if (!r.ok) return say(r.data ? r.data.error : "cannot open the ticket");
  showPanel(r.data, false);
}

function newTicket() {
  if (!closePanel()) return;
  showPanel({ title: "", status: state.board.default_status, labels: [], assignee: [], milestone: null, dependencies: [],
    description: null, plan: null, notes: null, final_summary: null, acceptance_criteria: [] }, true);
}

const text = (v) => v || "";
const list = (s) => s.split(",").map((x) => x.trim()).filter(Boolean);
const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);

function showPanel(t, isNew) {
  state.open = { orig: t, version: t.version, isNew, dirty: false };
  const field = (label, name, value, multi) => el("label", {}, label,
    multi ? el("textarea", { name }, value) : el("input", { type: "text", name, value }));
  const status = el("select", { name: "status" }, state.board.statuses.map((s) => el("option", { value: s, selected: s === t.status }, s)));
  const acs = t.acceptance_criteria.map((a) => el("div", { class: "ac" },
    el("input", { type: "checkbox", name: "ac", value: a.index, checked: a.checked, id: `ac${a.index}` }),
    el("label", { for: `ac${a.index}` }, `#${a.index} ${a.text}`)));
  const form = el("form", { id: "edit", oninput: markDirty, onsubmit: (e) => { e.preventDefault(); save(); } },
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
    el("h2", { id: "panel-title" }, isNew ? "New ticket" : `${t.id} · ${t.location}`),
    el("div", { class: "row" },
      el("button", { type: "submit", form: "edit", class: "primary" }, isNew ? "Create" : "Save"),
      el("button", { type: "button", onclick: () => closePanel() }, "Cancel"),
      isNew ? null : el("button", { type: "button", onclick: () => step(-1) }, "Move up"),
      isNew ? null : el("button", { type: "button", onclick: () => step(1) }, "Move down"),
      isNew ? null : el("button", { type: "button", onclick: () => archive(t.location !== "archived") },
        t.location === "archived" ? "Unarchive" : "Archive")),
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
    ? await api("POST", `/api/tickets/${enc(state.system)}`, edit)
    : await api("PUT", `/api/tickets/${enc(state.system)}/${enc(o.orig.id)}`, { version: o.version, edit });
  if (r.status === 409 && r.data && r.data.current) return conflict(r.data.current);
  if (!r.ok) { $("panel-error").textContent = r.data ? r.data.error : "saving failed"; return; }
  hidePanel();
  say("");
  await loadBoard();
}

// WEB-005: the current version beside the person's edits.
function conflict(current) {
  const summary = ["title", "status", "labels", "assignee", "milestone", "dependencies", "description", "notes", "final_summary"]
    .map((k) => `${k}: ${Array.isArray(current[k]) ? current[k].join(", ") : text(current[k])}`).join("\n");
  $("panel-notice").replaceChildren(el("div", { class: "notice" },
    "This ticket changed on disk after you opened it, so it was not saved. The current version:",
    el("pre", {}, summary),
    el("div", { class: "row" },
      el("button", { type: "button", onclick: () => { state.open.dirty = false; showPanel(current, false); } }, "Use current"),
      el("button", { type: "button", onclick: () => { state.open.version = current.version; $("panel-notice").replaceChildren(); } }, "Keep editing"))));
}

// CLI-007: archiving moves the file to backlog/archive/tasks; nothing is deleted.
async function archive(on) {
  const t = state.open.orig;
  if (state.open.dirty && !confirm("Discard the unsaved changes?")) return;
  const r = await api("POST", `/api/tickets/${enc(state.system)}/${enc(t.id)}/${on ? "archive" : "unarchive"}`, {});
  if (!r.ok) { $("panel-error").textContent = r.data ? r.data.error : "archiving failed"; return; }
  hidePanel();
  say(on ? `Archived ${t.id}; "Show archived" lists it, and Unarchive brings it back.` : `Unarchived ${t.id}.`, true);
  await loadBoard();
}

// Move up / down: the keyboard alternative to dragging within a column.
async function step(delta) {
  const t = state.open.orig, col = column(t.status), i = col.findIndex((c) => c.id === t.id), j = i + delta;
  if (i < 0 || j < 0 || j >= col.length) return;
  const after = delta > 0 ? col[j].id : (j > 0 ? col[j - 1].id : null);
  const before = delta < 0 && j === 0 ? col[0].id : null;
  await move(t.id, t.status, after, before);
}

// ---- changes on disk ----

async function watch() {
  for (;;) {
    try {
      const r = await api("GET", "/api/changes?since=" + enc(state.stamp));
      if (r.ok && r.data.stamp !== state.stamp) {
        const first = !state.stamp;
        state.stamp = r.data.stamp;
        if (!first) { await loadBoard(); await checkOpen(); }
      }
    } catch { await new Promise((ok) => setTimeout(ok, 2000)); }
  }
}

async function checkOpen() {
  const o = state.open;
  if (!o || o.isNew) return;
  const r = await api("GET", `/api/tickets/${enc(state.system)}/${enc(o.orig.id)}`);
  if (r.ok && r.data.version !== o.version && $("panel-notice") && !$("panel-notice").childElementCount) {
    $("panel-notice").replaceChildren(el("div", { class: "notice" }, "This ticket changed on disk. Your edits are kept; saving will show both versions."));
  }
}

// ---- start ----

for (const [id, key] of [["show-completed", "devkit.completed"], ["show-archived", "devkit.archived"]]) {
  $(id).checked = remember(key) === "1";
  $(id).addEventListener("change", () => { remember(key, $(id).checked ? "1" : "0"); loadBoard(); });
}
$("system").addEventListener("change", (e) => { if (closePanel()) { state.system = e.target.value; loadBoard(); } });
$("new").addEventListener("click", newTicket);
// Clicking outside the panel or pressing Esc closes it (asking first when there are unsaved changes).
document.addEventListener("mousedown", (e) => {
  if (!$("panel").hidden && !$("panel").contains(e.target) && !e.target.closest(".card, #new")) closePanel();
});
document.addEventListener("keydown", (e) => { if (e.key === "Escape" && !$("panel").hidden) closePanel(); });
loadBoard().then(watch);
