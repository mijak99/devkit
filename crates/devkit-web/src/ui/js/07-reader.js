// ---- ticket reader (docs/design/web-workspace-ux.md) ----
//
// One component for a ticket, beside the board or full width at the item address.
// A field saves when it loses focus; each save carries the ticket's current version.

const text = (v) => v || "";
const list = (s) => s.split(",").map((x) => x.trim()).filter(Boolean);
const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);
const statusOptions = (statuses, current) =>
  statuses.map((s) =>
  el("option", { value: s, selected: s.toLowerCase() === (current || "").toLowerCase() }, s));
const full = () => document.body.dataset.reader === "full";

// Keep the reader's address on the board and planning views, so reload and bookmarks reopen it.
function setOpenAddr(system, id) {
  if (!["board", "planning"].includes(state.view)) return;
  if (id) state.query.set("open", `${enc(system)}/${enc(id)}`); else state.query.delete("open");
  const q = state.query.toString();
  history.replaceState(null, "", location.hash.split("?")[0] + (q ? "?" + q : ""));
  here = location.hash;
}

function selectCard() {
  const o = state.open;
  for (const c of document.querySelectorAll(".card.selected")) c.classList.remove("selected");
  if (o && !o.isNew) for (
    const c of document.querySelectorAll(`.card[data-id="${CSS.escape(o.id)}"]`)) c.classList.add(
    "selected");
}

// Open the ticket's reader; the same ticket already shown is updated in place.
async function openTicket(system, id, asPage) {
  const [board, r, item] = await Promise.all([boardOf(system),
    api("GET", `/api/tickets/${enc(system)}/${enc(id)}`),
    api("GET", `/api/items/${enc(system)}/ticket/${enc(id)}`)]);
  if (!r.ok || !board) return say(r.data ? r.data.error : "cannot open the ticket");
  const o = state.open;
  if (o && !o.isNew && o.system === system && o.id === id && o.full === full()) {
    sync(r.data);
    if (item.ok) fillExtras(item.data);
    return;
  }
  hidePanel();
  showReader(r.data, false, board.statuses, item.ok ? item.data : null);
  if (!asPage) setOpenAddr(system, id);
  remember("devkit.recent",
    JSON.stringify(recentWith({ system, kind: "ticket", id, title: r.data.title })));
}

async function newTicket() {
  const system = state.selected[0];
  const board = await boardOf(system);
  if (!board) return;
  hidePanel();
  showReader({ system, title: "", status: board.default_status, labels: [], assignee: [],
    milestone: null, dependencies: [],
    description: null, plan: null, notes: null, final_summary: null, acceptance_criteria: [],
      html: {} }, true, board.statuses, null);
}

// ref -> fn(): which parts of the reader to refresh from a saved or reloaded ticket.
function showReader(t, isNew, statuses, item) {
  const o = state.open = { orig: t, version: t.version, isNew, system: t.system, id: t.id,
    full: full(), statuses,
    editing: new Set(), queue: Promise.resolve(), syncs: [] };
  const panel = $("panel");
  const notice = el("div", { class: "notices" });
  o.notice = notice;
  const close = el("button",
    { type: "button", class: "plain", "aria-label": "Close", title: "Close (Esc)", onclick: () =>
    closePanel() }, "×");
  const body = isNew ? newBody(t, statuses) : ticketBody(t, statuses);
  const head = el("div", { class: "head" },
    el("div", { class: "row" },
      el("span", { class: "id" }, isNew ? "New ticket" : label(t.system, t.id)),
      isNew ? null : [kindTag("ticket"), t.location !== "active" ?
        el("span", { class: "tag" }, t.location) : null],
      el("span", { class: "spacer" }), isNew ? null : moreMenu(t), close),
    isNew ? null : o.titleInput);
  panel.replaceChildren(head, notice, body);
  panel.hidden = false;
  if (full()) panel.scrollTop = 0;
  if (item) fillExtras(item);
  selectCard();
  if (isNew) o.titleInput.focus();
}

const moreMenu = (t) => {
  const menu = el("div", { class: "menu", hidden: true },
    el("button", { type: "button", onclick: () => step(-1) }, "Move up"),
    el("button", { type: "button", onclick: () => step(1) }, "Move down"),
    el("button", { type: "button", onclick: () => archive(t.location !== "archived") },
      t.location === "archived" ? "Unarchive" : "Archive"),
    full()
      ? el("a", { href: "#/board" }, "Back to the board")
      : el("a", { href: itemHref({ system: t.system, kind: "ticket", id: t.id }) },
        "Open full page"));
  const btn = el("button",
    { type: "button", class: "plain", "aria-label": "More", "aria-haspopup": "true", onclick: () =>
    { menu.hidden = !menu.hidden; } }, "⋯");
  menu.addEventListener("click", () => { menu.hidden = true; });
  return el("div", { class: "more" }, btn, menu);
};

