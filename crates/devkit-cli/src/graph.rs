//! `trace` and `matrix`: arguments and their plain text, markdown and JSON
//! output (TRACE-003).

use crate::SCHEMA;
use crate::common::{print_json, slash};
use clap::Args;
use devkit_core::{End, Item, Kind, Workspace};
use devkit_index::Dir;
use serde_json::{Value as Json, json};

#[derive(Args)]
pub struct Format {
    /// Plain text (the default).
    #[arg(long)]
    plain: bool,
    /// Markdown tables.
    #[arg(long, conflicts_with_all = ["plain", "json"])]
    markdown: bool,
    /// JSON as described by docs/schema/v1.json.
    #[arg(long, conflicts_with = "plain")]
    json: bool,
}

#[derive(Args)]
pub struct TraceArgs {
    /// `TASK-3`, `CLI-001`, `0006`, `system:ID`, or a design document's or
    /// test file's path.
    pub reference: String,
    /// How many relations to follow from the item.
    #[arg(long, default_value_t = 1)]
    depth: usize,
    #[command(flatten)]
    format: Format,
}

#[derive(Args)]
pub struct MatrixArgs {
    /// Kind of the listed items: ticket, draft, milestone, requirement, adr,
    /// design or test.
    from: String,
    /// Kind of the items to reach.
    to: String,
    /// Include `future` requirements.
    #[arg(long)]
    future: bool,
    #[command(flatten)]
    format: Format,
}

fn kind(name: &str) -> Result<Kind, String> {
    Kind::from_name(name).ok_or_else(|| {
        let all: Vec<_> = Kind::ALL.iter().map(|k| k.name()).collect();
        format!("unknown kind `{name}`; kinds: {}", all.join(", "))
    })
}

/// `ID`, or `system:ID` when the repository has several systems.
fn id(ws: &Workspace, i: usize) -> String {
    let item = &ws.items[i];
    // A commit spanning systems belongs to none.
    if ws.config.systems.len() > 1 && !item.system.is_empty() {
        format!("{}:{}", item.system, item.id)
    } else {
        item.id.clone()
    }
}

/// The ID followed by the title, if there is one.
fn label(ws: &Workspace, i: usize) -> String {
    let t = &ws.items[i].title;
    if t.is_empty() {
        id(ws, i)
    } else {
        format!("{} {t}", id(ws, i))
    }
}

fn end_label(ws: &Workspace, e: &End) -> String {
    match e {
        End::Item(i) => format!("{} ({})", label(ws, *i), ws.items[*i].kind.name()),
        End::Missing(r) => format!("{r} (missing)"),
    }
}

fn item_json(ws: &Workspace, i: usize) -> Json {
    let item = &ws.items[i];
    json!({
        "system": item.system,
        "kind": item.kind.name(),
        "id": item.id,
        "title": item.title,
        "path": slash(&item.path),
    })
}

fn end_json(ws: &Workspace, e: &End) -> Json {
    match e {
        End::Item(i) => item_json(ws, *i),
        End::Missing(r) => json!({ "missing": r }),
    }
}

fn cell(s: &str) -> String {
    s.replace('|', "\\|")
}

pub fn trace(ws: &Workspace, item: &Item, a: &TraceArgs) -> Result<(), String> {
    let me = ws
        .items
        .iter()
        .position(|i| std::ptr::eq(i, item))
        .expect("find returns an item of the workspace");
    let steps = devkit_index::trace(ws, me, a.depth);
    let dir_name = |d: Dir| if d == Dir::Out { "out" } else { "in" };
    if a.format.json {
        let links: Vec<Json> = steps
            .iter()
            .map(|s| {
                json!({
                    "depth": s.depth,
                    "direction": dir_name(s.dir),
                    "relation": s.name,
                    "from": item_json(ws, s.from),
                    "to": end_json(ws, &s.to),
                    "parent": s.parent,
                })
            })
            .collect();
        return print_json(&json!({
            "schema": SCHEMA,
            "kind": "trace",
            "item": item_json(ws, me),
            "depth": a.depth,
            "links": links,
        }));
    }
    if a.format.markdown {
        let mut s =
            String::from("| Depth | Direction | From | Relation | To |\n|---|---|---|---|---|\n");
        for st in &steps {
            s += &format!(
                "| {} | {} | {} | {} | {} |\n",
                st.depth,
                dir_name(st.dir),
                cell(&id(ws, st.from)),
                st.name,
                cell(&end_label(ws, &st.to))
            );
        }
        print!("{s}");
        return Ok(());
    }
    let mut s = format!("{} ({})\n", label(ws, me), item.kind.name());
    for (dir, title) in [(Dir::Out, "Outgoing"), (Dir::In, "Incoming")] {
        s += &format!("\n{title}:\n");
        let mut any = false;
        for st in steps.iter().filter(|st| st.dir == dir) {
            any = true;
            s += &format!(
                "{}{} {}\n",
                "  ".repeat(st.depth),
                st.name,
                end_label(ws, &st.to)
            );
        }
        if !any {
            s += "  (none)\n";
        }
    }
    print!("{s}");
    Ok(())
}

pub fn matrix(ws: &Workspace, a: &MatrixArgs) -> Result<(), String> {
    let (from, to) = (kind(&a.from)?, kind(&a.to)?);
    let rows = devkit_index::matrix(ws, from, to, a.future);
    let gaps = rows.iter().filter(|r| r.hits.is_empty()).count();
    let route = |path: &[(String, usize)]| {
        let hops: Vec<_> = path
            .iter()
            .map(|(n, i)| format!("{n} {}", id(ws, *i)))
            .collect();
        hops.join(" > ")
    };
    if a.format.json {
        let rows: Vec<Json> = rows
            .iter()
            .map(|r| {
                let targets: Vec<Json> = r
                    .hits
                    .iter()
                    .map(|h| {
                        let path: Vec<Json> = h
                            .path
                            .iter()
                            .map(|(n, i)| json!({"relation": n, "item": item_json(ws, *i)}))
                            .collect();
                        json!({"item": item_json(ws, h.target), "path": path})
                    })
                    .collect();
                json!({"source": item_json(ws, r.source), "targets": targets})
            })
            .collect();
        return print_json(&json!({
            "schema": SCHEMA,
            "kind": "matrix",
            "from": from.name(),
            "to": to.name(),
            "future": a.future,
            "rows": rows,
            "gaps": gaps,
        }));
    }
    let summary = format!(
        "{gaps} of {} {} items reach no {} item.\n",
        rows.len(),
        from.name(),
        to.name()
    );
    if a.format.markdown {
        let mut s = format!(
            "| {} | {} | Path |\n|---|---|---|\n",
            from.name(),
            to.name()
        );
        for r in &rows {
            let source = cell(&label(ws, r.source));
            if r.hits.is_empty() {
                s += &format!("| {source} | — | |\n");
            }
            for h in &r.hits {
                s += &format!(
                    "| {source} | {} | {} |\n",
                    cell(&label(ws, h.target)),
                    cell(&route(&h.path))
                );
            }
        }
        print!("{s}\n{summary}");
        return Ok(());
    }
    let mut s = String::new();
    for r in &rows {
        s += &format!("{}\n", label(ws, r.source));
        if r.hits.is_empty() {
            s += "  (none)\n";
        }
        for h in &r.hits {
            s += &format!("  {}  via {}\n", id(ws, h.target), route(&h.path));
        }
    }
    print!("{s}\n{summary}");
    Ok(())
}
