//! Saves the parsed game data in a binary file, for the tests only.
//!
//! Every test runs in its own process, so without this about 170 tests would parse the same
//! files again. [`cached`] parses once, writes the result to `target/dist-snapshots/`, and
//! later processes read it from there. For the skills this takes 85 ms instead of 627 ms.
//! The server itself always reads the XML files.
//!
//! A saved file is only valid for the data and the types it was made from. Its name
//! therefore contains a hash of:
//!
//! - the path, size and time of every file in the data folder, except `data/geodata`
//! - the source files in [`LAYOUT_SOURCES`], which can change the format
//! - [`SNAPSHOT_FORMAT`]
//!
//! Other source files are not part of the hash, or the files would be useless after every
//! change to a test. If anything goes wrong, the data is parsed as usual.

use serde::Serialize;
use serde::de::DeserializeOwned;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

/// Raise this when the saved bytes change their meaning in a way that neither the data nor
/// [`LAYOUT_SOURCES`] shows, such as another encoding.
const SNAPSHOT_FORMAT: u32 = 2;

/// The sources whose contents decide how a catalogue encodes: the loaders and
/// their types, plus the files outside `data/` that carry a `Serialize` derive
/// reachable from one. Paths are relative to the crate manifest.
const LAYOUT_SOURCES: &[&str] = &[
    "src/data",
    "src/enums.rs",
    "src/model/castle.rs",
    "src/model/clan_hall.rs",
    "src/model/cursed_weapon.rs",
    "src/model/movement.rs",
    "src/model/shortcut.rs",
    "src/model/siege.rs",
    "src/model/skill",
    "src/model/stats.rs",
];

/// The 1.4 GB of geodata no catalogue parses. Walking it would cost more than
/// the parse the cache is there to skip.
const SKIPPED_DIST_SUBDIR: &str = "geodata";

/// Reads the data from its saved file, or calls `parse` and saves the result. `dist_root`
/// is the folder that `parse` reads.
pub(crate) fn cached<T: Serialize + DeserializeOwned>(
    name: &str,
    dist_root: &str,
    parse: impl FnOnce() -> T,
) -> T {
    let Some(path) = snapshot_path(name, dist_root) else {
        return parse();
    };
    if let Some(value) = read(&path) {
        return value;
    }
    let value = parse();
    write(&path, &value);
    value
}

/// `target/dist-snapshots/<name>-<fingerprint>.bin`, or `None` if the data folder cannot be
/// read.
fn snapshot_path(name: &str, dist_root: &str) -> Option<PathBuf> {
    let mut h = DefaultHasher::new();
    SNAPSHOT_FORMAT.hash(&mut h);
    h.write_u64(dist_fingerprint(dist_root)?);
    h.write_u64(*LAYOUT_FINGERPRINT);
    Some(
        target_dir()
            .join("dist-snapshots")
            .join(format!("{name}-{:016x}.bin", h.finish())),
    )
}

/// Going through all data files takes about 20 ms, so the result is kept for the next call
/// with the same folder.
fn dist_fingerprint(dist_root: &str) -> Option<u64> {
    static MEMO: std::sync::OnceLock<(String, Option<u64>)> = std::sync::OnceLock::new();
    let take = || {
        let mut h = DefaultHasher::new();
        hash_tree(&mut h, Path::new(dist_root), Some(SKIPPED_DIST_SUBDIR))?;
        Some(h.finish())
    };
    let (root, fp) = MEMO.get_or_init(|| (dist_root.to_string(), take()));
    if root == dist_root { *fp } else { take() }
}

/// The part of the fingerprint that describes the layout. It is the same for all files, so
/// it is calculated only once.
static LAYOUT_FINGERPRINT: LazyLock<u64> = LazyLock::new(|| {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut h = DefaultHasher::new();
    for rel in LAYOUT_SOURCES {
        let path = manifest.join(rel);
        if path.is_dir() {
            hash_tree(&mut h, &path, None);
        } else {
            hash_entry(&mut h, &path);
        }
    }
    h.finish()
});

