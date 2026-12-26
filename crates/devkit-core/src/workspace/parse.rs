//! Reading one file into a `FileRecord`.

use super::{Decl, FileRecord, Source, SourceFile, Workspace};
use crate::config::{Config, SystemDecl};
use crate::item::{Item, Kind, Location, Problem, ReqStatus, TicketFields};
use crate::relations::{file_links, header_lines, header_relation, parse_entry};
use crate::{Checklist, Frontmatter, Section, TicketDoc};
use std::fs;
use std::path::{Path, PathBuf};

impl Workspace {
    /// Reads and parses one file.
    pub fn parse(root: &Path, config: &Config, file: &SourceFile) -> FileRecord {
        let mut rec = FileRecord::default();
        let text = match fs::read_to_string(root.join(&file.path)) {
            Ok(t) => t,
            // Binary and non-UTF-8 test files hold no references.
            Err(_) if file.source == Source::Test => String::new(),
            Err(e) => {
                rec.problem(&file.path, 1, format!("cannot read: {e}"));
                return rec;
            }
        };
        let sys = config
            .systems
            .iter()
            .find(|s| s.name == file.system)
            .expect("sources name declared systems");
        let path = file.path.clone();
        match file.source {
            Source::Backlog(kind, location) => {
                rec.backlog(config, sys, path, &text, kind, location)
            }
            Source::Spec => rec.spec(config, sys, path, &text),
            Source::Adr => rec.adr(config, sys, path, &text),
            Source::Design => rec.design(config, sys, path, &text),
            Source::Test => rec.test(sys, path, &text),
        }
        rec
    }
}

impl FileRecord {
    fn problem(&mut self, path: &Path, line: usize, message: String) {
        self.problems.push(Problem {
            path: path.to_path_buf(),
            line,
            message,
        });
    }

    fn push(&mut self, item: Item) -> usize {
        self.items.push(item);
        self.items.len() - 1
    }

    fn declare(&mut self, item: usize, name: &str, reference: &str, line: usize) {
        self.decls.push(Decl {
            item,
            name: name.to_string(),
            reference: reference.trim().to_string(),
            line,
        });
    }

    /// The `Key: value` lines under line `heading` of `lines` that name a
    /// relation type (LINK-004); other keys (`Status:`, `Date:`) are not
    /// relations.
    fn declare_header(&mut self, config: &Config, item: usize, lines: &[&str], heading: usize) {
        for (line, key, value) in header_lines(lines, heading) {
            let name = header_relation(key);
            if config.relation(&name).is_none() {
                continue;
            }
            for r in value.split(',').filter(|r| !r.trim().is_empty()) {
                self.declare(item, &name, r, line);
            }
        }
    }

    fn backlog(
        &mut self,
        config: &Config,
        sys: &SystemDecl,
        path: PathBuf,
        src: &str,
        kind: Kind,
        location: Location,
    ) {
        let doc = TicketDoc::parse(src);
        let (id, title) = match (doc.id(), doc.title()) {
            (Ok(Some(id)), Ok(title)) => (id, title.unwrap_or_default()),
            (Ok(None), _) => return self.problem(&path, 1, "no `id` in frontmatter".into()),
            (Err(e), _) | (_, Err(e)) => return self.problem(&path, 1, e.to_string()),
        };
        let fm = doc.frontmatter().expect("an id implies frontmatter");
        let s = |k: &str| fm.get_str(k).ok().flatten();
        let l = |k: &str| fm.get_list(k).unwrap_or_default();
        let ac = doc.body().checklist(Checklist::AcceptanceCriteria);
        let fields = TicketFields {
            status: s("status"),
            priority: s("priority"),
            milestone: s("milestone"),
            release: s("release"),
            created_date: s("created_date"),
            updated_date: s("updated_date"),
            labels: l("labels"),
            assignee: l("assignee"),
            dependencies: l("dependencies"),
            ac_done: ac.iter().filter(|i| i.checked).count(),
            ac_total: ac.len(),
            final_summary: doc
                .body()
                .section(Section::FinalSummary)
                .is_some_and(|s| !s.is_empty()),
            renumbered_from: doc
                .body()
                .section(Section::Notes)
                .unwrap_or_default()
                .lines()
                .filter_map(|l| l.trim().strip_prefix("Renumbered:")?.split_once("->"))
                .map(|(old, _)| old.trim().to_string())
                .collect(),
            ordinal: s("ordinal").and_then(|o| o.parse().ok()),
        };
        let me = self.push(Item {
            system: sys.name.clone(),
            kind,
            id,
            title,
            path: path.clone(),
            line: 1,
            location,
            req_status: None,
            ticket: Some(fields),
        });
        self.declare_ticket(config, me, &path, fm);
    }

