//! Reads the HTML dialogs and keeps them in memory.
//!
//! Comments, tabs and line breaks are removed from every file. The client does not
//! understand `<!-- -->` and would show parts of it as text.
//!
//! The setting `HtmCache` chooses how the files are read ([`install_cache`], at boot):
//!
//! - On: all files are loaded at the start, about 6 MB. The game thread then never reads
//!   the disk, and a file that was added later does not exist until `//reload html`.
//! - Off: a file is read when it is needed for the first time.
//!
//! A changed file always needs `//reload html`. Without an installed cache, as in the
//! tests, every read goes to the disk.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{OnceLock, RwLock};

/// The settings that change the text of every HTML file. They are set once at boot. The
/// default values are for the tests.
#[derive(Debug, Clone, Copy)]
pub struct HtmlSettings {
    /// `HideBypassRemoval`: removes the `-h` from three kinds of links.
    pub hide_bypass_removal: bool,
    /// `CheckHtmlEncoding`: logs a warning if a file is not pure ASCII.
    pub check_encoding: bool,
}

impl Default for HtmlSettings {
    fn default() -> Self {
        Self {
            hide_bypass_removal: true,
            check_encoding: true,
        }
    }
}

static HTML_SETTINGS: OnceLock<HtmlSettings> = OnceLock::new();

/// Sets the settings at boot. A second call does nothing.
pub fn set_html_settings(settings: HtmlSettings) {
    let _ = HTML_SETTINGS.set(settings);
}

fn settings() -> HtmlSettings {
    HTML_SETTINGS.get().copied().unwrap_or_default()
}

/// Removes comments, tabs and line feeds, then applies `HideBypassRemoval`.
pub fn strip_htm(content: &str) -> String {
    strip_htm_with(content, settings(), "")
}

/// Like [`strip_htm`], with the settings as a parameter and the path for the warning about
/// the encoding.
pub fn strip_htm_with(content: &str, settings: HtmlSettings, path: &str) -> String {
    let out = strip_htm_inner(content);
    let out = if settings.hide_bypass_removal {
        // The first of these has a space at the end, because `_Chat` takes an argument.
        out.replace(
            "bypass -h npc_%objectId%_Chat ",
            "bypass npc_%objectId%_Chat ",
        )
        .replace(
            "bypass -h npc_%objectId%_Quest",
            "bypass npc_%objectId%_Quest",
        )
        .replace(
            "bypass -h npc_%objectId%_showTeleports",
            "bypass npc_%objectId%_showTeleports",
        )
    } else {
        out
    };
    // Only a warning. The file is used anyway.
    if settings.check_encoding && !path.is_empty() && !out.is_ascii() {
        let rel = match path.find("data/") {
            Some(i) => &path[i..],
            None => path,
        };
        if !rel.starts_with("data/lang") {
            tracing::warn!("HTML encoding check: File {rel} contains non ASCII content.");
        }
    }
    out
}

fn strip_htm_inner(content: &str) -> String {
    let mut out = String::with_capacity(content.len());
    let mut rest = content;
    while let Some(start) = rest.find("<!--") {
        out.push_str(&rest[..start]);
        // A comment without an end hides the rest of the file.
        match rest[start..].find("-->") {
            Some(end) => rest = &rest[start + end + "-->".len()..],
            None => {
                rest = "";
                break;
            }
        }
    }
    out.push_str(rest);
    out.retain(|c| c != '\t' && c != '\n');
    out
}

/// The HTML files in memory, by the path `{root}data/html/…`.
///
/// Only the game thread uses it after boot, and the lock is never held while reading a
/// file.
struct Cache {
    eager: bool,
    files: RwLock<HashMap<PathBuf, String>>,
}

static CACHE: OnceLock<Cache> = OnceLock::new();

/// How much was loaded into memory.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct CacheStats {
    pub files: usize,
    /// The size of the files before anything was removed.
    pub bytes: u64,
}

impl CacheStats {
    pub fn megabytes(&self) -> f64 {
        self.bytes as f64 / 1_048_576.0
    }
}

/// Creates the cache at boot, after [`set_html_settings`]. With `eager` (the setting
/// `HtmCache`) it loads all files under `{root}data` now. A second call does nothing.
pub fn install_cache(root: &str, eager: bool) -> CacheStats {
    let (files, stats) = if eager {
        load_tree(&data_dir(root))
    } else {
        (HashMap::new(), CacheStats::default())
    };
    let _ = CACHE.set(Cache {
        eager,
        files: RwLock::new(files),
    });
    stats
}