/// Adds the path, size and time of every file under `root` to the hash, except for one
/// named subfolder. Returns `None` if `root` cannot be read.
///
/// The contents are not read, because that would take longer than parsing.
fn hash_tree(h: &mut DefaultHasher, root: &Path, skip: Option<&str>) -> Option<()> {
    let mut stack = vec![root.to_path_buf()];
    // The files of a folder come in any order. Each one is hashed alone and the results are
    // added, so the order does not matter.
    let mut acc = 0u64;
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).ok()?.flatten() {
            let path = entry.path();
            let is_dir = entry.file_type().is_ok_and(|t| t.is_dir());
            if is_dir {
                if skip.is_some_and(|s| path.file_name().is_some_and(|n| n == s)) {
                    continue;
                }
                stack.push(path);
            } else {
                let mut e = DefaultHasher::new();
                hash_entry(&mut e, &path);
                acc = acc.wrapping_add(e.finish());
            }
        }
    }
    h.write_u64(acc);
    Some(())
}

fn hash_entry(h: &mut DefaultHasher, path: &Path) {
    path.hash(h);
    if let Ok(meta) = std::fs::metadata(path) {
        meta.len().hash(h);
        if let Ok(t) = meta.modified().and_then(|t| {
            t.duration_since(std::time::UNIX_EPOCH)
                .map_err(|e| std::io::Error::other(e.to_string()))
        }) {
            t.as_nanos().hash(h);
        }
    }
}

fn read<T: DeserializeOwned>(path: &Path) -> Option<T> {
    let bytes = std::fs::read(path).ok()?;
    postcard::from_bytes(&bytes).ok()
}

/// Writes a temporary file and renames it, so that other test processes never read a file
/// that is half written.
fn write<T: Serialize>(path: &Path, value: &T) {
    let Ok(bytes) = postcard::to_allocvec(value) else {
        return;
    };
    let Some(dir) = path.parent() else { return };
    if std::fs::create_dir_all(dir).is_err() {
        return;
    }
    let tmp = dir.join(format!(
        "{}.{}.tmp",
        path.file_name().unwrap_or_default().to_string_lossy(),
        std::process::id()
    ));
    if std::fs::write(&tmp, &bytes).is_ok() && std::fs::rename(&tmp, path).is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
}

/// `CARGO_TARGET_DIR` when it is set (worktrees and CI override it), else the
/// workspace's own `target/`.
fn target_dir() -> PathBuf {
    match std::env::var_os("CARGO_TARGET_DIR") {
        Some(dir) => PathBuf::from(dir),
        None => Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every type that is saved must be in a file of [`LAYOUT_SOURCES`]. Otherwise a change
    /// to it would not make the saved files invalid, and the tests would read wrong data.
    /// If this fails, add the file to the list, or note below why it does not matter.
    #[test]
    fn every_serialized_source_is_fingerprinted() {
        let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
        let covered: Vec<PathBuf> = LAYOUT_SOURCES.iter().map(|r| manifest.join(r)).collect();
        let mut stray = Vec::new();
        let mut stack = vec![manifest.join("src")];
        while let Some(dir) = stack.pop() {
            for entry in std::fs::read_dir(&dir).unwrap().flatten() {
                let path = entry.path();
                if entry.file_type().is_ok_and(|t| t.is_dir()) {
                    stack.push(path);
                } else if path.extension().is_some_and(|e| e == "rs")
                    && std::fs::read_to_string(&path).is_ok_and(|s| s.contains("serde::Serialize"))
                    && !covered.iter().any(|c| path.starts_with(c) || path == *c)
                {
                    stray.push(path);
                }
            }
        }
        assert!(
            stray.is_empty(),
            "these carry a serde derive but are outside LAYOUT_SOURCES, so editing \
             them would not invalidate a dist snapshot: {stray:#?}"
        );
    }

    /// Reading the saved skills gives the same as parsing them.
    #[test]
    fn a_snapshot_decodes_to_what_the_parse_built() {
        let parsed = crate::data::SkillData::load_from(crate::data::DIST_GAME);
        let bytes = postcard::to_allocvec(&parsed).unwrap();
        let decoded: crate::data::SkillData = postcard::from_bytes(&bytes).unwrap();
        assert_eq!(
            format!("{:?}", decoded.gaps()),
            format!("{:?}", parsed.gaps())
        );
        for (id, level) in [(1, 1), (1177, 5), (247, 3)] {
            assert_eq!(
                format!("{:?}", decoded.get(id, level)),
                format!("{:?}", parsed.get(id, level)),
                "skill {id} level {level}"
            );
        }
    }
}
