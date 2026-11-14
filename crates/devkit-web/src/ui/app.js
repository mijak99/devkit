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
  for (const c of children.flat(Infinity)) if (c != null) e.append(c); // nested lists of nodes at any depth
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
  state.view = ["item", "search", "settings", "planning", "release"].includes(parts[0]) ? parts[0] : "board";
  document.body.dataset.view = state.view;
  const nav = state.view === "release" ? "planning" : state.view;
  for (const v of ["board", "planning", "search", "settings"]) $("nav-" + v).classList.toggle("current", nav === v);
  state.query = new URLSearchParams(query || "");
  if (state.view === "search") {
    const p = new URLSearchParams(query || "");
    if (document.activeElement !== $("q")) $("q").value = p.get("q") || "";
    $("kind").value = p.get("kind") || "";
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

function card(t, withStatus) {
  const meta = [
    withStatus === true && t.status ? el("span", { class: "tag" }, t.status) : null,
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
  $("view").replaceChildren(
    el("p", { class: "muted lead" }, "Milestones are added, renamed and archived in ", el("a", { href: "#/settings" }, "Settings"),
      ". ", el("a", { href: `#/release/${enc(state.selected[0])}` }, "Releases")),
    ...plans.map((p) => {
      const columns = el("div", { class: "board" }, p.columns.map((c) => milestoneEl(p.system, c)));
      return many ? el("section", { class: "lane", "aria-label": p.system }, el("h2", {}, p.system), columns) : columns;
    }));
}

// Columns come in the order the server gives: no milestone, active milestones by ID, then unknown values.
function milestoneEl(system, c) {
  const head = c.id
    ? [el("h2", {}, `${c.id} · ${c.title} (${c.tickets.length})`),
      el("div", { class: "progress" }, `${c.done} of ${c.total} done`, el("progress", { max: c.total || 1, value: c.done })),
      el("a", { href: `#/release/${enc(system)}/${enc(c.title)}?milestone=${enc(c.id)}` }, "Release view")]
    : el("h2", {}, `${c.title} (${c.tickets.length})`);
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
  const [system, version] = state.item;
  const milestone = state.query.get("milestone") || "";
  const [f, rel] = await Promise.all([
    api("GET", `/api/release/${enc(system)}`),
    version ? api("GET", `/api/release/${enc(system)}/${enc(version)}?milestone=${enc(milestone)}`) : null]);
  if (state.view !== "release") return;
  if (!f.ok) { $("view").replaceChildren(); return say(f.data ? f.data.error : "cannot load the release"); }
  const out = [el("h1", {}, version ? `${system} ${version}` : `${system} releases`), releaseForm(f.data, version, milestone)];
  if (rel && !rel.ok) say(rel.data ? rel.data.error : "cannot load the release");
  if (rel && rel.ok) out.push(...releaseBody(rel.data));
  $("view").replaceChildren(el("div", { class: "page release" }, out));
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
    relationGraph(it.graph),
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
        const d = el("div", { class: theme });
        d.innerHTML = await svgOf(g.source, theme); // sanitized by mermaid's strict level
        box.append(d);
      }
    } catch (e) {
      box.replaceChildren(el("p", { class: "diagram-error" }, String((e && e.message) || e)));
    }
  });
  return [box, g.omitted ? el("p", { class: "muted" }, `${g.omitted} more in Relations`) : null];
}

async function drawAll(blocks) {
  for (const code of blocks) {
    const text = code.textContent;
    try {
      const light = await diagram(text, "default"), dark = await diagram(text, "dark");
      code.parentElement.replaceWith(el("picture", { class: "diagram" },
        el("source", { media: "(prefers-color-scheme: dark)", srcset: dark }),
        el("img", { src: light, alt: text })));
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
  $("view").replaceChildren(el("div", { class: "page settings" },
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
// Leaving the settings with unsaved changes asks first.
let here = location.hash;
window.addEventListener("hashchange", () => {
  if (state.view === "settings" && settings.dirty.size && !confirm("Discard the unsaved settings?")) {
    history.replaceState(null, "", here);
    return;
  }
  if (state.view === "settings") settings.dirty.clear();
  here = location.hash;
  if (closePanel()) route();
});
window.addEventListener("beforeunload", (e) => { if (settings.dirty.size) e.preventDefault(); });
// Clicking outside the panel or pressing Esc closes it (asking first when there are unsaved changes).
document.addEventListener("mousedown", (e) => {
  if (!$("panel").hidden && !$("panel").contains(e.target) && !e.target.closest(".card, #new, [data-opens-panel]")) closePanel();
  if (!$("systems").contains(e.target)) $("systems").open = false;
});
document.addEventListener("keydown", (e) => { if (e.key === "Escape" && !$("panel").hidden) closePanel(); });
start();
