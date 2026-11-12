//! devkit core: the item model and lossless reading and writing of item files.

pub mod body;
pub mod config;
pub mod frontmatter;
pub mod item;
pub mod ticket;
pub mod workspace;
mod yaml;

pub use body::{Body, CheckItem, Checklist, Section};
pub use config::{Config, SystemDecl};
pub use frontmatter::{Frontmatter, Value};
pub use item::{Item, Kind, Location, Problem, ReqStatus};
pub use ticket::TicketDoc;
pub use workspace::{OpenError, Resolution, Workspace};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("frontmatter key `{key}` is not valid YAML: {message}")]
    Yaml { key: String, message: String },
    #[error("{checklist} item #{index} does not exist")]
    NoSuchItem { checklist: &'static str, index: u32 },
}

pub type Result<T> = std::result::Result<T, Error>;