// The state mark beside a field: Saving, Saved or the server's reason.
const mark_ = () => el("span", { class: "state", role: "status" });
function stateOf(m, kind, msg) { m.textContent = msg || "";
  m.className = "state" + (kind === "bad" ? " bad" : ""); }

// Save one field. Saves queue, so each carries the version the one before returned.
function saveField(edit, m, onOk) {
  const o = state.open;
  const run = async () => {
    stateOf(m, "", "Saving");
    const r = await api("PUT", `/api/tickets/${enc(o.system)}/${enc(o.id)}`,
      { version: o.version, edit });
    if (state.open !== o) return;
    if (r.status === 409 && r.data && r.data.current) { stateOf(m, "bad", "Changed on disk");
      return stale(r.data.current, edit, m, onOk); }
    if (!r.ok) return stateOf(m, "bad", r.data ? r.data.error : "saving failed");
    stateOf(m, "", "Saved");
    sync(r.data);
    if (onOk) onOk();
    refresh();
  };
  o.queue = o.queue.then(run, run);
  return o.queue;
}

// WEB-005: the current version beside what was typed.
function stale(current, edit, m, onOk) {
  const o = state.open;
  const shown = Object.keys(edit).map((k) =>
    `${k}: ${Array.isArray(current[k]) ? current[k].join(", ") : text(current[k])}`).join("\n") ||
    "(no field)";
  const note = el("div", { class: "notice" },
    "This ticket changed on disk, so the field was not saved. The current value:",
    el("pre", {}, shown),
    el("div", { class: "row" },
      el("button", { type: "button", onclick: () =>
        { note.remove(); sync(current, true); stateOf(m, "", ""); if (onOk) onOk(true); } },
        "Use current"),
      el("button", { type: "button", onclick: () =>
        { note.remove(); o.version = current.version; saveField(edit, m, onOk); } }, "Keep mine")));
  o.notice.append(note);
}

// A one-line field of the ticket that saves when left (Esc restores it).
function lineField(name, value, build, edit) {
  const m = mark_();
  const input = el("input", { type: "text", value: value, "aria-label": name, name });
  input.addEventListener("change", () => {
    const e = edit(input.value);
    if (e) saveField(e, m);
  });
  input.addEventListener("keydown", (e) => {
    if (e.key === "Enter") input.blur();
    if (e.key === "Escape") { e.stopPropagation(); input.value = build(state.open.orig);
      input.blur(); }
  });
  return { input, m, build };
}

// Markdown text that turns into a text box when clicked and saves when left.
function textSection(title, name, opts) {
  const o = state.open;
  const m = mark_();
  const view = el("div",
    { class: "view md", tabindex: "0", role: "button",
    "aria-label": `Edit ${title.toLowerCase()}` });
  const wrap = el("div", { class: "body" }, view);
  const fill = (d) => {
    const html = d.html && d.html[name];
    view.classList.toggle("empty", !text(d[name]).trim());
    if (text(d[name]).trim() && html != null) { view.innerHTML = html; diagrams(view);
      } else view.textContent = `Add ${title.toLowerCase()}`;
  };
  const begin = () => {
    if (o.editing.has(name)) return;
    o.editing.add(name);
    const ta = el("textarea", { "aria-label": title }, text(o.orig[name]));
    let cancelled = false;
    const finish = () => { o.editing.delete(name); ta.replaceWith(view); fill(o.orig); };
    ta.addEventListener("blur", () => {
      if (cancelled || ta.value.trim() === text(o.orig[name]).trim()) return finish();
      saveField({ [name]: ta.value }, m, finish);
    });
    ta.addEventListener("keydown", (e) =>
      { if (e.key === "Escape") { e.stopPropagation(); cancelled = true; ta.blur(); } });
    view.replaceWith(ta);
    ta.focus();
  };
  view.addEventListener("click", (e) => { if (!e.target.closest("a")) begin(); });
  view.addEventListener("keydown", (e) =>
    { if (e.key === "Enter" && e.target === view) { e.preventDefault(); begin(); } });
  fill(o.orig);
  o.syncs.push((d) => { if (!o.editing.has(name)) fill(d); });
  return el("section", { class: "sec", "aria-label": title }, el("h2", {}, title, m), wrap, opts &&
    opts.after ? opts.after : null);
}

