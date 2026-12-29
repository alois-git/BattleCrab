//! The pets (`data/stats/pets/*.xml`). A pet belongs to the collar that summons it. Its
//! food, its stats at each level and its skills come from here and not from its NPC
//! template.

use crate::data::xml;
use std::collections::HashMap;

use quick_xml::events::Event;
use tracing::info;

const PETS_DIR: &str = "data/stats/pets";

/// The values of a pet at one level.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PetLevel {
    /// How much food the pet can hold at this level.
    pub max_meal: i32,
    /// How much food the pet uses each time, outside and in a fight.
    pub consume_meal_in_normal: i32,
    pub consume_meal_in_battle: i32,
    /// Cumulative experience required to *be* this level.
    pub exp: i64,
    /// The percentage of the XP and SP that the owner keeps. The pet gets the rest. The
    /// default is 100, so the pet gets nothing.
    pub owner_exp_taken: i32,

    /// The base stats at this level. They replace those of the NPC template, and the usual
    /// bonuses are added to them.
    pub p_atk: f64,
    pub m_atk: f64,
    pub p_def: f64,
    pub m_def: f64,
    pub max_hp: f64,
    pub max_mp: f64,
    pub regen_hp: f64,
    pub regen_mp: f64,
    /// The speeds of a player who rides this animal. Flying uses the running speed.
    pub ride_walk_spd: f64,
    pub ride_run_spd: f64,
    pub ride_slow_swim_spd: f64,
    pub ride_fast_swim_spd: f64,
    /// The rider's own attack values, in place of his weapon. The wyvern has none.
    pub ride_p_atk: f64,
    pub ride_m_atk: f64,
    pub ride_p_atk_spd: f64,
    /// How many Beast shots of the owner one attack uses. The number grows with the pet's
    /// level.
    pub soulshot_count: i32,
    pub spiritshot_count: i32,
}

#[derive(Debug, Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
pub struct PetSkillLearn {
    pub skill_id: i32,
    /// 0 means that the skill's level follows the pet's level. See
    /// [`PetTemplate::available_level`].
    pub skill_level: i32,
    /// The pet level at which this row becomes usable.
    pub min_level: i32,
}

/// One kind of pet.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PetTemplate {
    pub npc_id: i32,
    /// The collar item that summons this pet. The pet's saved row is keyed by
    /// the *object id* of one such item, which is how two collars of the same
    /// kind stay two different pets.
    pub item_id: i32,
    /// The food item this pet eats (`PetFood` handler checks it).
    pub food_item_id: i32,
    pub hungry_limit: i32,
    /// Inventory weight limit.
    pub load: i32,
    /// Per-level rows, indexed by level.
    pub levels: HashMap<i32, PetLevel>,
    /// The skills that the owner can order the pet to use. Those of the Baby Buffalo (4717
    /// and 4718) are its automatic heals.
    pub skills: Vec<PetSkillLearn>,
}

impl PetTemplate {
    /// The food capacity at this level. If the level is missing, the highest one below it
    /// counts.
    pub fn max_meal(&self, level: i32) -> i32 {
        self.levels
            .get(&level)
            .map(|l| l.max_meal)
            .unwrap_or_else(|| {
                self.levels
                    .iter()
                    .filter(|(l, _)| **l <= level)
                    .max_by_key(|(l, _)| **l)
                    .map(|(_, r)| r.max_meal)
                    .unwrap_or(0)
            })
    }

    /// The lowest level that this pet has values for. A loaded pet is raised to it if its
    /// saved level is lower.
    pub fn min_level(&self) -> i32 {
        self.levels.keys().copied().min().unwrap_or(1)
    }

    /// The total XP needed for this level. A loaded pet gets at least this much, so it
    /// never loses a level when the XP table changes.
    pub fn exp_for_level(&self, level: i32) -> i64 {
        self.levels.get(&level).map(|l| l.exp).unwrap_or(0)
    }

