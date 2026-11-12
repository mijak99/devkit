//! devkit core: the item model and lossless reading and writing of item files.

pub mod body;
pub mod frontmatter;
pub mod ticket;
mod yaml;

pub use body::{Body, CheckItem, Checklist, Section};
pub use frontmatter::{Frontmatter, Value};
pub use ticket::TicketDoc;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("frontmatter key `{key}` is not valid YAML: {message}")]
    Yaml { key: String, message: String },
    #[error("{checklist} item #{index} does not exist")]
    NoSuchItem { checklist: &'static str, index: u32 },
}

pub type Result<T> = std::result::Result<T, Error>;
