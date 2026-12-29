//! Quest 373: Supplier of Reagents.
//!
//! Wesley gives a mixing stone, and monsters drop reagents. At the Mixing Urn the player
//! mixes an ingredient (ten of it, or one for the last three formulas) with a catalyst at
//! one of three temperatures. A higher temperature fails more often but gives more.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const WESLEY: i32 = 30166;
const URN: i32 = 31149;
// Monsters
const CRENDION: i32 = 20813;
const HALLATE_MAID: i32 = 20822;
const HALLATE_GUARDIAN: i32 = 21061;
const PLATINUM_TRIBE_SHAMAN: i32 = 20828;
const PLATINUM_GUARDIAN_SHAMAN: i32 = 21066;
const LAVA_WYRM: i32 = 21111;
const HAMES_ORC_SHAMAN: i32 = 21115;
// Items
const MIXING_STONE: i32 = 5904;
const MIXING_MANUAL: i32 = 6317;
const REAGENT_POUCH_1: i32 = 6007;
const REAGENT_POUCH_2: i32 = 6008;
const REAGENT_POUCH_3: i32 = 6009;
const REAGENT_BOX: i32 = 6010;
const WYRMS_BLOOD: i32 = 6011;
const LAVA_STONE: i32 = 6012;
const MOONSTONE_SHARD: i32 = 6013;
const ROTTEN_BONE: i32 = 6014;
const DEMONS_BLOOD: i32 = 6015;
const INFERNIUM_ORE: i32 = 6016;
const BLOOD_ROOT: i32 = 6017;
const VOLCANIC_ASH: i32 = 6018;
const QUICKSILVER: i32 = 6019;
const SULFUR: i32 = 6020;
const DEMONIC_ESSENCE: i32 = 6031;
const MIDNIGHT_OIL: i32 = 6030;
const DRACOPLASM: i32 = 6021;
const MAGMA_DUST: i32 = 6022;
const MOON_DUST: i32 = 6023;
const NECROPLASM: i32 = 6024;
const DEMONPLASM: i32 = 6025;
const INFERNO_DUST: i32 = 6026;
const FIRE_ESSENCE: i32 = 6028;
const LUNARGENT: i32 = 6029;
const DRACONIC_ESSENCE: i32 = 6027;
const ABYSS_OIL: i32 = 6032;
const HELLFIRE_OIL: i32 = 6033;
const NIGHTMARE_OIL: i32 = 6034;
const PURE_SILVER: i32 = 6320;
const MIN_LEVEL: i32 = 57;
const INGREDIENT: &str = "ingredient";
const CATALYST: &str = "catalyst";

/// What a monster drops.
enum Drop {
    /// One `item` under `chance` of 1,000,000.
    Single { item: i32, chance: i32 },
    /// Of 1000: below `first_cut` `first_count` of `first`, below
    /// `second_cut` `second_count` of `second`.
    Pair {
        first: i32,
        second: i32,
        first_cut: i32,
        second_cut: i32,
        first_count: i64,
        second_count: i64,
    },
}

fn drop_of(npc_id: i32) -> Option<Drop> {
    let pair = |first, second, first_cut, second_cut, first_count, second_count| Drop::Pair {
        first,
        second,
        first_cut,
        second_cut,
        first_count,
        second_count,
    };
    Some(match npc_id {
        PLATINUM_GUARDIAN_SHAMAN => Drop::Single {
            item: REAGENT_BOX,
            chance: 442_000,
        },
        HAMES_ORC_SHAMAN => Drop::Single {
            item: REAGENT_POUCH_3,
            chance: 470_000,
        },
        PLATINUM_TRIBE_SHAMAN => pair(REAGENT_POUCH_2, QUICKSILVER, 680, 900, 1, 2),
        HALLATE_MAID => pair(REAGENT_POUCH_1, VOLCANIC_ASH, 664, 844, 1, 1),
        HALLATE_GUARDIAN => pair(DEMONS_BLOOD, MOONSTONE_SHARD, 729, 833, 3, 1),
        CRENDION => pair(ROTTEN_BONE, QUICKSILVER, 618, 1000, 1, 1),
        LAVA_WYRM => pair(WYRMS_BLOOD, LAVA_STONE, 505, 750, 1, 1),
        _ => return None,
    })
}

/// Ingredients needed, ingredient, catalyst, product.
const FORMULAS: [(i64, i32, i32, i32); 15] = [
    (10, WYRMS_BLOOD, BLOOD_ROOT, DRACOPLASM),
    (10, LAVA_STONE, VOLCANIC_ASH, MAGMA_DUST),
    (10, MOONSTONE_SHARD, VOLCANIC_ASH, MOON_DUST),
    (10, ROTTEN_BONE, BLOOD_ROOT, NECROPLASM),
    (10, DEMONS_BLOOD, BLOOD_ROOT, DEMONPLASM),
    (10, INFERNIUM_ORE, VOLCANIC_ASH, INFERNO_DUST),
    (10, DRACOPLASM, QUICKSILVER, DRACONIC_ESSENCE),
    (10, MAGMA_DUST, SULFUR, FIRE_ESSENCE),
    (10, MOON_DUST, QUICKSILVER, LUNARGENT),
    (10, NECROPLASM, QUICKSILVER, MIDNIGHT_OIL),
    (10, DEMONPLASM, SULFUR, DEMONIC_ESSENCE),
    (10, INFERNO_DUST, SULFUR, ABYSS_OIL),
    (1, FIRE_ESSENCE, DEMONIC_ESSENCE, HELLFIRE_OIL),
    (1, LUNARGENT, MIDNIGHT_OIL, NIGHTMARE_OIL),
    (1, LUNARGENT, QUICKSILVER, PURE_SILVER),
];