    /// Backlog.md's `dependencies` and `parent_task_id`, and devkit's
    /// `relations:` list (LINK-003).
    fn declare_ticket(&mut self, config: &Config, item: usize, path: &Path, fm: &Frontmatter) {
        let read = (
            fm.get_list("dependencies"),
            fm.get_str("parent_task_id"),
            fm.get_list("relations"),
        );
        let (deps, parent, entries) = match read {
            (Ok(d), Ok(p), Ok(r)) => (d, p, r),
            (Err(e), ..) | (_, Err(e), _) | (.., Err(e)) => {
                return self.problem(path, 1, e.to_string());
            }
        };
        for d in deps {
            self.declare(item, "blocked by", &d, 1);
        }
        if let Some(p) = parent.filter(|p| !p.trim().is_empty()) {
            self.declare(item, "child", &p, 1);
        }
        for e in entries {
            match parse_entry(&e) {
                Some((name, r)) if config.relation(name).is_some() => {
                    self.declare(item, name, r, 1)
                }
                _ => self.problem(
                    path,
                    1,
                    format!("relations: `{e}` is not `<type> <ref>` with a known type"),
                ),
            }
        }
    }

    fn spec(&mut self, config: &Config, sys: &SystemDecl, path: PathBuf, src: &str) {
        let (fm, _) = Frontmatter::split(src);
        let code = match fm.map(|f| f.get_str("code")) {
            Some(Ok(Some(c))) => c,
            Some(Err(e)) => return self.problem(&path, 1, e.to_string()),
            _ => return self.problem(&path, 1, "spec has no `code` in frontmatter".into()),
        };
        let lines: Vec<&str> = src.lines().collect();
        let mut fence = false;
        for (i, line) in lines.iter().enumerate() {
            let t = line.trim_start();
            if t.starts_with("```") || t.starts_with("~~~") {
                fence = !fence;
            }
            if fence {
                continue;
            }
            let Some((id, title)) = requirement_heading(line) else {
                continue;
            };
            if !id.starts_with(&format!("{code}-")) {
                self.problem(
                    &path,
                    i + 1,
                    format!("requirement {id} does not use the file's code {code}"),
                );
                continue;
            }
            let status = lines[i + 1..]
                .iter()
                .find(|l| !l.trim().is_empty())
                .and_then(|l| l.trim().strip_prefix("Status:"))
                .map_or(ReqStatus::Missing, |s| match s.trim() {
                    "approved" => ReqStatus::Approved,
                    "future" => ReqStatus::Future,
                    other => ReqStatus::Other(other.to_string()),
                });
            let me = self.push(Item {
                system: sys.name.clone(),
                kind: Kind::Requirement,
                id: id.to_string(),
                title: title.to_string(),
                path: path.clone(),
                line: i + 1,
                location: Location::Active,
                req_status: Some(status),
                ticket: None,
            });
            self.declare_header(config, me, &lines, i);
        }
    }

    fn adr(&mut self, config: &Config, sys: &SystemDecl, path: PathBuf, src: &str) {
        let Some(digits) = adr_number(&path) else {
            return self.problem(
                &path,
                1,
                "ADR file name must start with a 4-digit number and `-`".into(),
            );
        };
        let title = first_heading(src)
            .map(|h| {
                h.trim_start_matches(&digits)
                    .trim_start_matches('.')
                    .trim()
                    .to_string()
            })
            .unwrap_or_default();
        let me = self.push(Item {
            system: sys.name.clone(),
            kind: Kind::Adr,
            id: digits,
            title,
            path,
            line: 1,
            location: Location::Active,
            req_status: None,
            ticket: None,
        });
        self.declare_doc_header(config, me, src);
    }

