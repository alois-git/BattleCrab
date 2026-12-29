//! Named groups of class ids and a few NPC ids (`data/CategoryData.xml`), used for example
//! to check a class change.

use crate::data::xml;
use std::collections::{HashMap, HashSet};

use quick_xml::events::Event;
use tracing::info;

pub const CATEGORY_FILE: &str = "data/CategoryData.xml";

#[derive(Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct CategoryData {
    by_name: HashMap<String, HashSet<i32>>,
}

impl CategoryData {
    pub fn load() -> Self {
        Self::load_from("")
    }

    pub fn load_from(file_path: &str) -> Self {
        let mut by_name: HashMap<String, HashSet<i32>> = HashMap::new();
        if let Ok(content) = std::fs::read_to_string(format!("{file_path}{CATEGORY_FILE}")) {
            let mut current: Option<String> = None;
            let mut in_id = false;
            for event in xml::events(&content) {
                match event {
                    Event::Start(e) => match e.name().as_ref() {
                        "category" => {
                            current = e
                                .attributes()
                                .flatten()
                                .find(|a| a.key.as_ref() == "name")
                                .map(|a| a.value.into_owned());
                        }
                        "id" => in_id = true,
                        _ => {}
                    },
                    Event::Text(t) if in_id => {
                        if let (Some(name), Ok(id)) =
                            (current.as_ref(), t.into_inner().trim().parse::<i32>())
                        {
                            by_name.entry(name.clone()).or_default().insert(id);
                        }
                    }
                    Event::End(e) => match e.name().as_ref() {
                        "category" => current = None,
                        "id" => in_id = false,
                        _ => {}
                    },
                    _ => {}
                }
            }
        }
        info!("CategoryData: Loaded {} categories.", by_name.len());
        Self { by_name }
    }

    #[doc(hidden)]
    pub fn empty() -> Self {
        Self::default()
    }

    /// Test hook.
    pub fn insert_for_test(&mut self, name: &str, ids: &[i32]) {
        self.by_name
            .insert(name.to_string(), ids.iter().copied().collect());
    }

    pub fn contains(&self, category: &str, id: i32) -> bool {
        self.by_name.get(category).is_some_and(|s| s.contains(&id))
    }

    /// All ids in the category.
    pub fn ids(&self, category: &str) -> Vec<i32> {
        self.by_name
            .get(category)
            .map(|s| s.iter().copied().collect())
            .unwrap_or_default()
    }

    pub fn len(&self) -> usize {
        self.by_name.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_name.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_real_dist_file() {
        let data = CategoryData::load_from(crate::data::DIST_GAME);
        assert!(
            data.len() > 50,
            "expected many categories, got {}",
            data.len()
        );
        // Orc Fighter (44) is a fighter of the first class.
        assert!(data.contains("FIGHTER_GROUP", 44));
        assert!(!data.contains("SECOND_CLASS_GROUP", 44));
        // Orc Raider (45) has done the first transfer.
        assert!(data.contains("SECOND_CLASS_GROUP", 45));
        // Orc Mystic (49) is a mage.
        assert!(data.contains("MAGE_GROUP", 49));
    }
}
