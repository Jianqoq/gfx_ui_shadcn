//! Preflight every destination before writing; restore prior bytes on a failed write.
use anyhow::{Context, Result, ensure};
use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};
static NEXT: AtomicU64 = AtomicU64::new(0);
#[derive(Clone)]
pub struct WriteFile {
    pub path: PathBuf,
    pub before: Option<Vec<u8>>,
    pub after: Vec<u8>,
}
pub fn confined(root: &Path, path: &Path) -> Result<()> {
    ensure!(
        path.starts_with(root),
        "destination escapes package: {}",
        path.display()
    );
    let mut existing = path;
    while !existing.exists() {
        existing = existing
            .parent()
            .context("destination has no existing parent")?;
    }
    ensure!(
        existing.canonicalize()?.starts_with(root),
        "destination traverses a link outside package: {}",
        path.display()
    );
    Ok(())
}
pub fn read(path: &Path) -> Result<Option<Vec<u8>>> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error).with_context(|| format!("read {}", path.display())),
    }
}
fn atomic_write(path: &Path, bytes: &[u8]) -> Result<()> {
    let parent = path.parent().context("destination parent")?;
    fs::create_dir_all(parent)?;
    let sequence = NEXT.fetch_add(1, Ordering::Relaxed);
    let temporary = parent.join(format!(
        ".gfx-ui-shadcn-{}-{sequence}.tmp",
        std::process::id()
    ));
    let result = (|| -> Result<()> {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temporary, path).with_context(|| format!("replace {}", path.display()))?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}
pub fn apply(root: &Path, files: &[WriteFile]) -> Result<()> {
    apply_with(root, files, atomic_write)
}
fn apply_with(
    root: &Path,
    files: &[WriteFile],
    write: impl Fn(&Path, &[u8]) -> Result<()>,
) -> Result<()> {
    for file in files {
        confined(root, &file.path)?;
        ensure!(
            read(&file.path)? == file.before,
            "file changed while planning: {}",
            file.path.display()
        );
    }
    for (index, file) in files.iter().enumerate() {
        if let Err(error) = write(&file.path, &file.after) {
            let mut rollback_errors = Vec::new();
            for previous in files[..index].iter().rev() {
                let result = match &previous.before {
                    Some(bytes) => atomic_write(&previous.path, bytes),
                    None => fs::remove_file(&previous.path).map_err(anyhow::Error::from),
                };
                if let Err(error) = result {
                    rollback_errors.push(error.to_string());
                }
            }
            if rollback_errors.is_empty() {
                return Err(error.context("source installation rolled back"));
            }
            return Err(error.context(format!(
                "rollback also failed: {}",
                rollback_errors.join("; ")
            )));
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    #[test]
    fn an_io_failure_restores_existing_bytes_and_removes_created_files() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let a = root.join("a.rs");
        fs::write(&a, b"original").unwrap();
        let b = root.join("b.rs");
        let c = root.join("c.rs");
        let files = vec![
            WriteFile {
                path: a.clone(),
                before: Some(b"original".to_vec()),
                after: b"new".to_vec(),
            },
            WriteFile {
                path: b.clone(),
                before: None,
                after: b"created".to_vec(),
            },
            WriteFile {
                path: c,
                before: None,
                after: b"fail".to_vec(),
            },
        ];
        let count = Cell::new(0);
        assert!(
            apply_with(&root, &files, |path, data| {
                count.set(count.get() + 1);
                if count.get() == 3 {
                    anyhow::bail!("disk failure")
                }
                atomic_write(path, data)
            })
            .is_err()
        );
        assert_eq!(fs::read(a).unwrap(), b"original");
        assert!(!b.exists());
    }
    #[test]
    fn a_concurrent_edit_is_rejected_before_any_write() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let path = root.join("a.rs");
        fs::write(&path, b"user").unwrap();
        let file = WriteFile {
            path: path.clone(),
            before: Some(b"old".to_vec()),
            after: b"new".to_vec(),
        };
        assert!(apply(&root, &[file]).is_err());
        assert_eq!(fs::read(path).unwrap(), b"user");
    }
}