    fn design(&mut self, config: &Config, sys: &SystemDecl, path: PathBuf, src: &str) {
        let id = path
            .strip_prefix(&sys.locations.design)
            .unwrap_or(&path)
            .with_extension("")
            .to_string_lossy()
            .replace('\\', "/");
        let me = self.push(Item {
            system: sys.name.clone(),
            kind: Kind::Design,
            id,
            title: first_heading(src).unwrap_or_default().to_string(),
            path: path.clone(),
            line: 1,
            location: Location::Active,
            req_status: None,
            ticket: None,
        });
        self.declare_doc_header(config, me, src);
        for l in file_links(&path, src) {
            // The files `sources` reads as ADRs, whether or not this one exists.
            let adr = adr_number(&l.path).is_some()
                && l.path.extension().is_some_and(|x| x == "md")
                && config
                    .systems
                    .iter()
                    .any(|s| l.path.parent() == Some(&s.locations.adr));
            if adr && !self.cites.iter().any(|(p, _)| *p == l.path) {
                self.cites.push((l.path, l.line));
            }
        }
    }

    /// Header lines under a document's `# Title`.
    fn declare_doc_header(&mut self, config: &Config, item: usize, src: &str) {
        let lines: Vec<&str> = src.lines().collect();
        if let Some(h) = lines.iter().position(|l| l.starts_with("# ")) {
            self.declare_header(config, item, &lines, h);
        }
    }

    /// A test file item, and the requirement-like tokens it mentions; they
    /// are resolved once every system's requirements are known.
    fn test(&mut self, sys: &SystemDecl, path: PathBuf, text: &str) {
        for (n, line) in text.lines().enumerate() {
            for token in line.split(|c: char| !(c.is_ascii_alphanumeric() || "-_:".contains(c))) {
                let token = token.trim_matches(|c| c == ':' || c == '-');
                if looks_like_requirement(token) && !self.mentions.iter().any(|(t, _)| t == token) {
                    self.mentions.push((token.to_string(), n + 1));
                }
            }
        }
        self.push(Item {
            system: sys.name.clone(),
            kind: Kind::Test,
            id: path.to_string_lossy().replace('\\', "/"),
            title: String::new(),
            path,
            line: 1,
            location: Location::Active,
            req_status: None,
            ticket: None,
        });
    }
}

/// `### AUTH-003: Title` at any heading level.
pub(super) fn requirement_heading(line: &str) -> Option<(&str, &str)> {
    let rest = line.trim_start_matches('#');
    if rest.len() == line.len() || !rest.starts_with(' ') {
        return None;
    }
    let (id, title) = rest.trim_start().split_once(':')?;
    let (code, num) = id.rsplit_once('-')?;
    let valid = !code.is_empty()
        && code.chars().all(|c| c.is_ascii_uppercase())
        && !num.is_empty()
        && num.chars().all(|c| c.is_ascii_digit());
    valid.then(|| (id, title.trim()))
}

/// The `0007` of an ADR file named `0007-title.md`.
pub(crate) fn adr_number(path: &Path) -> Option<String> {
    let (digits, _) = path.file_name()?.to_str()?.split_once('-')?;
    let valid = digits.len() == 4 && digits.bytes().all(|b| b.is_ascii_digit());
    valid.then(|| digits.to_string())
}

fn first_heading(src: &str) -> Option<&str> {
    src.lines()
        .find_map(|l| l.strip_prefix("# "))
        .map(str::trim)
}

/// `CODE-123`, optionally `system:CODE-123`.
fn looks_like_requirement(token: &str) -> bool {
    let id = token.rsplit(':').next().unwrap_or(token);
    id.split_once('-').is_some_and(|(code, num)| {
        !code.is_empty()
            && code.chars().all(|c| c.is_ascii_uppercase())
            && !num.is_empty()
            && num.chars().all(|c| c.is_ascii_digit())
    })
}
