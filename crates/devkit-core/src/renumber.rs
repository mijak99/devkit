//! ID allocation and renumbering (IDS-001..005).

use crate::backlog::now_utc;
use crate::item::{Item, Kind};
use crate::relations::{End, Relation, file_links, parse_entry};
use crate::tickets::{self, Saved};
use crate::workspace::{Change, adr_number};
use crate::{Section, TicketDoc, Value, Workspace, git};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// The highest ID of `kind` in `system`, completed and archived tickets
/// included, plus one; gaps are never filled (IDS-001, IDS-002). Tickets and
/// ADRs committed on any branch count too (ADR 0032). A requirement ID needs
/// its capability `code`.
pub fn next_id(
    ws: &Workspace,
    system: &str,
    kind: Kind,
    code: Option<&str>,
) -> Result<String, String> {
    let sys = ws
        .system(system)
        .ok_or_else(|| format!("unknown system `{system}`"))?;
    let of_kind = || ws.items_of(system).filter(move |i| i.kind == kind);
    match kind {
        Kind::Ticket => {
            let cfg = ws.backlog_config(sys).map_err(|e| e.to_string())?;
            ws.next_ticket_id(sys, &cfg.task_prefix)
        }
        Kind::Adr => {
            let folder = [sys.locations.adr.clone()];
            let committed = git::added_files(&ws.root, &folder)?;
            let max = of_kind()
                .map(|i| i.id.clone())
                .chain(committed.iter().filter_map(|f| adr_number(f)))
                .filter_map(|n| n.parse::<u32>().ok())
                .max()
                .unwrap_or(0);
            Ok(format!("{:04}", max + 1))
        }
        Kind::Requirement => {
            let code = code
                .map(|c| c.trim().to_uppercase())
                .filter(|c| !c.is_empty())
                .ok_or("give the capability code, as in `next req AUTH`")?;
            let prefix = format!("{code}-");
            let numbers: Vec<&str> = of_kind()
                .filter_map(|i| i.id.strip_prefix(&prefix))
                .collect();
            let max = numbers
                .iter()
                .filter_map(|n| n.parse::<u32>().ok())
                .max()
                .unwrap_or(0);
            let width = numbers.iter().map(|n| n.len()).max().unwrap_or(3).max(3);
            Ok(format!("{prefix}{:0width$}", max + 1))
        }
        other => Err(format!(
            "IDs are allocated for tickets, requirements and ADRs, not {}s",
            other.name()
        )),
    }
}

/// What `renumber` will do, worked out before anything is written.
#[derive(Debug, Clone)]
pub struct Renumbering {
    pub old: String,
    pub new: String,
    /// The item's file before and after, when its name carries the ID.
    pub moved: Option<(PathBuf, PathBuf)>,
    /// Files whose references are rewritten, sorted.
    pub updated: Vec<PathBuf>,
    /// References to a shared ID left as they are, as (file, line).
    pub ambiguous: Vec<(PathBuf, usize)>,
    /// Every file change, references first and the item's own file last.
    pub changes: Vec<Change>,
}

/// The ID change being made: what `fix` rewrites in a file.
struct Rename<'a> {
    ws: &'a Workspace,
    system: &'a str,
    old: String,
    new: String,
    /// Ticket IDs match regardless of case.
    any_case: bool,
}

/// Whether items of `kind` are renumbered.
pub fn can(kind: Kind) -> bool {
    matches!(kind, Kind::Ticket | Kind::Requirement | Kind::Adr)
}

/// A file whose references to a shared ID can be rewritten too.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SharedFile {
    pub path: PathBuf,
    pub lines: Vec<usize>,
    pub rewrite: bool,
}

/// What a person is asked before renumbering: the plan with the files they
/// chose in `rewrite`, and every file they can choose (IDS-003).
pub fn offer(
    ws: &Workspace,
    item: usize,
    rewrite: &[PathBuf],
) -> Result<(Renumbering, Vec<SharedFile>), String> {
    let mut made = plan(ws, item, &[])?;
    let mut files: Vec<SharedFile> = Vec::new();
    for (path, line) in &made.ambiguous {
        match files.last_mut().filter(|f| f.path == *path) {
            Some(f) => f.lines.push(*line),
            None => files.push(SharedFile {
                path: path.clone(),
                lines: vec![*line],
                rewrite: rewrite.contains(path),
            }),
        }
    }
    if !rewrite.is_empty() {
        made = plan(ws, item, rewrite)?;
    }
    Ok((made, files))
}