    /// The level at which this pet can use the skill, or 0 if it does not have the skill.
    ///
    /// A row with a fixed level counts once the pet has reached its `minLevel`, and the
    /// highest one wins. For a row with level 0 the skill follows the pet: `level / 10`
    /// below level 70, and one more for every 5 levels from there. This is limited to
    /// `max_skill_level`, because some skills have fewer levels.
    ///
    /// If the pet is below every `minLevel`, it still gets level 1.
    pub fn available_level(&self, skill_id: i32, pet_level: i32, max_skill_level: i32) -> i32 {
        let mut lvl = 0;
        let mut found = false;
        for row in self.skills.iter().filter(|s| s.skill_id == skill_id) {
            found = true;
            if row.skill_level == 0 {
                lvl = if pet_level < 70 {
                    (pet_level / 10).max(1)
                } else {
                    7 + ((pet_level - 70) / 5)
                };
                if lvl > max_skill_level {
                    lvl = max_skill_level;
                }
                break;
            } else if row.min_level <= pet_level && row.skill_level > lvl {
                lvl = row.skill_level;
            }
        }
        if found && lvl == 0 { 1 } else { lvl }
    }

    /// The values at this level. Above the table, the highest level counts. Returns `None`
    /// below it.
    pub fn level_row(&self, level: i32) -> Option<&PetLevel> {
        self.levels.get(&level).or_else(|| {
            let top = self.levels.keys().copied().max()?;
            if level > top {
                self.levels.get(&top)
            } else {
                None
            }
        })
    }
}

#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct PetData {
    by_npc: HashMap<i32, PetTemplate>,
    /// The pet's NPC id by the item id of its collar.
    by_item: HashMap<i32, i32>,
}

impl PetData {
    pub fn load() -> Self {
        Self::load_from("")
    }

    pub fn load_from(file_path: &str) -> Self {
        let mut by_npc: HashMap<i32, PetTemplate> = HashMap::new();
        let mut by_item: HashMap<i32, i32> = HashMap::new();
        {
            for path in crate::data::xml::xml_files_in(format!("{file_path}{PETS_DIR}")) {
                if let Ok(content) = std::fs::read_to_string(&path) {
                    parse_str(&content, &mut by_npc, &mut by_item);
                }
            }
        }
        info!("PetData: Loaded {} pet templates.", by_npc.len());
        Self { by_npc, by_item }
    }

    pub fn get(&self, npc_id: i32) -> Option<&PetTemplate> {
        self.by_npc.get(&npc_id)
    }

    /// The pet that this collar summons.
    pub fn by_item_id(&self, item_id: i32) -> Option<&PetTemplate> {
        self.by_item
            .get(&item_id)
            .and_then(|npc| self.by_npc.get(npc))
    }

    /// Whether this item is a pet collar at all.
    pub fn is_pet_collar(&self, item_id: i32) -> bool {
        self.by_item.contains_key(&item_id)
    }

    #[cfg(test)]
    pub fn insert_for_test(&mut self, t: PetTemplate) {
        self.by_item.insert(t.item_id, t.npc_id);
        self.by_npc.insert(t.npc_id, t);
    }

    pub fn len(&self) -> usize {
        self.by_npc.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_npc.is_empty()
    }
}

