//! `config/ClassMaster.xml`, read by CT_0's `ai/others/ClassMaster` script
//! (its `parseDocument`): whether the class master works at all, whether it
//! spawns its 16 NPCs, whether it pops a tutorial question mark, and the
//! payment options of each class change.

use crate::data::xml;
use quick_xml::events::Event;
use tracing::info;

pub const CLASS_MASTER_FILE: &str = "config/ClassMaster.xml";

#[derive(Default, Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct ClassMasterData {
    pub enabled: bool,
    pub spawn_class_masters: bool,
    pub show_popup_window: bool,
    pub options: Vec<ClassChangeOption>,
}

/// One `<classChangeOption>`: the categories it applies to, what it costs and
/// what it gives.
#[derive(Default, Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct ClassChangeOption {
    pub name: String,
    pub categories: Vec<String>,
    pub required_items: Vec<(i32, i64)>,
    pub rewarded_items: Vec<(i32, i64)>,
    pub reward_noblesse: bool,
    pub reward_hero: bool,
}

#[derive(PartialEq)]
enum Section {
    None,
    AppliesTo,
    Rewards,
    Conditions,
}

impl ClassMasterData {
    pub fn load_from(file_path: &str) -> Self {
        let data = std::fs::read_to_string(format!("{file_path}{CLASS_MASTER_FILE}"))
            .map(|content| Self::parse(&content))
            .unwrap_or_default();
        if data.enabled {
            info!(
                "ClassMaster: Loaded {} class change options.",
                data.options.len()
            );
        }
        data
    }

    pub fn parse(content: &str) -> Self {
        let mut data = Self::default();
        let mut option: Option<ClassChangeOption> = None;
        let mut section = Section::None;
        let mut in_category = false;
        for event in xml::events_trimmed(content) {
            match event {
                Event::Start(e) | Event::Empty(e) => {
                    let flag = |key: &str, default: bool| {
                        xml::attr_str(&e, key).map_or(default, |v| v.eq_ignore_ascii_case("true"))
                    };
                    match e.name().as_ref() {
                        "classMaster" => {
                            data.enabled = flag("classChangeEnabled", false);
                            // Java stops reading the file when the master is off.
                            if !data.enabled {
                                return data;
                            }
                            data.spawn_class_masters = flag("spawnClassMasters", true);
                            data.show_popup_window = flag("showPopupWindow", false);
                        }
                        "classChangeOption" => {
                            option = Some(ClassChangeOption {
                                name: xml::attr_str(&e, "name").unwrap_or_default(),
                                ..ClassChangeOption::default()
                            });
                        }
                        "appliesTo" => section = Section::AppliesTo,
                        "rewards" => section = Section::Rewards,
                        "conditions" => section = Section::Conditions,
                        "category" => in_category = section == Section::AppliesTo,
                        "item" => {
                            let item = xml::attr_i32(&e, "id")
                                .map(|id| (id, xml::attr_i64(&e, "count").unwrap_or(1)));
                            if let (Some(option), Some(item)) = (option.as_mut(), item) {
                                match section {
                                    Section::Rewards => option.rewarded_items.push(item),
                                    Section::Conditions => option.required_items.push(item),
                                    _ => {}
                                }
                            }
                        }
                        "setNoble" if section == Section::Rewards => {
                            if let Some(option) = option.as_mut() {
                                option.reward_noblesse = true;
                            }
                        }
                        "setHero" if section == Section::Rewards => {
                            if let Some(option) = option.as_mut() {
                                option.reward_hero = true;
                            }
                        }
                        _ => {}
                    }
                }
                Event::Text(text) if in_category => {
                    if let Some(option) = option.as_mut() {
                        option.categories.push(text.into_inner().trim().to_string());
                    }
                }
                Event::End(e) => match e.name().as_ref() {
                    "category" => in_category = false,
                    "appliesTo" | "rewards" | "conditions" => section = Section::None,
                    "classChangeOption" => {
                        // Java skips an option that applies to no category.
                        if let Some(option) = option.take().filter(|o| !o.categories.is_empty()) {
                            data.options.push(option);
                        }
                    }
                    _ => {}
                },
                _ => {}
            }
        }
        data
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ct0_file_leaves_the_class_master_off() {
        let data = ClassMasterData::load_from(crate::data::DIST_GAME);
        assert!(!data.enabled);
        assert!(data.options.is_empty());
    }

    #[test]
    fn an_enabled_file_reads_every_option() {
        let data = ClassMasterData::parse(
            r#"<list><classMaster classChangeEnabled="true" showPopupWindow="true">
                <classChangeOption name="Free"><appliesTo><category>FIRST_CLASS_GROUP</category></appliesTo></classChangeOption>
                <classChangeOption name="Pay"><appliesTo><category>SECOND_CLASS_GROUP</category><category>THIRD_CLASS_GROUP</category></appliesTo>
                    <rewards><item id="6622" /><setNoble /></rewards>
                    <conditions><item id="57" count="1000000" /></conditions></classChangeOption>
                <classChangeOption name="Nobody"><appliesTo></appliesTo></classChangeOption>
            </classMaster></list>"#,
        );
        assert!(data.enabled && data.spawn_class_masters && data.show_popup_window);
        assert_eq!(data.options.len(), 2);
        assert_eq!(
            data.options[1].categories,
            ["SECOND_CLASS_GROUP", "THIRD_CLASS_GROUP"]
        );
        assert_eq!(data.options[1].rewarded_items, [(6622, 1)]);
        assert_eq!(data.options[1].required_items, [(57, 1_000_000)]);
        assert!(data.options[1].reward_noblesse && !data.options[1].reward_hero);
    }
}
