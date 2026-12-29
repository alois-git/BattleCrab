//! Ports of CT_0 Interlude's three fishing loaders — `data/xml/FishData`
//! (`data/stats/fishing/fishes.xml`), `FishingRodsData` (`fishingRods.xml`)
//! and `FishingMonstersData` (`fishingMonsters.xml`).
//!
//! These feed Interlude's pumping/reeling minigame
//! (`game_loop::activities::fishing`, CT_0 `mechanics/fishing/Fishing.java`):
//! a fish with HP and a combat timer, fought with the Pumping and Reeling
//! skills.

use crate::data::xml;
use crate::data::xml::{attr_f64, attr_i32, attr_str};
use quick_xml::events::Event;
use std::collections::HashMap;
use tracing::info;

pub const FISHES_FILE: &str = "data/stats/fishing/fishes.xml";
pub const FISHING_RODS_FILE: &str = "data/stats/fishing/fishingRods.xml";
pub const FISHING_MONSTERS_FILE: &str = "data/stats/fishing/fishingMonsters.xml";
pub const LURES_FILE: &str = "data/stats/fishing/lures.xml";
pub const DISTRIBUTIONS_FILE: &str = "data/stats/fishing/distributions.xml";
pub const FISHING_PLACES_FILE: &str = "data/stats/fishing/fishingPlaces.xml";

/// How many groups of fish there are, see [`group_id`].
const FISH_GROUPS: usize = 11;
/// One number for each group of fish.
pub type FishGroupWeights = [i32; FISH_GROUPS];

/// Java `Fish` — one `<fish>` row.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Fish {
    pub fish_id: i32,
    pub item_id: i32,
    pub item_name: String,
    /// `fishGroup` as written (`swift`, `ugly`, `wide`, `easy_*`, `hard_*`,
    /// `fish_box`, `hs_fish`); Java maps it to a group id in `getGroupId`.
    pub fish_group: String,
    pub fish_level: i32,
    pub fish_bite_rate: f64,
    pub fish_guts: f64,
    pub fish_hp: i32,
    pub fish_max_length: i32,
    pub fish_length_rate: f64,
    pub hp_regen: f64,
    pub start_combat_time: i32,
    pub combat_duration: i32,
    pub guts_check_time: i32,
    pub guts_check_probability: f64,
    pub cheating_prob: f64,
    /// Java `getGroupId(fishGroup)`, the number the fish lookup and
    /// `ExFishingStart` use.
    pub fish_group_id: i32,
    /// Java `getGradeId(fishGrade)`: `fish_easy` 0, `fish_normal` 1,
    /// `fish_hard` 2.
    pub fish_grade: i32,
}

/// Java `FishingRod`.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct FishingRod {
    pub id: i32,
    pub item_id: i32,
    pub level: i32,
    pub name: String,
    pub damage: f64,
}

/// Java `FishingMonster` — the mob a reel-in can pull up instead of a fish.
#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct FishingMonster {
    pub user_min_level: i32,
    pub user_max_level: i32,
    pub npc_id: i32,
    pub probability: i32,
}

/// What a lure attracts, and how fast.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Lure {
    pub item_id: i32,
    /// The time until a bite is divided by this.
    pub bite_speed: f64,
    pub is_night_lure: bool,
    /// Added to the length of a fish in the championship, in thousandths of a centimetre.
    pub extra_length: i32,
    /// Added to the chance that a fish counts for the championship.
    pub extra_championship_percent: f64,
    pub liked_by: FishGroupWeights,
}

/// The fish that live in a place, in percent. What is missing to 100 is the
/// chance that nothing bites.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct FishDistribution {
    pub by_day: FishGroupWeights,
    pub at_night: FishGroupWeights,
}

/// Where places overlap, the special place wins over the ordinary one, and the
/// ordinary one over the default.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum FishingPlaceKind {
    Default,
    Ordinary,
    /// The line can land on dry ground here.
    Special,
}

/// The rules of a `fishing_place_N` zone.
#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct FishingPlace {
    pub distribution_id: i32,
    pub kind: FishingPlaceKind,
    /// Two casts closer than this are at the same spot.
    pub spot_radius: i32,
    /// After more casts than this at one spot, almost nothing bites there.
    pub casts_per_spot: u32,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct InterludeFishingData {
    pub fishes: Vec<Fish>,
    /// By item id.
    pub lures: HashMap<i32, Lure>,
    pub distributions: HashMap<i32, FishDistribution>,
    /// By the number in the name of the zone.
    pub places: HashMap<i32, FishingPlace>,
    /// `_fishingRods`, keyed by `fishingRodItemId`.
    pub rods: HashMap<i32, FishingRod>,
    /// `_fishingMonstersData`, keyed by `fishingMonsterId`.
    pub monsters: HashMap<i32, FishingMonster>,
}

/// The number of a group of fish, which the client knows too. Anything unknown
/// is 0, like `wide`.
fn group_id(group: &str) -> i32 {
    match group.to_ascii_lowercase().as_str() {
        "swift" => 1,
        "ugly" => 2,
        "fish_box" => 3,
        "easy_wide" => 4,
        "easy_swift" => 5,
        "easy_ugly" => 6,
        "hard_wide" => 7,
        "hard_swift" => 8,
        "hard_ugly" => 9,
        "hs_fish" => 10,
        _ => 0,
    }
}