/// Plans giving item `item` the next ID of its kind (IDS-003). When another
/// item of the same kind shares its ID, references to that ID are left
/// unchanged and listed, except in the files in `rewrite`.
pub fn plan(ws: &Workspace, item: usize, rewrite: &[PathBuf]) -> Result<Renumbering, String> {
    let it = &ws.items[item];
    if !can(it.kind) {
        return Err(format!(
            "only tickets, requirements and ADRs are renumbered, not {}s",
            it.kind.name()
        ));
    }
    let code = it.id.rsplit_once('-').map(|(c, _)| c);
    let ren = Rename {
        ws,
        system: &it.system,
        old: it.id.clone(),
        new: next_id(ws, &it.system, it.kind, code)?,
        any_case: it.kind == Kind::Ticket,
    };
    let shared = ws.items.iter().enumerate().any(|(n, o)| {
        n != item
            && o.system == it.system
            && o.kind == it.kind
            && o.id.eq_ignore_ascii_case(&ren.old)
    });
    let rewrite: BTreeSet<String> = rewrite.iter().map(|p| slash(p)).collect();

    let mut plan = Renumbering {
        old: ren.old.clone(),
        new: ren.new.clone(),
        moved: None,
        updated: Vec::new(),
        ambiguous: Vec::new(),
        changes: Vec::new(),
    };
    for (path, lines) in &references(ws, item, &ren.old)? {
        if shared && !rewrite.contains(&slash(path)) {
            // A ticket's or ADR's own file holds only its own declarations.
            if *path != it.path || it.kind == Kind::Requirement {
                plan.ambiguous
                    .extend(lines.iter().map(|l| (path.clone(), *l)));
            }
            continue;
        }
        let orig = read(ws, path)?;
        let text = rewrite_references(&ren, path, lines, &orig)?;
        if text != orig {
            plan.updated.push(path.clone());
            plan.changes.push(Change {
                path: path.clone(),
                expected: Some(orig),
                text: Some(text),
            });
        }
    }
    if it.kind == Kind::Adr {
        relink(&ren, item, &mut plan)?;
    }
    own_file(&ren, item, &mut plan)?;
    plan.updated.sort();
    Ok(plan)
}

/// Writes the plan for `item` as one operation, committed as ticket changes
/// are (IDS-005, ADR 0033): the settings of the item's system decide, also
/// for the files of other systems.
pub fn apply(ws: &Workspace, item: usize, plan: &Renumbering) -> crate::Result<Saved> {
    let it = &ws.items[item];
    let sys = ws.system(&it.system).expect("an item's system is declared");
    let what = format!("renumber {} to {}", plan.old, plan.new);
    // GIT-002: a commit that changes files of several systems names its ticket as `system:ID`.
    let elsewhere = plan
        .changes
        .iter()
        .any(|c| ws.system_of(&c.path).is_some_and(|s| s.name != it.system));
    let ticket = (it.kind == Kind::Ticket).then(|| match elsewhere {
        true => format!("{}:{}", it.system, plan.new),
        false => plan.new.clone(),
    });
    tickets::save_many(ws, sys, &plan.changes, &what, ticket.as_slice())
}

/// Where references to the item are: (file, line), 0 for a whole file.
fn references(
    ws: &Workspace,
    item: usize,
    old: &str,
) -> Result<BTreeMap<PathBuf, BTreeSet<usize>>, String> {
    let it = &ws.items[item];
    let mut refs: BTreeMap<PathBuf, BTreeSet<usize>> = BTreeMap::new();
    for r in &ws.relations {
        if (r.from == End::Item(item) || r.to == End::Item(item)) && !is_link(ws, it, r)? {
            refs.entry(r.path.clone()).or_default().insert(r.line);
        }
    }
    if it.kind == Kind::Adr {
        let status = format!("Superseded by {old}");
        for adr in ws.items_of(&it.system).filter(|i| i.kind == Kind::Adr) {
            let text = read(ws, &adr.path)?;
            let line = text.lines().position(|l| {
                l.strip_prefix("Status:")
                    .is_some_and(|s| s.trim().eq_ignore_ascii_case(&status))
            });
            if let Some(n) = line {
                refs.entry(adr.path.clone()).or_default().insert(n + 1);
            }
        }
    }
    Ok(refs)
}

