//! The classes that each trainer teaches (`data/SkillLearn.xml`).

use crate::data::xml;
use crate::data::xml::attr_i32;
use std::collections::HashMap;

use quick_xml::events::Event;
use tracing::info;

pub const SKILL_LEARN_FILE: &str = "data/SkillLearn.xml";

#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct SkillLearnData {
    /// By NPC id: the classes that it teaches, in the order of the file.
    teach: HashMap<i32, Vec<i32>>,
}

impl SkillLearnData {
    pub fn load_from(file_path: &str) -> Self {
        let mut teach: HashMap<i32, Vec<i32>> = HashMap::new();
        if let Ok(content) = std::fs::read_to_string(format!("{file_path}{SKILL_LEARN_FILE}")) {
            let mut npc: Option<i32> = None;
            let mut in_class = false;
            for event in xml::events(&content) {
                match event {
                    Event::Start(e) => match e.name().as_ref() {
                        "npc" => npc = attr_i32(&e, "id"),
                        "classId" => in_class = true,
                        _ => {}
                    },
                    Event::Text(t) if in_class => {
                        if let (Some(npc), Ok(class_id)) =
                            (npc, t.into_inner().trim().parse::<i32>())
                        {
                            teach.entry(npc).or_default().push(class_id);
                        }
                    }
                    Event::End(e) => match e.name().as_ref() {
                        "npc" => npc = None,
                        "classId" => in_class = false,
                        _ => {}
                    },
                    _ => {}
                }
            }
        }
        info!("SkillLearnData: Loaded {} npc skill learn.", teach.len());
        Self { teach }
    }

    pub fn empty() -> Self {
        Self::default()
    }

    /// Whether this trainer teaches the class. For a class of the third change, the caller
    /// must pass the class it came from, because the same trainers teach it.
    pub fn can_teach(&self, npc_id: i32, class_id: i32) -> bool {
        self.teach
            .get(&npc_id)
            .is_some_and(|classes| classes.contains(&class_id))
    }

    /// The classes this trainer teaches, in the order of the file.
    pub fn classes_to_teach(&self, npc_id: i32) -> &[i32] {
        self.teach.get(&npc_id).map_or(&[], Vec::as_slice)
    }

    /// Test hook.
    #[doc(hidden)]
    pub fn insert_for_test(&mut self, npc_id: i32, classes: &[i32]) {
        self.teach.insert(npc_id, classes.to_vec());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Auron (30010) teaches human fighters but no mystics.
    #[test]
    fn ct0_skill_learn_loads_the_trainer_class_lists() {
        let d = SkillLearnData::load_from(crate::data::DIST_GAME);
        assert_eq!(d.teach.len(), 217);
        assert!(d.can_teach(30010, 0));
        assert!(d.can_teach(30010, 9));
        assert!(!d.can_teach(30010, 10));
    }
}
