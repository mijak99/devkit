//! Writing files: one at a time, or a batch that is applied or undone as a whole.

use super::Workspace;
use std::fs;
use std::path::{Path, PathBuf};

/// One file of a `Workspace::write_all` batch, relative to the root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub path: PathBuf,
    /// The content read before the change; `None` for a file to create.
    pub expected: Option<String>,
    /// The new content; `None` deletes the file.
    pub text: Option<String>,
}

impl Workspace {
    /// Writes `text` to `path` (relative to the root) through a temporary
    /// file renamed into place. `expected` is the content read before the
    /// edit; if the file now differs, nothing is written. `None` creates the
    /// file and refuses to replace an existing one.
    pub fn write(&self, path: &Path, expected: Option<&str>, text: &str) -> crate::Result<()> {
        self.writable()?;
        let abs = self.root.join(path);
        let io = |source| crate::Error::Io {
            path: path.to_path_buf(),
            source,
        };
        match expected {
            Some(old) => {
                if fs::read_to_string(&abs).map_err(io)? != old {
                    return Err(crate::Error::Changed(path.to_path_buf()));
                }
            }
            None if abs.exists() => return Err(crate::Error::Exists(path.to_path_buf())),
            None => {
                if let Some(dir) = abs.parent() {
                    fs::create_dir_all(dir).map_err(io)?;
                }
            }
        }
        let name = abs.file_name().unwrap_or_default().to_string_lossy();
        let tmp = abs.with_file_name(format!(".{name}.devkit-tmp"));
        fs::write(&tmp, text).map_err(io)?;
        fs::rename(&tmp, &abs).map_err(|e| {
            let _ = fs::remove_file(&tmp);
            io(e)
        })
    }

    /// Applies `changes` as one operation: either every file ends up as
    /// asked, or every file is left as it was. Each change's `expected` is
    /// the content read before planning (`None`: the file must not exist).
    pub fn write_all(&self, changes: &[Change]) -> crate::Result<()> {
        self.writable()?;
        self.write_all_failing_at(changes, None)
    }

    /// Refuses writes to a repository of a newer schema than this binary
    /// knows (MIGR-002); reading it still works.
    pub fn writable(&self) -> crate::Result<()> {
        if self.config.schema > crate::migrate::SCHEMA {
            return Err(crate::Error::NewerSchema(self.config.schema));
        }
        Ok(())
    }

    /// `write_all` without the schema check, failing just before change
    /// `fail_at` is swapped in; for migrations and tests of the undo path.
    #[doc(hidden)]
    pub fn write_all_failing_at(
        &self,
        changes: &[Change],
        fail_at: Option<usize>,
    ) -> crate::Result<()> {
        let batch = Batch {
            root: &self.root,
            changes,
        };
        batch.verify()?;
        batch.stage()?;
        batch.swap(fail_at)?;
        batch.drop_backups();
        Ok(())
    }
}

/// A `write_all` batch being applied under `root`: each file's new text is
/// staged beside it, then swapped in with the original kept as a backup, so
/// that a failure can put every file back.
struct Batch<'a> {
    root: &'a Path,
    changes: &'a [Change],
}

impl Batch<'_> {
    fn abs(&self, p: &Path) -> PathBuf {
        self.root.join(p)
    }

    fn tmp(&self, p: &Path) -> PathBuf {
        sibling(&self.abs(p), "devkit-tmp")
    }

    fn bak(&self, p: &Path) -> PathBuf {
        sibling(&self.abs(p), "devkit-bak")
    }

    fn io(p: &Path, source: std::io::Error) -> crate::Error {
        crate::Error::Io {
            path: p.to_path_buf(),
            source,
        }
    }

    /// Every file is as its change expects it.
    fn verify(&self) -> crate::Result<()> {
        for c in self.changes {
            match (&c.expected, fs::read_to_string(self.abs(&c.path))) {
                (Some(old), Ok(now)) if *old == now => {}
                (None, Err(e)) if e.kind() == std::io::ErrorKind::NotFound => {}
                (None, _) => return Err(crate::Error::Exists(c.path.clone())),
                _ => return Err(crate::Error::Changed(c.path.clone())),
            }
        }
        Ok(())
    }

    /// Writes each new text beside its file; none is left behind on failure.
    fn stage(&self) -> crate::Result<()> {
        for c in self.changes {
            let Some(text) = &c.text else { continue };
            let staged = self
                .abs(&c.path)
                .parent()
                .map_or(Ok(()), fs::create_dir_all)
                .and_then(|_| fs::write(self.tmp(&c.path), text));
            if let Err(e) = staged {
                self.remove_temps();
                return Err(Self::io(&c.path, e));
            }
        }
        Ok(())
    }

    /// Moves each original aside and its new text into place; on failure the
    /// files already swapped are put back.
    fn swap(&self, fail_at: Option<usize>) -> crate::Result<()> {
        // Per change: 1 once the original is moved aside, 2 once the new
        // text is in place.
        let mut stage = vec![0u8; self.changes.len()];
        for (n, c) in self.changes.iter().enumerate() {
            if let Err(e) = self.swap_one(c, fail_at == Some(n), &mut stage[n]) {
                self.undo(&stage);
                self.remove_temps();
                return Err(Self::io(&c.path, e));
            }
        }
        Ok(())
    }

    fn swap_one(&self, c: &Change, fail: bool, stage: &mut u8) -> std::io::Result<()> {
        if fail {
            return Err(std::io::Error::other("injected failure"));
        }
        if c.expected.is_some() {
            fs::rename(self.abs(&c.path), self.bak(&c.path))?;
            *stage = 1;
        }
        if c.text.is_some() {
            fs::rename(self.tmp(&c.path), self.abs(&c.path))?;
            *stage = 2;
        }
        Ok(())
    }

    fn undo(&self, stage: &[u8]) {
        for (n, c) in self.changes.iter().enumerate().rev() {
            if stage[n] == 2 && c.text.is_some() {
                let _ = fs::remove_file(self.abs(&c.path));
            }
            if stage[n] >= 1 && c.expected.is_some() {
                let _ = fs::rename(self.bak(&c.path), self.abs(&c.path));
            }
        }
    }

    fn remove_temps(&self) {
        for c in self.changes.iter().filter(|c| c.text.is_some()) {
            let _ = fs::remove_file(self.tmp(&c.path));
        }
    }

    fn drop_backups(&self) {
        for c in self.changes.iter().filter(|c| c.expected.is_some()) {
            let _ = fs::remove_file(self.bak(&c.path));
        }
    }
}

/// `.name.ext` beside `path`.
fn sibling(path: &Path, ext: &str) -> PathBuf {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    path.with_file_name(format!(".{name}.{ext}"))
}