/// Whether `r` is a design document's link to the file of `adr` (LINK-007):
/// `relink` rewrites those.
fn is_link(ws: &Workspace, adr: &Item, r: &Relation) -> Result<bool, String> {
    Ok(r.name == "cites"
        && file_links(&r.path, &read(ws, &r.path)?)
            .iter()
            .any(|l| l.line == r.line && l.path == adr.path))
}

/// Points the design documents' links to ADR `item` at its new number and
/// file. The link names the file, so this holds for a shared number too.
fn relink(ren: &Rename, item: usize, plan: &mut Renumbering) -> Result<(), String> {
    let ws = ren.ws;
    let adr = &ws.items[item];
    // An ADR's file name starts with its number, however a link encodes the rest.
    let (old_name, new_name) = (format!("{}-", ren.old), format!("{}-", ren.new));
    let docs: BTreeSet<&PathBuf> = ws
        .relations
        .iter()
        .filter(|r| r.name == "cites" && r.to == End::Item(item))
        .map(|r| &r.path)
        .collect();
    for path in docs {
        let done = plan.changes.iter().position(|c| c.path == *path);
        let orig = match done {
            Some(n) => plan.changes[n].text.clone().unwrap_or_default(),
            None => read(ws, path)?,
        };
        let mut text = orig.clone();
        for l in file_links(path, &orig).iter().rev() {
            if l.path == adr.path
                && let Some((label, target)) = orig[l.span.clone()].rsplit_once("](")
            {
                // Read as a mention in the ADR's own system: the link says which ADR it is.
                let label = ren.fix(label, &adr.path);
                let target = target.replacen(&old_name, &new_name, 1);
                text.replace_range(l.span.clone(), &format!("{label}]({target}"));
            }
        }
        match done {
            Some(n) => plan.changes[n].text = Some(text),
            None if text != orig => {
                plan.updated.push(path.clone());
                plan.changes.push(Change {
                    path: path.clone(),
                    expected: Some(orig),
                    text: Some(text),
                });
            }
            None => {}
        }
    }
    Ok(())
}

/// `orig`, the file at `path`, with the references on `lines` rewritten.
fn rewrite_references(
    ren: &Rename,
    path: &Path,
    lines: &BTreeSet<usize>,
    orig: &str,
) -> Result<String, String> {
    let kind = ren
        .ws
        .items
        .iter()
        .find(|i| i.path == *path)
        .map(|i| i.kind);
    Ok(match kind {
        Some(Kind::Ticket | Kind::Draft | Kind::Milestone) => rewrite_ticket(ren, path, orig)?,
        Some(Kind::Test) => ren.fix(orig, path),
        _ => edit_lines(orig, |n, line| {
            if lines.contains(&n) {
                ren.fix(line, path)
            } else {
                line.to_string()
            }
        }),
    })
}

/// A ticket file with its dependency, relation and parent references fixed.
fn rewrite_ticket(ren: &Rename, path: &Path, orig: &str) -> Result<String, String> {
    let mut doc = TicketDoc::parse(orig);
    if let Some(fm) = doc.frontmatter_mut() {
        for key in ["dependencies", "relations"] {
            let list = fm
                .get_list(key)
                .map_err(|e| format!("{}: {e}", slash(path)))?;
            let fixed: Vec<String> = list
                .iter()
                .map(|e| match parse_entry(e).filter(|_| key == "relations") {
                    Some((name, r)) => format!("{name} {}", ren.fix(r, path)),
                    None => ren.fix(e, path),
                })
                .collect();
            if fixed != list {
                fm.set(key, &Value::List(fixed));
            }
        }
        if let Ok(Some(p)) = fm.get_str("parent_task_id")
            && ren.fix(&p, path) != p
        {
            fm.set("parent_task_id", &Value::Str(ren.fix(&p, path)));
        }
    }
    Ok(doc.render())
}

/// The item's own file with its ID changed.
fn renumbered_text(ren: &Rename, it: &Item, orig: &str) -> Result<String, String> {
    let (old, new) = (&ren.old, &ren.new);
    Ok(match it.kind {
        Kind::Ticket => {
            let mut doc = TicketDoc::parse(orig);
            doc.frontmatter_mut()
                .ok_or("the ticket has no frontmatter")?
                .set("id", &Value::Str(new.clone()));
            let date = &now_utc()[..10];
            doc.body_mut().append_section(
                Section::Notes,
                &format!("Renumbered: {old} -> {new} ({date})"),
            );
            doc.render()
        }
        Kind::Requirement => edit_lines(orig, |n, line| {
            if n == it.line {
                line.replacen(&format!("{old}:"), &format!("{new}:"), 1)
            } else {
                line.to_string()
            }
        }),
        _ => edit_lines(orig, |_, line| {
            match line.strip_prefix(&format!("# {old}")) {
                Some(rest) if line.starts_with("# ") => format!("# {new}{rest}"),
                _ => line.to_string(),
            }
        }),
    })
}

