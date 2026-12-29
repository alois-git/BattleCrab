//! Inhabitants of the Forest of the Dead (24) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00024_InhabitantsOfTheForestOfTheDead/Q00024_InhabitantsOfTheForestOfTheDead.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const DORIAN: i32 = 31389;
const WIZARD: i32 = 31522;
const TOMBSTONE: i32 = 31531;
const MAID_OF_LIDIA: i32 = 31532;
const MOBS: [i32; 8] = [
    21557, // BONE_SNATCHER
    21558, // BONE_SNATCHER_A
    21560, // BONE_SHAPER
    21563, // BONE_COLLECTOR
    21564, // SKULL_COLLECTOR
    21565, // BONE_ANIMATOR
    21566, // SKULL_ANIMATOR
    21567, // BONE_SLAYER
];
/// `addAggroRangeEnterId(25332)`.
const AGGRO_NPC: i32 = 25332;

// Items
const LETTER: i32 = 7065;
const HAIRPIN: i32 = 7148;
const TOTEM: i32 = 7151;
const FLOWER: i32 = 7152;
const SILVER_CROSS: i32 = 7153;
const BROKEN_SILVER_CROSS: i32 = 7154;
const SUSPICIOUS_TOTEM: i32 = 7156;

pub struct Q00024InhabitantsOfTheForestOfTheDead;

impl QuestScript for Q00024InhabitantsOfTheForestOfTheDead {
    fn id(&self) -> i32 {
        24
    }

