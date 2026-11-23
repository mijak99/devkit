//! Request parsing, lookups and the shared error type of the handlers.

use crate::Ctx;
use devkit_core::item::{Item, Kind, Location};
use devkit_core::{SystemDecl, Workspace};
use serde::Deserialize;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::Path;

/// `%XX` and `+` decoded.
pub(crate) fn decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'%' if i + 2 < b.len() => {
                match u8::from_str_radix(std::str::from_utf8(&b[i + 1..i + 3]).unwrap_or(""), 16) {
                    Ok(v) => {
                        out.push(v);
                        i += 3;
                        continue;
                    }
                    Err(_) => out.push(b'%'),
                }
            }
            b'+' => out.push(b' '),
            c => out.push(c),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

pub(crate) fn param(query: &str, key: &str) -> Option<String> {
    query
        .split('&')
        .filter_map(|kv| kv.split_once('='))
        .find(|(k, _)| *k == key)
        .map(|(_, v)| decode(v))
}

pub(crate) fn open(ctx: &Ctx) -> Result<Workspace, (u16, String)> {
    devkit_index::open(&ctx.root).map_err(|e| (500, e.to_string()))
}

pub(crate) fn system<'a>(ws: &'a Workspace, name: &str) -> Result<&'a SystemDecl, (u16, String)> {
    ws.system(name)
        .ok_or_else(|| (404, format!("unknown system `{name}`")))
}

pub(crate) fn ticket<'a>(
    ws: &'a Workspace,
    system: &str,
    id: &str,
) -> Result<&'a Item, (u16, String)> {
    let found: Vec<&Item> = ws
        .indices(system, id)
        .map_err(|s| (404, format!("unknown system `{s}`")))?
        .into_iter()
        .map(|n| &ws.items[n])
        .filter(|i| i.kind == Kind::Ticket)
        .collect();
    match found.as_slice() {
        [one] => Ok(one),
        [] => Err((404, format!("no ticket {system}:{id}"))),
        _ => Err((
            409,
            format!("{system}:{id} names several tickets; renumber one with `devkit renumber`"),
        )),
    }
}

pub(crate) fn read(ws: &Workspace, item: &Item) -> Result<String, (u16, String)> {
    std::fs::read_to_string(ws.root.join(&item.path))
        .map_err(|e| (500, format!("{}: {e}", item.path.display())))
}

/// A hash of a file's content: what an edit says it was based on.
pub(crate) fn version(text: &str) -> String {
    let mut h = DefaultHasher::new();
    text.hash(&mut h);
    format!("{:016x}", h.finish())
}

pub(crate) fn location(l: Location) -> &'static str {
    match l {
        Location::Active => "active",
        Location::Completed => "completed",
        Location::Archived => "archived",
    }
}

pub(crate) fn parse<'a, T: Deserialize<'a>>(body: &'a str) -> Result<T, (u16, String)> {
    serde_json::from_str(body).map_err(|e| (400, format!("bad request: {e}")))
}

pub(crate) fn file_text(ws: &Workspace, path: &Path) -> Result<String, (u16, String)> {
    match std::fs::read_to_string(ws.root.join(path)) {
        Ok(t) => Ok(t),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(e) => Err((500, format!("{}: {e}", path.display()))),
    }
}
