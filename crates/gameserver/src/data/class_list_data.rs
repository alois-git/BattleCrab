//! The names of the classes (`data/stats/players/classList.xml`), shown for example when
//! choosing a subclass.

use crate::data::xml;
use std::collections::HashMap;

use quick_xml::events::Event;
use tracing::info;

pub const CLASS_LIST_FILE: &str = "data/stats/players/classList.xml";

#[derive(Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct ClassListData {
    names: HashMap<i32, String>,
}

impl ClassListData {
    pub fn load_from(file_path: &str) -> Self {
        let mut names = HashMap::new();
        if let Ok(content) = std::fs::read_to_string(format!("{file_path}{CLASS_LIST_FILE}")) {
            for event in xml::events(&content) {
                if let Event::Empty(e) | Event::Start(e) = event
                    && e.name().as_ref() == "class"
                {
                    let attr = |key: &str| {
                        e.attributes()
                            .flatten()
                            .find(|a| a.key.as_ref() == key)
                            .map(|a| a.value.into_owned())
                    };
                    if let (Some(id), Some(name)) =
                        (attr("classId").and_then(|v| v.parse().ok()), attr("name"))
                    {
                        names.insert(id, name);
                    }
                }
            }
        }
        info!("ClassListData: Loaded {} classes.", names.len());
        Self { names }
    }

    #[doc(hidden)]
    pub fn empty() -> Self {
        Self::default()
    }

    /// The name of the class, or its id if the file does not have it.
    pub fn class_name(&self, class_id: i32) -> String {
        self.names
            .get(&class_id)
            .cloned()
            .unwrap_or_else(|| class_id.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ct0_class_list_names_every_class() {
        let data = ClassListData::load_from(crate::data::DIST_GAME);
        assert_eq!(data.class_name(0), "Human Fighter");
        assert_eq!(data.class_name(118), "Maestro");
    }
}
