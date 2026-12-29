//! The names, types and icons of all items, read from the game server's own files
//! (`dist/game/data/stats/items/*.xml`) at boot.
//!
//! The files are read line by line: every `<item …>` tag is on one line, and the icon is a
//! `<set name="icon" …/>` line below it. A broken file only means that some items get a
//! placeholder name.

use std::collections::HashMap;
use std::path::Path;

pub struct ItemDef {
    pub name: String,
    /// `Weapon`, `Armor` or `EtcItem`.
    pub kind: String,
    /// Icon reference as the grp files spell it (`icon.weapon_arcana_mace_i00`),
    /// lowercased to match the web's atlas map keys.
    pub icon: Option<String>,
    /// Quest items have a tab of their own, as in the client.
    pub quest: bool,
}

#[derive(Default)]
pub struct Catalog {
    items: HashMap<i32, ItemDef>,
}

impl Catalog {
    /// Reads every item file in `<game_data_dir>/data/stats/items`. If the folder is
    /// missing, it warns and returns an empty catalog, because the dashboard must start
    /// anyway.
    pub fn load(game_data_dir: &str) -> Catalog {
        if game_data_dir.is_empty() {
            return Catalog::default();
        }
        let dir = Path::new(game_data_dir).join("data/stats/items");
        let entries = match std::fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(e) => {
                tracing::warn!(
                    "item catalog disabled — {} is unreadable: {e}",
                    dir.display()
                );
                return Catalog::default();
            }
        };

        // `additionalName` is an optional suffix for special abilities ("Arcana Mace" +
        // "Acumen"). The attributes can come in any order.
        let item_tag = regex::Regex::new(r#"<item id="(\d+)"([^>]*)>"#).unwrap();
        let attr = |rest: &str, key: &str| -> Option<String> {
            let needle = format!(" {key}=\"");
            let start = rest.find(&needle)? + needle.len();
            let end = rest[start..].find('"')? + start;
            Some(rest[start..end].to_string())
        };
        let icon_set = regex::Regex::new(r#"<set name="icon" val="([^"]+)""#).unwrap();
        let quest_set = r#"<set name="is_questitem" val="true""#;

        let mut items = HashMap::new();
        let mut current: Option<i32> = None;
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().is_none_or(|e| e != "xml") {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&path) else {
                tracing::warn!("item catalog: skipping unreadable {}", path.display());
                continue;
            };
            for line in text.lines() {
                if let Some(c) = item_tag.captures(line)
                    && let (Some(name), Some(kind)) = (attr(&c[2], "name"), attr(&c[2], "type"))
                {
                    let id: i32 = c[1].parse().unwrap_or(-1);
                    let name = match attr(&c[2], "additionalName") {
                        Some(extra) => format!("{} - {}", unescape(&name), unescape(&extra)),
                        None => unescape(&name),
                    };
                    items.insert(
                        id,
                        ItemDef {
                            name,
                            kind,
                            icon: None,
                            quest: false,
                        },
                    );
                    current = Some(id);
                } else if let Some(c) = icon_set.captures(line)
                    && let Some(def) = current.and_then(|id| items.get_mut(&id))
                {
                    // A property line belongs to the item tag most recently
                    // opened; files never interleave items.
                    def.icon = Some(c[1].to_lowercase());
                } else if line.contains(quest_set)
                    && let Some(def) = current.and_then(|id| items.get_mut(&id))
                {
                    def.quest = true;
                }
            }
            current = None;
        }

        tracing::info!("item catalog: {} items from {}", items.len(), dir.display());
        Catalog { items }
    }

    pub fn get(&self, id: i32) -> Option<&ItemDef> {
        self.items.get(&id)
    }
}

/// Replaces the five standard XML entities, such as `&amp;`.
fn unescape(text: &str) -> String {
    text.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Reads the real item files, to test the expressions on their actual form.
    #[test]
    fn reads_the_real_datapack() {
        let catalog = Catalog::load(concat!(env!("CARGO_MANIFEST_DIR"), "/../../dist/game"));

        let arcana = catalog.get(6579).expect("item 6579 exists");
        assert_eq!(arcana.name, "Arcana Mace");
        assert_eq!(arcana.kind, "Weapon");
        assert_eq!(arcana.icon.as_deref(), Some("icon.weapon_arcana_mace_i00"));

        // Adena, the one row every database has.
        let adena = catalog.get(57).expect("item 57 exists");
        assert_eq!(adena.kind, "EtcItem");
        assert!(!adena.quest);

        // A quest item: `is_questitem` puts it on its own tab.
        let book = catalog.get(1001).expect("item 1001 exists");
        assert_eq!(book.name, "Book of Aklantoth - Part 4");
        assert!(book.quest);

        // A weapon with a special ability.
        let acumen = catalog.get(6608).expect("item 6608 exists");
        assert_eq!(acumen.name, "Arcana Mace - Acumen");
        assert_eq!(acumen.icon.as_deref(), Some("icon.weapon_arcana_mace_i01"));
    }

    #[test]
    fn a_missing_directory_yields_an_empty_catalog() {
        assert!(Catalog::load("/nonexistent").get(57).is_none());
        assert!(Catalog::load("").get(57).is_none());
    }
}
