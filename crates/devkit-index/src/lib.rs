//! The disposable SQLite index under `.devkit/` (ADR 0006), and graph
//! queries over a workspace's relations.

mod cache;
mod graph;

pub use cache::open;
pub use graph::{Dir, Hit, Row, Step, matrix, trace};