fn parse_str(
    content: &str,
    by_npc: &mut HashMap<i32, PetTemplate>,
    by_item: &mut HashMap<i32, i32>,
) {
    let mut cur: Option<PetTemplate> = None;
    let mut cur_level: i32 = 0;
    let mut in_stats = false;

    for event in xml::events(content) {
        match event {
            Event::Start(e) | Event::Empty(e) => {
                let name = e.name().as_ref().to_owned();
                match name.as_str() {
                    "pet" => {
                        let mut t = PetTemplate::default();
                        for a in e.attributes().flatten() {
                            let v = a.value.parse::<i32>().unwrap_or(0);
                            match a.key.as_ref() {
                                "id" => t.npc_id = v,
                                "itemId" => t.item_id = v,
                                _ => {}
                            }
                        }
                        cur = Some(t);
                    }
                    "stats" => in_stats = true,
                    // Only skills use the tag `<skill>` in these files.
                    "skill" => {
                        let mut row = PetSkillLearn::default();
                        for a in e.attributes().flatten() {
                            let v = a.value.parse::<i32>().unwrap_or(0);
                            match a.key.as_ref() {
                                "skillId" => row.skill_id = v,
                                "skillLevel" => row.skill_level = v,
                                "minLevel" => row.min_level = v,
                                _ => {}
                            }
                        }
                        if let Some(t) = cur.as_mut()
                            && row.skill_id != 0
                        {
                            t.skills.push(row);
                        }
                    }
                    "stat" => {
                        cur_level = e
                            .attributes()
                            .flatten()
                            .find(|a| a.key.as_ref() == "level")
                            .and_then(|a| a.value.parse().ok())
                            .unwrap_or(0);
                        if let Some(t) = cur.as_mut() {
                            t.levels.entry(cur_level).or_default();
                        }
                    }
                    "set" => {
                        let mut key = String::new();
                        let mut val = String::new();
                        // `speed_on_ride` has several attributes instead of `val`.
                        let mut ride = [0.0f64; 4];
                        for a in e.attributes().flatten() {
                            match a.key.as_ref() {
                                "name" => key = a.value.into_owned(),
                                "val" => val = a.value.into_owned(),
                                k @ ("walk" | "run" | "slowSwim" | "fastSwim") => {
                                    let idx = match k {
                                        "walk" => 0,
                                        "run" => 1,
                                        "slowSwim" => 2,
                                        _ => 3,
                                    };
                                    ride[idx] = a.value.parse().unwrap_or(0.0);
                                }
                                _ => {}
                            }
                        }
                        let Some(t) = cur.as_mut() else { continue };
                        // Outside `<stats>` the sets are species-wide; inside
                        // they belong to the level being built.
                        if !in_stats {
                            match key.as_str() {
                                // The food can be a list, such as `5169;5168;6316` for
                                // striders. Only the first one is kept.
                                "food" => {
                                    t.food_item_id = val
                                        .split(';')
                                        .next()
                                        .and_then(|v| v.trim().parse().ok())
                                        .unwrap_or(0)
                                }
                                "hungry_limit" => t.hungry_limit = val.parse().unwrap_or(0),
                                "load" => t.load = val.parse().unwrap_or(0),
                                _ => {}
                            }
                        } else if let Some(row) = t.levels.get_mut(&cur_level) {
                            match key.as_str() {
                                "max_meal" => row.max_meal = val.parse().unwrap_or(0),
                                // The owner's percentage, 73 for most pets.
                                "get_exp_type" => row.owner_exp_taken = val.parse().unwrap_or(100),
                                "org_pattack" => row.p_atk = val.parse().unwrap_or(0.0),
                                "org_mattack" => row.m_atk = val.parse().unwrap_or(0.0),
                                "org_pdefend" => row.p_def = val.parse().unwrap_or(0.0),
                                "org_mdefend" => row.m_def = val.parse().unwrap_or(0.0),
                                "org_hp" => row.max_hp = val.parse().unwrap_or(0.0),
                                "org_mp" => row.max_mp = val.parse().unwrap_or(0.0),
                                "org_hp_regen" => row.regen_hp = val.parse().unwrap_or(0.0),
                                "soulshot_count" => row.soulshot_count = val.parse().unwrap_or(0),
                                "spiritshot_count" => {
                                    row.spiritshot_count = val.parse().unwrap_or(0)
                                }
                                "org_mp_regen" => row.regen_mp = val.parse().unwrap_or(0.0),
                                "consume_meal_in_normal" => {
                                    row.consume_meal_in_normal = val.parse().unwrap_or(0)
                                }
                                "consume_meal_in_battle" => {
                                    row.consume_meal_in_battle = val.parse().unwrap_or(0)
                                }
                                "exp" => row.exp = val.parse().unwrap_or(0),
                                "pattack_on_ride" => row.ride_p_atk = val.parse().unwrap_or(0.0),
                                "mattack_on_ride" => row.ride_m_atk = val.parse().unwrap_or(0.0),
                                "attack_speed_on_ride" => {
                                    row.ride_p_atk_spd = val.parse().unwrap_or(0.0)
                                }
                                "speed_on_ride" => {
                                    row.ride_walk_spd = ride[0];
                                    row.ride_run_spd = ride[1];
                                    row.ride_slow_swim_spd = ride[2];
                                    row.ride_fast_swim_spd = ride[3];
                                }
                                _ => {}
                            }
                        }
                    }
                    _ => {}
                }
            }
            Event::End(e) => match e.name().as_ref() {
                "stats" => in_stats = false,
                "pet" => {
                    if let Some(t) = cur.take()
                        && t.npc_id > 0
                    {
                        if t.item_id > 0 {
                            by_item.insert(t.item_id, t.npc_id);
                        }
                        by_npc.insert(t.npc_id, t);
                    }
                }
                _ => {}
            },
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::data::dist;

    #[test]
    fn real_dist_pets_load() {
        let d = dist::pets();
        assert_eq!(d.len(), 12, "pet species");

        // Wind Strider (12526) lists three foods (`5169;5168;6316`); the
        // first must survive the parse instead of the whole value failing.
        assert_eq!(d.get(12526).expect("Wind Strider").food_item_id, 5169);

        let wolf = d.get(12077).expect("Wolf 12077 loads");
        assert_eq!(wolf.item_id, 2375, "summoned by the Wolf Collar");
        assert_eq!(wolf.food_item_id, 2515, "eats Pet Food");
        assert_eq!(wolf.hungry_limit, 55);

        let l1 = wolf.levels.get(&1).expect("Wolf level 1");
        assert!(
            (l1.p_atk - 2.118_644_068).abs() < 1e-6,
            "org_pattack: {}",
            l1.p_atk
        );
        assert!(
            (l1.m_atk - 1.446_759_259).abs() < 1e-6,
            "org_mattack: {}",
            l1.m_atk
        );
        assert!(
            (l1.p_def - 11.111_111_11).abs() < 1e-6,
            "org_pdefend: {}",
            l1.p_def
        );
        assert!(
            (l1.max_hp - 19.872_596_153_846).abs() < 1e-6,
            "org_hp: {}",
            l1.max_hp
        );
        assert_eq!(l1.max_mp, 20.0, "org_mp");
        assert_eq!(l1.regen_hp, 2.0, "org_hp_regen");
        assert!(
            (l1.regen_mp - 0.9).abs() < 1e-9,
            "org_mp_regen: {}",
            l1.regen_mp
        );
        assert_eq!(l1.soulshot_count, 1, "soulshot_count");
        assert_eq!(l1.spiritshot_count, 1, "spiritshot_count");
        assert_eq!(
            l1.owner_exp_taken, 73,
            "get_exp_type is the owner's percentage share"
        );

        // Growth is the whole point: a higher level must be strictly stronger.
        let top = wolf.levels.keys().copied().max().expect("levels");
        let ltop = wolf.levels.get(&top).unwrap();
        assert!(
            ltop.p_atk > l1.p_atk,
            "p.atk grows with level ({} → {})",
            l1.p_atk,
            ltop.p_atk
        );
        assert!(
            ltop.max_hp > l1.max_hp,
            "HP grows with level ({} → {})",
            l1.max_hp,
            ltop.max_hp
        );
        assert!(
            ltop.regen_hp > l1.regen_hp,
            "regen grows with level ({} → {})",
            l1.regen_hp,
            ltop.regen_hp
        );
        assert!(
            ltop.soulshot_count > l1.soulshot_count,
            "shot cost grows with level ({} → {})",
            l1.soulshot_count,
            ltop.soulshot_count
        );
        assert_eq!(wolf.max_meal(1), 248, "level 1 food capacity");

        // The collar lookup is what `SummonPet` uses.
        assert_eq!(d.by_item_id(2375).map(|t| t.npc_id), Some(12077));
        assert!(d.is_pet_collar(2375));
        assert!(!d.is_pet_collar(57), "adena is not a collar");
    }

    /// The values of the pet and those of one level are both `<set>` tags. Only the ones
    /// inside `<stats>` belong to a level.
    #[test]
    fn species_and_level_sets_do_not_bleed_into_each_other() {
        let d = dist::pets();
        let wolf = d.get(12077).unwrap();
        assert!(wolf.levels.len() > 1, "several levels parsed");
        // `food` is species-wide and must not have landed in a level row.
        assert!(
            wolf.levels.values().all(|l| l.max_meal > 0),
            "every level got its own max_meal"
        );
    }

    #[test]
    fn a_strider_has_attack_values_for_its_rider() {
        let data = dist::pets();
        let row = data.get(12526).unwrap().level_row(60).unwrap();
        assert!((row.ride_p_atk - 187.3).abs() < 0.1, "{}", row.ride_p_atk);
        assert!(row.ride_m_atk > 0.0);
        assert_eq!(row.ride_p_atk_spd, 350.0);
    }

    /// A player on a wyvern moves at the wyvern's speed. Above the highest level in the
    /// table, that level counts.
    #[test]
    fn wyvern_ride_speeds_parse() {
        let d = dist::pets();
        let wyvern = d.get(12621).expect("wyvern 12621 loads");
        let row = wyvern.level_row(1).expect("level 1 row");
        assert_eq!(row.ride_run_spd, 250.0);
        assert_eq!(row.ride_walk_spd, 250.0);
        assert_eq!(row.ride_fast_swim_spd, 140.0);
        assert_eq!(row.ride_slow_swim_spd, 140.0);
        let top = wyvern.levels.keys().copied().max().unwrap();
        assert!(
            wyvern.level_row(top + 40).is_some(),
            "past the table, the top row answers"
        );
        assert!(
            wyvern.level_row(0).is_none(),
            "below the floor Java returns null (caller keeps its base)"
        );
    }

    /// `max_meal` falls back to the highest level at or below the one asked
    /// for, so an out-of-table level still answers.
    #[test]
    fn max_meal_clamps_to_the_table() {
        let d = dist::pets();
        let wolf = d.get(12077).unwrap();
        let top = wolf.levels.keys().copied().max().unwrap();
        assert_eq!(
            wolf.max_meal(top + 50),
            wolf.max_meal(top),
            "past the table, use its top row"
        );
    }

    /// The skills of a Baby Buffalo follow its level.
    #[test]
    fn real_dist_pet_skills_load_and_scale() {
        let d = dist::pets();
        let buffalo = d.get(12780).expect("Baby Buffalo 12780 loads");
        assert!(
            buffalo.skills.iter().any(|s| s.skill_id == 4717),
            "Heal Trick is declared"
        );
        assert!(
            buffalo.skills.iter().any(|s| s.skill_id == 4718),
            "Greater Heal Trick too"
        );
        assert!(
            buffalo.skills.iter().all(|s| s.skill_level == 0),
            "both auto-scale off the pet's level"
        );

        // `level / 10` below 70 but at least 1, then `7 + (level - 70) / 5`. The skill has
        // 12 levels.
        assert_eq!(buffalo.available_level(4717, 5, 12), 1, "floored at 1");
        assert_eq!(buffalo.available_level(4717, 40, 12), 4);
        assert_eq!(buffalo.available_level(4717, 75, 12), 8);
        assert_eq!(buffalo.available_level(4717, 99, 12), 12, "12 is its top");
        // A skill with fewer levels limits the result.
        assert_eq!(
            buffalo.available_level(4717, 99, 3),
            3,
            "clamped to the skill's own max"
        );
        assert_eq!(
            buffalo.available_level(1234, 40, 12),
            0,
            "not this pet's skill"
        );

        // Every pet skill in the files follows the pet's level.
        assert!(
            d.by_npc
                .values()
                .all(|t| t.skills.iter().all(|s| s.skill_level == 0)),
            "no fixed-level pet skill"
        );

        // A row can also have a fixed level.
        let mut fixed = buffalo.clone();
        fixed.skills = vec![
            super::PetSkillLearn {
                skill_id: 4710,
                skill_level: 2,
                min_level: 20,
            },
            super::PetSkillLearn {
                skill_id: 4710,
                skill_level: 5,
                min_level: 50,
            },
        ];
        assert_eq!(
            fixed.available_level(4710, 19, 99),
            1,
            "below its minLevel the row still answers 1"
        );
        assert_eq!(fixed.available_level(4710, 20, 99), 2);
        assert_eq!(
            fixed.available_level(4710, 60, 99),
            5,
            "the highest row reached"
        );
    }
}