function acSection() {
  const o = state.open;
  const m = mark_();
  const rows = el("div", { class: "rows" });
  const fill = (d) => rows.replaceChildren(...d.acceptance_criteria.map((a) =>
    el("div", { class: "ac" },
    el("input", { type: "checkbox", checked: a.checked, id: `ac${a.index}`, onchange: (e) =>
      saveField({ [e.target.checked ? "check_ac" : "uncheck_ac"]: [a.index] }, m) }),
    el("label", { for: `ac${a.index}` }, `#${a.index} ${a.text}`),
    el("button", { type: "button", class: "rm", title: "Remove this criterion",
      "aria-label": `Remove criterion ${a.index}`, onclick: () =>
      saveField({ remove_ac: [a.index] }, m) }, "×"))));
  fill(o.orig);
  o.syncs.push((d) => { if (!rows.contains(document.activeElement)) fill(d); });
  const add = el("input",
    { type: "text", placeholder: "Add an acceptance criterion",
    "aria-label": "Add an acceptance criterion" });
  const go = () => { const v = add.value.trim(); if (!v) return; add.value = "";
    saveField({ add_ac: [v] }, m); };
  add.addEventListener("keydown", (e) => { if (e.key === "Enter") { e.preventDefault(); go(); } });
  return el("section", { class: "sec", "aria-label": "Acceptance criteria" },
    el("h2", {}, "Acceptance criteria", m), rows,
    el("div", { class: "add" }, add, el("button", { type: "button", onclick: go }, "Add")));
}

function appendNote() {
  const m = mark_();
  const input = el("input",
    { type: "text", placeholder: "Append to the notes (keeps what is there)",
    "aria-label": "Append to notes" });
  const go = () => { const v = input.value; if (!v.trim()) return; input.value = "";
    saveField({ append_notes: [v] }, m); };
  input.addEventListener("keydown", (e) =>
    { if (e.key === "Enter") { e.preventDefault(); go(); } });
  return el("div", { class: "add" }, input, el("button", { type: "button", onclick: go }, "Append"),
    m);
}

function ticketBody(t, statuses) {
  const o = state.open;
  const title = lineField("Title", t.title, (d) => d.title, (v) =>
    (v.trim() && v.trim() !== o.orig.title ? { title: v } : null));
  title.input.classList.add("title");
  o.titleInput = title.input;
  o.syncs.push((d) => { if (document.activeElement !== title.input) title.input.value = d.title; });
  const sm = mark_();
  const status = el("select",
    { "aria-label": "Status", onchange: (e) => saveField({ status: e.target.value }, sm) },
    statusOptions(statuses, t.status));
  o.syncs.push((d) => {
    if (document.activeElement !== status) status.value = statuses.find((s) =>
    s.toLowerCase() === (d.status || "").toLowerCase()) || status.value; });
  const priority = el("select",
    { "aria-label": "Priority", onchange: (e) => saveField({ priority: e.target.value }, pm) },
    ["", "high", "medium", "low"].map((p) =>
      el("option", { value: p, selected: p === (t.priority || "").toLowerCase() }, p || "none")));
  o.syncs.push((d) => {
    if (document.activeElement !== priority) priority.value = (d.priority || "").toLowerCase(); });
  const pm = mark_();
  const row = (name, f) => [el("span", { class: "k" }, name), el("div", {}, f.input, f.m)];
  const text_ = (name, key, build, edit) => {
    const f = lineField(name, build(t), build, edit);
    o.syncs.push((d) => { if (document.activeElement !== f.input) f.input.value = build(d); });
    return row(name, f);
  };
  const lists = (key) => (v) =>
    { const x = list(v); return same(x, o.orig[key]) ? null : { [key]: x }; };
  const facts = el("div", { class: "facts" },
    el("span", { class: "k" }, "Status"), el("div", {}, status, sm),
    el("span", { class: "k" }, "Priority"), el("div", {}, priority, pm),
    text_("Milestone", "milestone", (d) => text(d.milestone), (v) =>
      (v.trim() === text(o.orig.milestone).trim() ? null : { milestone: v })),
    text_("Assignee", "assignee", (d) => d.assignee.join(", "), lists("assignee")),
    text_("Labels", "labels", (d) => d.labels.join(", "), lists("labels")),
    text_("Blocked by", "dependencies", (d) => d.dependencies.join(", "), lists("dependencies")));
  o.relations = el("div", { class: "extras" });
  const body = el("div", { class: "ticket" }, facts,
    textSection("Description", "description"), acSection(),
    textSection("Implementation plan", "plan"),
    textSection("Implementation notes", "notes", { after: appendNote() }),
    textSection("Final summary", "final_summary"),
    o.relations);
  return body;
}

