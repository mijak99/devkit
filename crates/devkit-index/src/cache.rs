//! Per-file parse results kept in `.devkit/index.db`, keyed by path,
//! modification time and size. The files stay the only source of truth: a
//! record is reused only while its file is unchanged, and the whole index is
//! dropped when the binary, the record format or `devkit.toml` changes.

use devkit_core::workspace::{FileRecord, OpenError, SourceFile};
use devkit_core::{Config, Workspace};
use rusqlite::{Connection, params};
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::Path;

/// Bumped when `FileRecord` or the tables change shape.
const FORMAT: u32 = 4;

/// Opens the workspace at `root`, reading only the files that changed since
/// the index last saw them. If the index cannot be used, every file is read
/// and a warning is printed; the result is the same either way.
pub fn open(root: &Path) -> Result<Workspace, OpenError> {
    let (config, text) = Workspace::read_config(root)?;
    let sources = Workspace::sources(root, &config);
    let records = match records(root, &config, &text, &sources) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("warning: index under .devkit/ not used ({e}); reading every file");
            sources
                .iter()
                .map(|s| Workspace::parse(root, &config, s))
                .collect()
        }
    };
    Ok(Workspace::assemble(root.to_path_buf(), config, records))
}

fn records(
    root: &Path,
    config: &Config,
    config_text: &str,
    sources: &[SourceFile],
) -> rusqlite::Result<Vec<FileRecord>> {
    std::fs::create_dir_all(root.join(".devkit"))
        .map_err(|e| rusqlite::Error::InvalidPath(root.join(format!(".devkit: {e}"))))?;
    let mut db = Connection::open(root.join(".devkit/index.db"))?;
    db.busy_timeout(std::time::Duration::from_secs(2))?;
    db.execute_batch(
        "CREATE TABLE IF NOT EXISTS meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);
         CREATE TABLE IF NOT EXISTS files (
             path TEXT PRIMARY KEY, modified INTEGER NOT NULL, len INTEGER NOT NULL, record TEXT NOT NULL);",
    )?;
    let stamp = stamp(config_text);
    let stored: Option<String> = db
        .query_row("SELECT value FROM meta WHERE key = 'stamp'", [], |r| {
            r.get(0)
        })
        .ok();
    if stored.as_deref() != Some(stamp.as_str()) {
        db.execute_batch("DELETE FROM files")?;
        db.execute(
            "INSERT OR REPLACE INTO meta (key, value) VALUES ('stamp', ?1)",
            params![stamp],
        )?;
    }

    let mut cached: HashMap<String, (i64, i64, String)> = HashMap::new();
    {
        let mut q = db.prepare("SELECT path, modified, len, record FROM files")?;
        let rows = q.query_map([], |r| Ok((r.get(0)?, (r.get(1)?, r.get(2)?, r.get(3)?))))?;
        for row in rows {
            let (path, v): (String, (i64, i64, String)) = row?;
            cached.insert(path, v);
        }
    }

    let mut out = Vec::with_capacity(sources.len());
    let mut changed = Vec::new();
    for s in sources {
        let key = key(s);
        let len = s.len as i64;
        let hit = cached
            .remove(&key)
            .filter(|(m, l, _)| *m == s.modified && *l == len && s.modified != 0)
            .and_then(|(.., rec)| serde_json::from_str::<FileRecord>(&rec).ok());
        match hit {
            Some(rec) => out.push(rec),
            None => {
                let rec = Workspace::parse(root, config, s);
                changed.push((
                    key,
                    s.modified,
                    len,
                    serde_json::to_string(&rec).unwrap_or_default(),
                ));
                out.push(rec);
            }
        }
    }

    // Whatever is left in `cached` belongs to files that are gone.
    if !changed.is_empty() || !cached.is_empty() {
        let tx = db.transaction()?;
        {
            let mut put = tx.prepare(
                "INSERT OR REPLACE INTO files (path, modified, len, record) VALUES (?1, ?2, ?3, ?4)",
            )?;
            for (path, m, l, rec) in &changed {
                put.execute(params![path, m, l, rec])?;
            }
            let mut del = tx.prepare("DELETE FROM files WHERE path = ?1")?;
            for path in cached.keys() {
                del.execute(params![path])?;
            }
        }
        tx.commit()?;
    }
    Ok(out)
}

/// The cache key: a file is cached under its system, too, since a nested
/// system can own a path another system's location also lists.
fn key(s: &SourceFile) -> String {
    format!(
        "{}\t{}",
        s.system,
        s.path.to_string_lossy().replace('\\', "/")
    )
}

/// Changes whenever a cached record could mean something else.
fn stamp(config_text: &str) -> String {
    let mut h = DefaultHasher::new();
    config_text.hash(&mut h);
    format!("{FORMAT}:{}:{:x}", env!("CARGO_PKG_VERSION"), h.finish())
}
