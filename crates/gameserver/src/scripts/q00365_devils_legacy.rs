//! Quest 365: Devil's Legacy.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const RANDOLF: i32 = 30095;
const COLLOB: i32 = 30092;
// Monsters
const PIRATE_ZOMBIE: i32 = 20836;
const PIRATES_ZOMBIE_CAPTAIN: i32 = 20845;
const PIRATE_ZOMBIE_CAPTAIN: i32 = 21629;
const PIRATE_ZOMBIE_CAPTAIN_2: i32 = 21630;
// Items
const PIRATE_TREASURE_CHEST: i32 = 5873;
const ADENA: i32 = 57;
const MIN_LEVEL: i32 = 39;
const CHEST_POISON_SKILL: i32 = 4035;
const CHEST_POISON_LEVEL: i32 = 2;
/// Set by a poisoned chest: Collob opens no other until one more chest drops.
const COLLOB_IS_ILL: &str = "collob_is_ill";

pub struct Q00365DevilsLegacy;

impl QuestScript for Q00365DevilsLegacy {
    fn id(&self) -> i32 {
        365
    }

    fn name(&self) -> &'static str {
        "Q00365_DevilsLegacy"
    }

    fn description(&self) -> &'static str {
        "Devil's Legacy"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00365_DevilsLegacy"
    }

    fn start_npcs(&self) -> &[i32] {
        &[RANDOLF]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[RANDOLF, COLLOB]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[
            PIRATE_ZOMBIE,
            PIRATES_ZOMBIE_CAPTAIN,
            PIRATE_ZOMBIE_CAPTAIN,
            PIRATE_ZOMBIE_CAPTAIN_2,
        ]
    }

    fn quest_items(&self) -> &[i32] {
        &[PIRATE_TREASURE_CHEST]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "30095-02.htm" => {
                if ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
                    ctx.start_quest();
                }
            }
            "30095-06.htm" => {
                if ctx.is_started() {
                    ctx.exit_quest(true, true);
                }
            }
            "30092-05.htm" => {
                if !ctx.has_quest_items(&[PIRATE_TREASURE_CHEST]) {
                    htmltext = "30092-02.htm".into();
                } else if ctx.quest_items_count(ADENA) < 600 {
                    htmltext = "30092-03.htm".into();
                } else if ctx.get_int(COLLOB_IS_ILL) == 1 {
                    htmltext = "30092-04.htm".into();
                } else {
                    ctx.take_items(PIRATE_TREASURE_CHEST, 1);
                    ctx.take_items(ADENA, 600);
                    if ctx.roll(100) < 80 {
                        let i0 = ctx.roll(100);
                        // Scroll: Enchant Weapon/Armor (D), Coal, Iron Ore, Animal Bone
                        let item = match i0 {
                            ..1 => 955,
                            1..4 => 956,
                            4..36 => 1868,
                            36..68 => 1884,
                            _ => 1872,
                        };
                        ctx.give_items(item, 1);
                        htmltext = "30092-05.htm".into();
                    } else {
                        let i0 = ctx.roll(1000);
                        let item = match i0 {
                            ..10 => 951,
                            10..40 => 952,
                            40..60 => 955,
                            60..260 => 956,
                            260..445 => 1879,
                            445..630 => 1880,
                            630..815 => 1882,
                            _ => 1881,
                        };
                        ctx.give_items(item, 1);
                        htmltext = "30092-06.htm".into();
                        ctx.set_var(COLLOB_IS_ILL, "1");
                        let (npc, player) = (ctx.npc, ctx.player);
                        if !ctx.is_affected_by_skill(player, CHEST_POISON_SKILL) {
                            ctx.apply_skill_effects(
                                npc,
                                player,
                                CHEST_POISON_SKILL,
                                CHEST_POISON_LEVEL,
                            );
                        }
                    }
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < MIN_LEVEL {
                    "30095-00.htm"
                } else {
                    "30095-01.htm"
                }
                .into();
            }
            state::STARTED => match ctx.npc_id {
                RANDOLF => {
                    if !ctx.has_quest_items(&[PIRATE_TREASURE_CHEST]) {
                        htmltext = "30095-03.htm".into();
                    } else {
                        htmltext = "30095-05.htm".into();
                        let reward = ctx.quest_items_count(PIRATE_TREASURE_CHEST) * 400 + 4670;
                        ctx.take_items(PIRATE_TREASURE_CHEST, -1);
                        ctx.give_adena(reward, true);
                    }
                }
                COLLOB => {
                    htmltext = if ctx.get_int(COLLOB_IS_ILL) == 1 {
                        "30092-04.htm"
                    } else {
                        "30092-01.htm"
                    }
                    .into();
                }
                _ => {}
            },
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let Some(member) = ctx.random_party_member_state(-1, 1) else {
            return;
        };
        let chance = if ctx.npc_id == PIRATE_ZOMBIE {
            0.36
        } else {
            0.52
        };
        ctx.retarget(member);
        if ctx.give_item_randomly(PIRATE_TREASURE_CHEST, 1, 0, chance, true) {
            ctx.unset(COLLOB_IS_ILL);
        }
    }
}
