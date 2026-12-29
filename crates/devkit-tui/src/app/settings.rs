//! The settings view: what WEB-009 lets a person edit, saved row by row (TUI-018).

use super::{App, Choice, Effect, Modal, Tab, Then, list};
use devkit_core::config::{self, Config};
use devkit_core::relations::{RelationType, default_types};
use devkit_core::settings::{self, BacklogSettings, SaveError, System};
use devkit_core::tickets::Saved;
use devkit_core::{BacklogConfig, SystemDecl};
use ratatui::crossterm::event::{KeyCode, KeyEvent};

/// The sections in the order of the web's Settings page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Group {
    Statuses,
    Labels,
    Milestones,
    Systems,
    Relations,
}

const GROUPS: [(Group, &str); 5] = [
    (Group::Statuses, "Statuses"),
    (Group::Labels, "Labels"),
    (Group::Milestones, "Milestones"),
    (Group::Systems, "Systems"),
    (Group::Relations, "Relation types"),
];

pub struct Row {
    pub group: Group,
    /// What names it in its section: None for the heading, and for the row
    /// that says the section is empty.
    pub key: Option<String>,
    pub text: String,
    pub heading: bool,
}

/// The settings as last read, with the texts they were read from: a file
/// that holds something else when a change is written refuses it.
#[derive(Default)]
pub struct Settings {
    pub rows: Vec<Row>,
    pub at: usize,
    yml: String,
    toml: String,
    /// Why `config.yml` and `devkit.toml` could not be read.
    yml_why: Option<String>,
    toml_why: Option<String>,
}

impl Settings {
    /// Why the file of `group` could not be read.
    fn why(&self, group: Group) -> Option<&String> {
        match group {
            Group::Statuses | Group::Labels => self.yml_why.as_ref(),
            Group::Milestones => None,
            Group::Systems | Group::Relations => self.toml_why.as_ref(),
        }
    }

    pub fn reasons(&self) -> impl Iterator<Item = &String> {
        self.yml_why.iter().chain(&self.toml_why)
    }
}

/// A change a prompt or list is open for, with the text of the file as it
/// was shown.
#[derive(Clone)]
pub struct Change {
    base: String,
    edit: Edit,
}

/// Positions are in the file as shown.
#[derive(Clone)]
enum Edit {
    /// A new one when there is no position.
    Status(Option<usize>),
    Label(Option<usize>),
    Remove(Group, usize),
    /// Lists the fields of a system or relation type.
    Fields(Group, usize),
    /// A field of one, by its position in that list.
    Field(Group, usize, usize),
    /// A new one, once its name is given.
    New(Group, Option<String>),
    Swap(usize, usize),
    Default(usize),
}

const SYSTEM_FIELDS: [&str; 3] = ["Path", "Tag pattern", "Test patterns (comma-separated)"];
const RELATION_FIELDS: [&str; 4] = [
    "Reverse name",
    "From kinds (comma-separated)",
    "To kinds (comma-separated)",
    "Name",
];

fn builtin(name: &str) -> Option<RelationType> {
    default_types().into_iter().find(|t| t.name == name)
}

fn system(s: &SystemDecl) -> System {
    System {
        name: s.name.clone(),
        path: s.path.to_string_lossy().replace('\\', "/"),
        tag: s.tag.clone(),
        tests: s.tests.clone(),
    }
}

fn new_system(name: &str, path: &str) -> System {
    System {
        name: name.into(),
        path: path.into(),
        tag: None,
        tests: Vec::new(),
    }
}

fn new_relation(name: &str, reverse: &str) -> RelationType {
    RelationType {
        name: name.into(),
        reverse: reverse.into(),
        from: vec!["any".into()],
        to: vec!["any".into()],
    }
}

fn system_fields(s: &System) -> Vec<String> {
    let tag = s.tag.clone().unwrap_or_default();
    vec![s.path.clone(), tag, s.tests.join(", ")]
}

/// The name comes last, so that a built-in type, which keeps its name, has
/// the same positions.
fn relation_fields(r: &RelationType) -> Vec<String> {
    let mut out = vec![r.reverse.clone(), r.from.join(", "), r.to.join(", ")];
    if builtin(&r.name).is_none() {
        out.push(r.name.clone());
    }
    out
}

