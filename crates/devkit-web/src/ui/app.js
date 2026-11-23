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

// The search page's own box and kind (the header's search is the palette).
const Q = el("input", { type: "search", id: "q", placeholder: "Search tickets, requirements, ADRs, design", "aria-label": "Search" });
const K = el("select", { id: "kind", "aria-label": "Kind" },
  [["", "Any kind"], ["ticket", "Tickets"], ["requirement", "Requirements"], ["adr", "ADRs"], ["design", "Design docs"]]
    .map(([value, text]) => el("option", { value }, text)));

// Show nodes in the main area. A refresh of the same view keeps the page's, the
// columns' and the board's scroll position and the focused card; another view starts at the top.
let painted = "";
function paint(...nodes) {
  const view = $("view"), key = location.hash.split("?")[0] + "|" + state.selected;
  const keep = key === painted;
  painted = key;
  const top = view.scrollTop;
  const cols = [...view.querySelectorAll(".column")].map((c) => c.scrollTop);
  const lefts = [...view.querySelectorAll(".board")].map((b) => b.scrollLeft);
  const a = document.activeElement;
  const focusId = keep && a && view.contains(a) && a.classList.contains("card") ? a.dataset.id : null;
  view.replaceChildren(...nodes);
  if (!keep) return void (view.scrollTop = 0);
  view.scrollTop = top;
  view.querySelectorAll(".board").forEach((b, i) => { b.scrollLeft = lefts[i] || 0; });
  view.querySelectorAll(".column").forEach((c, i) => { c.scrollTop = cols[i] || 0; });
  if (focusId) view.querySelector(`.card[data-id="${CSS.escape(focusId)}"]`)?.focus({ preventScroll: true });
}

function el(tag, attrs, ...children) {
  const e = document.createElement(tag);
  for (const [k, v] of Object.entries(attrs || {})) {
    if (k.startsWith("on")) e.addEventListener(k.slice(2), v);
    else if (v === true) e.setAttribute(k, "");
    else if (v !== false && v != null) e.setAttribute(k, v);
  }
  for (const c of children.flat(Infinity)) if (c != null) e.append(c); // nested lists of nodes at any depth
  return e;
}

function remember(key, value) {
  try { if (value === undefined) return localStorage.getItem(key); localStorage.setItem(key, value); } catch { return null; }
}

// WEB-017: the busy bar shows once a request has been outstanding for 300 ms; waiting for changes does not count.
let inflight = 0, busyTimer = null;
function busy(delta) {
  inflight += delta;
  if (inflight > 0) busyTimer ??= setTimeout(() => { $("busy").hidden = false; }, 300);
  else { clearTimeout(busyTimer); busyTimer = null; $("busy").hidden = true; }
}

async function api(method, path, body, quiet) {
  const opts = { method, headers: {} };
  if (body !== undefined) { opts.headers["Content-Type"] = "application/json"; opts.body = JSON.stringify(body); }
  if (!quiet) busy(1);
  try {
    const res = await fetch(path, opts);
    let data = null;
    try { data = await res.json(); } catch { data = null; }
    if (data && data.warning) say(data.warning);
    return { ok: res.ok, status: res.status, data };
  } finally { if (!quiet) busy(-1); }
}

// Messages are toasts: an info one fades after a few seconds, an error stays until dismissed.
function say(text, info) {
  if (!text) return;
  for (const old of [...$("toast").children]) if (old.dataset.text === text) old.remove();
  const t = el("div", { class: info ? "info" : "", "data-text": text }, text);
  t.prepend(el("button", { type: "button", "aria-label": "Dismiss", onclick: () => t.remove() }, "×"));
  $("toast").append(t);
  if (info) setTimeout(() => t.remove(), 6000);
}

// The tone of a status from its place in the board's order: first, last, "review", or in between.
function tone(statuses, status) {
  const i = statuses.findIndex((s) => s.toLowerCase() === (status || "").toLowerCase());
  if (i < 0) return "todo";
  if (/review/i.test(status)) return "review";
  return i === 0 ? "todo" : i === statuses.length - 1 ? "done" : "doing";
}
const initials = (name) => name.replace(/^@/, "").slice(0, 2).toUpperCase();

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

const VIEW_TITLES = { board: "Board", planning: "Planning", release: "Releases", search: "Search", settings: "Settings", item: "Item" };

function route() {
  const hash = location.hash.slice(1) || "/board";
  const [path, query] = hash.split("?");
  const parts = path.split("/").filter(Boolean).map(decodeURIComponent);
  state.view = ["item", "search", "settings", "planning", "release"].includes(parts[0]) ? parts[0] : "board";
  document.body.dataset.view = state.view;
  document.body.dataset.reader = "";
  $("view-title").textContent = VIEW_TITLES[state.view];
  for (const v of ["board", "planning", "release", "search", "settings"]) $("nav-" + v).classList.toggle("current", state.view === v);
  state.query = new URLSearchParams(query || "");
  if (state.view === "search") {
    if (document.activeElement !== Q) Q.value = state.query.get("q") || "";
    K.value = state.query.get("kind") || "";
  }
  state.item = ["item", "release"].includes(state.view) ? parts.slice(1) : null;
  return refresh();
}

async function refresh() {
  say("");
  if (state.view === "board") return loadBoard();
  if (state.view === "planning") return loadPlanning();
  if (state.view === "release") return loadRelease();
  if (state.view === "search") return loadSearch();
  if (state.view === "settings") return loadSettings();
  return loadItem();
}

// Search box and kind: replace the search address while typing, so Back leaves search in one step.
let typing = null;
function searchNow() {
  clearTimeout(typing);
  const q = new URLSearchParams();
  if (Q.value.trim()) q.set("q", Q.value);
  if (K.value) q.set("kind", K.value);
  const hash = "#/search" + (q.toString() ? "?" + q : "");
  if (state.view === "search") { history.replaceState(null, "", hash); route(); } else location.hash = hash;
}

// ---- systems and filters ----

function renderSystems() {
  $("nav-release").href = `#/release/${enc(state.selected[0])}`;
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
  leave();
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
    const select = el("select", { "data-filter": k, "aria-label": name, onchange: setFilter },
      el("option", { value: "" }, name), values.map((v) => el("option", { value: v, selected: v === state.filter[k] }, v)));
    return el("span", { class: `chip${state.filter[k] ? " set" : ""}` }, select,
      el("button", { type: "button", "aria-label": `Clear ${name}`, onclick: () => { select.value = ""; select.dispatchEvent(new Event("change")); } }, "×"));
  }));
  $("clear").hidden = !Object.values(state.filter).some(Boolean);
}

