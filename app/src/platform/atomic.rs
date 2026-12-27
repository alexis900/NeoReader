//! Atomic file replacement helpers for NeoReader's private persistence.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

fn temp_prefix(file_name: &str) -> String {
    format!(".{file_name}.tmp.")
}

fn create_temp(path: &Path) -> io::Result<(PathBuf, File)> {
    let parent = path
        .parent()
        .filter(|dir| !dir.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let name = path
        .file_name()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "path has no file name"))?;
    let name = name.to_string_lossy();
    let prefix = temp_prefix(&name);
    let pid = std::process::id();
    for _ in 0..64 {
        let serial = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let candidate = parent.join(format!("{prefix}{pid}.{serial}"));
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&candidate)
        {
            Ok(file) => {
                return Ok((candidate, file));
            }
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(err) => return Err(err),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "could not create a unique temporary file",
    ))
}

/// Remove abandoned `.name.tmp.*` files left by an interrupted atomic write.
pub(crate) fn cleanup_orphaned_temps(dir: &Path) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some((target, suffix)) = name.to_str().and_then(|n| n.split_once(".tmp.")) else {
            continue;
        };
        if !matches!(
            target,
            ".progress.tsv"
                | ".settings.tsv"
                | ".bookmarks.tsv"
                | ".highlights.tsv"
                | ".last_read.txt"
        ) {
            continue;
        }
        let Some((pid, serial)) = suffix.split_once('.') else {
            continue;
        };
        let (Ok(pid), Ok(serial)) = (pid.parse::<i32>(), serial.parse::<u64>()) else {
            continue;
        };
        if pid <= 0 || suffix != format!("{pid}.{serial}") {
            continue;
        }
        // Signal zero checks existence only. Keep files on permission errors.
        if unsafe { libc::kill(pid, 0) } == -1
            && io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH)
            && entry.file_type().is_ok_and(|ty| ty.is_file())
        {
            let _ = fs::remove_file(entry.path());
        }
    }
}

fn sync_parent_dir(parent: &Path) {
    // Directory fsync is best-effort: some mounted filesystems (e.g. vfat)
    // do not support it, but ext4/tmpfs benefit from it.
    if let Ok(dir) = File::open(parent) {
        let _ = dir.sync_all();
    }
}

/// Write `bytes` to `path` via a same-directory temp file, fsync and rename.
/// On any failure the previous target file is left untouched and the temp
/// file is removed.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let parent = path
        .parent()
        .filter(|dir| !dir.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent)?;
    let (tmp, mut file) = create_temp(path)?;
    let result = (|| -> io::Result<()> {
        file.write_all(bytes)?;
        file.flush()?;
        file.sync_all()?;
        drop(file);
        fs::rename(&tmp, path)?;
        sync_parent_dir(parent);
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir(name: &str) -> PathBuf {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "neoreader-atomic-{name}-{}-{stamp}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn writes_atomically_and_replaces_existing_content() {
        let dir = temp_dir("replace");
        let path = dir.join("settings.tsv");
        write_atomic(&path, b"first\n").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"first\n");
        write_atomic(&path, b"second\n").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"second\n");
        let leftovers: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .filter(|entry| entry.file_name().to_string_lossy().contains(".tmp."))
            .collect();
        assert!(leftovers.is_empty());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn cleans_orphaned_temporary_files() {
        let dir = temp_dir("stale");
        let path = dir.join("progress.tsv");
        let stale = dir.join(".progress.tsv.tmp.2147483647.9");
        fs::write(&stale, b"partial").unwrap();
        let stale_other = dir.join(".highlights.tsv.tmp.old");
        fs::write(&stale_other, b"partial").unwrap();
        let unrelated = dir.join(".other.tmp.2147483647.9");
        fs::write(&unrelated, b"keep").unwrap();
        let (active, _file) = create_temp(&path).unwrap();
        write_atomic(&path, b"ok\n").unwrap();
        cleanup_orphaned_temps(&dir);
        assert!(!stale.exists());
        assert!(active.exists());
        assert!(unrelated.exists());
        assert!(stale_other.exists());
        assert_eq!(fs::read(&path).unwrap(), b"ok\n");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn rename_failure_preserves_previous_target_and_removes_temp() {
        let dir = temp_dir("failure");
        let target = dir.join("bookmarks.tsv");
        fs::create_dir(&target).unwrap();
        let err = write_atomic(&target, b"data").unwrap_err();
        assert!(target.is_dir(), "previous target must remain: {err}");
        let leftovers: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .filter(|entry| entry.file_name().to_string_lossy().contains(".tmp."))
            .collect();
        assert!(leftovers.is_empty());
        let _ = fs::remove_dir_all(&dir);
    }
}
