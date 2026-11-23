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
    Statuses: () => listSection("Statuses", "status", d.backlog.statuses, statusRow, () => "",
      (rows) => {
      const def = rows.find((r) => r.querySelector("[type=radio]").checked) || rows[0];
      return backlogBody({ statuses: rows.map((r) => val(r, "name")), default_status: def ?
        val(def, "name") : "" });
    }, "backlog"),
    Labels: () => listSection("Labels", "label", d.backlog.labels, labelRow, () => "",
      (rows) => backlogBody({ labels: rows.map((r) => val(r, "name")) }), "backlog"),
    Milestones: () => listSection("Milestones", "milestone", d.milestones.list, milestoneRow, () =>
      ({ id: null, title: "" }),
      (rows) => ({ version: settings.data.milestones.version,
        list: rows.map((r) => ({ id: r.dataset.id || null, title: val(r, "title") })) }),
        "milestones"),
    Systems: () => listSection("Systems", "system", d.devkit.systems, systemRow, () =>
      ({ name: "", path: "", tag: null, tests: [], isNew: true }),
      (rows) => devkitBody({
        systems: rows.map((r) =>
        ({ name: val(r, "name"), path: val(r, "path"), tag: val(r, "tag") || null,
        tests: list(val(r, "tests")) })) }), "devkit"),
    "Relation types": () =>
      listSection("Relation types", "relation type", d.devkit.relations, relationRow,
      () => ({ name: "", reverse: "", from: ["any"], to: ["any"], isNew: true }),
      (rows) => devkitBody({
        relations: rows.map((r) =>
        ({ name: val(r, "name"), reverse: val(r, "reverse"), from: list(val(r, "from")),
        to: list(val(r, "to")) })) }), "devkit"),
  };
  for (const name of SECTIONS) if (!settings.dirty.has(name)) settings.els[name] = build[name]();
  const many = state.systems.length > 1;
  const pick = many ? el("label", {}, "System ", el("select", { onchange: (e) => {
    if (settings.dirty.size && !confirm("Discard the unsaved changes?")) {
      e.target.value = settings.system; return; }
    settings.dirty.clear();
    settings.system = e.target.value;
    loadSettings();
  } }, state.systems.map((s) =>
    el("option", { value: s, selected: s === settings.system }, s)))) : null;
  paint(el("div", { class: "page settings" },
    el("nav", { class: "subnav", "aria-label": "Sections" },
      SECTIONS.map((n) => el("a", { href: "#/settings",
      onclick: (e) => { e.preventDefault(); settings.els[n].scrollIntoView({ block: "start" }); } },
        n))),
    el("h1", {}, many ? "System settings" : "Settings"),
    el("p", { class: "muted" }, "Saved to the system's backlog/config.yml and milestone files."),
      pick,
    SECTIONS.slice(0, 3).map((n) => settings.els[n]),
    el("h1", {}, "Repository settings"), el("p", { class: "muted" }, "Saved to devkit.toml."),
    SECTIONS.slice(3).map((n) => settings.els[n])));
}

// A save sends the section's values with the saved values of the other sections sharing its file.
function backlogBody(part) {
  const b = settings.data.backlog;
  return { version: b.version, statuses: b.statuses, default_status: b.default_status,
    labels: b.labels, ...part };
}
function devkitBody(part) {
  const b = settings.data.devkit;
  return { version: b.version, systems: b.systems, relations: b.relations, ...part };
}

const val = (row, field) =>
  { const f = row.querySelector(`[data-field="${field}"]`); return f ? f.value.trim() : ""; };
const changed = (node) => node.dispatchEvent(new Event("input", { bubbles: true }));
const input = (field, value, attrs) =>
  el("input", { type: "text", "data-field": field, value: value ?? "", "aria-label": field,
  ...attrs });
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
    el("label", { class: "inline" },
      el("input", { type: "radio", name: "default-status",
      checked: s.toLowerCase() === d.default_status.toLowerCase() }), " Default"),
    moveRow("Move up", true), moveRow("Move down", false), remove());
}
const labelRow = (l) => el("div", { class: "srow" }, input("name", l), remove());
const milestoneRow = (m) => el("div", { class: "srow", "data-id": m.id || "" },
  el("span", { class: "id" }, m.id || "new"), input("title", m.title),
    remove(m.id ? "Archive" : "Remove"));
const systemRow = (s) => el("div", { class: "srow" },
  input("name", s.name,
    { placeholder: "name", readonly: !s.isNew, title: s.isNew ?
    null : "An existing system's name is fixed." }),
  input("path", s.path, { placeholder: "path" }),
    input("tag", s.tag, { placeholder: "tag pattern, e.g. v{version}" }),
  input("tests", s.tests.join(", "), { placeholder: "test patterns" }), remove());

function relationRow(t) {
  const builtin = settings.data.devkit.builtins.find((b) => b.name === t.name);
  const fields = (r) => [r.name, r.reverse, r.from.join(", "), r.to.join(", ")];
  const row = el("div", { class: "srow" },
    input("name", t.name, { placeholder: "name", readonly: !!builtin }),
      input("reverse", t.reverse, { placeholder: "reverse name" }),
    input("from", t.from.join(", "), { placeholder: "from kinds" }),
      input("to", t.to.join(", "), { placeholder: "to kinds" }),
    builtin ? el("span", { class: "tag" }, "built-in") : null,
    !builtin ? remove() : same(t, builtin) ? null : rowButton("Reset", (r) => {
      ["name", "reverse", "from", "to"].forEach((f, i) =>
        { r.querySelector(`[data-field="${f}"]`).value = fields(builtin)[i]; });
    }));
  return row;
}

function listSection(title, noun, items, makeRow, blank, collect, file) {
  const rows = el("div", { class: "rows" }, items.map(makeRow));
  const error = el("div", { class: "error", role: "alert" });
  const head = el("h2", {}, title);
  const save = el("button",
    { type: "button", class: "primary", disabled: true, onclick: async () => {
    const r = await api("PUT",
      `/api/config/${file === "devkit" ? "devkit" : enc(settings.system) + "/" + file}?system=${enc(settings.system)}`,
      collect([...rows.children]));
    if (r.status === 409) {
      return error.replaceChildren(r.data.error, " ",
        el("button", { type: "button", onclick: () =>
        { settings.dirty.delete(title); loadSettings(); } }, "Reload"));
    }
    if (!r.ok) return error.replaceChildren(r.data ? r.data.error : "saving failed");
    settings.dirty.delete(title);
    settings.data = r.data;
    renderSettings();
    say(`${title} saved.`, true);
  } }, "Save");
  const revert = el("button",
    { type: "button", disabled: true, onclick: () =>
    { settings.dirty.delete(title); renderSettings(); } }, "Revert");
  return el("section", { class: "settings-section", "aria-label": title, oninput: () => {
    settings.dirty.add(title);
    save.disabled = revert.disabled = false;
    head.classList.add("dirty");
  } }, head, rows,
  el("button", { type: "button", onclick: (e) =>
    { rows.append(makeRow(blank())); changed(e.target); } }, `Add ${noun}`),
  el("div", { class: "row" }, save, revert), error);
}