impl App {
    /// Reads the settings again, with the cursor on the same row.
    pub(super) fn load_settings(&mut self) {
        if self.tab != Tab::Settings {
            return;
        }
        let Some(sys) = self.ws.system(&self.system) else {
            return;
        };
        let slash = |p: &std::path::Path| p.to_string_lossy().replace('\\', "/");
        let read = |path: &std::path::Path| match std::fs::read_to_string(self.root.join(path)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                (String::new(), Some(format!("{}: {e}", slash(path))))
            }
            text => (text.unwrap_or_default(), None),
        };
        let yml_path = settings::config_yml(&self.ws, sys);
        let (yml, mut yml_why) = read(&yml_path);
        let (toml, mut toml_why) = read(config::FILE_NAME.as_ref());
        let backlog = BacklogConfig::parse(&yml);
        let backlog = backlog.map_err(|e| {
            yml_why.get_or_insert(format!("{}: {e}", slash(&yml_path)));
        });
        let backlog = backlog.ok().filter(|_| yml_why.is_none());
        let config = Config::parse(&toml);
        let config = config.map_err(|e| {
            toml_why.get_or_insert(e.to_string());
        });
        let config = config.ok();
        let mut rows = Vec::new();
        for (group, title) in GROUPS {
            let file = match group {
                Group::Statuses | Group::Labels => slash(&yml_path),
                Group::Milestones => slash(&yml_path.with_file_name("milestones")),
                Group::Systems | Group::Relations => config::FILE_NAME.to_string(),
            };
            rows.push(Row {
                group,
                key: None,
                text: format!("{title}  {file}"),
                heading: true,
            });
            let found: Vec<(String, String)> = match group {
                Group::Statuses => backlog
                    .iter()
                    .flat_map(|b| {
                        b.statuses.iter().map(|s| {
                            let default = s.eq_ignore_ascii_case(&b.default_status);
                            let mark = if default { "  (default)" } else { "" };
                            (s.clone(), format!("{s}{mark}"))
                        })
                    })
                    .collect(),
                Group::Labels => backlog
                    .iter()
                    .flat_map(|b| b.labels.iter().map(|l| (l.clone(), l.clone())))
                    .collect(),
                Group::Milestones => settings::active_milestones(&self.ws, &self.system)
                    .iter()
                    .map(|m| (m.id.clone(), format!("{}  {}", m.id, m.title)))
                    .collect(),
                Group::Systems => config
                    .iter()
                    .flat_map(|c| &c.systems)
                    .map(|s| {
                        let s = system(s);
                        let mut text = format!("{}   {}", s.name, s.path);
                        if let Some(t) = &s.tag {
                            text += &format!("   tag {t}");
                        }
                        if !s.tests.is_empty() {
                            text += &format!("   tests {}", s.tests.join(", "));
                        }
                        (s.name, text)
                    })
                    .collect(),
                Group::Relations => config
                    .iter()
                    .flat_map(|c| &c.relations)
                    .map(|r| {
                        let kind = match builtin(&r.name) {
                            Some(b) if b == *r => "   built-in",
                            Some(_) => "   built-in, changed",
                            None => "",
                        };
                        let (from, to) = (r.from.join(", "), r.to.join(", "));
                        let text = format!("{} / {}   {from} -> {to}{kind}", r.name, r.reverse);
                        (r.name.clone(), text)
                    })
                    .collect(),
            };
            if found.is_empty() {
                rows.push(Row {
                    group,
                    key: None,
                    text: match group {
                        Group::Statuses | Group::Labels if yml_why.is_some() => "cannot be read",
                        Group::Systems | Group::Relations if toml_why.is_some() => "cannot be read",
                        _ => "none: c adds one",
                    }
                    .into(),
                    heading: false,
                });
            }
            rows.extend(found.into_iter().map(|(key, text)| Row {
                group,
                key: Some(key),
                text,
                heading: false,
            }));
        }
        let old = &self.settings;
        let chosen = old.rows.get(old.at).map(|r| (r.group, r.key.clone()));
        let (group, key) = chosen.unwrap_or((Group::Statuses, None));
        let near = |(n, _): &(usize, &Row)| n.abs_diff(old.at);
        // A row that is gone leaves the cursor on the nearest one of its section.
        let section = || {
            let rows = rows.iter().enumerate();
            rows.filter(|(_, r)| !r.heading && r.group == group)
        };
        let at = section()
            .find(|(_, r)| key.is_some() && r.key == key)
            .or_else(|| section().min_by_key(near))
            .map_or(0, |(n, _)| n);
        self.settings = Settings {
            rows,
            at,
            yml,
            toml,
            yml_why,
            toml_why,
        };
    }

    /// Moves the cursor by `d` rows, past headings.
    fn step_setting(&mut self, d: isize) {
        let s = &mut self.settings;
        let stops: Vec<usize> = (0..s.rows.len()).filter(|n| !s.rows[*n].heading).collect();
        let at = stops
            .iter()
            .position(|n| *n >= s.at)
            .unwrap_or(stops.len().saturating_sub(1));
        let to = at
            .saturating_add_signed(d)
            .min(stops.len().saturating_sub(1));
        s.at = stops.get(to).copied().unwrap_or(0);
    }

    /// The row the cursor is on: its section, its position there and its key.
    fn setting(&self) -> Option<(Group, usize, Option<String>)> {
        let s = &self.settings;
        let row = s.rows.get(s.at)?;
        let first = s.rows.iter().position(|r| r.group == row.group)? + 1;
        Some((row.group, s.at - first, row.key.clone()))
    }

    fn change(&self, group: Group, edit: Edit) -> Then {
        let base = match group {
            Group::Systems | Group::Relations => self.settings.toml.clone(),
            _ => self.settings.yml.clone(),
        };
        Then::Setting(Box::new(Change { base, edit }))
    }

    // ---- keys ----

    pub(super) fn settings_key(&mut self, k: KeyEvent) -> Effect {
        let page = isize::from(self.height.saturating_sub(4) as i16).max(1);
        match k.code {
            KeyCode::Esc => self.go(Tab::Board),
            KeyCode::Char('q') => return Effect::Quit,
            KeyCode::Char('?') => self.modal = Some(Modal::Help),
            KeyCode::Tab => self.next_system(),
            KeyCode::Down | KeyCode::Char('j') => self.step_setting(1),
            KeyCode::Up | KeyCode::Char('k') => self.step_setting(-1),
            KeyCode::PageDown => self.step_setting(page),
            KeyCode::PageUp => self.step_setting(-page),
            KeyCode::Char('g') | KeyCode::Home => self.step_setting(isize::MIN),
            KeyCode::Char('G') | KeyCode::End => self.step_setting(isize::MAX),
            code => {
                let Some((group, n, key)) = self.setting() else {
                    return Effect::None;
                };
                match code {
                    KeyCode::Char(c @ (']' | '[')) => {
                        let at = GROUPS.iter().position(|g| g.0 == group).unwrap_or(0);
                        let to = if c == ']' {
                            at + 1
                        } else {
                            at.saturating_sub(1)
                        };
                        let to = GROUPS[to.min(GROUPS.len() - 1)].0;
                        let head = self.settings.rows.iter().position(|r| r.group == to);
                        self.settings.at = head.map_or(0, |h| h + 1);
                    }
                    KeyCode::Char('c') => self.add_setting(group),
                    _ => {
                        if let Some(key) = key {
                            self.setting_key(code, group, n, key);
                        }
                    }
                }
            }
        }
        Effect::None
    }

    fn add_setting(&mut self, group: Group) {
        if let Some(why) = self.settings.why(group).cloned() {
            return self.notice(why, true);
        }
        let (label, then) = match group {
            Group::Statuses => ("New status", self.change(group, Edit::Status(None))),
            Group::Labels => ("New label", self.change(group, Edit::Label(None))),
            Group::Milestones => ("New milestone title", Then::Milestone),
            Group::Systems => (
                "Name of the new system",
                self.change(group, Edit::New(group, None)),
            ),
            Group::Relations => (
                "Name of the new relation type",
                self.change(group, Edit::New(group, None)),
            ),
        };
        self.prompt(label, String::new(), then);
    }

    /// The keys that act on row `n` of `group`, named `key`.
    fn setting_key(&mut self, code: KeyCode, group: Group, n: usize, key: String) {
        match (code, group) {
            (KeyCode::Enter, Group::Statuses) => {
                let then = self.change(group, Edit::Status(Some(n)));
                self.prompt("Status", key, then);
            }
            (KeyCode::Enter, Group::Labels) => {
                let then = self.change(group, Edit::Label(Some(n)));
                self.prompt("Label", key, then);
            }
            (KeyCode::Enter, Group::Milestones) => self.ask_milestone(key, false),
            (KeyCode::Enter, _) => {
                let then = self.change(group, Edit::Fields(group, n));
                self.ask_fields(group, n, then);
            }
            (KeyCode::Char('-'), Group::Milestones) => self.ask_milestone(key, true),
            (KeyCode::Char('-'), _) => {
                let mut label = format!("Remove `{key}`?");
                if group == Group::Relations
                    && let Some(b) = builtin(&key)
                {
                    let config = Config::parse(&self.settings.toml).ok();
                    if config.is_some_and(|c| c.relations.get(n) == Some(&b)) {
                        return self.notice("a built-in relation type cannot be removed", true);
                    }
                    label = format!("Set `{key}` back to the built-in relation type?");
                }
                let then = self.change(group, Edit::Remove(group, n));
                self.confirm(label, then);
            }
            (KeyCode::Char(c @ ('K' | 'J')), Group::Statuses) => {
                let to = if c == 'J' {
                    Some(n + 1)
                } else {
                    n.checked_sub(1)
                };
                let last = self
                    .settings
                    .rows
                    .iter()
                    .filter(|r| r.group == group && !r.heading);
                if let Some(to) = to.filter(|t| *t < last.count()) {
                    self.set(Edit::Swap(n, to), group);
                }
            }
            (KeyCode::Char('d'), Group::Statuses) => self.set(Edit::Default(n), group),
            _ => {}
        }
    }

    /// Makes a change that asks nothing.
    fn set(&mut self, edit: Edit, group: Group) {
        if let Then::Setting(c) = self.change(group, edit) {
            self.save_setting(*c, "");
        }
    }

    fn ask_fields(&mut self, group: Group, n: usize, then: Then) {
        let Ok(c) = Config::parse(&self.settings.toml) else {
            return;
        };
        let (label, names, values) = match group {
            Group::Systems => {
                let s = system(&c.systems[n]);
                (s.name.clone(), &SYSTEM_FIELDS[..], system_fields(&s))
            }
            _ => {
                let r = &c.relations[n];
                (r.name.clone(), &RELATION_FIELDS[..], relation_fields(r))
            }
        };
        let fixed = names.len() > values.len() || group == Group::Systems;
        self.modal = Some(Modal::Choice(Choice {
            body: match fixed {
                true => vec!["Its name cannot be changed.".into()],
                false => Vec::new(),
            },
            label,
            scroll: 0,
            top: Default::default(),
            options: names
                .iter()
                .zip(&values)
                .map(|(name, v)| format!("{name}: {v}"))
                .collect(),
            at: 0,
            then,
        }));
    }

    /// An answer to a list: the field to edit, or yes or no.
    pub(super) fn chose_setting(&mut self, c: Change, at: usize) {
        match c.edit {
            Edit::Fields(group, n) => {
                let Ok(config) = Config::parse(&c.base) else {
                    return;
                };
                let (names, values) = match group {
                    Group::Systems => (
                        &SYSTEM_FIELDS[..],
                        system_fields(&system(&config.systems[n])),
                    ),
                    _ => (&RELATION_FIELDS[..], relation_fields(&config.relations[n])),
                };
                let then = Then::Setting(Box::new(Change {
                    base: c.base,
                    edit: Edit::Field(group, n, at),
                }));
                self.prompt(names[at], values[at].clone(), then);
            }
            _ if at > 0 => self.save_setting(c, ""),
            _ => {}
        }
    }

    /// Writes the change with `text` as the answer to its prompt.
    pub(super) fn save_setting(&mut self, c: Change, text: &str) {
        let text = text.trim().to_string();
        if let Edit::New(group, None) = c.edit {
            // Refused before the second question, while the name can be corrected.
            if let Err(e) = self.check_name(group, &c.base, &text) {
                self.wrote(Err(e.into()), String::new());
                return;
            }
            let label = match group {
                Group::Systems => format!("Path of `{text}`"),
                _ => format!("Reverse name of `{text}`"),
            };
            let then = Then::Setting(Box::new(Change {
                base: c.base,
                edit: Edit::New(group, Some(text)),
            }));
            return self.prompt(&label, String::new(), then);
        }
        let before = self.settings.at;
        let (group, saved) = match self.changed(&c, &text) {
            Ok((group, key, saved)) => {
                // The cursor follows what was changed.
                if let Some(row) = self.settings.rows.get_mut(before)
                    && let Some(key) = key
                {
                    (row.group, row.key) = (group, Some(key));
                }
                (group, Ok(saved))
            }
            Err(e) => (Group::Statuses, Err(e)),
        };
        let what = GROUPS.iter().find(|g| g.0 == group).map_or("", |g| g.1);
        self.wrote(saved, format!("{what}: saved"));
    }

    /// Whether a system or relation type can be named `name`: core judges it
    /// with a second answer that nothing else has.
    fn check_name(&self, group: Group, base: &str, name: &str) -> Result<(), String> {
        let old = Config::parse(base).map_err(|e| e.to_string())?;
        let mut systems: Vec<System> = old.systems.iter().map(system).collect();
        let mut relations = old.relations;
        match group {
            Group::Systems => systems.push(new_system(name, "devkit-new-system")),
            _ => relations.push(new_relation(name, &format!("{name} (reverse)"))),
        }
        settings::devkit(&self.ws, base, &systems, &relations).map(|_| ())
    }

    /// Does the change: the section, the name of the row it leaves the cursor
    /// on when that is another, and what was written.
    fn changed(&self, c: &Change, text: &str) -> Result<(Group, Option<String>, Saved), SaveError> {
        let sys = self.ws.system(&self.system);
        let sys = sys.ok_or_else(|| format!("unknown system `{}`", self.system))?;
        let refused = |e: config::ConfigError| SaveError::Refused(e.to_string());
        let parsed = || Config::parse(&c.base).map_err(refused);
        let named = Some(text.to_string());
        let (group, key) = match &c.edit {
            Edit::Status(_) | Edit::Swap(..) | Edit::Default(_) => (Group::Statuses, named),
            Edit::Label(_) => (Group::Labels, named),
            Edit::Remove(g, _) | Edit::Fields(g, _) => (*g, None),
            // The name is the last field of a relation type.
            Edit::Field(g, _, at) => (*g, named.filter(|_| *g == Group::Relations && *at == 3)),
            Edit::New(g, name) => (*g, name.clone()),
        };
        if matches!(group, Group::Statuses | Group::Labels) {
            let old = BacklogConfig::parse(&c.base)?;
            let mut new = BacklogSettings {
                statuses: old.statuses,
                default_status: old.default_status,
                labels: old.labels,
            };
            let mut key = key;
            match c.edit {
                Edit::Status(None) => new.statuses.push(text.into()),
                Edit::Status(Some(n)) => {
                    // The default stays the same status under its new name.
                    if new.statuses[n].eq_ignore_ascii_case(&new.default_status) {
                        new.default_status = text.into();
                    }
                    new.statuses[n] = text.into();
                }
                Edit::Label(None) => new.labels.push(text.into()),
                Edit::Label(Some(n)) => new.labels[n] = text.into(),
                Edit::Swap(a, b) => {
                    key = Some(new.statuses[a].clone());
                    new.statuses.swap(a, b);
                }
                Edit::Default(n) => {
                    key = Some(new.statuses[n].clone());
                    new.default_status = new.statuses[n].clone();
                }
                Edit::Remove(Group::Labels, n) => _ = new.labels.remove(n),
                Edit::Remove(_, n) => {
                    new.statuses.remove(n);
                }
                _ => {}
            }
            // Without a default among them, the first is, as on the web.
            let is = |s: &String| s.eq_ignore_ascii_case(&new.default_status);
            if !new.statuses.iter().any(is)
                && let Some(first) = new.statuses.first()
            {
                new.default_status = first.clone();
            }
            let saved = settings::save_backlog(&self.ws, sys, &c.base, &new)?;
            return Ok((group, key, saved));
        }
        let old = parsed()?;
        let mut systems: Vec<System> = old.systems.iter().map(system).collect();
        let mut relations = old.relations;
        match &c.edit {
            Edit::Remove(Group::Systems, n) => _ = systems.remove(*n),
            Edit::Remove(_, n) => match builtin(&relations[*n].name) {
                Some(b) => relations[*n] = b,
                None => _ = relations.remove(*n),
            },
            Edit::Field(Group::Systems, n, at) => {
                let s = &mut systems[*n];
                match at {
                    0 => s.path = text.into(),
                    1 => s.tag = Some(text.to_string()).filter(|t| !t.is_empty()),
                    _ => s.tests = list(text),
                }
            }
            Edit::Field(_, n, at) => {
                let r = &mut relations[*n];
                match at {
                    0 => r.reverse = text.into(),
                    1 => r.from = list(text),
                    2 => r.to = list(text),
                    _ => r.name = text.into(),
                }
            }
            Edit::New(g, name) => {
                let name = name.clone().unwrap_or_default();
                match g {
                    Group::Systems => systems.push(new_system(&name, text)),
                    _ => relations.push(new_relation(&name, text)),
                }
            }
            _ => {}
        }
        let saved = settings::save_devkit(&self.ws, &c.base, &systems, &relations)?;
        Ok((group, key, saved))
    }
}