/// Temperature: success chance of 100 and products made.
const TEMPERATURES: [(i32, i32, i64); 3] = [(1, 100, 1), (2, 33, 3), (3, 20, 5)];

/// The item id in `event` at characters 9..13 (`31149-03-6011.htm`).
fn item_in(event: &str) -> Option<i32> {
    event.get(9..13)?.parse().ok()
}

pub struct Q00373SupplierOfReagents;

impl QuestScript for Q00373SupplierOfReagents {
    fn id(&self) -> i32 {
        373
    }

    fn name(&self) -> &'static str {
        "Q00373_SupplierOfReagents"
    }

    fn description(&self) -> &'static str {
        "Supplier of Reagents"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00373_SupplierOfReagents"
    }

    fn start_npcs(&self) -> &[i32] {
        &[WESLEY]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[WESLEY, URN]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[
            CRENDION,
            HALLATE_MAID,
            HALLATE_GUARDIAN,
            PLATINUM_TRIBE_SHAMAN,
            PLATINUM_GUARDIAN_SHAMAN,
            LAVA_WYRM,
            HAMES_ORC_SHAMAN,
        ]
    }

    fn quest_items(&self) -> &[i32] {
        &[MIXING_STONE, MIXING_MANUAL]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return Some(event.to_string());
        }
        if event == "30166-04.htm" && ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
            ctx.start_quest();
            ctx.give_items(MIXING_STONE, 1);
            ctx.give_items(MIXING_MANUAL, 1);
        } else if event == "30166-09.htm" && ctx.is_started() {
            ctx.exit_quest(true, true);
        } else if event == "31149-02.htm" {
            if !ctx.has_quest_items(&[MIXING_STONE]) {
                return Some("31149-04.htm".into());
            }
        } else if event.starts_with("31149-03-") {
            let ingredient = item_in(event)?;
            if let Some(formula) = FORMULAS.iter().find(|f| f.1 == ingredient)
                && ctx.quest_items_count(ingredient) >= formula.0
            {
                ctx.set_var(INGREDIENT, ingredient.to_string());
                return Some(event.to_string());
            }
            return Some("31149-04.htm".into());
        } else if event.starts_with("31149-06-") {
            let catalyst = item_in(event)?;
            if !ctx.has_quest_items(&[catalyst]) {
                return Some("31149-04.htm".into());
            }
            ctx.set_var(CATALYST, catalyst.to_string());
        } else if event.starts_with("31149-12-") {
            let ingredient = ctx.get_int(INGREDIENT);
            let catalyst = ctx.get_int(CATALYST);
            if let Some(&(needed, _, _, product)) = FORMULAS
                .iter()
                .find(|f| f.1 == ingredient && f.2 == catalyst)
                && ctx.quest_items_count(ingredient) >= needed
                && ctx.has_quest_items(&[catalyst])
            {
                ctx.take_items(ingredient, needed);
                ctx.take_items(catalyst, 1);
                let temperature = event.get(9..10).and_then(|t| t.parse::<i32>().ok());
                if let Some(&(_, chance, made)) =
                    TEMPERATURES.iter().find(|t| Some(t.0) == temperature)
                {
                    if ctx.roll(100) < chance {
                        ctx.give_items(product, made);
                        return Some(format!("31149-12-{product}.htm"));
                    }
                    return Some("31149-11.htm".into());
                }
            }
            return Some("31149-13.htm".into());
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < MIN_LEVEL {
                    "30166-01.htm"
                } else {
                    "30166-02.htm"
                }
                .into();
            }
            state::STARTED => {
                htmltext = if ctx.npc_id == WESLEY {
                    "30166-05.htm"
                } else {
                    "31149-01.htm"
                }
                .into();
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let Some(member) = ctx.random_party_member_state(-1, 1) else {
            return;
        };
        let Some(drop) = drop_of(ctx.npc_id) else {
            return;
        };
        match drop {
            Drop::Single { item, chance } => {
                if ctx.roll(1_000_000) < chance {
                    ctx.retarget(member);
                    ctx.give_items(item, 1);
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                }
            }
            Drop::Pair {
                first,
                second,
                first_cut,
                second_cut,
                first_count,
                second_count,
            } => {
                let random = ctx.roll(1000);
                if random < second_cut {
                    let (item, count) = if random < first_cut {
                        (first, first_count)
                    } else {
                        (second, second_count)
                    };
                    ctx.retarget(member);
                    ctx.give_items(item, count);
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                }
            }
        }
    }
}
