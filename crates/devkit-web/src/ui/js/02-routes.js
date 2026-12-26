// ---- routes ----

const VIEW_TITLES = { board: "Board", planning: "Planning", release: "Releases", search: "Search",
  settings: "Settings", item: "Item", check: "Check" };

function route() {
  releaseDraft = null; // typed text lasts over refreshes, not over opening another address
  planDraft = null;
  for (const k of Object.keys(milestoneDraft)) delete milestoneDraft[k];
  for (const k of Object.keys(newReleaseDrafts)) delete newReleaseDrafts[k];
  const hash = location.hash.slice(1) || "/board";
  const [path, query] = hash.split("?");
  const parts = path.split("/").filter(Boolean).map(decodeURIComponent);
  state.view = ["item", "search", "settings", "planning", "release", "check"].includes(parts[0]) ?
    parts[0] : "board";
  document.body.dataset.view = state.view;
  document.body.dataset.reader = "";
  $("view-title").textContent = VIEW_TITLES[state.view];
  for (const v of ["board", "planning", "release", "search", "check",
    "settings"]) $("nav-" + v).classList.toggle("current", state.view === v);
  state.query = new URLSearchParams(query || "");
  if (state.view === "search") {
    if (document.activeElement !== Q) Q.value = state.query.get("q") || "";
    K.value = state.query.get("kind") || "";
  }
  state.item = ["item", "release", "check"].includes(state.view) ? parts.slice(1) : null;
  return refresh();
}

async function refresh() {
  say("");
  if (state.view === "board") return loadBoard();
  if (state.view === "planning") return loadPlanning();
  if (state.view === "release") return loadRelease();
  if (state.view === "search") return loadSearch();
  if (state.view === "check") return loadCheck();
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
  if (state.view === "search") { history.replaceState(null, "", hash); route();
    } else location.hash = hash;
}

// ---- systems and filters ----

function renderSystems() {
  $("nav-release").href = `#/release/${enc(state.selected[0])}`;
  const many = state.systems.length > 1;
  $("systems").hidden = !many;
  if (!many) return;
  const all = state.selected.length === state.systems.length;
  $("systems-label").textContent = "Systems: " + (all ? "all" : state.selected.join(", "));
  const box = (value, checked, onchange, text) =>
    el("label", {}, el("input", { type: "checkbox", value, checked, onchange }), " ", text);
  $("systems-list").replaceChildren(
    box("", all, (e) => pickSystems(e.target.checked ? state.systems : [state.home]), "All"),
    ...state.systems.map((s) => box(s, state.selected.includes(s), (e) => {
      const next = e.target.checked ?
        [...state.selected, s] : state.selected.filter((x) => x !== s);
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
    if (state.filter[k] &&
      !values.some((v) =>
      v.toLowerCase() === state.filter[k].toLowerCase())) values.push(state.filter[k]);
    const select = el("select", { "data-filter": k, "aria-label": name, onchange: setFilter },
      el("option", { value: "" }, name),
        values.map((v) => el("option", { value: v, selected: v === state.filter[k] }, v)));
    return el("span", { class: `chip${state.filter[k] ? " set" : ""}` }, select,
      el("button", { type: "button", "aria-label": `Clear ${name}`, onclick: () =>
        { select.value = ""; select.dispatchEvent(new Event("change")); } }, "×"));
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
  for (const s of document.querySelectorAll("[data-filter]")) { s.value = "";
    s.closest(".chip").classList.remove("set"); }
  $("clear").hidden = true;
  refresh();
}

