//! WEB-014: an item's relations as mermaid source, which the page draws
//! inline so its nodes can link (ADR 0020). Every piece of file text goes in
//! as entity codes, so only this module decides the diagram's structure.

use devkit_core::relations::{End, Link};
use devkit_core::{Workspace, star};
use serde_json::{Value as Json, json};
use std::fmt::Write;

/// `{source, omitted}` for the item `n` with `links`, or null without links.
pub fn graph(ws: &Workspace, n: usize, links: &[Link]) -> Json {
    if links.is_empty() {
        return Json::Null;
    }
    let label = |i: usize| {
        let l = star::label(ws, i);
        let mut s = text(&format!("{}: {}", l.id, l.title));
        if let Some(st) = l.status {
            s += "<br>"; // ours, not file text: the one markup a label holds
            s += &text(&format!("[{st}]"));
        }
        s
    };
    let star = star::star(ws, n, links);
    let mut s = format!("flowchart LR\n  n0[\"{}\"]\n", label(n));
    let mut done_nodes: Vec<usize> = Vec::new();
    if star.done {
        done_nodes.push(0);
    }
    for (k, e) in star.ends.iter().enumerate() {
        let k = k + 1;
        match e {
            End::Item(i) => {
                let _ = writeln!(s, "  n{k}[\"{}\"]", label(*i));
                let _ = writeln!(s, "  click n{k} href \"{}\"", crate::href(&ws.items[*i]));
                if star.ends_done[k - 1] {
                    done_nodes.push(k);
                }
            }
            End::Missing(r) => _ = writeln!(s, "  n{k}[\"{}\"]", text(&format!("{r} (not found)"))),
        }
    }
    for e in &star.edges {
        let (name, k) = (text(&e.name), e.end + 1);
        let _ = if e.incoming {
            writeln!(s, "  n{k} -->|\"{name}\"| n0")
        } else {
            writeln!(s, "  n0 -->|\"{name}\"| n{k}")
        };
    }
    if !done_nodes.is_empty() {
        let ids: Vec<String> = done_nodes.iter().map(|k| format!("n{k}")).collect();
        let _ = writeln!(s, "  class {} done", ids.join(","));
        s += "  classDef done stroke:#2e7d32,stroke-width:3px\n";
    }
    json!({"source": s, "omitted": star.omitted})
}

/// `t` with every character but an ASCII letter, digit or space as mermaid's
/// entity code, so it can only ever be label text.
fn text(t: &str) -> String {
    t.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == ' ' {
                c.to_string()
            } else {
                format!("#{};", c as u32)
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    // WEB-014
    #[test]
    fn file_text_is_only_entity_codes() {
        assert_eq!(super::text("a\"] --> b"), "a#34;#93; #45;#45;#62; b");
        assert_eq!(super::text("ﬂ°°x¶ß`"), "#64258;#176;#176;x#182;#223;#96;");
    }
}
