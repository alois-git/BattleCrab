//! Moves the launcher into the game folder after an install, next to `system/`, where the
//! player will look for it.
//!
//! Windows does not let a running program be deleted, but it can be renamed. Renaming only
//! works on the same drive. On another drive the launcher is copied and the original stays
//! where it was, which does no harm.

use std::path::{Path, PathBuf};

use anyhow::Context;

#[derive(Debug, PartialEq, Eq)]
pub enum Relocation {
    /// Already in the install root; nothing to do.
    AlreadyInPlace,
    /// Renamed into place. The running process is unaffected.
    Moved(PathBuf),
    /// Copied across a volume boundary; the original could not be removed.
    CopiedLeftOriginal(PathBuf),
}

/// Moves `current_exe` into `install_dir`. It is separate from [`relocate_self`] so that
/// tests can use ordinary files.
pub fn relocate_exe(current_exe: &Path, install_dir: &Path) -> anyhow::Result<Relocation> {
    let file_name = current_exe
        .file_name()
        .context("executable path has no file name")?;
    let target = install_dir.join(file_name);

    // Compare canonicalised parents: the install dir may be given with symlinks or a
    // trailing component that differs textually from `current_exe`'s parent while
    // naming the same directory.
    let current_parent = current_exe
        .parent()
        .context("executable path has no parent")?;
    if same_dir(current_parent, install_dir) {
        return Ok(Relocation::AlreadyInPlace);
    }

    std::fs::create_dir_all(install_dir)
        .with_context(|| format!("cannot create {}", install_dir.display()))?;

    // Renaming a running image is allowed on Windows and is atomic within a volume.
    if std::fs::rename(current_exe, &target).is_ok() {
        return Ok(Relocation::Moved(target));
    }

    // On another drive the file is copied and the original deleted. On Windows that fails
    // because the program is running, so the old file just stays there.
    std::fs::copy(current_exe, &target)
        .with_context(|| format!("cannot copy launcher to {}", target.display()))?;

    match std::fs::remove_file(current_exe) {
        Ok(()) => Ok(Relocation::Moved(target)),
        Err(e) => {
            tracing::debug!("left original launcher at {}: {e}", current_exe.display());
            Ok(Relocation::CopiedLeftOriginal(target))
        }
    }
}

/// Moves the running launcher. Skipped in debug builds, where it would move
/// `target/debug/launcher` into the game folder.
pub fn relocate_self(install_dir: &Path) -> anyhow::Result<Relocation> {
    if cfg!(debug_assertions) {
        tracing::info!(
            "debug build: skipping relocation into {}",
            install_dir.display()
        );
        return Ok(Relocation::AlreadyInPlace);
    }
    let current = std::env::current_exe().context("cannot determine current executable")?;
    relocate_exe(&current, install_dir)
}

/// True when both paths name the same directory, resolving symlinks where possible.
fn same_dir(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        // A directory that does not exist yet cannot be where we already are.
        _ => a == b,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Unique scratch directory; avoids pulling in a temp-dir dependency.
    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("launcher-relocate-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write_exe(dir: &Path, name: &str) -> PathBuf {
        let path = dir.join(name);
        std::fs::write(&path, b"MZ fake executable").unwrap();
        path
    }

    #[test]
    fn moves_into_the_install_root() {
        let root = scratch("move");
        let downloads = root.join("Downloads");
        let install = root.join("BattleCrab");
        std::fs::create_dir_all(&downloads).unwrap();
        let exe = write_exe(&downloads, "launcher.exe");

        let outcome = relocate_exe(&exe, &install).unwrap();

        assert_eq!(outcome, Relocation::Moved(install.join("launcher.exe")));
        assert!(
            install.join("launcher.exe").is_file(),
            "launcher should be in the game folder"
        );
        assert!(
            !exe.exists(),
            "original should be gone after a same-volume move"
        );
    }

    #[test]
    fn creates_the_install_dir_if_absent() {
        let root = scratch("create");
        let exe = write_exe(&root, "launcher.exe");
        let install = root.join("nested/game/dir");

        relocate_exe(&exe, &install).unwrap();

        assert!(install.join("launcher.exe").is_file());
    }

    /// The common case on a second run: relocating again must be a no-op rather than
    /// copying the launcher onto itself.
    #[test]
    fn already_in_place_is_a_no_op() {
        let install = scratch("inplace");
        let exe = write_exe(&install, "launcher.exe");

        let outcome = relocate_exe(&exe, &install).unwrap();

        assert_eq!(outcome, Relocation::AlreadyInPlace);
        assert!(exe.is_file(), "launcher must survive a no-op relocation");
    }

    /// A path with `.` at the end means the same folder. The comparison must notice that,
    /// or the launcher would copy onto itself.
    #[test]
    fn already_in_place_survives_a_non_canonical_path() {
        let install = scratch("noncanon");
        let exe = write_exe(&install, "launcher.exe");

        let outcome = relocate_exe(&exe, &install.join(".")).unwrap();

        assert_eq!(outcome, Relocation::AlreadyInPlace);
        assert!(exe.is_file());
    }
}