/// Loads all files again, or forgets them if `HtmCache` is off. Without a cache it does
/// nothing.
pub fn reload_cache(root: &str) -> CacheStats {
    let Some(cache) = CACHE.get() else {
        return CacheStats::default();
    };
    if !cache.eager {
        write(cache).clear();
        return CacheStats::default();
    }
    let (files, stats) = load_tree(&data_dir(root));
    *write(cache) = files;
    stats
}

/// Loads one file, or all files of a folder, again (`//reload html <path>`). Returns `None`
/// if the path does not exist.
pub fn reload_cache_path(path: &Path) -> Option<CacheStats> {
    if !path.exists() {
        return None;
    }
    let Some(cache) = CACHE.get() else {
        return Some(CacheStats::default());
    };
    let (files, stats) = if path.is_dir() {
        load_tree(path)
    } else {
        let mut one = HashMap::new();
        let mut stats = CacheStats::default();
        if is_html(path)
            && let Some((text, bytes)) = load_file(path)
        {
            one.insert(path.to_path_buf(), text);
            stats = CacheStats { files: 1, bytes };
        }
        (one, stats)
    };
    write(cache).extend(files);
    Some(stats)
}

fn data_dir(root: &str) -> PathBuf {
    PathBuf::from(format!("{root}data"))
}

fn write(cache: &Cache) -> std::sync::RwLockWriteGuard<'_, HashMap<PathBuf, String>> {
    cache.files.write().unwrap_or_else(|e| e.into_inner())
}

/// Whether the file name ends in `.htm` or `.html`, in any case.
fn is_html(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("htm") || e.eq_ignore_ascii_case("html"))
}

/// Loads all HTML files in this folder and the folders below it.
fn load_tree(dir: &Path) -> (HashMap<PathBuf, String>, CacheStats) {
    let mut files = HashMap::new();
    let mut stats = CacheStats::default();
    let mut pending = vec![dir.to_path_buf()];
    while let Some(dir) = pending.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            match entry.file_type() {
                Ok(t) if t.is_dir() => pending.push(path),
                Ok(_) if is_html(&path) => {
                    if let Some((text, bytes)) = load_file(&path) {
                        stats.files += 1;
                        stats.bytes += bytes;
                        files.insert(path, text);
                    }
                }
                _ => {}
            }
        }
    }
    (files, stats)
}

/// Reads one file and cleans it up. Also returns its original size.
fn load_file(path: &Path) -> Option<(String, u64)> {
    let raw = std::fs::read_to_string(path).ok()?;
    let shown = path.to_string_lossy();
    Some((strip_htm_with(&raw, settings(), &shown), raw.len() as u64))
}

/// Reads an HTML file. Returns `None` if it does not exist, so that the caller can try
/// another one.
pub fn read_htm(path: impl AsRef<Path>) -> Option<String> {
    let p = path.as_ref();
    let Some(cache) = CACHE.get() else {
        return load_file(p).map(|(text, _)| text);
    };
    if let Some(hit) = cache.files.read().unwrap_or_else(|e| e.into_inner()).get(p) {
        return Some(hit.clone());
    }
    // Eager: everything was loaded at boot, so a miss is a missing file.
    if cache.eager {
        return None;
    }
    let (text, _) = load_file(p)?;
    write(cache).insert(p.to_path_buf(), text.clone());
    Some(text)
}

/// Like [`read_htm`], for a page that is shown to a player. If `GMDebugHtmlPaths` is on, a
/// GM also gets the file's path in the chat.
pub fn read_htm_for(
    world: &crate::world::World,
    player_object_id: i32,
    path: impl AsRef<std::path::Path>,
) -> Option<String> {
    let content = read_htm(&path);
    if world.cfg.general.gm_debug_html_paths
        && crate::game_loop::helpers::is_gm(world, player_object_id)
    {
        let shown = path.as_ref().to_string_lossy().into_owned();
        // Only show the part of the path after `data/`.
        let shown = match shown.find("data/") {
            Some(i) => shown[i + "data/".len()..].to_string(),
            None => shown,
        };
        crate::game_loop::helpers::send_to_player(
            world,
            player_object_id,
            crate::network::server_packets::system_message_with(
                crate::network::server_packets::sm_ids::S1_2,
                &[crate::network::server_packets::SmParam::Text(shown)],
            ),
        );
    }
    content
}

