//! A system's Backlog.md settings, and the names and dates Backlog.md writes.

use crate::{Error, Result};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};
use yaml_rust2::{Yaml, YamlLoader};

/// The parts of `backlog/config.yml` that ticket commands use.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BacklogConfig {
    pub task_prefix: String,
    pub statuses: Vec<String>,
    pub default_status: String,
    pub labels: Vec<String>,
    pub definition_of_done: Vec<String>,
    /// The web UI's port and whether `serve` opens a browser.
    pub default_port: u16,
    pub auto_open_browser: bool,
    /// Whether ticket commands commit what they change, and whether that
    /// commit skips git hooks (CLI-010).
    pub auto_commit: bool,
    pub bypass_git_hooks: bool,
}

impl Default for BacklogConfig {
    fn default() -> Self {
        BacklogConfig {
            task_prefix: "task".into(),
            statuses: vec!["To Do".into(), "In Progress".into(), "Done".into()],
            default_status: "To Do".into(),
            labels: Vec::new(),
            definition_of_done: Vec::new(),
            default_port: 6420,
            auto_open_browser: true,
            auto_commit: false,
            bypass_git_hooks: false,
        }
    }
}

impl BacklogConfig {
    /// Reads `path`; a missing file gives Backlog.md's defaults.
    pub fn read(path: &Path) -> Result<BacklogConfig> {
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(source) => {
                return Err(Error::Io {
                    path: path.to_path_buf(),
                    source,
                });
            }
        };
        Self::parse(&text).map_err(|message| Error::Config {
            path: path.to_path_buf(),
            message,
        })
    }

    /// Reads the text of a `config.yml`.
    pub fn parse(text: &str) -> std::result::Result<BacklogConfig, String> {
        let docs = YamlLoader::load_from_str(text).map_err(|e| e.to_string())?;
        let Some(y) = docs.first() else {
            return Ok(Self::default());
        };
        let list = |k: &str| match &y[k] {
            Yaml::Array(a) => a
                .iter()
                .filter_map(|v| v.as_str().map(String::from))
                .collect(),
            _ => Vec::new(),
        };
        let d = Self::default();
        let statuses = list("statuses");
        Ok(BacklogConfig {
            task_prefix: y["task_prefix"]
                .as_str()
                .map_or(d.task_prefix, String::from),
            statuses: if statuses.is_empty() {
                d.statuses
            } else {
                statuses
            },
            default_status: y["default_status"]
                .as_str()
                .map_or(d.default_status, String::from),
            labels: list("labels"),
            definition_of_done: list("definition_of_done"),
            default_port: y["default_port"]
                .as_i64()
                .and_then(|p| u16::try_from(p).ok())
                .unwrap_or(d.default_port),
            auto_open_browser: y["auto_open_browser"]
                .as_bool()
                .unwrap_or(d.auto_open_browser),
            auto_commit: y["auto_commit"].as_bool().unwrap_or(d.auto_commit),
            bypass_git_hooks: y["bypass_git_hooks"]
                .as_bool()
                .unwrap_or(d.bypass_git_hooks),
        })
    }

    /// The configured spelling of `status`, matched regardless of case.
    pub fn status(&self, status: &str) -> Option<&str> {
        self.statuses
            .iter()
            .find(|s| s.eq_ignore_ascii_case(status.trim()))
            .map(String::as_str)
    }

    /// `3` becomes `TASK-3`; anything else is returned as given.
    pub fn ticket_id(&self, reference: &str) -> String {
        let r = reference.trim();
        if !r.is_empty() && r.chars().all(|c| c.is_ascii_digit()) {
            format!("{}-{r}", self.task_prefix.to_uppercase())
        } else {
            r.to_string()
        }
    }
}

/// Backlog.md's file name for a ticket: `task-12 - Title-in-words.md`.
pub fn ticket_file_name(id: &str, title: &str) -> String {
    let slug: String = title
        .trim()
        .chars()
        .filter_map(|c| match c {
            c if c.is_alphanumeric() || "-_.".contains(c) => Some(c),
            c if c.is_whitespace() || c == '/' || c == '\\' => Some('-'),
            _ => None,
        })
        .collect();
    format!("{} - {slug}.md", id.to_lowercase())
}

/// The current UTC time as Backlog.md writes it: `2026-11-12T19:27:00Z`.
pub fn now_utc() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs()) as i64;
    utc(secs)
}

fn utc(secs: i64) -> String {
    let (days, rem) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    // Civil date from days since 1970-01-01 (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:00Z",
        rem / 3600,
        rem % 3600 / 60
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_name_follows_backlog() {
        assert_eq!(
            ticket_file_name("TASK-1", "Probe: a, b/c it's"),
            "task-1 - Probe-a-b-c-its.md"
        );
        assert_eq!(
            ticket_file_name("TASK-14", "flow: backend selection and trailers"),
            "task-14 - flow-backend-selection-and-trailers.md"
        );
    }

    #[test]
    fn utc_dates() {
        assert_eq!(utc(0), "1970-01-01T00:00:00Z");
        assert_eq!(utc(11_017 * 86_400 + 3_725), "2000-03-01T01:02:00Z");
    }

    #[test]
    fn statuses_and_ids() {
        let c = BacklogConfig::default();
        assert_eq!(c.status("in progress"), Some("In Progress"));
        assert_eq!(c.status("Review"), None);
        assert_eq!(c.ticket_id("3"), "TASK-3");
        assert_eq!(c.ticket_id("task-3"), "task-3");
    }
}