// Relations, their graph and the file as written come from the item page's data.
function fillExtras(it) {
  const o = state.open;
  if (!o || !o.relations) return;
  const source = el("details", { class: "source" }, el("summary", {}, `File: ${it.path}`),
    el("pre", {}, it.content));
  o.relations.replaceChildren(relationsEl(it), source);
}

// A change on disk or a save's answer, applied to every field not being edited.
function sync(d, force) {
  const o = state.open;
  if (!o) return;
  o.orig = d;
  o.version = d.version;
  for (const n of o.notice.querySelectorAll(".changed")) n.remove();
  if (force) o.editing.clear();
  for (const fn of o.syncs) fn(d);
}

function newBody(t, statuses) {
  const o = state.open;
  const title = el("input",
    { type: "text", name: "title", "aria-label": "Title", placeholder: "Title" });
  o.titleInput = title;
  const status = el("select", { name: "status", "aria-label": "Status" },
    statusOptions(statuses, t.status));
  const err = el("div", { class: "error", role: "alert" });
  const system = state.selected.length > 1
    ? el("label", {}, "System", el("select", { name: "system", onchange: async (e) => {
      const b = await boardOf(e.target.value);
      if (!b) return;
      o.system = e.target.value;
      status.replaceChildren(...statusOptions(b.statuses, b.default_status));
    } }, state.selected.map((s) => el("option", { value: s, selected: s === t.system }, s))))
    : null;
  const create = async () => {
    const r = await api("POST", `/api/tickets/${enc(o.system)}`,
      { title: title.value, status: status.value });
    if (!r.ok) { err.textContent = r.data ? r.data.error : "creating failed"; return; }
    await refresh();
    await openTicket(r.data.system, r.data.id);
  };
  title.addEventListener("keydown", (e) => { if (e.key === "Enter") create(); });
  return el("div", { class: "new" }, system, el("label", {}, "Title", title),
    el("label", {}, "Status", status), err,
    el("div", { class: "add" },
      el("button", { type: "button", class: "primary", onclick: create }, "Create"),
      el("button", { type: "button", onclick: () => closePanel() }, "Cancel")));
}

function hidePanel() {
  $("panel").hidden = true;
  $("panel").replaceChildren();
  state.open = null;
  selectCard();
}

// Navigating away: the focused field saves itself on losing focus, then the reader goes.
function leave() {
  const a = document.activeElement;
  if (a && $("panel").contains(a)) a.blur();
  hidePanel();
}

// Leaving a field saves it, so closing only has to let the focused field go.
function closePanel() {
  const a = document.activeElement;
  if (a && $("panel").contains(a)) a.blur();
  const was = state.open;
  hidePanel();
  if (was && full()) { location.hash = "#/board"; return true; }
  if (was) setOpenAddr(was.system, null);
  return true;
}

// The reader refreshed after a change on disk (WEB-005): fields being edited keep what was typed.
async function checkOpen() {
  const o = state.open;
  if (!o || o.isNew) return;
  const r = await api("GET", `/api/tickets/${enc(o.system)}/${enc(o.id)}`);
  if (!r.ok || state.open !== o || r.data.version === o.version) return;
  // Mid-edit, the typed text and the version it was based on stay; saving then shows both
  // (WEB-005).
  const a = document.activeElement;
  const typing = o.editing.size ||
    (a && $("panel").contains(a) && /^(INPUT|TEXTAREA)$/.test(a.tagName) && a.type !== "checkbox");
  if (typing) {
    if (!o.notice.querySelector(".changed")) o.notice.append(el("div", { class: "notice changed" },
      "This ticket changed on disk. Your edit is kept; saving will show both versions."));
    return;
  }
  await o.queue;
  if (state.open === o && r.data.version !== o.version) sync(r.data);
}

// CLI-007: archiving moves the file to backlog/archive/tasks; nothing is deleted.
async function archive(on) {
  const t = state.open.orig;
  const r = await api("POST",
    `/api/tickets/${enc(t.system)}/${enc(t.id)}/${on ? "archive" : "unarchive"}`, {});
  if (!r.ok) return say(r.data ? r.data.error : "archiving failed");
  closePanel();
  await refresh();
  say(on
    ? `Archived ${label(t.system, t.id)}; "Show archived" lists it, and Unarchive brings it back.`
    : `Unarchived ${label(t.system, t.id)}.`, true);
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