/// Java `Fish.getGradeId`.
fn grade_id(grade: &str) -> Option<i32> {
    match grade {
        "fish_easy" => Some(0),
        "fish_normal" => Some(1),
        "fish_hard" => Some(2),
        _ => None,
    }
}

fn load_lures(xml_text: &str) -> HashMap<i32, Lure> {
    let mut lures = HashMap::new();
    let mut current: Option<Lure> = None;
    for event in xml::events(xml_text) {
        match event {
            Event::Start(e) if e.name().as_ref() == "lure" => {
                current = Some(Lure {
                    item_id: attr_i32(&e, "lureItemId").unwrap_or(0),
                    bite_speed: attr_f64(&e, "revisionNumber").unwrap_or(1.0),
                    is_night_lure: attr_str(&e, "lureType").as_deref() == Some("NIGHT_LURE"),
                    extra_length: attr_f64(&e, "lengthBonus").unwrap_or(0.0) as i32,
                    extra_championship_percent: attr_f64(&e, "lengthRateBonus").unwrap_or(0.0),
                    liked_by: FishGroupWeights::default(),
                });
            }
            Event::Empty(e) if e.name().as_ref() == "set" => {
                if let Some(lure) = &mut current {
                    set_weight(&mut lure.liked_by, &e);
                }
            }
            Event::End(e) if e.name().as_ref() == "lure" => {
                lures.extend(current.take().map(|lure| (lure.item_id, lure)));
            }
            _ => {}
        }
    }
    lures
}

fn load_distributions(xml_text: &str) -> HashMap<i32, FishDistribution> {
    let mut distributions: HashMap<i32, FishDistribution> = HashMap::new();
    let mut id = 0;
    let mut at_night = false;
    for event in xml::events(xml_text) {
        match event {
            Event::Start(e) => match e.name().as_ref() {
                "distribution" => id = attr_i32(&e, "id").unwrap_or(0),
                "defaultFishing" => at_night = false,
                "nightFishing" => at_night = true,
                _ => {}
            },
            Event::Empty(e) if e.name().as_ref() == "set" => {
                let distribution = distributions.entry(id).or_default();
                let weights = if at_night {
                    &mut distribution.at_night
                } else {
                    &mut distribution.by_day
                };
                set_weight(weights, &e);
            }
            _ => {}
        }
    }
    distributions
}

fn set_weight(weights: &mut FishGroupWeights, set: &quick_xml::events::BytesStart) {
    let group = group_id(&attr_str(set, "fishType").unwrap_or_default());
    weights[group as usize] = attr_i32(set, "value").unwrap_or(0);
}

fn load_places(xml_text: &str) -> HashMap<i32, FishingPlace> {
    let mut places = HashMap::new();
    for event in xml::events(xml_text) {
        if let Event::Empty(e) | Event::Start(e) = event
            && e.name().as_ref() == "fishingPlace"
        {
            let kind = match attr_str(&e, "fishingPlaceType").as_deref() {
                Some("FISHING_PLACE_TYPE2") => FishingPlaceKind::Special,
                Some("FISHING_PLACE_TYPE1") => FishingPlaceKind::Ordinary,
                _ => FishingPlaceKind::Default,
            };
            let place = FishingPlace {
                distribution_id: attr_i32(&e, "distributionId").unwrap_or(0),
                kind,
                spot_radius: attr_i32(&e, "limitGrid").unwrap_or(0),
                casts_per_spot: attr_i32(&e, "maintainDistributionTime").unwrap_or(0) as u32,
            };
            places.insert(attr_i32(&e, "id").unwrap_or(0), place);
        }
    }
    places
}

