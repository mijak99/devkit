// ---- search ----

const searchResults = el("div", {});
const searchPage = el("div", { class: "page" }, el("div", { class: "searchbar" }, Q, K),
  searchResults);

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
    : total > results.length ?
      `Showing ${results.length} of ${total} results.` :
      `${total} result${total === 1 ? "" : "s"}.`;
  searchResults.replaceChildren(el("p", { class: "muted" }, head), resultList(results, words));
  if ($("view").firstElementChild !== searchPage) { hidePanel(); paint(searchPage); }
}

function resultList(results, words) {
  return el("ul", { class: "results" }, results.map((h) => el("li", {},
    el("a", { href: itemHref(h) }, kindTag(h.kind), " ",
      el("span", { class: "id" }, label(h.system, h.id)), " ", mark(h.title, words),
      h.kind === "ticket" && h.location !== "active" ?
        el("span", { class: "tag" }, h.location) : null),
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
  pr.replaceChildren(...(items.length ?
    items.map((h, i) => el("li", { role: "option", "aria-selected": String(i === pSel) },
    el("a", { href: itemHref(h), onclick: () => palette.close() }, kindTag(h.kind), " ",
      el("span", { class: "id" }, label(h.system, h.id)), " ", mark(h.title, words),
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
  [...pr.children].forEach((li, i) =>
    { li.setAttribute("aria-selected", String(i === pSel));
    if (i === pSel) li.scrollIntoView({ block: "nearest" }); });
}

pq.addEventListener("input", () => { clearTimeout(pTimer); pTimer = setTimeout(runPalette, 150); });
pq.addEventListener("keydown", (e) => {
  if (e.key === "ArrowDown") { e.preventDefault(); movePalette(1); }
  if (e.key === "ArrowUp") { e.preventDefault(); movePalette(-1); }
  if (e.key === "Enter" && pItems[pSel]) { e.preventDefault();
    location.hash = itemHref(pItems[pSel]); palette.close(); }
});
palette.addEventListener("click", (e) => { if (e.target === palette) palette.close(); });
$("open-palette").addEventListener("click", openPalette);
document.addEventListener("keydown", (e) => {
  const field = e.target.closest && e.target.closest("input, textarea, select, [contenteditable]");
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") { e.preventDefault(); openPalette();
    }
  else if (e.key === "/" && !field && !palette.open) { e.preventDefault(); openPalette(); }
});

// `text` with each of `words` wrapped in <mark>, as DOM nodes (never HTML).
function mark(text, words) {
  // The search also takes an ID without its dash: web006 finds web-006 (CLI-009).
  words = words.flatMap((w) => (/^\p{L}+\d+$/u.test(w) ? [w, w.replace(/(\d+)$/, "-$1")] : [w]));
  const out = [], low = text.toLowerCase();
  let i = 0;
  while (words.length) {
    let at = -1, len = 0;
    for (const w of words) { const j = low.indexOf(w, i);
      if (j >= 0 && (at < 0 || j < at)) { at = j; len = w.length; } }
    if (at < 0) break;
    out.push(text.slice(i, at), el("mark", {}, text.slice(at, at + len)));
    i = at + len;
  }
  out.push(text.slice(i));
  return out;
}

