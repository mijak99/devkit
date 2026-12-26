// ---- item pages ----

// WEB-008: grouped by the relation's name as seen from this item, in the server's order (outgoing
// first).
function relationsEl(it) {
  const groups = new Map();
  for (const rel of it.relations) (groups.get(rel.name) ||
    groups.set(rel.name, []).get(rel.name)).push(rel.other);
  return el("section", { class: "relations", "aria-label": "Relations" }, el("h2", {}, "Relations"),
    relationGraph(it.graph),
    groups.size ? [...groups].map(([name, others]) =>
      el("div", { class: "group" }, el("h3", {}, name),
      el("ul", {}, others.map((o) => el("li", {}, o.missing
        ? el("span", { class: "missing" }, `${o.missing} (not found)`)
        : el("a", { href: itemHref(o) }, kindTag(o.kind), " ",
          el("span", { class: "id" }, label(o.system, o.id)), " ", o.title))))))
      : el("p", { class: "muted" }, "No relations."));
}

async function loadItem() {
  const [system, kind, id] = state.item;
  // One of several items sharing an ID, as a finding names it.
  const which = state.query.get("file") ? "?" + new URLSearchParams({
    file: state.query.get("file"), line: state.query.get("line") || "" }) : "";
  if (kind === "ticket" && !which) { // a ticket's page is the reader at full width
    document.body.dataset.reader = "full";
    paint();
    return openTicket(system, id, true);
  }
  const r = await api("GET", `/api/items/${enc(system)}/${enc(kind)}/${enc(id)}${which}`);
  if (state.view !== "item") return;
  hidePanel();
  if (!r.ok) { paint(); return say(r.data ? r.data.error : "cannot open the item"); }
  const it = r.data;
  remember("devkit.recent",
    JSON.stringify(recentWith({ system: it.system, kind: it.kind, id: it.id, title: it.title })));
  const facts = [
    it.path ? `${it.path}${it.line > 1 ? ":" + it.line : ""}` : null,
    it.status, it.req_status,
  ].filter(Boolean).join(" · ");
  paint(el("article", { class: "page item" },
    el("header", {}, el("div", {}, kindTag(it.kind), " ",
      el("span", { class: "id" }, label(it.system, it.id))),
      el("h1", {}, it.title), el("div", { class: "muted" }, facts),
      ["ticket", "requirement", "adr"].includes(it.kind) ? el("button", { type: "button",
        onclick: () => renumber(it.path, it.id, it.line) }, "Renumber…") : null),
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
  mermaidQueue ||= new Promise((ok, fail) =>
    document.head.append(el("script", { src: "/mermaid.js", onload: ok, onerror: fail })));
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
    n.nodeValue = v.replace(/&#([0-9]+);/g, (m, c) =>
      (Number(c) <= 0x10ffff ? String.fromCodePoint(Number(c)) : m));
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
        el("img", { class: "t-light", src: light, alt: text }),
          el("img", { class: "t-dark", src: dark, alt: text })));
    } catch (e) {
      code.parentElement.after(el("p", { class: "diagram-error" }, String((e && e.message) || e)));
    }
  }
}

let drawn = 0;
async function svgOf(text, theme) {
  mermaid.initialize({ startOnLoad: false, securityLevel: "strict", theme, htmlLabels: false,
    flowchart: { htmlLabels: false }, suppressErrorRendering: true });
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
  return "data:image/svg+xml;charset=utf-8," + encodeURIComponent(
    new XMLSerializer().serializeToString(root));
}

