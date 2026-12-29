//! The launcher's saved settings. They are in the user's config folder
//! (`%APPDATA%\BattleCrab\launcher.json` on Windows), so deleting the game does not lose
//! the chosen install path.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// The root of all downloads, such as `https://static.battlecrab.com/`. The client's parts
/// are in its `client/` folder.
///
/// It comes from `LAUNCHER_CLIENT_URL` at build time (see `bake_in_config` in `build.rs`).
/// It is not a saved setting, because an old saved address would win over a new release.
pub const CLIENT_URL: &str = env!("LAUNCHER_CLIENT_URL");

/// Server address passed to `l2.exe`, baked in from `LAUNCHER_SERVER_IP`.
pub const SERVER_IP: &str = env!("LAUNCHER_SERVER_IP");

/// The executable the Play button starts.
pub const GAME_EXE: &str = "l2.exe";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Where the archive is unpacked.
    pub install_dir: PathBuf,
    /// The path of `l2.exe`, saved after an install. It is not guessed from `install_dir`,
    /// because the archive may put everything into a folder of its own.
    pub game_exe: Option<PathBuf>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            install_dir: default_install_dir(),
            game_exe: None,
        }
    }
}

impl Config {
    pub fn load() -> Self {
        let path = config_path();
        match std::fs::read_to_string(&path) {
            Ok(raw) => serde_json::from_str(&raw).unwrap_or_else(|e| {
                tracing::warn!(
                    "config at {} is malformed ({e}); using defaults",
                    path.display()
                );
                Self::default()
            }),
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self) -> anyhow::Result<()> {
        let path = config_path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&path, serde_json::to_string_pretty(self)?)?;
        Ok(())
    }

    /// Whether the client's executable exists. The saved path is not enough, because the
    /// player may have moved or deleted the folder.
    pub fn is_installed(&self) -> bool {
        self.game_exe.as_deref().is_some_and(Path::is_file)
    }

    /// Re-resolves [`Config::game_exe`] by looking for the game under `install_dir`.
    pub fn refresh_game_exe(&mut self) {
        self.game_exe = locate_game_exe(&self.install_dir);
    }
}

/// Finds `system/l2.exe` in `root`, or one folder deeper, because an archive often has a
/// single top folder. It does not search further: the client is 19 GB. Upper and lower case
/// do not matter.
pub fn locate_game_exe(root: &Path) -> Option<PathBuf> {
    if let Some(found) = game_exe_in(root) {
        return Some(found);
    }
    std::fs::read_dir(root)
        .ok()?
        .flatten()
        .filter(|e| e.path().is_dir())
        .find_map(|e| game_exe_in(&e.path()))
}

/// `dir/system/l2.exe`, case-insensitively on both components.
fn game_exe_in(dir: &Path) -> Option<PathBuf> {
    let system = find_child(dir, "system")?;
    let exe = find_child(&system, GAME_EXE)?;
    exe.is_file().then_some(exe)
}

fn find_child(dir: &Path, name: &str) -> Option<PathBuf> {
    // Try the exact name first: one stat beats listing a directory that, for the
    // client root, holds thousands of entries.
    let direct = dir.join(name);
    if direct.exists() {
        return Some(direct);
    }
    std::fs::read_dir(dir).ok()?.flatten().find_map(|e| {
        e.file_name()
            .to_str()
            .is_some_and(|n| n.eq_ignore_ascii_case(name))
            .then(|| e.path())
    })
}

/// The launcher's own folder (`%APPDATA%\\BattleCrab` on Windows), for its settings and the
/// lock that allows only one launcher.
pub fn app_dir() -> PathBuf {
    directories::ProjectDirs::from("", "", "BattleCrab")
        .map(|d| d.config_dir().to_path_buf())
        .unwrap_or_else(|| Path::new(".").to_path_buf())
}

fn config_path() -> PathBuf {
    app_dir().join("launcher.json")
}

/// Where the client is installed by default. It is not under Program Files, because writing
/// there needs admin rights and the game writes into its own folder.
fn default_install_dir() -> PathBuf {
    directories::UserDirs::new()
        .and_then(|d| d.home_dir().to_path_buf().into())
        .unwrap_or_else(|| PathBuf::from("."))
        .join("BattleCrab")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("launcher-config-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn make_exe(dir: &Path, rel: &str) -> PathBuf {
        let path = dir.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, b"MZ").unwrap();
        path
    }

    #[test]
    fn finds_the_exe_at_the_install_root() {
        let root = scratch("root");
        let exe = make_exe(&root, "system/l2.exe");
        assert_eq!(locate_game_exe(&root), Some(exe));
    }

    /// A 7z commonly wraps everything in one top-level folder. Assuming
    /// `install_dir/system/l2.exe` would leave Play permanently unavailable here.
    #[test]
    fn finds_the_exe_nested_one_level_down() {
        let root = scratch("nested");
        let exe = make_exe(&root, "L2_Client/system/l2.exe");
        assert_eq!(locate_game_exe(&root), Some(exe));
    }

    /// Archives use both `System` and `system`. On macOS and Windows the returned path may
    /// have the requested case instead of the one on disk, so compare the files and not the
    /// strings.
    #[test]
    fn matching_is_case_insensitive() {
        let root = scratch("case");
        let exe = make_exe(&root, "System/L2.exe");

        let found = locate_game_exe(&root).expect("should find the exe whatever the casing");
        assert!(found.is_file());
        assert_eq!(
            found.canonicalize().unwrap(),
            exe.canonicalize().unwrap(),
            "located path must resolve to the same file"
        );
    }

    #[test]
    fn reports_nothing_when_absent() {
        let root = scratch("absent");
        make_exe(&root, "system/other.exe");
        assert_eq!(locate_game_exe(&root), None);
    }

    /// Guards the Play button: a recorded path whose file has since been deleted must
    /// not count as installed.
    #[test]
    fn not_installed_when_the_recorded_exe_is_gone() {
        let root = scratch("stale");
        let exe = make_exe(&root, "system/l2.exe");
        let mut config = Config {
            install_dir: root,
            game_exe: Some(exe.clone()),
        };
        assert!(config.is_installed());

        std::fs::remove_file(&exe).unwrap();
        assert!(
            !config.is_installed(),
            "deleted client must not count as installed"
        );

        config.refresh_game_exe();
        assert_eq!(config.game_exe, None);
    }
}
