//! Reads files and attributes for all the loaders of XML data.
//!
//! Two loaders read attributes on their own. `npc_data` resolves XML entities such as
//! `&amp;`, and `route_data` ignores upper and lower case in attribute names.

use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};
use std::path::{Path, PathBuf};

/// All parts of an XML text, up to its end or the first error.
///
/// After an error the loader keeps what it has read so far, so one mistake in a file only
/// costs what follows it. `experience` and `stat_bonus` stop the server instead, because it
/// cannot run without them, and so have their own loop.
pub(crate) fn events(content: &str) -> impl Iterator<Item = Event<'_>> {
    events_with(content, false)
}

/// Like [`events`], but without the spaces around text, and without text that is only
/// spaces. For files with values between tags, such as `<classId>44</classId>`.
pub(crate) fn events_trimmed(content: &str) -> impl Iterator<Item = Event<'_>> {
    events_with(content, true)
}

fn events_with(content: &str, trim_text: bool) -> impl Iterator<Item = Event<'_>> {
    let mut reader = Reader::from_str(content);
    reader.config_mut().trim_text(trim_text);
    std::iter::from_fn(move || match reader.read_event() {
        Ok(Event::Eof) | Err(_) => None,
        Ok(event) => Some(event),
    })
}

/// All `.xml` files directly in this folder, sorted by path. The order matters when an id
/// appears twice.
///
/// A folder that does not exist gives an empty list. The offline tools use this too, so
/// that they see the same files.
pub fn xml_files_in(dir: impl AsRef<Path>) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut paths: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("xml"))
        .collect();
    paths.sort();
    paths
}

/// All `.xml` files in this folder and the folders below it, sorted by path. Folders that
/// cannot be read are skipped.
pub(crate) fn xml_files_under(dir: impl AsRef<Path>) -> Vec<PathBuf> {
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(&path, out);
            } else if path.extension().and_then(|e| e.to_str()) == Some("xml") {
                out.push(path);
            }
        }
    }
    let mut out = Vec::new();
    walk(dir.as_ref(), &mut out);
    out.sort();
    out
}

/// The value of an attribute as it is in the file. Entities such as `&amp;` are not
/// resolved.
pub(crate) fn attr_str(e: &BytesStart, key: &str) -> Option<String> {
    e.attributes()
        .flatten()
        .find(|a| a.key.as_ref() == key)
        .map(|a| a.value.into_owned())
}

/// The attribute as a number. `None` if it is missing or not a number.
pub(crate) fn attr_i32(e: &BytesStart, key: &str) -> Option<i32> {
    attr_str(e, key).and_then(|v| v.parse().ok())
}

/// An attribute as a number, without the spaces around it. `instances.xml` and
/// `ItemAuction.xml` have such spaces, and [`attr_i32`] rejects them.
pub(crate) fn attr_i32_trimmed(e: &BytesStart, key: &str) -> Option<i32> {
    attr_str(e, key).and_then(|v| v.trim().parse().ok())
}

/// The attribute as a large number, for counts and times.
pub(crate) fn attr_i64(e: &BytesStart, key: &str) -> Option<i64> {
    attr_str(e, key).and_then(|v| v.parse().ok())
}

/// The attribute as a decimal number.
pub(crate) fn attr_f64(e: &BytesStart, key: &str) -> Option<f64> {
    attr_str(e, key).and_then(|v| v.parse().ok())
}

/// All attributes as names and values, in the order of the file. For tags whose attribute
/// names are not fixed, such as the conditions in `<player races="…" level="…"/>`.
pub(crate) fn attr_pairs(e: &BytesStart) -> Vec<(String, String)> {
    e.attributes()
        .flatten()
        .map(|a| (a.key.as_ref().to_owned(), a.value.into_owned()))
        .collect()
}
