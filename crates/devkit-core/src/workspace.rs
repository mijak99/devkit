//! A repository opened through its `devkit.toml`: systems, their items, and
//! reference resolution.

use crate::config::{self, Config, ConfigError, SystemDecl};
use crate::item::{Item, Kind, Location, Problem, ReqStatus};
use crate::relations::{End, Link, Relation, header_lines, header_relation, parse_entry};
use crate::{BacklogConfig, Frontmatter, TicketDoc};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, thiserror::Error)]
pub enum OpenError {
    #[error("no devkit.toml in {0}")]
    NotFound(PathBuf),
    #[error("cannot read {path}: {source}")]
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error(transparent)]
    Config(#[from] ConfigError),
}

#[derive(Debug)]
pub struct Workspace {
    pub root: PathBuf,
    pub config: Config,
    pub items: Vec<Item>,
    pub relations: Vec<Relation>,
    pub problems: Vec<Problem>,
    /// Relations as declared during discovery, resolved once every item
    /// is known.
    decls: Vec<Decl>,
}

#[derive(Debug)]
struct Decl {
    item: usize,
    /// A type's name or reverse name, as written.
    name: String,
    reference: String,
    line: usize,
}

/// The outcome of resolving a reference such as `TASK-12` or `worker:API-003`.
#[derive(Debug, PartialEq, Eq)]
pub enum Resolution<'a> {
    Found(&'a Item),
    NotFound,
    UnknownSystem(String),
    Ambiguous(Vec<&'a Item>),
}

/// Backlog.md folders holding one kind of file, relative to a system.
const BACKLOG_DIRS: &[(&str, Kind, Location)] = &[
    ("backlog/tasks", Kind::Ticket, Location::Active),
    ("backlog/completed", Kind::Ticket, Location::Completed),
    ("backlog/archive/tasks", Kind::Ticket, Location::Archived),
    ("backlog/drafts", Kind::Draft, Location::Active),
    ("backlog/archive/drafts", Kind::Draft, Location::Archived),
    ("backlog/milestones", Kind::Milestone, Location::Active),
    (
        "backlog/archive/milestones",
        Kind::Milestone,
        Location::Archived,
    ),
];

impl Workspace {
    /// The nearest directory at or above `start` holding a `devkit.toml`.
    pub fn find_root(start: &Path) -> Option<PathBuf> {
        start
            .ancestors()
            .find(|d| d.join(config::FILE_NAME).is_file())
            .map(Path::to_path_buf)
    }

    /// Reads `devkit.toml` in `root` and discovers every system's items.
    pub fn open(root: &Path) -> Result<Workspace, OpenError> {
        let cfg_path = root.join(config::FILE_NAME);
        if !cfg_path.is_file() {
            return Err(OpenError::NotFound(root.to_path_buf()));
        }
        let text = fs::read_to_string(&cfg_path).map_err(|source| OpenError::Io {
            path: cfg_path,
            source,
        })?;
        let mut ws = Workspace {
            root: root.to_path_buf(),
            config: Config::parse(&text)?,
            items: Vec::new(),
            relations: Vec::new(),
            problems: Vec::new(),
            decls: Vec::new(),
        };
        let systems = ws.config.systems.clone();
        for sys in &systems {
            ws.discover(sys);
        }
        for sys in &systems {
            ws.discover_tests(sys);
        }
        ws.link();
        Ok(ws)
    }

    /// Every relation of item `item` (an index into `items`), named as
    /// seen from it (LINK-006).
    pub fn links(&self, item: usize) -> Vec<Link<'_>> {
        let me = End::Item(item);
        self.relations
            .iter()
            .filter_map(|r| {
                let (t, _) = self.config.relation(&r.name)?;
                if r.from == me {
                    Some(Link {
                        name: &t.name,
                        other: &r.to,
                        relation: r,
                    })
                } else if r.to == me {
                    Some(Link {
                        name: &t.reverse,
                        other: &r.from,
                        relation: r,
                    })
                } else {
                    None
                }
            })
            .collect()
    }

    pub fn system(&self, name: &str) -> Option<&SystemDecl> {
        self.config.systems.iter().find(|s| s.name == name)
    }

    /// The system owning `path` (relative to the root): the deepest declared
    /// path containing it.
    pub fn system_of(&self, path: &Path) -> Option<&SystemDecl> {
        self.config
            .systems
            .iter()
            .filter(|s| s.path == Path::new(".") || path.starts_with(&s.path))
            .max_by_key(|s| {
                if s.path == Path::new(".") {
                    0
                } else {
                    s.path.components().count()
                }
            })
    }

    pub fn items_of<'a>(&'a self, system: &'a str) -> impl Iterator<Item = &'a Item> + 'a {
        self.items.iter().filter(move |i| i.system == system)
    }

    /// Resolves `reference` as written in an item of `from_system`: `ID`
    /// within that system, `system:ID` in the named one. Ticket, draft and
    /// milestone IDs match regardless of case.
    pub fn resolve(&self, from_system: &str, reference: &str) -> Resolution<'_> {
        match self.indices(from_system, reference) {
            Err(system) => Resolution::UnknownSystem(system),
            Ok(found) => match found.as_slice() {
                [] => Resolution::NotFound,
                [i] => Resolution::Found(&self.items[*i]),
                _ => Resolution::Ambiguous(found.iter().map(|i| &self.items[*i]).collect()),
            },
        }
    }

    /// As `resolve`, giving indices into `items`; `Err` names an unknown
    /// system.
    pub fn indices(&self, from_system: &str, reference: &str) -> Result<Vec<usize>, String> {
        let (system, id) = match reference.split_once(':') {
            Some((s, id)) => (s.trim(), id.trim()),
            None => (from_system, reference.trim()),
        };
        if self.system(system).is_none() {
            return Err(system.to_string());
        }
        Ok((0..self.items.len())
            .filter(|&n| {
                let i = &self.items[n];
                i.system == system
                    && match i.kind {
                        Kind::Ticket | Kind::Draft | Kind::Milestone => {
                            i.id.eq_ignore_ascii_case(id)
                        }
                        Kind::Requirement | Kind::Adr => i.id == id,
                        Kind::Design | Kind::Test => false,
                    }
            })
            .collect())
    }

    /// Where new tickets of `sys` are written, relative to the root.
    pub fn tickets_dir(&self, sys: &SystemDecl) -> PathBuf {
        rel_join(&sys.path, "backlog/tasks")
    }

    pub fn backlog_config(&self, sys: &SystemDecl) -> crate::Result<BacklogConfig> {
        BacklogConfig::read(&self.root.join(rel_join(&sys.path, "backlog/config.yml")))
    }

    /// The highest `PREFIX-n` ticket number in `system`, completed and
    /// archived tickets included, plus one (IDS-001, IDS-002).
    pub fn next_ticket_id(&self, system: &str, prefix: &str) -> String {
        let prefix = format!("{}-", prefix.to_uppercase());
        let max = self
            .items_of(system)
            .filter(|i| i.kind == Kind::Ticket)
            .filter_map(|i| {
                i.id.to_uppercase()
                    .strip_prefix(&prefix)?
                    .parse::<u64>()
                    .ok()
            })
            .max()
            .unwrap_or(0);
        format!("{prefix}{}", max + 1)
    }

    /// Writes `text` to `path` (relative to the root) through a temporary
    /// file renamed into place. `expected` is the content read before the
    /// edit; if the file now differs, nothing is written. `None` creates the
    /// file and refuses to replace an existing one.
    pub fn write(&self, path: &Path, expected: Option<&str>, text: &str) -> crate::Result<()> {
        let abs = self.root.join(path);
        let io = |source| crate::Error::Io {
            path: path.to_path_buf(),
            source,
        };
        match expected {
            Some(old) => {
                if fs::read_to_string(&abs).map_err(io)? != old {
                    return Err(crate::Error::Changed(path.to_path_buf()));
                }
            }
            None if abs.exists() => return Err(crate::Error::Exists(path.to_path_buf())),
            None => {
                if let Some(dir) = abs.parent() {
                    fs::create_dir_all(dir).map_err(io)?;
                }
            }
        }
        let name = abs.file_name().unwrap_or_default().to_string_lossy();
        let tmp = abs.with_file_name(format!(".{name}.devkit-tmp"));
        fs::write(&tmp, text).map_err(io)?;
        fs::rename(&tmp, &abs).map_err(|e| {
            let _ = fs::remove_file(&tmp);
            io(e)
        })
    }

    fn discover(&mut self, sys: &SystemDecl) {
        for (dir, kind, location) in BACKLOG_DIRS {
            for path in self.md_files(sys, dir, false) {
                self.read_backlog_file(sys, path, *kind, *location);
            }
        }
        for path in self.md_files(sys, "docs/specs", false) {
            self.read_spec(sys, path);
        }
        for path in self.md_files(sys, "docs/adr", false) {
            self.read_adr(sys, path);
        }
        let design_root = rel_join(&sys.path, "docs/design");
        for path in self.md_files(sys, "docs/design", true) {
            self.read_design(sys, &design_root, path);
        }
    }

    /// `.md` files in `dir` of `sys` (relative to the root), sorted, owned by
    /// `sys`, excluding Backlog.md's `readme.md` files.
    fn md_files(&self, sys: &SystemDecl, dir: &str, recursive: bool) -> Vec<PathBuf> {
        fn walk(abs: &Path, rel: &Path, recursive: bool, out: &mut Vec<PathBuf>) {
            let Ok(entries) = fs::read_dir(abs) else {
                return;
            };
            for e in entries.flatten() {
                let name = e.file_name();
                let (a, r) = (abs.join(&name), rel.join(&name));
                if a.is_dir() {
                    if recursive {
                        walk(&a, &r, recursive, out);
                    }
                } else if r.extension().is_some_and(|x| x == "md")
                    && !name.eq_ignore_ascii_case("readme.md")
                {
                    out.push(r);
                }
            }
        }
        let rel = rel_join(&sys.path, dir);
        let mut out = Vec::new();
        walk(&self.root.join(&rel), &rel, recursive, &mut out);
        out.retain(|p| self.system_of(p).is_some_and(|s| s.name == sys.name));
        out.sort();
        out
    }

    fn read(&mut self, path: &Path) -> Option<String> {
        match fs::read_to_string(self.root.join(path)) {
            Ok(s) => Some(s),
            Err(e) => {
                self.problem(path, 1, format!("cannot read: {e}"));
                None
            }
        }
    }

    fn problem(&mut self, path: &Path, line: usize, message: String) {
        self.problems.push(Problem {
            path: path.to_path_buf(),
            line,
            message,
        });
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
    fn declare_header(&mut self, item: usize, lines: &[&str], heading: usize) {
        for (line, key, value) in header_lines(lines, heading) {
            let name = header_relation(key);
            if self.config.relation(&name).is_none() {
                continue;
            }
            for r in value.split(',').filter(|r| !r.trim().is_empty()) {
                self.declare(item, &name, r, line);
            }
        }
    }

    /// Backlog.md's `dependencies` and `parent_task_id`, and devkit's
    /// `relations:` list (LINK-003).
    fn declare_ticket(&mut self, item: usize, path: &Path, doc: &TicketDoc) {
        let Some(fm) = doc.frontmatter() else { return };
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
                Some((name, r)) if self.config.relation(name).is_some() => {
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

    fn read_backlog_file(
        &mut self,
        sys: &SystemDecl,
        path: PathBuf,
        kind: Kind,
        location: Location,
    ) {
        let Some(src) = self.read(&path) else { return };
        let doc = TicketDoc::parse(&src);
        let (id, title) = match (doc.id(), doc.title()) {
            (Ok(Some(id)), Ok(title)) => (id, title.unwrap_or_default()),
            (Ok(None), _) => return self.problem(&path, 1, "no `id` in frontmatter".into()),
            (Err(e), _) | (_, Err(e)) => return self.problem(&path, 1, e.to_string()),
        };
        self.declare_ticket(self.items.len(), &path, &doc);
        self.items.push(Item {
            system: sys.name.clone(),
            kind,
            id,
            title,
            path,
            line: 1,
            location,
            req_status: None,
        });
    }

    fn read_spec(&mut self, sys: &SystemDecl, path: PathBuf) {
        let Some(src) = self.read(&path) else { return };
        let (fm, _) = Frontmatter::split(&src);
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
            self.declare_header(self.items.len(), &lines, i);
            self.items.push(Item {
                system: sys.name.clone(),
                kind: Kind::Requirement,
                id: id.to_string(),
                title: title.to_string(),
                path: path.clone(),
                line: i + 1,
                location: Location::Active,
                req_status: Some(status),
            });
        }
    }

    fn read_adr(&mut self, sys: &SystemDecl, path: PathBuf) {
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        let digits: String = name.chars().take_while(char::is_ascii_digit).collect();
        if digits.len() != 4 || name.as_bytes().get(4) != Some(&b'-') {
            return self.problem(
                &path,
                1,
                "ADR file name must start with a 4-digit number and `-`".into(),
            );
        }
        let Some(src) = self.read(&path) else { return };
        let title = first_heading(&src)
            .map(|h| {
                h.trim_start_matches(&digits)
                    .trim_start_matches('.')
                    .trim()
                    .to_string()
            })
            .unwrap_or_default();
        self.declare_doc_header(&src);
        self.items.push(Item {
            system: sys.name.clone(),
            kind: Kind::Adr,
            id: digits,
            title,
            path,
            line: 1,
            location: Location::Active,
            req_status: None,
        });
    }

    fn read_design(&mut self, sys: &SystemDecl, design_root: &Path, path: PathBuf) {
        let Some(src) = self.read(&path) else { return };
        let id = path
            .strip_prefix(design_root)
            .unwrap_or(&path)
            .with_extension("")
            .to_string_lossy()
            .replace('\\', "/");
        self.declare_doc_header(&src);
        self.items.push(Item {
            system: sys.name.clone(),
            kind: Kind::Design,
            id,
            title: first_heading(&src).unwrap_or_default().to_string(),
            path,
            line: 1,
            location: Location::Active,
            req_status: None,
        });
    }

    /// Header lines under the `# Title` of the document about to be pushed.
    fn declare_doc_header(&mut self, src: &str) {
        let lines: Vec<&str> = src.lines().collect();
        if let Some(h) = lines.iter().position(|l| l.starts_with("# ")) {
            self.declare_header(self.items.len(), &lines, h);
        }
    }

    /// Test files matched by `sys.tests`, each an item, with a `verifies`
    /// relation to every requirement whose ID it mentions (LINK-005). Runs
    /// after every system's requirements are known.
    fn discover_tests(&mut self, sys: &SystemDecl) {
        let base = rel_join(&sys.path, "");
        let mut files: Vec<PathBuf> = sys
            .tests
            .iter()
            .flat_map(|p| glob(&self.root, &base, p))
            .filter(|p| self.system_of(p).is_some_and(|s| s.name == sys.name))
            .collect();
        files.sort();
        files.dedup();
        for path in files {
            // Binary and non-UTF-8 files hold no references.
            let Ok(text) = fs::read_to_string(self.root.join(&path)) else {
                continue;
            };
            let test = self.items.len();
            let mut seen = Vec::new();
            for (n, line) in text.lines().enumerate() {
                for token in line.split(|c: char| !(c.is_ascii_alphanumeric() || "-_:".contains(c)))
                {
                    let token = token.trim_matches(|c| c == ':' || c == '-');
                    if !looks_like_requirement(token) {
                        continue;
                    }
                    for target in self.indices(&sys.name, token).unwrap_or_default() {
                        if self.items[target].kind == Kind::Requirement && !seen.contains(&target) {
                            seen.push(target);
                            self.relations.push(Relation {
                                name: "verifies".into(),
                                from: End::Item(test),
                                to: End::Item(target),
                                path: path.clone(),
                                line: n + 1,
                            });
                        }
                    }
                }
            }
            self.items.push(Item {
                system: sys.name.clone(),
                kind: Kind::Test,
                id: path.to_string_lossy().replace('\\', "/"),
                title: String::new(),
                path,
                line: 1,
                location: Location::Active,
                req_status: None,
            });
        }
    }

    /// Resolves the declared relations into `relations`. A reference to no
    /// item is kept as `End::Missing`; `check` reports it.
    fn link(&mut self) {
        let mut out = Vec::new();
        for d in std::mem::take(&mut self.decls) {
            let Some((t, forward)) = self.config.relation(&d.name) else {
                continue;
            };
            let me = &self.items[d.item];
            for target in self.targets(&me.system, &d.reference) {
                let (from, to) = if forward {
                    (End::Item(d.item), target)
                } else {
                    (target, End::Item(d.item))
                };
                out.push(Relation {
                    name: t.name.clone(),
                    from,
                    to,
                    path: me.path.clone(),
                    line: d.line,
                });
            }
        }
        self.relations.extend(out);
    }

    /// The items `reference` names from `system`; a capability code such as
    /// `STORE` or `worker:API` names every requirement of that capability.
    fn targets(&self, system: &str, reference: &str) -> Vec<End> {
        if let Ok(found) = self.indices(system, reference) {
            if !found.is_empty() {
                return found.into_iter().map(End::Item).collect();
            }
            let (sys, code) = reference.split_once(':').unwrap_or((system, reference));
            let code = code.trim();
            if !code.is_empty() && code.chars().all(|c| c.is_ascii_uppercase()) {
                let prefix = format!("{code}-");
                let reqs: Vec<End> = (0..self.items.len())
                    .filter(|&n| {
                        let i = &self.items[n];
                        i.kind == Kind::Requirement
                            && i.system == sys.trim()
                            && i.id.starts_with(&prefix)
                    })
                    .map(End::Item)
                    .collect();
                if !reqs.is_empty() {
                    return reqs;
                }
            }
        }
        vec![End::Missing(reference.to_string())]
    }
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

/// Files under `root/base` matched by `pattern`: `/`-separated, `*` within a
/// segment, `**` across segments; a matched folder gives every file below
/// it. Paths are relative to `root`.
fn glob(root: &Path, base: &Path, pattern: &str) -> Vec<PathBuf> {
    fn dirs_below(root: &Path, dir: &Path, out: &mut Vec<PathBuf>) {
        out.push(dir.to_path_buf());
        for e in fs::read_dir(root.join(dir)).into_iter().flatten().flatten() {
            if e.path().is_dir() {
                dirs_below(root, &dir.join(e.file_name()), out);
            }
        }
    }
    fn files_below(root: &Path, p: &Path, out: &mut Vec<PathBuf>) {
        let abs = root.join(p);
        if abs.is_file() {
            out.push(p.to_path_buf());
        } else {
            for e in fs::read_dir(abs).into_iter().flatten().flatten() {
                files_below(root, &p.join(e.file_name()), out);
            }
        }
    }
    let mut current = vec![base.to_path_buf()];
    for seg in pattern.split('/').filter(|s| !s.is_empty() && *s != ".") {
        let mut next = Vec::new();
        for dir in &current {
            if seg == "**" {
                dirs_below(root, dir, &mut next);
                continue;
            }
            for e in fs::read_dir(root.join(dir)).into_iter().flatten().flatten() {
                let name = e.file_name();
                if wildcard(seg.as_bytes(), name.to_string_lossy().as_bytes()) {
                    next.push(dir.join(name));
                }
            }
        }
        current = next;
    }
    let mut out = Vec::new();
    for p in current {
        files_below(root, &p, &mut out);
    }
    out
}

/// `*` matches any run of characters; everything else matches itself.
fn wildcard(p: &[u8], s: &[u8]) -> bool {
    match p.split_first() {
        None => s.is_empty(),
        Some((b'*', rest)) => (0..=s.len()).any(|i| wildcard(rest, &s[i..])),
        Some((c, rest)) => s.first() == Some(c) && wildcard(rest, &s[1..]),
    }
}

fn rel_join(base: &Path, dir: &str) -> PathBuf {
    if base == Path::new(".") {
        PathBuf::from(dir)
    } else {
        base.join(dir)
    }
}

/// `### AUTH-003: Title` at any heading level.
fn requirement_heading(line: &str) -> Option<(&str, &str)> {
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

fn first_heading(src: &str) -> Option<&str> {
    src.lines()
        .find_map(|l| l.strip_prefix("# "))
        .map(str::trim)
}
