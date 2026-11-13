//! `devkit.toml`: the repository's schema version and declared systems.

use crate::relations::{self, KINDS, RelationType};
use serde::Deserialize;
use std::path::{Component, Path, PathBuf};

pub const FILE_NAME: &str = "devkit.toml";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub schema: u32,
    pub profile: Option<String>,
    pub systems: Vec<SystemDecl>,
    /// The default relation types with the configured ones applied.
    pub relations: Vec<RelationType>,
    /// Words and phrases that mark change wording in specs and design
    /// documents (CHECK-006).
    pub end_state_words: Vec<String>,
    /// ADR changes up to this git revision are not checked (CHECK-004).
    pub adr_baseline: Option<String>,
}

/// CHECK-006's default list.
pub const END_STATE_WORDS: &[&str] = &[
    "previously",
    "used to",
    "no longer",
    "now",
    "replaces",
    "before this change",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SystemDecl {
    pub name: String,
    /// Relative to the repository root, normalised (`.` for the root).
    pub path: PathBuf,
    pub tag: Option<String>,
    /// Test file patterns relative to `path`, `/`-separated.
    pub tests: Vec<String>,
}

impl Config {
    /// The type `name` spells, and whether it is the type's name (`true`)
    /// rather than its reverse name. Matched regardless of case.
    pub fn relation(&self, name: &str) -> Option<(&RelationType, bool)> {
        let name = name.trim();
        self.relations.iter().find_map(|t| {
            if t.name.eq_ignore_ascii_case(name) {
                Some((t, true))
            } else if t.reverse.eq_ignore_ascii_case(name) {
                Some((t, false))
            } else {
                None
            }
        })
    }
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ConfigError {
    #[error("devkit.toml: {0}")]
    Syntax(String),
    #[error("devkit.toml declares no systems")]
    NoSystems,
    #[error("devkit.toml: system name `{0}` must be letters, digits, `-` or `_`")]
    BadName(String),
    #[error("devkit.toml: system `{0}` is declared twice")]
    DuplicateName(String),
    #[error("devkit.toml: systems `{0}` and `{1}` have the same path")]
    DuplicatePath(String, String),
    #[error("devkit.toml: path of system `{0}` must be relative and inside the repository")]
    BadPath(String),
    #[error("devkit.toml: `tests` of system `{0}` must be relative and inside the repository")]
    BadTests(String),
    #[error("devkit.toml: relation type `{0}`: {1}")]
    BadRelation(String, String),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Raw {
    schema: u32,
    profile: Option<String>,
    #[serde(default)]
    system: Vec<RawSystem>,
    #[serde(default)]
    relation: Vec<RelationType>,
    #[serde(default)]
    check: RawCheck,
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct RawCheck {
    end_state_words: Option<Vec<String>>,
    adr_baseline: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawSystem {
    name: String,
    path: String,
    tag: Option<String>,
    tests: Option<Vec<String>>,
}

impl Config {
    pub fn parse(text: &str) -> Result<Config, ConfigError> {
        let raw: Raw =
            toml::from_str(text).map_err(|e| ConfigError::Syntax(e.message().to_string()))?;
        if raw.system.is_empty() {
            return Err(ConfigError::NoSystems);
        }
        let mut systems: Vec<SystemDecl> = Vec::new();
        for s in raw.system {
            if s.name.is_empty()
                || !s
                    .name
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
            {
                return Err(ConfigError::BadName(s.name));
            }
            let path = normalise(&s.path).ok_or_else(|| ConfigError::BadPath(s.name.clone()))?;
            if let Some(other) = systems.iter().find(|o| o.name == s.name) {
                return Err(ConfigError::DuplicateName(other.name.clone()));
            }
            if let Some(other) = systems.iter().find(|o| o.path == path) {
                return Err(ConfigError::DuplicatePath(other.name.clone(), s.name));
            }
            let tests = s
                .tests
                .unwrap_or_else(|| vec!["tests".into()])
                .iter()
                .map(|t| normalise(t).map(|p| p.to_string_lossy().replace('\\', "/")))
                .collect::<Option<Vec<_>>>()
                .ok_or_else(|| ConfigError::BadTests(s.name.clone()))?;
            systems.push(SystemDecl {
                name: s.name,
                path,
                tag: s.tag,
                tests,
            });
        }
        Ok(Config {
            schema: raw.schema,
            profile: raw.profile,
            systems,
            relations: merge_relations(raw.relation)?,
            end_state_words: raw
                .check
                .end_state_words
                .unwrap_or_else(|| END_STATE_WORDS.iter().map(|w| w.to_string()).collect()),
            adr_baseline: raw.check.adr_baseline,
        })
    }
}

/// The defaults with `configured` added; one named like a default replaces
/// it. Every name and reverse name must be unique, a symmetric type's own
/// pair excepted, so a name always says which type and direction it means.
fn merge_relations(configured: Vec<RelationType>) -> Result<Vec<RelationType>, ConfigError> {
    let mut types = relations::default_types();
    for t in configured {
        let bad = |m: &str| ConfigError::BadRelation(t.name.clone(), m.into());
        if t.name.trim().is_empty() || t.reverse.trim().is_empty() {
            return Err(bad("name and reverse must not be empty"));
        }
        if let Some(k) = t
            .from
            .iter()
            .chain(&t.to)
            .find(|k| !KINDS.contains(&k.as_str()))
        {
            return Err(bad(&format!(
                "unknown kind `{k}`; kinds: {}",
                KINDS.join(", ")
            )));
        }
        types.retain(|d| !d.name.eq_ignore_ascii_case(&t.name));
        types.push(t);
    }
    let mut seen: Vec<(String, &str)> = Vec::new();
    for t in &types {
        let mut names = vec![t.name.to_lowercase()];
        if !t.reverse.eq_ignore_ascii_case(&t.name) {
            names.push(t.reverse.to_lowercase());
        }
        for n in names {
            if let Some((_, other)) = seen.iter().find(|(s, _)| *s == n) {
                return Err(ConfigError::BadRelation(
                    t.name.clone(),
                    format!("`{n}` is already a name of `{other}`"),
                ));
            }
            seen.push((n, &t.name));
        }
    }
    Ok(types)
}

/// A relative path with `.` and empty parts removed; `None` if absolute or
/// leaving the repository.
pub(crate) fn normalise(p: &str) -> Option<PathBuf> {
    let mut out = PathBuf::new();
    for c in Path::new(p).components() {
        match c {
            Component::Normal(part) => out.push(part),
            Component::CurDir => {}
            _ => return None,
        }
    }
    Some(if out.as_os_str().is_empty() {
        PathBuf::from(".")
    } else {
        out
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_systems() {
        let c = Config::parse(
            "schema = 1\nprofile = \"flow@1\"\n[[system]]\nname = \"meshar\"\npath = \".\"\n[[system]]\nname = \"worker\"\npath = \"./worker/\"\ntag = \"worker/v{version}\"\n",
        )
        .unwrap();
        assert_eq!(c.schema, 1);
        assert_eq!(c.systems[0].path, PathBuf::from("."));
        assert_eq!(c.systems[1].path, PathBuf::from("worker"));
        assert_eq!(c.systems[1].tag.as_deref(), Some("worker/v{version}"));
        assert_eq!(c.systems[0].tests, ["tests"]);
    }

    // LINK-001, LINK-002, LINK-005
    #[test]
    fn relation_types_and_tests() {
        let base = "schema = 1\n[[system]]\nname = \"a\"\npath = \".\"\ntests = [\"crates/*/tests/*.rs\"]\n";
        let c = Config::parse(base).unwrap();
        assert_eq!(c.systems[0].tests, ["crates/*/tests/*.rs"]);
        assert_eq!(c.relations, relations::default_types());
        assert_eq!(
            c.relation("Blocked By").map(|(t, f)| (t.name.as_str(), f)),
            Some(("blocks", false))
        );
        let custom = "[[relation]]\nname = \"mitigates\"\nreverse = \"mitigated by\"\nfrom = [\"ticket\"]\nto = [\"requirement\"]\n[[relation]]\nname = \"blocks\"\nreverse = \"holds up\"\nfrom = [\"any\"]\nto = [\"any\"]\n";
        let c = Config::parse(&format!("{base}{custom}")).unwrap();
        assert_eq!(c.relations.len(), relations::default_types().len() + 1);
        assert_eq!(c.relation("mitigated by").unwrap().0.name, "mitigates");
        assert_eq!(c.relation("holds up").unwrap().0.name, "blocks");
        assert!(c.relation("blocked by").is_none());
        let clash = "[[relation]]\nname = \"waits\"\nreverse = \"child\"\nfrom = [\"any\"]\nto = [\"any\"]\n";
        assert!(matches!(
            Config::parse(&format!("{base}{clash}")),
            Err(ConfigError::BadRelation(..))
        ));
        let kind =
            "[[relation]]\nname = \"x\"\nreverse = \"y\"\nfrom = [\"bug\"]\nto = [\"any\"]\n";
        assert!(matches!(
            Config::parse(&format!("{base}{kind}")),
            Err(ConfigError::BadRelation(..))
        ));
        assert!(matches!(
            Config::parse(
                "schema = 1\n[[system]]\nname = \"a\"\npath = \".\"\ntests = [\"../x\"]\n"
            ),
            Err(ConfigError::BadTests(_))
        ));
    }

    #[test]
    fn rejects_invalid_declarations() {
        let sys = |n: &str, p: &str| format!("[[system]]\nname = \"{n}\"\npath = \"{p}\"\n");
        let cfg = |s: String| Config::parse(&format!("schema = 1\n{s}"));
        assert_eq!(Config::parse("schema = 1\n"), Err(ConfigError::NoSystems));
        assert!(matches!(cfg(sys("a b", ".")), Err(ConfigError::BadName(_))));
        assert!(matches!(
            cfg(sys("a", ".") + &sys("a", "x")),
            Err(ConfigError::DuplicateName(_))
        ));
        assert!(matches!(
            cfg(sys("a", "x") + &sys("b", "./x")),
            Err(ConfigError::DuplicatePath(..))
        ));
        assert!(matches!(
            cfg(sys("a", "../x")),
            Err(ConfigError::BadPath(_))
        ));
        assert!(matches!(cfg(sys("a", "/x")), Err(ConfigError::BadPath(_))));
        assert!(matches!(
            Config::parse("schema = 1\nsystems = 2\n"),
            Err(ConfigError::Syntax(_))
        ));
    }
}