/// Like [`read_htm_for`], but with a client id. If the client has no player in the game, no
/// path is shown.
pub fn read_htm_for_client(
    world: &crate::world::World,
    client_id: u32,
    path: impl AsRef<std::path::Path>,
) -> Option<String> {
    match world.player_oid(client_id) {
        Some(oid) => read_htm_for(world, oid, path),
        None => read_htm(path),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_commented_out_button() {
        // Verbatim from data/html/default/31076.htm (Newbie Guide).
        let html = "<html><body>Newbie Guide:<br>\n\
                    <Button action=\"bypass -h npc_%objectId%_Chat 1\">Ask for advice.</Button>\n\
                    <!-- <Button action=\"bypass -h npc_%objectId%_Chat 2\">Novices</Button> -->\n\
                    <Button action=\"bypass -h Quest\">Quest</Button>\n</body></html>";
        let out = strip_htm(html);
        assert!(!out.contains("-->"), "comment terminator leaked: {out}");
        assert!(!out.contains("Novices"));
        assert!(out.contains("Ask for advice."));
        assert!(out.contains("Quest"));
    }

    #[test]
    fn strips_tabs_and_newlines_but_keeps_text() {
        assert_eq!(
            strip_htm("<html>\n\t<body>hi</body>\n</html>"),
            "<html><body>hi</body></html>"
        );
    }

    #[test]
    fn handles_multiline_and_multiple_comments() {
        assert_eq!(strip_htm("a<!-- one\ntwo -->b<!--x-->c"), "abc");
    }

    #[test]
    fn drops_unterminated_comment() {
        assert_eq!(strip_htm("keep<!-- dangling"), "keep");
    }

    /// A temporary data folder with `data/html/…`. The path ends in a slash.
    fn scratch_root(name: &str) -> String {
        let dir = std::env::temp_dir().join(format!("htm_cache_{name}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("data/html/default")).unwrap();
        std::fs::create_dir_all(dir.join("data/scripts/quests/Q1")).unwrap();
        format!("{}/", dir.display())
    }

    /// Every `.htm` and `.html` file under `data/` is loaded, in upper or lower case and in
    /// any subfolder, and nothing else. The size is counted before the clean-up.
    #[test]
    fn tree_load_takes_html_only_and_normalizes() {
        let root = scratch_root("tree");
        let raw = "<html>\n<!-- gone -->hi</html>";
        std::fs::write(format!("{root}data/html/default/30001.htm"), raw).unwrap();
        std::fs::write(format!("{root}data/scripts/quests/Q1/start.HTML"), "x").unwrap();
        std::fs::write(format!("{root}data/html/default/notes.txt"), "no").unwrap();
        std::fs::write(format!("{root}data/Routes.xml"), "<list/>").unwrap();

        let (files, stats) = load_tree(&data_dir(&root));
        assert_eq!(stats.files, 2);
        assert_eq!(stats.bytes, raw.len() as u64 + 1);
        assert_eq!(files.len(), 2);
        let key = PathBuf::from(format!("{root}data/html/default/30001.htm"));
        assert_eq!(files.get(&key).map(String::as_str), Some("<html>hi</html>"));
        assert!(files.contains_key(&PathBuf::from(format!(
            "{root}data/scripts/quests/Q1/start.HTML"
        ))));
        let _ = std::fs::remove_dir_all(root);
    }

    /// `Path` equality is per component, so a caller's doubled separator
    /// (`{root}` already ends in `/`, then a `/` in the format string) still
    /// hits the entry the walk stored.
    #[test]
    fn cache_keys_ignore_doubled_separators() {
        let root = scratch_root("keys");
        std::fs::write(format!("{root}data/html/default/1.htm"), "a").unwrap();
        let (files, _) = load_tree(&data_dir(&root));
        let sloppy = PathBuf::from(format!("{root}/data//html/default/1.htm"));
        assert!(files.contains_key(&sloppy));
        let _ = std::fs::remove_dir_all(root);
    }

    /// The path that a dialog builds must find a preloaded file.
    #[test]
    fn preloads_the_dist_tree_and_serves_dialog_paths() {
        let root = crate::data::DIST_GAME;
        let started = std::time::Instant::now();
        let (files, stats) = load_tree(&data_dir(root));
        eprintln!(
            "dist html preload: {} files, {:.3} MB, {:?}",
            stats.files,
            stats.megabytes(),
            started.elapsed()
        );
        assert!(stats.files > 9000, "dist html present? {}", stats.files);
        let page = PathBuf::from(format!(
            "{root}data/scripts/ai/others/VillageMaster/ClanMaster/NoMoreSkills.htm"
        ));
        let html = files.get(&page).expect("ClanMaster NoMoreSkills preloaded");
        assert!(!html.contains('\n') && !html.contains("<!--"));
    }

    #[test]
    fn html_filter_is_extension_based_and_case_blind() {
        assert!(is_html(Path::new("a/b.htm")));
        assert!(is_html(Path::new("a/b.HTML")));
        assert!(!is_html(Path::new("a/b.htm.bak")));
        assert!(!is_html(Path::new("a/htm")));
    }
}