    fn name(&self) -> &'static str {
        "Q00024_InhabitantsOfTheForestOfTheDead"
    }

    fn description(&self) -> &'static str {
        "Inhabitants of the Forest of the Dead"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00024_InhabitantsOfTheForestOfTheDead"
    }

    fn start_npcs(&self) -> &[i32] {
        &[DORIAN]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[DORIAN, TOMBSTONE, MAID_OF_LIDIA, WIZARD]
    }

    fn kill_npcs(&self) -> &[i32] {
        &MOBS
    }

    fn aggro_enter_npcs(&self) -> &[i32] {
        &[AGGRO_NPC]
    }

    fn quest_items(&self) -> &[i32] {
        &[FLOWER, SILVER_CROSS, BROKEN_SILVER_CROSS, LETTER, HAIRPIN, TOTEM]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return Some(event.to_string());
        }

        let mut htmltext = event.to_string();
        match event {
            "31389-03.htm" => {
                if ctx.is_created() && ctx.player_level() >= 65 {
                    ctx.start_quest();
                    ctx.set_var("state", "1");
                    ctx.give_items(FLOWER, 1);
                }
            }
            "31389-08.htm" => {
                if ctx.get_int("state") == 2 {
                    ctx.set_var("state", "3");
                }
            }
            "31389-13.htm" => {
                if ctx.get_int("state") == 3 {
                    ctx.set_cond(3, true);
                    ctx.set_var("state", "4");
                    ctx.give_items(SILVER_CROSS, 1);
                }
            }
            "31389-18.htm" => {
                ctx.play_sound(QuestSound::INTERFACESOUND_CHARSTAT_OPEN);
            }
            "31389-19.htm" => {
                if ctx.get_int("state") == 4 && ctx.has_quest_items(&[BROKEN_SILVER_CROSS]) {
                    ctx.set_cond(5, true);
                    ctx.set_var("state", "5");
                    ctx.take_items(BROKEN_SILVER_CROSS, -1);
                }
            }
            "31522-03.htm" => {
                if ctx.get_int("state") == 11 && ctx.has_quest_items(&[TOTEM]) {
                    ctx.set_var("state", "12");
                    ctx.take_items(TOTEM, -1);
                }
            }
            "31522-08.htm" => {
                if ctx.get_int("state") == 12 {
                    ctx.set_cond(11, true);
                    ctx.set_var("state", "13");
                }
            }
            "31522-17.htm" => {
                ctx.set_var("state", "14");
            }
            "31522-21.htm" => {
                if ctx.get_int("state") == 14 {
                    ctx.give_items(SUSPICIOUS_TOTEM, 1);
                    ctx.exit_quest(false, true);
                }
            }
            "31532-04.htm" => {
                if ctx.get_int("state") == 5 {
                    ctx.set_cond(6, true);
                    ctx.set_var("state", "6");
                    ctx.give_items(LETTER, 1);
                }
            }
            "31532-06.htm" => {
                if ctx.has_quest_items(&[HAIRPIN]) {
                    ctx.set_var("state", "8");
                    ctx.take_items(LETTER, -1);
                    ctx.take_items(HAIRPIN, -1);
                } else {
                    ctx.set_cond(7, false);
                    ctx.set_var("state", "7");
                    htmltext = "31532-07.htm".into();
                }
            }
            "31532-10.htm" => {
                ctx.set_var("state", "9");
            }
            "31532-14.htm" => {
                ctx.set_var("state", "10");
            }
            "31532-19.htm" => {
                if ctx.get_int("state") == 10 {
                    ctx.set_cond(9, true);
                    ctx.set_var("state", "11");
                }
            }
            "31531-02.htm" => {
                if ctx.get_int("state") == 1 && ctx.has_quest_items(&[FLOWER]) {
                    ctx.set_cond(2, true);
                    ctx.set_var("state", "2");
                    ctx.take_items(FLOWER, -1);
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
                if ctx.npc_id == DORIAN {
                    htmltext = if ctx.other_quest_completed("Q00023_LidiasHeart")
                        && ctx.player_level() >= 65
                    {
                        "31389-01.htm"
                    } else {
                        "31389-02.htm"
                    }
                    .into();
                }
            }
            state::STARTED => {
                let state = ctx.get_int("state");
                match ctx.npc_id {
                    DORIAN => {
                        if state == 1 {
                            htmltext = "31389-04.htm".into();
                        } else if state == 2 {
                            htmltext = "31389-05.htm".into();
                        } else if state == 3 {
                            htmltext = "31389-09.htm".into();
                        } else if state == 4 {
                            if ctx.has_quest_items(&[SILVER_CROSS]) {
                                htmltext = "31389-14.htm".into();
                            } else if ctx.has_quest_items(&[BROKEN_SILVER_CROSS]) {
                                htmltext = "31389-15.htm".into();
                            }
                        } else if state == 5 {
                            htmltext = "31389-20.htm".into();
                        } else if state == 7 && !ctx.has_quest_items(&[HAIRPIN]) {
                            htmltext = "31389-21.htm".into();
                            ctx.set_cond(8, true);
                            ctx.give_items(HAIRPIN, 1);
                        } else if (state == 7 && ctx.has_quest_items(&[HAIRPIN])) || state == 6 {
                            htmltext = "31389-22.htm".into();
                        }
                    }
                    WIZARD => {
                        if state == 11 && ctx.has_quest_items(&[TOTEM]) {
                            htmltext = "31522-01.htm".into();
                        } else if state == 12 {
                            htmltext = "31522-04.htm".into();
                        } else if state == 13 {
                            htmltext = "31522-09.htm".into();
                        } else if state == 14 {
                            htmltext = "31522-18.htm".into();
                        }
                    }
                    TOMBSTONE => {
                        if state == 1 && ctx.has_quest_items(&[FLOWER]) {
                            htmltext = "31531-01.htm".into();
                            ctx.play_sound(QuestSound::AMDSOUND_WIND_LOOT);
                        } else if state == 2 {
                            htmltext = "31531-03.htm".into();
                        }
                    }
                    MAID_OF_LIDIA => {
                        if state == 5 {
                            htmltext = "31532-01.htm".into();
                        } else if state == 6 && ctx.has_quest_items(&[LETTER]) {
                            htmltext = "31532-05.htm".into();
                        } else if state == 7 {
                            htmltext = "31532-07a.htm".into();
                        } else if state == 8 {
                            htmltext = "31532-08.htm".into();
                        } else if state == 9 {
                            htmltext = "31532-11.htm".into();
                        } else if state == 10 {
                            htmltext = "31532-15.htm".into();
                        } else if state == 11 {
                            htmltext = "31532-20.htm".into();
                        }
                    }
                    _ => {}
                }
            }
            state::COMPLETED => {
                htmltext = if ctx.npc_id == WIZARD {
                    "31522-22.htm".into()
                } else {
                    ctx.already_completed_html()
                };
            }
            _ => {}
        }

        Some(htmltext)
    }

    fn on_aggro_range_enter(&self, ctx: &mut QuestCtx) {
        // Java's `isPet` branch (`npc.getAttackByList().remove(player.getSummon())`)
        // never runs here: the aggro scan notifies players only, never a summon.
        // TODO(attack-by-list): `npc.getAttackByList().remove(player)` — the engine keeps no attack-by list apart from the hate list.
        if ctx.has_qs() && ctx.quest_items_count(SILVER_CROSS) > 0 {
            ctx.take_items(SILVER_CROSS, -1);
            ctx.give_items(BROKEN_SILVER_CROSS, 1);
            ctx.set_cond(4, false);
            ctx.npc_say_text("That sign!");
        }
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if ctx.has_qs() && ctx.is_cond(9) && ctx.in_party_range(ctx.player, true) && ctx.roll(100) < 10 {
            ctx.give_items(TOTEM, 1);
            ctx.set_cond(10, true);
        }
    }
}
