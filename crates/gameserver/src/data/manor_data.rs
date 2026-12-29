//! The seeds that can be planted, by castle (`data/Seeds.xml`). They are loaded even if
//! `AllowManor` is off.

use crate::data::xml::attr_i32_trimmed as attr_i32;
use std::collections::HashMap;

use quick_xml::Reader;
use quick_xml::events::Event;
use tracing::info;

const SEEDS_XML: &str = "data/Seeds.xml";

/// One seed and its crop. Their prices come from `ItemData` when they are needed.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Seed {
    /// The castle whose manor offers this seed (from the parent `<castle id>`).
    pub castle_id: i32,
    /// The seed that is sown into a monster.
    pub seed_id: i32,
    /// The crop that the monster then gives.
    pub crop_id: i32,
    /// The ripe crop, which the manor manager gives in exchange.
    pub mature_id: i32,
    pub level: i32,
    pub reward1: i32,
    pub reward2: i32,
    /// Whether this is the alternative seed, with a higher limit and a smaller yield.
    pub alternative: bool,
    pub limit_seeds: i32,
    pub limit_crops: i32,
}

impl Seed {
    /// The item of reward 1 or 2.
    pub fn reward(&self, reward_type: i32) -> i32 {
        if reward_type == 1 {
            self.reward1
        } else {
            self.reward2
        }
    }
}

/// The seeds by castle id.
#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct ManorData {
    by_castle: HashMap<i32, Vec<Seed>>,
}

impl ManorData {
    pub fn load() -> Self {
        Self::load_from("")
    }

    pub fn load_from(file_path: &str) -> Self {
        let content =
            std::fs::read_to_string(format!("{file_path}{SEEDS_XML}")).unwrap_or_default();
        let by_castle = parse(&content);
        let total: usize = by_castle.values().map(Vec::len).sum();
        info!(
            "ManorData: Loaded {total} seeds across {} castles.",
            by_castle.len()
        );
        Self { by_castle }
    }

    #[doc(hidden)]
    pub fn empty() -> Self {
        Self {
            by_castle: HashMap::new(),
        }
    }

    /// The seeds of a castle.
    pub fn seeds_for_castle(&self, castle_id: i32) -> &[Seed] {
        self.by_castle
            .get(&castle_id)
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    /// The castles that have seeds, sorted by id.
    pub fn manor_castle_ids(&self) -> Vec<i32> {
        let mut ids: Vec<i32> = self.by_castle.keys().copied().collect();
        ids.sort_unstable();
        ids
    }

    /// One seed for each crop of all castles, for `ExShowManorDefaultInfo`. The castles are
    /// sorted, so the list is always the same.
    pub fn all_crops(&self) -> Vec<&Seed> {
        let mut seen = std::collections::HashSet::new();
        let mut out = Vec::new();
        for castle_id in self.manor_castle_ids() {
            for seed in self.seeds_for_castle(castle_id) {
                if seen.insert(seed.crop_id) {
                    out.push(seed);
                }
            }
        }
        out
    }

    /// The seed with this id at a castle.
    pub fn seed(&self, castle_id: i32, seed_id: i32) -> Option<&Seed> {
        self.seeds_for_castle(castle_id)
            .iter()
            .find(|s| s.seed_id == seed_id)
    }

    /// The seed with this id at any castle. Seed ids are unique.
    pub fn seed_by_id(&self, seed_id: i32) -> Option<&Seed> {
        self.by_castle
            .values()
            .flatten()
            .find(|s| s.seed_id == seed_id)
    }

    /// The first seed that gives this crop, at any castle.
    pub fn seed_by_crop(&self, crop_id: i32) -> Option<&Seed> {
        self.by_castle
            .values()
            .flatten()
            .find(|s| s.crop_id == crop_id)
    }

    #[doc(hidden)]
    pub fn insert_for_test(&mut self, seed: Seed) {
        self.by_castle.entry(seed.castle_id).or_default().push(seed);
    }
}

fn parse(content: &str) -> HashMap<i32, Vec<Seed>> {
    let mut reader = Reader::from_str(content);
    let mut out: HashMap<i32, Vec<Seed>> = HashMap::new();
    let mut castle_id = 0;
    let mut buf = Vec::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) if e.name().as_ref() == "castle" => {
                castle_id = attr_i32(&e, "id").unwrap_or(0);
            }
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) if e.name().as_ref() == "crop" => {
                if let (Some(crop_id), Some(seed_id)) = (attr_i32(&e, "id"), attr_i32(&e, "seedId"))
                {
                    let alternative = e
                        .attributes()
                        .flatten()
                        .find(|a| a.key.as_ref() == "alternative")
                        .map(|a| a.value.into_owned())
                        .as_deref()
                        == Some("true");
                    out.entry(castle_id).or_default().push(Seed {
                        castle_id,
                        seed_id,
                        crop_id,
                        mature_id: attr_i32(&e, "mature_Id").unwrap_or(0),
                        level: attr_i32(&e, "level").unwrap_or(0),
                        reward1: attr_i32(&e, "reward1").unwrap_or(0),
                        reward2: attr_i32(&e, "reward2").unwrap_or(0),
                        alternative,
                        limit_seeds: attr_i32(&e, "limit_seed").unwrap_or(0),
                        limit_crops: attr_i32(&e, "limit_crops").unwrap_or(0),
                    });
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
        buf.clear();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const DIST: &str = crate::data::DIST_GAME;

    /// All nine castles have seeds.
    #[test]
    fn loads_the_seed_catalogue() {
        let m = ManorData::load_from(DIST);
        assert_eq!(
            m.manor_castle_ids(),
            (1..=9).collect::<Vec<_>>(),
            "9 castles have manor data"
        );

        let seed = m.seed(1, 5016).expect("Gludio's seed 5016");
        assert_eq!(seed.crop_id, 5073);
        assert_eq!(seed.mature_id, 5103);
        assert_eq!(seed.level, 10);
        assert_eq!(seed.reward(1), 1864);
        assert_eq!(seed.reward(2), 1878);
        assert!(!seed.alternative);
        assert_eq!(seed.limit_seeds, 8100);

        let seed_count: usize = m.by_castle.values().map(Vec::len).sum();
        assert_eq!(seed_count, 246);
        let thorn_cobol = m.seed(5, 5053).unwrap();
        assert_eq!(
            (thorn_cobol.limit_seeds, thorn_cobol.limit_crops),
            (1345, 1494)
        );
        assert!(m.seed(8, 8523).is_some_and(|s| s.level == 82));

        // The same-level alternative line is flagged.
        assert!(
            m.seed(1, 5650).is_some_and(|s| s.alternative),
            "the alternative seed is flagged"
        );
        // A castle with no such seed returns nothing.
        assert!(m.seed(1, 999_999).is_none());
    }
}