impl InterludeFishingData {
    pub fn load_from(file_path: &str) -> Self {
        let mut data = Self::default();
        let read = |f: &str| std::fs::read_to_string(format!("{file_path}{f}")).unwrap_or_default();

        for event in xml::events(&read(FISHES_FILE)) {
            if let Event::Empty(e) | Event::Start(e) = event
                && e.name().as_ref() == "fish"
            {
                let s = |k: &str| attr_str(&e, k).unwrap_or_default();
                let i = |k: &str| attr_i32(&e, k).unwrap_or(0);
                let f = |k: &str| attr_f64(&e, k).unwrap_or(0.0);
                // `getGradeId` answers -1 for an unknown grade, which the
                // switch then files nowhere.
                let Some(fish_grade) = grade_id(&s("fishGrade")) else {
                    continue;
                };
                let fish = Fish {
                    fish_id: i("fishId"),
                    item_id: i("itemId"),
                    item_name: s("itemName"),
                    fish_group_id: group_id(&s("fishGroup")),
                    fish_group: s("fishGroup"),
                    fish_level: i("fishLevel"),
                    fish_bite_rate: f("fishBiteRate"),
                    fish_guts: f("fishGuts"),
                    fish_hp: i("fishHp"),
                    fish_max_length: i("fishMaxLength"),
                    fish_length_rate: f("fishLengthRate"),
                    hp_regen: f("hpRegen"),
                    start_combat_time: i("startCombatTime"),
                    combat_duration: i("combatDuration"),
                    guts_check_time: i("gutsCheckTime"),
                    guts_check_probability: f("gutsCheckProbability"),
                    cheating_prob: f("cheatingProb"),
                    fish_grade,
                };
                data.fishes.push(fish);
            }
        }

        for event in xml::events(&read(FISHING_RODS_FILE)) {
            if let Event::Empty(e) | Event::Start(e) = event
                && e.name().as_ref() == "fishingRod"
            {
                let rod = FishingRod {
                    id: attr_i32(&e, "fishingRodId").unwrap_or(0),
                    item_id: attr_i32(&e, "fishingRodItemId").unwrap_or(0),
                    level: attr_i32(&e, "fishingRodLevel").unwrap_or(0),
                    name: attr_str(&e, "fishingRodName").unwrap_or_default(),
                    damage: attr_f64(&e, "fishingRodDamage").unwrap_or(0.0),
                };
                data.rods.insert(rod.item_id, rod);
            }
        }

        for event in xml::events(&read(FISHING_MONSTERS_FILE)) {
            if let Event::Empty(e) | Event::Start(e) = event
                && e.name().as_ref() == "fishingMonster"
            {
                let m = FishingMonster {
                    user_min_level: attr_i32(&e, "userMinLevel").unwrap_or(0),
                    user_max_level: attr_i32(&e, "userMaxLevel").unwrap_or(0),
                    npc_id: attr_i32(&e, "fishingMonsterId").unwrap_or(0),
                    probability: attr_i32(&e, "probability").unwrap_or(0),
                };
                data.monsters.insert(m.npc_id, m);
            }
        }

        data.lures = load_lures(&read(LURES_FILE));
        data.distributions = load_distributions(&read(DISTRIBUTIONS_FILE));
        data.places = load_places(&read(FISHING_PLACES_FILE));

        info!("FishData: Loaded {} fishes.", data.fishes.len());
        info!("FishData: Loaded {} lures.", data.lures.len());
        info!("FishingRodsData: Loaded {} fishing rods.", data.rods.len());
        info!(
            "FishingMonstersData: Loaded {} fishing monsters.",
            data.monsters.len()
        );
        data
    }

    pub fn empty() -> Self {
        Self::default()
    }

    pub fn fish_for(&self, level: i32, group: i32) -> Vec<&Fish> {
        self.fishes
            .iter()
            .filter(|f| f.fish_level == level && f.fish_group_id == group)
            .collect()
    }

    pub fn lure(&self, item_id: i32) -> Option<&Lure> {
        self.lures.get(&item_id)
    }

    /// Java `FishingRodsData.getFishingRod(itemId)`.
    pub fn rod(&self, item_id: i32) -> Option<&FishingRod> {
        self.rods.get(&item_id)
    }

    /// Java `FishingMonstersData.getFishingMonster(level)`: the first monster
    /// whose player level range holds `level` (the ranges do not overlap).
    pub fn monster_for_level(&self, level: i32) -> Option<&FishingMonster> {
        self.monsters
            .values()
            .find(|m| level >= m.user_min_level && level <= m.user_max_level)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Counts are what CT_0's three loaders report on its own datapack:
    /// 278 `<fish>` rows with distinct ids per grade, 6 rods, 8 monsters.
    #[test]
    fn ct0_fishing_tables_load() {
        let d = InterludeFishingData::load_from(crate::data::DIST_GAME);
        assert_eq!(d.fishes.len(), 278);
        assert_eq!(d.lures.len(), 30);
        assert_eq!(d.distributions.len(), 4);
        assert_eq!(d.places.len(), 43);
        assert_eq!(d.rods.len(), 6);
        assert_eq!(d.monsters.len(), 8);

        // fishes.xml row 1: Small Nimble Green Fish, a normal-grade swift fish.
        let nimble = &d.fishes[0];
        assert_eq!(nimble.item_id, 6411);
        assert_eq!(nimble.fish_group, "swift");
        assert_eq!(nimble.fish_hp, 100);
        assert_eq!(nimble.combat_duration, 24);
        assert_eq!(nimble.fish_group_id, 1);

        // Level 1 normal-grade swift fish: just the one.
        let ids: Vec<i32> = d.fish_for(1, 1).iter().map(|f| f.item_id).collect();
        assert_eq!(ids, vec![6411]);
        assert_eq!(d.monster_for_level(5).map(|m| m.npc_id), None);
        assert_eq!(d.monster_for_level(30).map(|m| m.npc_id), Some(18321));

        // fishingRods.xml: Baby Duck Rod (6529), level 20, damage 20.
        let rod = &d.rods[&6529];
        assert_eq!((rod.level, rod.damage), (20, 20.0));

        // fishingMonsters.xml: 18319 for players 6..15 at 5%.
        let m = d.monsters[&18319];
        assert_eq!(
            (m.user_min_level, m.user_max_level, m.probability),
            (6, 15, 5)
        );
    }
}
