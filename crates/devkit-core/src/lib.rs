//! devkit core: the item model and lossless reading and writing of item files.

pub mod backlog;
pub mod body;
pub mod check;
pub mod commits;
pub mod config;
pub mod frontmatter;
pub mod git;
pub mod item;
pub mod migrate;
pub mod planning;
pub mod plans;
pub mod relations;
pub mod releases;
pub mod renumber;
pub mod search;
pub mod settings;
pub mod star;
pub mod ticket;
pub mod tickets;
pub mod workspace;
mod yaml;

pub use backlog::BacklogConfig;
pub use body::{Body, CheckItem, Checklist, Section};
pub use config::{Config, SystemDecl};
pub use frontmatter::{Frontmatter, Value};
pub use item::{Item, Kind, Location, Problem, ReqStatus};
pub use relations::{End, Link, Relation, RelationType};
pub use ticket::TicketDoc;
pub use workspace::{OpenError, Resolution, Workspace};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("frontmatter key `{key}` is not valid YAML: {message}")]
    Yaml { key: String, message: String },
    #[error("{checklist} item #{index} does not exist")]
    NoSuchItem { checklist: &'static str, index: u32 },
    #[error("{}: {source}", path.display())]
    Io {
        path: std::path::PathBuf,
        source: std::io::Error,
    },
    #[error("{}: {message}", path.display())]
    Config {
        path: std::path::PathBuf,
        message: String,
    },
    #[error("{} changed on disk after it was read", .0.display())]
    Changed(std::path::PathBuf),
    #[error("{} already exists", .0.display())]
    Exists(std::path::PathBuf),
    #[error("{}", crate::migrate::newer(*.0, crate::migrate::SCHEMA))]
    NewerSchema(u32),
}

pub type Result<T> = std::result::Result<T, Error>;
