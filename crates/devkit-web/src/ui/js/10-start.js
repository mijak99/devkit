// ---- changes on disk ----

async function watch() {
  for (;;) {
    try {
      const r = await api("GET", "/api/changes?since=" + enc(state.stamp), undefined, true);
      if (r.ok && r.data.stamp !== state.stamp) {
        const first = !state.stamp;
        state.stamp = r.data.stamp;
        await state.writing; // a renumbering changes the address of the page shown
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
  try { state.filter = JSON.parse(remember("devkit.filter") || "{}") || {}; } catch {
    state.filter = {}; }
  renderSystems();
  await loadFacets();
  await route();
  watch();
}

for (const [id, key] of [["show-completed", "devkit.completed"],
  ["show-archived", "devkit.archived"]]) {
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
$("collapse").addEventListener("click", () =>
  collapse(!document.body.classList.contains("collapsed")));
// Leaving the settings with unsaved changes asks first.
let here = location.hash;
window.addEventListener("hashchange", () => {
  if (state.view === "settings" && settings.dirty.size &&
    !confirm("Discard the unsaved settings?")) {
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
  for (const m of document.querySelectorAll(".view-menu[open]")) if (!m.contains(e.target)) m.open =
    false;
  for (const m of document.querySelectorAll(".more .menu:not([hidden])")) if (
    !m.parentElement.contains(e.target)) m.hidden = true;
});
document.addEventListener("keydown", (e) =>
  { if (e.key === "Escape" && !$("panel").hidden && !palette.open) closePanel(); });
start();
