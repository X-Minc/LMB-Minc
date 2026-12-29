//! Keep originals until the entire batch has been installed.
use super::{safe_rel_path, sha256_file_hex};
use crate::{atomic, inside, no_link};
use anyhow::{Context, Result, bail, ensure};
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
};

pub(super) fn digest(path: &Path) -> Result<Option<String>> {
    if !path.try_exists()? {
        return Ok(None);
    }
    no_link(path)?;
    ensure!(path.is_file(), "Expected a file: {}", path.display());
    Ok(Some(sha256_file_hex(path)?))
}

struct Original {
    path: PathBuf,
    copy: Option<PathBuf>,
}

pub(super) struct Transaction {
    root: PathBuf,
    store: Option<tempfile::TempDir>,
    seen: BTreeSet<String>,
    originals: Vec<Original>,
    dirs: Vec<PathBuf>,
}

impl Transaction {
    pub(super) fn run<T>(
        root: &Path,
        task: impl FnOnce(&mut Self) -> Result<T>,
    ) -> Result<(T, Option<PathBuf>)> {
        let mut tx = Self {
            root: root.into(),
            store: None,
            seen: BTreeSet::new(),
            originals: Vec::new(),
            dirs: Vec::new(),
        };
        match task(&mut tx) {
            Ok(result) => {
                tx.originals.clear();
                tx.dirs.clear();
                Ok((result, tx.store.take().map(|s| s.keep())))
            }
            Err(e) => {
                let failures = tx.restore();
                if failures.is_empty() {
                    return Err(e);
                }
                let path = tx.store.take().map_or(root.to_owned(), |s| s.keep());
                bail!(
                    "Rollback incomplete: {} ({}) · {e:#}",
                    failures.join(", "),
                    path.display()
                )
            }
        }
    }

    pub(super) fn protect(&mut self, rel: &Path) -> Result<PathBuf> {
        let rel = safe_rel_path(rel)?;
        let path = inside(&self.root, &rel)?;
        let key = rel.to_string_lossy().replace('\\', "/").to_lowercase();
        if !self.seen.insert(key) {
            return Ok(path);
        }
        let copy = if let Some(old) = digest(&path)? {
            ensure!(
                !path.metadata()?.permissions().readonly(),
                "Read-only file: {}",
                rel.display()
            );
            if self.store.is_none() {
                let parent = inside(&self.root, Path::new("mod-backups"))?;
                fs::create_dir_all(&parent)?;
                self.store = Some(
                    tempfile::Builder::new()
                        .prefix("import-")
                        .tempdir_in(parent)?,
                );
            }
            let to = self.store.as_ref().unwrap().path().join(&rel);
            fs::create_dir_all(to.parent().context("Backup directory")?)?;
            fs::copy(&path, &to)?;
            ensure!(
                sha256_file_hex(&to)? == old,
                "Backup verification failed: {}",
                rel.display()
            );
            Some(to)
        } else {
            None
        };
        self.originals.push(Original {
            path: path.clone(),
            copy,
        });
        Ok(path)
    }

    pub(super) fn write(&mut self, rel: &Path, data: &[u8]) -> Result<()> {
        let target = self.protect(rel)?;
        let parent = target.parent().context("Mod directory")?;
        let mut dirs: Vec<_> = parent.ancestors().take_while(|p| !p.exists()).collect();
        while let Some(dir) = dirs.pop() {
            fs::create_dir(dir)?;
            self.dirs.push(dir.to_owned());
        }
        no_link(parent)?;
        atomic(&target, data).with_context(|| format!("Cannot install {}", rel.display()))
    }

    fn restore(&mut self) -> Vec<String> {
        let mut errors = Vec::new();
        for orig in self.originals.drain(..).rev() {
            let result = (|| -> Result<()> {
                if let Some(saved) = orig.copy {
                    let bytes = fs::read(saved)?;
                    if fs::read(&orig.path).ok().as_deref() != Some(bytes.as_slice()) {
                        atomic(&orig.path, &bytes)?;
                    }
                } else if orig.path.try_exists()? {
                    no_link(&orig.path)?;
                    fs::remove_file(&orig.path)?;
                }
                Ok(())
            })();
            if result.is_err() {
                errors.push(orig.path.display().to_string());
            }
        }
        for dir in self.dirs.drain(..).rev() {
            let _ = fs::remove_dir(dir);
        }
        errors
    }
}

impl Drop for Transaction {
    fn drop(&mut self) {
        if !self.restore().is_empty()
            && let Some(dir) = self.store.take()
        {
            let _ = dir.keep();
        }
    }
}
