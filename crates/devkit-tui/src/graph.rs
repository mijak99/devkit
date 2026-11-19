//! The relationship picture of one ticket (TUI-009): the star core builds,
//! laid out as text. Earlier or incoming items stand on the left, later or
//! outgoing ones on the right, each arrow carrying its relation's name.
//! Pure text with a tone per piece; the view turns tones into styles.

use devkit_core::Workspace;
use devkit_core::relations::End;
use devkit_core::star::{self, Star};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tone {
    Plain,
    /// Arrows and relation names.
    Edge,
    /// A ticket in its system's last status.
    Done,
    /// A reference that names no item.
    Missing,
    Centre,
    CentreDone,
}

pub type Row = Vec<(String, Tone)>;

/// Width of the centre box, borders included.
const CENTRE: usize = 24;
/// Narrowest label column the picture is drawn with; below it, a list.
const MIN_SIDE: usize = 16;

/// The plain text of each row.
pub fn plain(rows: &[Row]) -> Vec<String> {
    rows.iter()
        .map(|r| r.iter().map(|(s, _)| s.as_str()).collect())
        .collect()
}

/// Cuts to `width` characters, ending in an ellipsis when it cut.
fn cut(s: &str, width: usize) -> String {
    if s.chars().count() <= width {
        s.to_string()
    } else {
        let mut t: String = s.chars().take(width.saturating_sub(1)).collect();
        t.push('…');
        t
    }
}

fn pad(s: &str, width: usize) -> String {
    let n = s.chars().count();
    format!("{s}{}", " ".repeat(width.saturating_sub(n)))
}

fn node(ws: &Workspace, s: &Star, k: usize) -> (String, Tone) {
    match s.ends[k] {
        End::Item(i) => {
            let l = star::label(ws, *i);
            let status = l.status.map(|st| format!(" [{st}]")).unwrap_or_default();
            let tone = if s.ends_done[k] {
                Tone::Done
            } else {
                Tone::Plain
            };
            (format!("{} {}{status}", l.id, l.title), tone)
        }
        End::Missing(r) => (format!("{r} (not found)"), Tone::Missing),
    }
}

/// An arrow `width` wide: `─blocks──▶`.
fn arrow(name: &str, width: usize) -> String {
    let fill = width.saturating_sub(2 + name.chars().count());
    format!("─{name}{}▶", "─".repeat(fill))
}

/// The rows for item `n` drawn to `width` columns: the picture when each
/// side keeps room for its labels, else a list.
pub fn rows(ws: &Workspace, n: usize, width: usize) -> Vec<Row> {
    let links = ws.links(n);
    if links.is_empty() {
        return vec![vec![("This item has no relations.".into(), Tone::Plain)]];
    }
    let s = star::star(ws, n, &links);
    let me = star::label(ws, n);
    let me_status = me
        .status
        .as_ref()
        .map(|st| format!("[{st}]"))
        .unwrap_or_default();
    let (me_tone, edge_names) = (
        if s.done {
            Tone::CentreDone
        } else {
            Tone::Centre
        },
        |incoming: bool| -> Vec<(&str, usize)> {
            s.edges
                .iter()
                .filter(|e| e.incoming == incoming)
                .map(|e| (e.name.as_str(), e.end))
                .collect()
        },
    );
    let (left, right) = (edge_names(true), edge_names(false));
    let side = |v: &[(&str, usize)]| {
        v.iter()
            .map(|(n, _)| n.chars().count() + 4)
            .max()
            .unwrap_or(0)
    };
    let (lc, rc) = (side(&left), side(&right));
    let free = width.saturating_sub(CENTRE + lc + rc);
    let (lw, rw) = match (left.is_empty(), right.is_empty()) {
        (false, false) => (free / 2, free - free / 2),
        (false, true) => (free, 0),
        _ => (0, free),
    };
    let mut out: Vec<Row> = Vec::new();
    if (!left.is_empty() && lw < MIN_SIDE) || (!right.is_empty() && rw < MIN_SIDE) {
        out.push(vec![(
            cut(&format!("{} {} {me_status}", me.id, me.title), width),
            me_tone,
        )]);
        out.push(Vec::new());
        for (arrow_, v) in [("←", &left), ("→", &right)] {
            for (name, k) in v {
                let prefix = format!("{arrow_} {name}  ");
                let (text, tone) = node(ws, &s, *k);
                let room = width.saturating_sub(prefix.chars().count());
                out.push(vec![(prefix, Tone::Edge), (cut(&text, room), tone)]);
            }
        }
    } else {
        let rows = left.len().max(right.len()).max(3);
        let inner = CENTRE - 2;
        let blank = |w: usize| (" ".repeat(w), Tone::Plain);
        let centre_text = [me.id.clone(), me.title.clone(), me_status];
        for r in 0..rows + 2 {
            let mut row: Row = Vec::new();
            let i = r.wrapping_sub(1);
            // Left label and arrow.
            match left.get(i).copied().filter(|_| r > 0 && r <= rows) {
                Some((name, k)) => {
                    let (text, tone) = node(ws, &s, k);
                    // Right-aligned, so each label sits against its arrow.
                    let label = cut(&text, lw.saturating_sub(1));
                    let gap = lw.saturating_sub(1 + label.chars().count());
                    row.push((format!("{}{label} ", " ".repeat(gap)), tone));
                    row.push((format!("{} ", arrow(name, lc - 1)), Tone::Edge));
                }
                None => row.push(blank(lw + lc)),
            }
            // The centre box.
            let line = if r == 0 {
                format!("┏{}┓", "━".repeat(inner))
            } else if r == rows + 1 {
                format!("┗{}┛", "━".repeat(inner))
            } else {
                let t = centre_text.get(i).map(String::as_str).unwrap_or("");
                format!("┃{}┃", pad(&cut(&format!(" {t}"), inner), inner))
            };
            row.push((line, me_tone));
            // Arrow and right label.
            if let Some((name, k)) = right.get(i).copied().filter(|_| r > 0 && r <= rows) {
                row.push((format!(" {}", arrow(name, rc - 1)), Tone::Edge));
                let (text, tone) = node(ws, &s, k);
                row.push((cut(&format!(" {text}"), rw), tone));
            }
            out.push(row);
        }
    }
    if s.omitted > 0 {
        out.push(Vec::new());
        out.push(vec![(format!("{} more not drawn", s.omitted), Tone::Plain)]);
    }
    out
}
