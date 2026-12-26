// devkit web UI (docs/design/web-ux.md). Plain DOM; all file logic is on the server.
"use strict";

const state = {
  systems: [], home: "", selected: [], boards: {}, stamp: "", open: null,
  filter: {}, view: "board",
};
const FILTERS = [["status", "Status"], ["label", "Label"], ["milestone", "Milestone"],
  ["assignee", "Assignee"], ["priority", "Priority"], ["release", "Release"]];
const KINDS = { ticket: "Ticket", requirement: "Requirement", adr: "ADR", design: "Design",
  test: "Test", commit: "Commit", draft: "Draft", milestone: "Milestone" };
const $ = (id) => document.getElementById(id);
const enc = encodeURIComponent;

// The search page's own box and kind (the header's search is the palette).
const Q = el("input",
  { type: "search", id: "q", placeholder: "Search tickets, requirements, ADRs, design",
  "aria-label": "Search" });
const K = el("select", { id: "kind", "aria-label": "Kind" },
  [["", "Any kind"], ["ticket", "Tickets"], ["requirement", "Requirements"], ["adr", "ADRs"],
    ["design", "Design docs"]]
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
  const focusId = keep && a && view.contains(a) && a.classList.contains("card") ?
    a.dataset.id : null;
  view.replaceChildren(...nodes);
  if (!keep) return void (view.scrollTop = 0);
  view.scrollTop = top;
  view.querySelectorAll(".board").forEach((b, i) => { b.scrollLeft = lefts[i] || 0; });
  view.querySelectorAll(".column").forEach((c, i) => { c.scrollTop = cols[i] || 0; });
  if (focusId) view.querySelector(`.card[data-id="${CSS.escape(focusId)}"]`)?.focus({
    preventScroll: true });
}

function el(tag, attrs, ...children) {
  const e = document.createElement(tag);
  for (const [k, v] of Object.entries(attrs || {})) {
    if (k.startsWith("on")) e.addEventListener(k.slice(2), v);
    else if (v === true) e.setAttribute(k, "");
    else if (v !== false && v != null) e.setAttribute(k, v);
  }
  for (const c of children.flat(Infinity)) if (c != null) e.append(c);
    // nested lists of nodes at any depth
  return e;
}

function remember(key, value) {
  try { if (value === undefined) return localStorage.getItem(key); localStorage.setItem(key, value);
    } catch { return null; }
}

// WEB-017: the busy bar shows once a request has been outstanding for 300 ms; waiting for changes
// does not count.
let inflight = 0, busyTimer = null;
function busy(delta) {
  inflight += delta;
  if (inflight > 0) busyTimer ??= setTimeout(() => { $("busy").hidden = false; }, 300);
  else { clearTimeout(busyTimer); busyTimer = null; $("busy").hidden = true; }
}

async function api(method, path, body, quiet) {
  const opts = { method, headers: {} };
  if (body !== undefined) { opts.headers["Content-Type"] = "application/json";
    opts.body = JSON.stringify(body); }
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
  t.prepend(el("button", { type: "button", "aria-label": "Dismiss", onclick: () => t.remove() },
    "×"));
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
const itemHref = (o) => `#/item/${enc(o.system || "-")}/${enc(o.kind)}/${enc(o.id)}` +
  (o.file ? `?file=${enc(o.file)}&line=${o.line}` : ""); // one of several sharing the ID

function filterQuery() {
  const q = new URLSearchParams();
  for (const [k] of FILTERS) if (state.filter[k]) q.set(k, state.filter[k]);
  return q;
}

