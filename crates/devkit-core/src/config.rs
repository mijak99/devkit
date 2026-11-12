//! `devkit.toml`: the repository's schema version and declared systems.

use serde::Deserialize;
use std::path::{Component, Path, PathBuf};

pub const FILE_NAME: &str = "devkit.toml";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub schema: u32,
    pub profile: Option<String>,
    pub systems: Vec<SystemDecl>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SystemDecl {
    pub name: String,
    /// Relative to the repository root, normalised (`.` for the root).
    pub path: PathBuf,
    pub tag: Option<String>,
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
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Raw {
    schema: u32,
    profile: Option<String>,
    #[serde(default)]
    system: Vec<RawSystem>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawSystem {
    name: String,
    path: String,
    tag: Option<String>,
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
            systems.push(SystemDecl {
                name: s.name,
                path,
                tag: s.tag,
            });
        }
        Ok(Config {
            schema: raw.schema,
            profile: raw.profile,
            systems,
        })
    }
}

/// A relative path with `.` and empty parts removed; `None` if absolute or
/// leaving the repository.
fn normalise(p: &str) -> Option<PathBuf> {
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
