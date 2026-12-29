//! Makes sure that only one launcher runs, because two could write to the same install
//! folder.
//!
//! It locks a file in the launcher's config folder. The system releases the lock when the
//! process ends, even after a crash, so no stale lock can stay behind. The empty file is
//! never deleted, because another launcher could be locking it at that moment.

use std::fs::{File, OpenOptions, TryLockError};
use std::path::{Path, PathBuf};

use crate::config;

/// Holds the lock while the launcher runs. When it ends, the next one can start. `None`
/// means that there is no lock, see [`acquire`].
pub struct InstanceLock {
    _file: Option<File>,
}

/// Takes the lock. `None` means that another launcher is running and this one should exit.
///
/// If the file cannot be created or locked for another reason, the launcher starts anyway.
/// That is better than not running at all.
pub fn acquire() -> Option<InstanceLock> {
    let path = lock_path();
    match try_acquire_at(&path) {
        Ok(Some(lock)) => Some(lock),
        Ok(None) => None,
        Err(e) => {
            tracing::warn!(
                "could not use single-instance lock at {}: {e:#}; continuing unguarded",
                path.display()
            );
            Some(InstanceLock { _file: None })
        }
    }
}

/// `Ok(None)` means another live process holds the lock.
fn try_acquire_at(path: &Path) -> anyhow::Result<Option<InstanceLock>> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    // Not `create_new`: the file persists across runs by design. `truncate(false)`
    // because only the lock matters, never the contents.
    let file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(path)?;
    match file.try_lock() {
        Ok(()) => Ok(Some(InstanceLock { _file: Some(file) })),
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(e)) => Err(e.into()),
    }
}

fn lock_path() -> PathBuf {
    config::app_dir().join("launcher.lock")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A file lock belongs to an open handle, so a second handle in the same process is
    /// refused just like a second process.
    #[test]
    fn second_acquire_is_refused_until_the_first_is_dropped() {
        let path = std::env::temp_dir().join(format!("launcher-lock-test-{}", std::process::id()));
        let _ = std::fs::remove_file(&path);

        let first = try_acquire_at(&path)
            .expect("locking a fresh temp file should not error")
            .expect("first acquire should win the lock");

        assert!(
            try_acquire_at(&path)
                .expect("contended try_lock is WouldBlock, not an error")
                .is_none(),
            "second acquire must be refused while the first lock lives"
        );

        drop(first);
        assert!(
            try_acquire_at(&path).unwrap().is_some(),
            "lock must be reclaimable once released"
        );
    }
}