function setFilter(e) {
  state.filter[e.target.dataset.filter] = e.target.value;
  e.target.closest(".chip").classList.toggle("set", !!e.target.value);
  remember("devkit.filter", JSON.stringify(state.filter));
  $("clear").hidden = !Object.values(state.filter).some(Boolean);
  refresh();
}

function clearFilters() {
  state.filter = {};
  remember("devkit.filter", "{}");
  for (const s of document.querySelectorAll("[data-filter]")) { s.value = ""; s.closest(".chip").classList.remove("set"); }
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

// The reader named in the address (`?open=<system>/<id>`), after a view has loaded.
function reopen() {
  const o = state.query && state.query.get("open");
  if (!o || state.open) return;
  const [s, id] = o.split("/").map(decodeURIComponent);
  if (s && id) openTicket(s, id);
}

// The statuses of a system, for the reader on any view.
async function boardOf(system) {
  return state.boards[system] || fetchBoard(system, true);
}

async function loadBoard() {
  const boards = (await Promise.all(state.selected.map((s) => fetchBoard(s, true)))).filter(Boolean);
  if (state.view !== "board") return;
  const many = state.selected.length > 1;
  paint(...boards.map((b) => {
    const columns = el("div", { class: "board" }, b.statuses.map((status) => columnEl(b, status)));
    return many ? el("section", { class: "lane", "aria-label": b.system }, el("h2", {}, b.system), columns) : columns;
  }));
  // The toggles add tickets from backlog/completed and the archive; say so when there are none.
  const none = ["completed", "archived"].filter((l) =>
    $("show-" + l).checked && !boards.some((b) => b.tickets.some((t) => t.location === l)));
  if (none.length) say(`No ${none.join(" or ")} tickets: Done tickets stay in the Done column until \`backlog cleanup\` moves them to backlog/completed.`, true);
  reopen();
}

function column(board, status) {
  return board.tickets.filter((t) => (t.status || "").toLowerCase() === status.toLowerCase());
}

function columnEl(board, status) {
  const tickets = column(board, status);
  // WEB-016: the last column is folded unless the browser chose to unfold it.
  const foldable = status === board.statuses[board.statuses.length - 1];
  const folded = foldable && remember("devkit.doneOpen") !== "1";
  const flip = () => { remember("devkit.doneOpen", folded ? "1" : "0"); refresh(); };
  const toggle = foldable ? el("button", { class: "fold", type: "button", "aria-expanded": String(!folded),
    onclick: flip }, folded ? "Unfold" : "Fold") : null;
  const col = el("section", { class: `column${folded ? " folded" : ""}`, "data-status": status, "data-tone": tone(board.statuses, status) },
    el("h2", {}, status, " ", el("span", { class: "count" }, tickets.length), toggle),
    el("ul", { class: "cards" }, folded ? (tickets.length ? el("li", {}, el("button", { class: "unfold", type: "button", onclick: flip },
      `${tickets.length} hidden ticket${tickets.length === 1 ? "" : "s"} – show`)) : []) : tickets.map((t) => card(t))));
  col.addEventListener("dragover", (e) => { e.preventDefault(); col.classList.add("drop"); });
  col.addEventListener("dragleave", () => col.classList.remove("drop"));
  col.addEventListener("drop", (e) => drop(e, col, board.system, status));
  return col;
}

function card(t, withStatus) {
  const meta = [
    withStatus === true && t.status ? el("span", { class: "tag" }, t.status) : null,
    ...t.labels.map((l) => el("span", { class: "tag" }, l)),
    ...t.assignee.map((a) => el("span", { class: "who", title: a }, initials(a))),
    t.ac_total ? [el("progress", { max: t.ac_total, value: t.ac_done, "aria-label": "Acceptance criteria" }), el("span", {}, `${t.ac_done}/${t.ac_total}`)] : null,
    t.location !== "active" ? el("span", { class: "tag" }, t.location) : null,
  ];
  const sel = state.open && state.open.system === t.system && state.open.orig.id === t.id;
  const li = el("li", { class: `card ${t.location}${sel ? " selected" : ""}`, draggable: "true", tabindex: "0", "data-id": t.id,
    "data-priority": (t.priority || "").toLowerCase() },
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
  const card = col.parentElement.querySelector(`.card[data-id="${CSS.escape(id)}"]`);
  await move(system, id, status, after, before, card && place(card, col, before));
}

// WEB-017: shows the dropped card in its new place at once; the function returned puts it back.
function place(card, col, before) {
  const srcUl = card.parentElement, srcCol = srcUl.closest(".column"), next = card.nextElementSibling;
  const shift = (c, d) => {
    const n = c.querySelector(".count"), k = +n.textContent + d;
    n.textContent = k;
    const b = c.querySelector(".unfold");
    if (b) b.textContent = `${k} hidden ticket${k === 1 ? "" : "s"} – show`;
  };
  const put = (ul, anchor, c) => { if (c.classList.contains("folded")) card.remove(); else ul.insertBefore(card, anchor); };
  const dstUl = col.querySelector(".cards");
  put(dstUl, before ? [...dstUl.children].find((c) => c.dataset.id === before) || null : null, col);
  if (col !== srcCol) { shift(srcCol, -1); shift(col, 1); }
  return () => { put(srcUl, next, srcCol); if (col !== srcCol) { shift(col, -1); shift(srcCol, 1); } };
}

async function move(system, id, status, after, before, undo) {
  const r = await api("POST", `/api/tickets/${enc(system)}/${enc(id)}/move`, { status, after, before });
  if (!r.ok) { if (undo) undo(); say(r.data ? r.data.error : "the move failed"); }
  await refresh();
}

// ---- planning (WEB-011, docs/design/planning-ux.md) ----

async function fetchPlanning(system) {
  const q = filterQuery();
  q.set("system", system);
  if ($("show-completed").checked) q.set("completed", "1");
  if ($("show-archived").checked) q.set("archived", "1");
  const r = await api("GET", "/api/planning?" + q);
  if (!r.ok) { say(r.data ? r.data.error : "cannot load the planning view"); return null; }
  return r.data;
}

async function loadPlanning() {
  const plans = (await Promise.all(state.selected.map(fetchPlanning))).filter(Boolean);
  if (state.view !== "planning") return;
  const many = state.selected.length > 1;
  paint(
    el("p", { class: "muted lead" }, "Milestones are added, renamed and archived in ", el("a", { href: "#/settings" }, "Settings"),
      ". ", el("a", { href: `#/release/${enc(state.selected[0])}` }, "Releases")),
    ...plans.map((p) => {
      const columns = el("div", { class: "board" }, p.columns.map((c) => milestoneEl(p.system, c)));
      return many ? el("section", { class: "lane", "aria-label": p.system }, el("h2", {}, p.system), columns) : columns;
    }));
  reopen();
}

// Columns come in the order the server gives: no milestone, active milestones by ID, then unknown values.
function milestoneEl(system, c) {
  const head = c.id
    ? [el("h2", {}, `${c.id} · ${c.title} `, el("span", { class: "count" }, c.tickets.length)),
      el("div", { class: "progress" }, `${c.done} of ${c.total} done`, el("progress", { max: c.total || 1, value: c.done })),
      el("a", { href: `#/release/${enc(system)}/${enc(c.title)}?milestone=${enc(c.id)}` }, "Release view")]
    : el("h2", {}, c.title, " ", el("span", { class: "count" }, c.tickets.length));
  const col = el("section", { class: "column", "data-milestone": c.key }, head,
    el("ul", { class: "cards" }, c.tickets.map((t) => card(t, true))));
  col.addEventListener("dragover", (e) => { e.preventDefault(); col.classList.add("drop"); });
  col.addEventListener("dragleave", () => col.classList.remove("drop"));
  col.addEventListener("drop", (e) => assign(e, col, system, c.key));
  return col;
}

// WEB-011: a drop on another column sets the milestone alone, through the same edit `task edit --milestone` makes.
async function assign(e, col, system, milestone) {
  e.preventDefault();
  col.classList.remove("drop");
  let from;
  try { from = JSON.parse(e.dataTransfer.getData("text/plain")); } catch { return; }
  const [sys, id] = from;
  if (sys !== system) return say(`${label(sys, id)} belongs to ${sys}; cards move only within their own system's lane.`);
  if ([...col.querySelectorAll(".card")].some((c) => c.dataset.id === id)) return; // order within a milestone is not stored
  const path = `/api/tickets/${enc(system)}/${enc(id)}`;
  const cur = await api("GET", path);
  const r = cur.ok ? await api("PUT", path, { version: cur.data.version, edit: { milestone } }) : cur;
  await refresh();
  if (!r.ok) say(r.data ? r.data.error : "the move failed");
}

// ---- releases (WEB-012) ----

// The section order planning-ux.md fixes; the web test checks it.
const RELEASE_SECTIONS = ["Planned, not shipped", "Shipped, not planned", "Release notes", "Planned"];

async function loadRelease() {
  const system = state.item[0] || state.selected[0], version = state.item[1];
  const milestone = state.query.get("milestone") || "";
  const [f, rel] = await Promise.all([
    api("GET", `/api/release/${enc(system)}`),
    version ? api("GET", `/api/release/${enc(system)}/${enc(version)}?milestone=${enc(milestone)}`) : null]);
  if (state.view !== "release") return;
  if (!f.ok) { paint(); return say(f.data ? f.data.error : "cannot load the release"); }
  const out = [el("h1", {}, version ? `${system} ${version}` : `${system} releases`), releaseForm(f.data, version, milestone)];
  if (rel && !rel.ok) say(rel.data ? rel.data.error : "cannot load the release");
  if (rel && rel.ok) out.push(...releaseBody(rel.data));
  paint(el("div", { class: "page release" }, out));
}

function releaseForm(f, version, milestone) {
  if (f.error) return el("p", { class: "error" }, f.error);
  const sys = state.systems.length > 1
    ? el("label", {}, "System ", el("select", { onchange: (e) => { location.hash = `#/release/${enc(e.target.value)}`; } },
      state.systems.map((s) => el("option", { value: s, selected: s === f.system }, s))))
    : null;
  const ver = el("input", { type: "text", list: "versions", required: true, value: version || f.versions[0] || "", "aria-label": "Version" });
  const ms = el("select", { "aria-label": "Milestone" }, el("option", { value: "" }, "Named after the version"),
    f.milestones.map((m) => el("option", { value: m.id, selected: m.id === milestone }, `${m.id} · ${m.title}`)));
  return el("form", { onsubmit: (e) => {
    e.preventDefault();
    location.hash = `#/release/${enc(f.system)}/${enc(ver.value.trim())}` + (ms.value ? `?milestone=${enc(ms.value)}` : "");
  } }, sys, el("label", {}, "Version ", ver), el("datalist", { id: "versions" }, f.versions.map((v) => el("option", { value: v }))),
  el("label", {}, "Milestone ", ms), el("button", { type: "submit", class: "primary" }, "Show"));
}

// As `release diff` and `release notes` list them.
function releaseBody(r) {
  const link = (o) => el("a", { href: itemHref(o) }, el("span", { class: "id" }, label(o.system, o.id)), " ", o.title);
  const tickets = (list, status) => list.length
    ? el("ul", {}, list.map((o) => el("li", {}, link(o), status && o.status ? [" ", el("span", { class: "tag" }, o.status)] : null)))
    : el("p", { class: "muted" }, "(none)");
  const loose = r.commits.filter((c) => !c.tickets.length);
  const notes = [
    ...r.groups.map((g) => [el("h3", {}, g.label), el("ul", {}, g.tickets.map((t) => el("li", {}, link(t.ticket),
      t.requirements.length ? [" (", t.requirements.flatMap((q, i) => [i ? ", " : null, el("a", { href: itemHref(q) }, q.id)]), ")"] : null)))]),
    loose.length ? [el("h3", {}, "Commits without a ticket"), el("ul", {}, loose.map((c) =>
      el("li", {}, el("a", { href: itemHref({ system: "", kind: "commit", id: c.hash }) }, c.hash), " ", c.subject)))] : null,
    !r.groups.length && !loose.length ? el("p", { class: "muted" }, "(none)") : null,
  ];
  const body = {
    "Planned, not shipped": tickets(r.planned_not_shipped),
    "Shipped, not planned": tickets(r.shipped_not_planned),
    "Release notes": notes,
    Planned: tickets(r.planned, true),
  };
  const end = r.tagged ? r.tag : `HEAD (no tag ${r.tag} yet)`;
  return [el("p", { class: "muted" }, `From ${r.previous || "the first commit"} to ${end}, ${r.commits.length} commits. `,
    `${r.planned.length} planned, ${r.shipped.length} shipped.`),
  ...RELEASE_SECTIONS.map((s) => el("section", { "aria-label": s }, el("h2", {}, s), body[s]))];
}

// ---- search ----

const searchResults = el("div", {});
const searchPage = el("div", { class: "page" }, el("div", { class: "searchbar" }, Q, K), searchResults);

async function loadSearch() {
  const q = filterQuery();
  q.set("systems", state.selected.join(","));
  if (Q.value.trim()) q.set("q", Q.value);
  if (K.value) q.set("kind", K.value);
  const r = await api("GET", "/api/search?" + q);
  if (state.view !== "search") return;
  if (!r.ok) return say(r.data ? r.data.error : "search failed");
  const { total, results } = r.data;
  const words = Q.value.toLowerCase().split(/\s+/).filter(Boolean);
  const head = !words.length && !Object.values(state.filter).some(Boolean)
    ? "Type to search, or set a filter to list tickets."
    : total > results.length ? `Showing ${results.length} of ${total} results.` : `${total} result${total === 1 ? "" : "s"}.`;
  searchResults.replaceChildren(el("p", { class: "muted" }, head), resultList(results, words));
  if ($("view").firstElementChild !== searchPage) { hidePanel(); paint(searchPage); }
}

function resultList(results, words) {
  return el("ul", { class: "results" }, results.map((h) => el("li", {},
    el("a", { href: itemHref(h) }, kindTag(h.kind), " ", el("span", { class: "id" }, label(h.system, h.id)), " ", mark(h.title, words),
      h.kind === "ticket" && h.location !== "active" ? el("span", { class: "tag" }, h.location) : null),
    h.snippet ? el("div", { class: "snippet" }, mark(h.snippet, words)) : null)));
}

// ---- command palette (WEB-015) ----

// The items opened most recently in this browser, newest first.
function recentWith(entry) {
  let all = [];
  try { all = JSON.parse(remember("devkit.recent") || "[]"); } catch { all = []; }
  const key = (e) => `${e.system}/${e.kind}/${e.id}`;
  return [entry, ...all.filter((e) => key(e) !== key(entry))].slice(0, 5);
}

const palette = $("palette"), pq = $("palette-q"), pr = $("palette-results");
let pItems = [], pSel = 0, pSeq = 0, pTimer = null;

function openPalette() {
  if (!palette.open) palette.showModal();
  pq.value = "";
  pq.focus();
  runPalette();
}

function paletteShow(items, words) {
  pItems = items;
  pSel = 0;
  pr.replaceChildren(...(items.length ? items.map((h, i) => el("li", { role: "option", "aria-selected": String(i === pSel) },
    el("a", { href: itemHref(h), onclick: () => palette.close() }, kindTag(h.kind), " ", el("span", { class: "id" }, label(h.system, h.id)), " ", mark(h.title, words),
      h.snippet ? el("div", { class: "snippet" }, mark(h.snippet, words)) : null)))
    : [el("li", { class: "muted" }, "Nothing found.")]));
}

async function runPalette() {
  let words = pq.value.trim(), kind = "";
  const m = words.match(/^kind:(\w+)\s*/i);
  if (m) { kind = m[1].toLowerCase(); words = words.slice(m[0].length); }
  const seq = ++pSeq;
  if (!words && !kind) {
    let all = [];
    try { all = JSON.parse(remember("devkit.recent") || "[]"); } catch { all = []; }
    return paletteShow(all, []);
  }
  const q = filterQuery();
  q.set("systems", state.selected.join(","));
  if (words) q.set("q", words);
  if (kind) q.set("kind", kind);
  const r = await api("GET", "/api/search?" + q);
  if (seq !== pSeq || !r.ok) return;
  paletteShow(r.data.results.slice(0, 30), words.toLowerCase().split(/\s+/).filter(Boolean));
}

function movePalette(delta) {
  if (!pItems.length) return;
  pSel = (pSel + delta + pItems.length) % pItems.length;
  [...pr.children].forEach((li, i) => { li.setAttribute("aria-selected", String(i === pSel)); if (i === pSel) li.scrollIntoView({ block: "nearest" }); });
}

pq.addEventListener("input", () => { clearTimeout(pTimer); pTimer = setTimeout(runPalette, 150); });
pq.addEventListener("keydown", (e) => {
  if (e.key === "ArrowDown") { e.preventDefault(); movePalette(1); }
  if (e.key === "ArrowUp") { e.preventDefault(); movePalette(-1); }
  if (e.key === "Enter" && pItems[pSel]) { e.preventDefault(); location.hash = itemHref(pItems[pSel]); palette.close(); }
});
palette.addEventListener("click", (e) => { if (e.target === palette) palette.close(); });
$("open-palette").addEventListener("click", openPalette);
document.addEventListener("keydown", (e) => {
  const field = e.target.closest && e.target.closest("input, textarea, select, [contenteditable]");
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") { e.preventDefault(); openPalette(); }
  else if (e.key === "/" && !field && !palette.open) { e.preventDefault(); openPalette(); }
});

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

// WEB-008: grouped by the relation's name as seen from this item, in the server's order (outgoing first).
function relationsEl(it) {
  const groups = new Map();
  for (const rel of it.relations) (groups.get(rel.name) || groups.set(rel.name, []).get(rel.name)).push(rel.other);
  return el("section", { class: "relations", "aria-label": "Relations" }, el("h2", {}, "Relations"),
    relationGraph(it.graph),
    groups.size ? [...groups].map(([name, others]) => el("div", { class: "group" }, el("h3", {}, name),
      el("ul", {}, others.map((o) => el("li", {}, o.missing
        ? el("span", { class: "missing" }, `${o.missing} (not found)`)
        : el("a", { href: itemHref(o) }, kindTag(o.kind), " ", el("span", { class: "id" }, label(o.system, o.id)), " ", o.title))))))
      : el("p", { class: "muted" }, "No relations."));
}

async function loadItem() {
  const [system, kind, id] = state.item;
  if (kind === "ticket") { // a ticket's page is the reader at full width
    document.body.dataset.reader = "full";
    paint();
    return openTicket(system, id, true);
  }
  const r = await api("GET", `/api/items/${enc(system)}/${enc(kind)}/${enc(id)}`);
  if (state.view !== "item") return;
  hidePanel();
  if (!r.ok) { paint(); return say(r.data ? r.data.error : "cannot open the item"); }
  const it = r.data;
  remember("devkit.recent", JSON.stringify(recentWith({ system: it.system, kind: it.kind, id: it.id, title: it.title })));
  const facts = [
    it.path ? `${it.path}${it.line > 1 ? ":" + it.line : ""}` : null,
    it.status, it.req_status,
  ].filter(Boolean).join(" · ");
  paint(el("article", { class: "page item" },
    el("header", {}, el("div", {}, kindTag(it.kind), " ", el("span", { class: "id" }, label(it.system, it.id))),
      el("h1", {}, it.title), el("div", { class: "muted" }, facts)),
    el("div", { class: "split" }, relationsEl(it),
      el("section", { class: "content", "aria-label": "Content" }, content(it)))));
}
// WEB-010: Markdown items rendered, with the source a click away (kept per browser).
function content(it) {
  const pre = el("pre", {}, it.content);
  if (it.html == null) return [el("h2", {}, "Content"), pre];
  const md = el("div", { class: "md" });
  md.innerHTML = it.html; // the server's rendering: none of the file's HTML, no script URLs
  diagrams(md);
  const toggle = el("button", { type: "button", class: "toggle", onclick: () => show(md.hidden) });
  const show = (source) => {
    pre.hidden = !source;
    md.hidden = source;
    toggle.textContent = source ? "Rendered" : "Source";
    remember("source", source ? "1" : "");
  };
  show(remember("source") === "1");
  return [el("h2", {}, "Content ", toggle), md, pre];
}

// WEB-013: mermaid blocks drawn as images, so a diagram can run no script and
// fetch nothing; a light and a dark rendering follow the theme (ADR 0019).
let mermaidQueue; // loads /mermaid.js once, then draws one task at a time (initialize is global)
function withMermaid(task) {
  mermaidQueue ||= new Promise((ok, fail) => document.head.append(el("script", { src: "/mermaid.js", onload: ok, onerror: fail })));
  mermaidQueue = mermaidQueue.then(task, () => say("cannot load the diagram renderer"));
}

function diagrams(md) {
  const blocks = [...md.querySelectorAll("pre > code.language-mermaid")];
  if (blocks.length) withMermaid(() => drawAll(blocks));
}

// WEB-014: the relations as a graph the server generated, its file text all
// entity codes. Inserted as SVG, not an image, so its nodes link (ADR 0020).
function relationGraph(g) {
  if (!g) return null;
  const box = el("div", { class: "graph" });
  withMermaid(async () => {
    try {
      for (const theme of ["default", "dark"]) {
        const d = el("div", { class: theme === "dark" ? "t-dark" : "t-light" });
        d.innerHTML = await svgOf(g.source, theme); // sanitized by mermaid's strict level
        decodeEntities(d);
        box.append(d);
      }
    } catch (e) {
      box.replaceChildren(el("p", { class: "diagram-error" }, String((e && e.message) || e)));
    }
  });
  return [box, g.omitted ? el("p", { class: "muted" }, `${g.omitted} more in Relations`) : null];
}

// The graph's labels reach the SVG as the entity codes the server wrote (#45;); show them as the
// characters they stand for. Set as text, so nothing here can become markup. Mermaid breaks a long
// word across lines anywhere, even inside a code (`&#` | `58;`), so an unfinished code is carried
// into the next piece of the same <text>.
function decodeEntities(root) {
  const walk = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
  let carry = "", owner = null, last = null;
  for (let n = walk.nextNode(); n; n = walk.nextNode()) {
    const text = n.parentNode.closest("text");
    if (text !== owner) { if (last) last.nodeValue += carry; carry = ""; owner = text; }
    let v = carry + n.nodeValue;
    carry = text ? (v.match(/&(#[0-9]*)?$/) || [""])[0] : "";
    v = v.slice(0, v.length - carry.length);
    n.nodeValue = v.replace(/&#([0-9]+);/g, (m, c) => (Number(c) <= 0x10ffff ? String.fromCodePoint(Number(c)) : m));
    last = n;
  }
  if (last) last.nodeValue += carry;
}

async function drawAll(blocks) {
  for (const code of blocks) {
    const text = code.textContent;
    try {
      const light = await diagram(text, "default"), dark = await diagram(text, "dark");
      code.parentElement.replaceWith(el("div", { class: "diagram" },
        el("img", { class: "t-light", src: light, alt: text }), el("img", { class: "t-dark", src: dark, alt: text })));
    } catch (e) {
      code.parentElement.after(el("p", { class: "diagram-error" }, String((e && e.message) || e)));
    }
  }
}

let drawn = 0;
async function svgOf(text, theme) {
  mermaid.initialize({ startOnLoad: false, securityLevel: "strict", theme, htmlLabels: false, flowchart: { htmlLabels: false }, suppressErrorRendering: true });
  return (await mermaid.render(`diagram-${++drawn}`, text)).svg;
}

async function diagram(text, theme) {
  const svg = await svgOf(text, theme);
  // Mermaid sizes the SVG to its container; as an image it needs its own size.
  const root = new DOMParser().parseFromString(svg, "image/svg+xml").documentElement;
  const box = (root.getAttribute("viewBox") || "").split(/[\s,]+/);
  if (box.length === 4) {
    root.setAttribute("width", box[2]);
    root.setAttribute("height", box[3]);
    root.removeAttribute("style");
  }
  return "data:image/svg+xml;charset=utf-8," + encodeURIComponent(new XMLSerializer().serializeToString(root));
}

// ---- ticket reader (docs/design/web-workspace-ux.md) ----
//
// One component for a ticket, beside the board or full width at the item address.
// A field saves when it loses focus; each save carries the ticket's current version.

const text = (v) => v || "";
const list = (s) => s.split(",").map((x) => x.trim()).filter(Boolean);
const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);
const statusOptions = (statuses, current) => statuses.map((s) => el("option", { value: s, selected: s.toLowerCase() === (current || "").toLowerCase() }, s));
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
  if (o && !o.isNew) for (const c of document.querySelectorAll(`.card[data-id="${CSS.escape(o.id)}"]`)) c.classList.add("selected");
}

// Open the ticket's reader; the same ticket already shown is updated in place.
async function openTicket(system, id, asPage) {
  const [board, r, item] = await Promise.all([boardOf(system), api("GET", `/api/tickets/${enc(system)}/${enc(id)}`),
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
  remember("devkit.recent", JSON.stringify(recentWith({ system, kind: "ticket", id, title: r.data.title })));
}

async function newTicket() {
  const system = state.selected[0];
  const board = await boardOf(system);
  if (!board) return;
  hidePanel();
  showReader({ system, title: "", status: board.default_status, labels: [], assignee: [], milestone: null, dependencies: [],
    description: null, plan: null, notes: null, final_summary: null, acceptance_criteria: [], html: {} }, true, board.statuses, null);
}

// ref -> fn(): which parts of the reader to refresh from a saved or reloaded ticket.
function showReader(t, isNew, statuses, item) {
  const o = state.open = { orig: t, version: t.version, isNew, system: t.system, id: t.id, full: full(), statuses,
    editing: new Set(), queue: Promise.resolve(), syncs: [] };
  const panel = $("panel");
  const notice = el("div", { class: "notices" });
  o.notice = notice;
  const close = el("button", { type: "button", class: "plain", "aria-label": "Close", title: "Close (Esc)", onclick: () => closePanel() }, "×");
  const body = isNew ? newBody(t, statuses) : ticketBody(t, statuses);
  const head = el("div", { class: "head" },
    el("div", { class: "row" },
      el("span", { class: "id" }, isNew ? "New ticket" : label(t.system, t.id)),
      isNew ? null : [kindTag("ticket"), t.location !== "active" ? el("span", { class: "tag" }, t.location) : null],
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
    el("button", { type: "button", onclick: () => archive(t.location !== "archived") }, t.location === "archived" ? "Unarchive" : "Archive"),
    full()
      ? el("a", { href: "#/board" }, "Back to the board")
      : el("a", { href: itemHref({ system: t.system, kind: "ticket", id: t.id }) }, "Open full page"));
  const btn = el("button", { type: "button", class: "plain", "aria-label": "More", "aria-haspopup": "true", onclick: () => { menu.hidden = !menu.hidden; } }, "⋯");
  menu.addEventListener("click", () => { menu.hidden = true; });
  return el("div", { class: "more" }, btn, menu);
};

// The state mark beside a field: Saving, Saved or the server's reason.
const mark_ = () => el("span", { class: "state", role: "status" });
function stateOf(m, kind, msg) { m.textContent = msg || ""; m.className = "state" + (kind === "bad" ? " bad" : ""); }

// Save one field. Saves queue, so each carries the version the one before returned.
function saveField(edit, m, onOk) {
  const o = state.open;
  const run = async () => {
    stateOf(m, "", "Saving");
    const r = await api("PUT", `/api/tickets/${enc(o.system)}/${enc(o.id)}`, { version: o.version, edit });
    if (state.open !== o) return;
    if (r.status === 409 && r.data && r.data.current) { stateOf(m, "bad", "Changed on disk"); return stale(r.data.current, edit, m, onOk); }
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
  const shown = Object.keys(edit).map((k) => `${k}: ${Array.isArray(current[k]) ? current[k].join(", ") : text(current[k])}`).join("\n") || "(no field)";
  const note = el("div", { class: "notice" }, "This ticket changed on disk, so the field was not saved. The current value:",
    el("pre", {}, shown),
    el("div", { class: "row" },
      el("button", { type: "button", onclick: () => { note.remove(); sync(current, true); stateOf(m, "", ""); if (onOk) onOk(true); } }, "Use current"),
      el("button", { type: "button", onclick: () => { note.remove(); o.version = current.version; saveField(edit, m, onOk); } }, "Keep mine")));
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
    if (e.key === "Escape") { e.stopPropagation(); input.value = build(state.open.orig); input.blur(); }
  });
  return { input, m, build };
}

// Markdown text that turns into a text box when clicked and saves when left.
function textSection(title, name, opts) {
  const o = state.open;
  const m = mark_();
  const view = el("div", { class: "view md", tabindex: "0", role: "button", "aria-label": `Edit ${title.toLowerCase()}` });
  const wrap = el("div", { class: "body" }, view);
  const fill = (d) => {
    const html = d.html && d.html[name];
    view.classList.toggle("empty", !text(d[name]).trim());
    if (text(d[name]).trim() && html != null) { view.innerHTML = html; diagrams(view); } else view.textContent = `Add ${title.toLowerCase()}`;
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
    ta.addEventListener("keydown", (e) => { if (e.key === "Escape") { e.stopPropagation(); cancelled = true; ta.blur(); } });
    view.replaceWith(ta);
    ta.focus();
  };
  view.addEventListener("click", (e) => { if (!e.target.closest("a")) begin(); });
  view.addEventListener("keydown", (e) => { if (e.key === "Enter" && e.target === view) { e.preventDefault(); begin(); } });
  fill(o.orig);
  o.syncs.push((d) => { if (!o.editing.has(name)) fill(d); });
  return el("section", { class: "sec", "aria-label": title }, el("h2", {}, title, m), wrap, opts && opts.after ? opts.after : null);
}

function acSection() {
  const o = state.open;
  const m = mark_();
  const rows = el("div", { class: "rows" });
  const fill = (d) => rows.replaceChildren(...d.acceptance_criteria.map((a) => el("div", { class: "ac" },
    el("input", { type: "checkbox", checked: a.checked, id: `ac${a.index}`, onchange: (e) => saveField({ [e.target.checked ? "check_ac" : "uncheck_ac"]: [a.index] }, m) }),
    el("label", { for: `ac${a.index}` }, `#${a.index} ${a.text}`),
    el("button", { type: "button", class: "rm", title: "Remove this criterion", "aria-label": `Remove criterion ${a.index}`, onclick: () => saveField({ remove_ac: [a.index] }, m) }, "×"))));
  fill(o.orig);
  o.syncs.push((d) => { if (!rows.contains(document.activeElement)) fill(d); });
  const add = el("input", { type: "text", placeholder: "Add an acceptance criterion", "aria-label": "Add an acceptance criterion" });
  const go = () => { const v = add.value.trim(); if (!v) return; add.value = ""; saveField({ add_ac: [v] }, m); };
  add.addEventListener("keydown", (e) => { if (e.key === "Enter") { e.preventDefault(); go(); } });
  return el("section", { class: "sec", "aria-label": "Acceptance criteria" }, el("h2", {}, "Acceptance criteria", m), rows,
    el("div", { class: "add" }, add, el("button", { type: "button", onclick: go }, "Add")));
}

function appendNote() {
  const m = mark_();
  const input = el("input", { type: "text", placeholder: "Append to the notes (keeps what is there)", "aria-label": "Append to notes" });
  const go = () => { const v = input.value; if (!v.trim()) return; input.value = ""; saveField({ append_notes: [v] }, m); };
  input.addEventListener("keydown", (e) => { if (e.key === "Enter") { e.preventDefault(); go(); } });
  return el("div", { class: "add" }, input, el("button", { type: "button", onclick: go }, "Append"), m);
}

function ticketBody(t, statuses) {
  const o = state.open;
  const title = lineField("Title", t.title, (d) => d.title, (v) => (v.trim() && v.trim() !== o.orig.title ? { title: v } : null));
  title.input.classList.add("title");
  o.titleInput = title.input;
  o.syncs.push((d) => { if (document.activeElement !== title.input) title.input.value = d.title; });
  const sm = mark_();
  const status = el("select", { "aria-label": "Status", onchange: (e) => saveField({ status: e.target.value }, sm) }, statusOptions(statuses, t.status));
  o.syncs.push((d) => { if (document.activeElement !== status) status.value = statuses.find((s) => s.toLowerCase() === (d.status || "").toLowerCase()) || status.value; });
  const priority = el("select", { "aria-label": "Priority", onchange: (e) => saveField({ priority: e.target.value }, pm) },
    ["", "high", "medium", "low"].map((p) => el("option", { value: p, selected: p === (t.priority || "").toLowerCase() }, p || "none")));
  o.syncs.push((d) => { if (document.activeElement !== priority) priority.value = (d.priority || "").toLowerCase(); });
  const pm = mark_();
  const row = (name, f) => [el("span", { class: "k" }, name), el("div", {}, f.input, f.m)];
  const text_ = (name, key, build, edit) => {
    const f = lineField(name, build(t), build, edit);
    o.syncs.push((d) => { if (document.activeElement !== f.input) f.input.value = build(d); });
    return row(name, f);
  };
  const lists = (key) => (v) => { const x = list(v); return same(x, o.orig[key]) ? null : { [key]: x }; };
  const facts = el("div", { class: "facts" },
    el("span", { class: "k" }, "Status"), el("div", {}, status, sm),
    el("span", { class: "k" }, "Priority"), el("div", {}, priority, pm),
    text_("Milestone", "milestone", (d) => text(d.milestone), (v) => (v.trim() === text(o.orig.milestone).trim() ? null : { milestone: v })),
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
  const source = el("details", { class: "source" }, el("summary", {}, `File: ${it.path}`), el("pre", {}, it.content));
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
  const title = el("input", { type: "text", name: "title", "aria-label": "Title", placeholder: "Title" });
  o.titleInput = title;
  const status = el("select", { name: "status", "aria-label": "Status" }, statusOptions(statuses, t.status));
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
    const r = await api("POST", `/api/tickets/${enc(o.system)}`, { title: title.value, status: status.value });
    if (!r.ok) { err.textContent = r.data ? r.data.error : "creating failed"; return; }
    await refresh();
    await openTicket(r.data.system, r.data.id);
  };
  title.addEventListener("keydown", (e) => { if (e.key === "Enter") create(); });
  return el("div", { class: "new" }, system, el("label", {}, "Title", title), el("label", {}, "Status", status), err,
    el("div", { class: "add" }, el("button", { type: "button", class: "primary", onclick: create }, "Create"),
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
  // Mid-edit, the typed text and the version it was based on stay; saving then shows both (WEB-005).
  const a = document.activeElement;
  const typing = o.editing.size || (a && $("panel").contains(a) && /^(INPUT|TEXTAREA)$/.test(a.tagName) && a.type !== "checkbox");
  if (typing) {
    if (!o.notice.querySelector(".changed")) o.notice.append(el("div", { class: "notice changed" }, "This ticket changed on disk. Your edit is kept; saving will show both versions."));
    return;
  }
  await o.queue;
  if (state.open === o && r.data.version !== o.version) sync(r.data);
}

// CLI-007: archiving moves the file to backlog/archive/tasks; nothing is deleted.
async function archive(on) {
  const t = state.open.orig;
  const r = await api("POST", `/api/tickets/${enc(t.system)}/${enc(t.id)}/${on ? "archive" : "unarchive"}`, {});
  if (!r.ok) return say(r.data ? r.data.error : "archiving failed");
  closePanel();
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

// ---- settings (WEB-009) ----

// The section order web-ux.md fixes; the web test checks it.
const SECTIONS = ["Statuses", "Labels", "Milestones", "Systems", "Relation types"];
const settings = { system: "", data: null, dirty: new Set(), els: {} };

async function loadSettings() {
  const system = settings.system || state.selected[0];
  const r = await api("GET", "/api/config?system=" + enc(system));
  if (state.view !== "settings") return;
  if (!r.ok) return say(r.data ? r.data.error : "cannot load the settings");
  settings.data = r.data;
  settings.system = r.data.system;
  renderSettings();
}

// Sections with unsaved edits keep them; the others show what is on disk.
function renderSettings() {
  const d = settings.data;
  const build = {
    Statuses: () => listSection("Statuses", "status", d.backlog.statuses, statusRow, () => "", (rows) => {
      const def = rows.find((r) => r.querySelector("[type=radio]").checked) || rows[0];
      return backlogBody({ statuses: rows.map((r) => val(r, "name")), default_status: def ? val(def, "name") : "" });
    }, "backlog"),
    Labels: () => listSection("Labels", "label", d.backlog.labels, labelRow, () => "",
      (rows) => backlogBody({ labels: rows.map((r) => val(r, "name")) }), "backlog"),
    Milestones: () => listSection("Milestones", "milestone", d.milestones.list, milestoneRow, () => ({ id: null, title: "" }),
      (rows) => ({ version: settings.data.milestones.version, list: rows.map((r) => ({ id: r.dataset.id || null, title: val(r, "title") })) }), "milestones"),
    Systems: () => listSection("Systems", "system", d.devkit.systems, systemRow, () => ({ name: "", path: "", tag: null, tests: [], isNew: true }),
      (rows) => devkitBody({ systems: rows.map((r) => ({ name: val(r, "name"), path: val(r, "path"), tag: val(r, "tag") || null, tests: list(val(r, "tests")) })) }), "devkit"),
    "Relation types": () => listSection("Relation types", "relation type", d.devkit.relations, relationRow,
      () => ({ name: "", reverse: "", from: ["any"], to: ["any"], isNew: true }),
      (rows) => devkitBody({ relations: rows.map((r) => ({ name: val(r, "name"), reverse: val(r, "reverse"), from: list(val(r, "from")), to: list(val(r, "to")) })) }), "devkit"),
  };
  for (const name of SECTIONS) if (!settings.dirty.has(name)) settings.els[name] = build[name]();
  const many = state.systems.length > 1;
  const pick = many ? el("label", {}, "System ", el("select", { onchange: (e) => {
    if (settings.dirty.size && !confirm("Discard the unsaved changes?")) { e.target.value = settings.system; return; }
    settings.dirty.clear();
    settings.system = e.target.value;
    loadSettings();
  } }, state.systems.map((s) => el("option", { value: s, selected: s === settings.system }, s)))) : null;
  paint(el("div", { class: "page settings" },
    el("nav", { class: "subnav", "aria-label": "Sections" }, SECTIONS.map((n) => el("a", { href: "#/settings",
      onclick: (e) => { e.preventDefault(); settings.els[n].scrollIntoView({ block: "start" }); } }, n))),
    el("h1", {}, many ? "System settings" : "Settings"),
    el("p", { class: "muted" }, "Saved to the system's backlog/config.yml and milestone files."), pick,
    SECTIONS.slice(0, 3).map((n) => settings.els[n]),
    el("h1", {}, "Repository settings"), el("p", { class: "muted" }, "Saved to devkit.toml."),
    SECTIONS.slice(3).map((n) => settings.els[n])));
}

// A save sends the section's values with the saved values of the other sections sharing its file.
function backlogBody(part) {
  const b = settings.data.backlog;
  return { version: b.version, statuses: b.statuses, default_status: b.default_status, labels: b.labels, ...part };
}
function devkitBody(part) {
  const b = settings.data.devkit;
  return { version: b.version, systems: b.systems, relations: b.relations, ...part };
}

const val = (row, field) => { const f = row.querySelector(`[data-field="${field}"]`); return f ? f.value.trim() : ""; };
const changed = (node) => node.dispatchEvent(new Event("input", { bubbles: true }));
const input = (field, value, attrs) => el("input", { type: "text", "data-field": field, value: value ?? "", "aria-label": field, ...attrs });
const rowButton = (text, act) => el("button", { type: "button", onclick: (e) => {
  const row = e.target.closest(".srow"), sec = row.closest("section");
  act(row);
  changed(sec);
} }, text);
const remove = (text) => rowButton(text || "Remove", (row) => row.remove());
const moveRow = (text, up) => rowButton(text, (row) => {
  const other = up ? row.previousElementSibling : row.nextElementSibling;
  if (other) up ? other.before(row) : other.after(row);
});

function statusRow(s) {
  const d = settings.data.backlog;
  return el("div", { class: "srow" }, input("name", s),
    el("label", { class: "inline" }, el("input", { type: "radio", name: "default-status", checked: s.toLowerCase() === d.default_status.toLowerCase() }), " Default"),
    moveRow("Move up", true), moveRow("Move down", false), remove());
}
const labelRow = (l) => el("div", { class: "srow" }, input("name", l), remove());
const milestoneRow = (m) => el("div", { class: "srow", "data-id": m.id || "" },
  el("span", { class: "id" }, m.id || "new"), input("title", m.title), remove(m.id ? "Archive" : "Remove"));
const systemRow = (s) => el("div", { class: "srow" },
  input("name", s.name, { placeholder: "name", readonly: !s.isNew, title: s.isNew ? null : "An existing system's name is fixed." }),
  input("path", s.path, { placeholder: "path" }), input("tag", s.tag, { placeholder: "tag pattern, e.g. v{version}" }),
  input("tests", s.tests.join(", "), { placeholder: "test patterns" }), remove());

function relationRow(t) {
  const builtin = settings.data.devkit.builtins.find((b) => b.name === t.name);
  const fields = (r) => [r.name, r.reverse, r.from.join(", "), r.to.join(", ")];
  const row = el("div", { class: "srow" },
    input("name", t.name, { placeholder: "name", readonly: !!builtin }), input("reverse", t.reverse, { placeholder: "reverse name" }),
    input("from", t.from.join(", "), { placeholder: "from kinds" }), input("to", t.to.join(", "), { placeholder: "to kinds" }),
    builtin ? el("span", { class: "tag" }, "built-in") : null,
    !builtin ? remove() : same(t, builtin) ? null : rowButton("Reset", (r) => {
      ["name", "reverse", "from", "to"].forEach((f, i) => { r.querySelector(`[data-field="${f}"]`).value = fields(builtin)[i]; });
    }));
  return row;
}

function listSection(title, noun, items, makeRow, blank, collect, file) {
  const rows = el("div", { class: "rows" }, items.map(makeRow));
  const error = el("div", { class: "error", role: "alert" });
  const head = el("h2", {}, title);
  const save = el("button", { type: "button", class: "primary", disabled: true, onclick: async () => {
    const r = await api("PUT", `/api/config/${file === "devkit" ? "devkit" : enc(settings.system) + "/" + file}?system=${enc(settings.system)}`,
      collect([...rows.children]));
    if (r.status === 409) {
      return error.replaceChildren(r.data.error, " ", el("button", { type: "button", onclick: () => { settings.dirty.delete(title); loadSettings(); } }, "Reload"));
    }
    if (!r.ok) return error.replaceChildren(r.data ? r.data.error : "saving failed");
    settings.dirty.delete(title);
    settings.data = r.data;
    renderSettings();
    say(`${title} saved.`, true);
  } }, "Save");
  const revert = el("button", { type: "button", disabled: true, onclick: () => { settings.dirty.delete(title); renderSettings(); } }, "Revert");
  return el("section", { class: "settings-section", "aria-label": title, oninput: () => {
    settings.dirty.add(title);
    save.disabled = revert.disabled = false;
    head.classList.add("dirty");
  } }, head, rows,
  el("button", { type: "button", onclick: (e) => { rows.append(makeRow(blank())); changed(e.target); } }, `Add ${noun}`),
  el("div", { class: "row" }, save, revert), error);
}

// ---- changes on disk ----

async function watch() {
  for (;;) {
    try {
      const r = await api("GET", "/api/changes?since=" + enc(state.stamp), undefined, true);
      if (r.ok && r.data.stamp !== state.stamp) {
        const first = !state.stamp;
        state.stamp = r.data.stamp;
        if (!first) { await refresh(); await loadFacets(); await checkOpen(); }
      }
    } catch { await new Promise((ok) => setTimeout(ok, 2000)); }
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
// Theme: System, Light or Dark, kept per browser (the page head applies it before painting).
const THEMES = [["system", "System"], ["light", "Light"], ["dark", "Dark"]];
function showTheme() {
  const t = remember("devkit.theme") || "system";
  document.documentElement.dataset.theme = t === "system" ? "" : t;
  if (t === "system") document.documentElement.removeAttribute("data-theme");
  $("theme").querySelector(".lbl").textContent = "Theme: " + THEMES.find(([k]) => k === t)[1];
}
$("theme").addEventListener("click", () => {
  const t = remember("devkit.theme") || "system";
  remember("devkit.theme", THEMES[(THEMES.findIndex(([k]) => k === t) + 1) % THEMES.length][0]);
  showTheme();
});
showTheme();
$("new").addEventListener("click", newTicket);
$("clear").addEventListener("click", clearFilters);
Q.addEventListener("input", () => { clearTimeout(typing); typing = setTimeout(searchNow, 200); });
Q.addEventListener("keydown", (e) => { if (e.key === "Enter") searchNow(); });
K.addEventListener("change", searchNow);
// The rail collapses to icons; the choice is kept per browser.
const collapse = (on) => {
  document.body.classList.toggle("collapsed", on);
  $("collapse").textContent = on ? "»" : "«";
  remember("devkit.collapsed", on ? "1" : "");
};
collapse(remember("devkit.collapsed") === "1");
$("collapse").addEventListener("click", () => collapse(!document.body.classList.contains("collapsed")));
// Leaving the settings with unsaved changes asks first.
let here = location.hash;
window.addEventListener("hashchange", () => {
  if (state.view === "settings" && settings.dirty.size && !confirm("Discard the unsaved settings?")) {
    history.replaceState(null, "", here);
    return;
  }
  if (state.view === "settings") settings.dirty.clear();
  here = location.hash;
  leave();
  route();
});
window.addEventListener("beforeunload", (e) => { if (settings.dirty.size) e.preventDefault(); });
// Esc closes the reader; the menus close on a click elsewhere.
document.addEventListener("mousedown", (e) => {
  if (!$("systems").contains(e.target)) $("systems").open = false;
  for (const m of document.querySelectorAll(".view-menu[open]")) if (!m.contains(e.target)) m.open = false;
  for (const m of document.querySelectorAll(".more .menu:not([hidden])")) if (!m.parentElement.contains(e.target)) m.hidden = true;
});
document.addEventListener("keydown", (e) => { if (e.key === "Escape" && !$("panel").hidden && !palette.open) closePanel(); });
start();