/// The item's new file name, when the name carries the ID.
fn renamed_file(ren: &Rename, it: &Item) -> Option<String> {
    let (old, new) = (&ren.old, &ren.new);
    let name = it
        .path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();
    match it.kind {
        Kind::Ticket => name
            .strip_prefix(&format!("{} - ", old.to_lowercase()))
            .map(|rest| format!("{} - {rest}", new.to_lowercase())),
        Kind::Adr => name
            .strip_prefix(&format!("{old}-"))
            .map(|rest| format!("{new}-{rest}")),
        _ => None,
    }
}

/// Adds the item's own file to `plan`, last: the new ID in place, and the
/// file moved when its name carries the ID.
fn own_file(ren: &Rename, item: usize, plan: &mut Renumbering) -> Result<(), String> {
    let ws = ren.ws;
    let it = &ws.items[item];
    let orig = plan
        .changes
        .iter()
        .find(|c| c.path == it.path)
        .and_then(|c| c.text.clone())
        .map_or_else(|| read(ws, &it.path), Ok)?;
    plan.changes.retain(|c| c.path != it.path);
    plan.updated.retain(|p| *p != it.path);
    let text = renumbered_text(ren, it, &orig)?;
    let renamed = renamed_file(ren, it);
    let expected = Some(read(ws, &it.path)?);
    match renamed {
        Some(n) => {
            let to = it.path.with_file_name(n);
            plan.changes.push(Change {
                path: it.path.clone(),
                expected,
                text: None,
            });
            plan.changes.push(Change {
                path: to.clone(),
                expected: None,
                text: Some(text),
            });
            plan.moved = Some((it.path.clone(), to));
        }
        None => plan.changes.push(Change {
            path: it.path.clone(),
            expected,
            text: Some(text),
        }),
    }
    Ok(())
}

fn read(ws: &Workspace, path: &Path) -> Result<String, String> {
    std::fs::read_to_string(ws.root.join(path)).map_err(|e| format!("{}: {e}", slash(path)))
}

fn slash(p: &Path) -> String {
    p.to_string_lossy().replace('\\', "/")
}

/// `text` with each 1-based line passed through `f`; line endings kept.
fn edit_lines(text: &str, mut f: impl FnMut(usize, &str) -> String) -> String {
    text.split_inclusive('\n')
        .enumerate()
        .map(|(n, l)| {
            let content = l.trim_end_matches(['\r', '\n']);
            f(n + 1, content) + &l[content.len()..]
        })
        .collect()
}

impl Rename<'_> {
    /// `text` with each whole-token mention of `old` that refers to the item in
    /// `system` replaced by `new`: `other:OLD` is left alone, and an
    /// unqualified `OLD` counts only in a file of the item's system. Ticket IDs
    /// match regardless of case.
    fn fix(&self, text: &str, file: &Path) -> String {
        let Rename {
            ws,
            system,
            old,
            new,
            any_case,
        } = self;
        let id_char = |c: u8| c.is_ascii_alphanumeric() || c == b'-' || c == b'_';
        let file_system = ws.system_of(file).map(|s| s.name.as_str());
        let (hay, needle) = if *any_case {
            (text.to_lowercase(), old.to_lowercase())
        } else {
            (text.to_string(), old.to_string())
        };
        let b = text.as_bytes();
        let mut out = String::with_capacity(text.len());
        let mut last = 0;
        for (i, _) in hay.match_indices(&needle) {
            let end = i + needle.len();
            if i < last || (i > 0 && id_char(b[i - 1])) || b.get(end).is_some_and(|c| id_char(*c)) {
                continue;
            }
            let qualifier = (i > 0 && b[i - 1] == b':').then(|| {
                let start = text[..i - 1]
                    .rfind(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_'))
                    .map_or(0, |p| p + 1);
                &text[start..i - 1]
            });
            let ours = match qualifier {
                Some(q) if !q.is_empty() => q == *system,
                _ => file_system == Some(*system),
            };
            if ours {
                out.push_str(&text[last..i]);
                out.push_str(new);
                last = end;
            }
        }
        out.push_str(&text[last..]);
        out
    }
}
