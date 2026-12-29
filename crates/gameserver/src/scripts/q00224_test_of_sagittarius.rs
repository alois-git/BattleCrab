//! Quest 224: Test of Sagittarius.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;
use crate::scripts::second_class_quest::{give_diamonds_of_level_39, killer_is_in_range};

// NPCs
const BERNARD: i32 = 30702;
const HAMIL: i32 = 30626;
const SIR_ARON_TANFORD: i32 = 30653;
const VOKIAN: i32 = 30514;
const GAUEN: i32 = 30717;
// Monsters
const ANT: i32 = 20079;
const ANT_CAPTAIN: i32 = 20080;
const ANT_OVERSEER: i32 = 20081;
const ANT_RECRUIT: i32 = 20082;
const ANT_PATROL: i32 = 20084;
const ANT_GUARD: i32 = 20086;
const NOBLE_ANT: i32 = 20089;
const NOBLE_ANT_LEADER: i32 = 20090;
const BREKA_ORC_SHAMAN: i32 = 20269;
const BREKA_ORC_OVERLORD: i32 = 20270;
const MARSH_STAKATO_WORKER: i32 = 20230;
const MARSH_STAKATO_SOLDIER: i32 = 20232;
const MARSH_STAKATO_DRONE: i32 = 20234;
const MARSH_SPIDER: i32 = 20233;
const ROAD_SCAVENGER: i32 = 20551;
const MANASHEN_GARGOYLE: i32 = 20563;
const LETO_LIZARDMAN: i32 = 20577;
const LETO_LIZARDMAN_ARCHER: i32 = 20578;
const LETO_LIZARDMAN_SOLDIER: i32 = 20579;
const LETO_LIZARDMAN_WARRIOR: i32 = 20580;
const LETO_LIZARDMAN_SHAMAN: i32 = 20581;
const LETO_LIZARDMAN_OVERLORD: i32 = 20582;
const SERPENT_DEMON_KADESH: i32 = 27090;
// Items
const BERNARD_INTRODUCTION: i32 = 3294;
const HAMIL_LETTER_1: i32 = 3295;
const HAMIL_LETTER_2: i32 = 3296;
const HAMIL_LETTER_3: i32 = 3297;
const HUNTER_RUNE_1: i32 = 3298;
const HUNTER_RUNE_2: i32 = 3299;
const TALISMAN_OF_KADESH: i32 = 3300;
const TALISMAN_OF_SNAKE: i32 = 3301;
const MITHRIL_CLIP: i32 = 3302;
const STAKATO_CHITIN: i32 = 3303;
const REINFORCED_BOWSTRING: i32 = 3304;
const MANASHEN_HORN: i32 = 3305;
const BLOOD_OF_LIZARDMAN: i32 = 3306;
const CRESCENT_MOON_BOW: i32 = 3028;
const WOODEN_ARROW: i32 = 17;
// Rewards
const MARK_OF_SAGITTARIUS: i32 = 3293;
// PlayerClass ordinals
const ROGUE: i32 = 7;
const ELVEN_SCOUT: i32 = 22;
const ASSASSIN: i32 = 35;

pub struct Q00224TestOfSagittarius;

/// A part of the bow, 10 % per kill. With the other three, the quest goes to condition 11.
fn bow_part(ctx: &mut QuestCtx, item: i32, others: &[i32]) {
    if ctx.is_cond(10) && !ctx.has_quest_items(&[item]) && ctx.roll(10) < 1 {
        ctx.give_items(item, 1);
        if ctx.has_quest_items(others) {
            ctx.set_cond(11, true);
        } else {
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}

impl QuestScript for Q00224TestOfSagittarius {
    fn id(&self) -> i32 {
        224
    }
    fn name(&self) -> &'static str {
        "Q00224_TestOfSagittarius"
    }
    fn description(&self) -> &'static str {
        "Test of Sagittarius"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00224_TestOfSagittarius"
    }
    fn start_npcs(&self) -> &[i32] {
        &[BERNARD]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[BERNARD, HAMIL, SIR_ARON_TANFORD, VOKIAN, GAUEN]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[
            ANT,
            ANT_CAPTAIN,
            ANT_OVERSEER,
            ANT_RECRUIT,
            ANT_PATROL,
            ANT_GUARD,
            NOBLE_ANT,
            NOBLE_ANT_LEADER,
            BREKA_ORC_SHAMAN,
            BREKA_ORC_OVERLORD,
            MARSH_STAKATO_WORKER,
            MARSH_STAKATO_SOLDIER,
            MARSH_STAKATO_DRONE,
            MARSH_SPIDER,
            ROAD_SCAVENGER,
            MANASHEN_GARGOYLE,
            LETO_LIZARDMAN,
            LETO_LIZARDMAN_ARCHER,
            LETO_LIZARDMAN_SOLDIER,
            LETO_LIZARDMAN_WARRIOR,
            LETO_LIZARDMAN_SHAMAN,
            LETO_LIZARDMAN_OVERLORD,
            SERPENT_DEMON_KADESH,
        ]
    }
    fn quest_items(&self) -> &[i32] {
        &[
            BERNARD_INTRODUCTION,
            HAMIL_LETTER_1,
            HAMIL_LETTER_2,
            HAMIL_LETTER_3,
            HUNTER_RUNE_1,
            HUNTER_RUNE_2,
            TALISMAN_OF_KADESH,
            TALISMAN_OF_SNAKE,
            MITHRIL_CLIP,
            STAKATO_CHITIN,
            REINFORCED_BOWSTRING,
            MANASHEN_HORN,
            BLOOD_OF_LIZARDMAN,
            CRESCENT_MOON_BOW,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "30702-04.htm" => {
                if ctx.is_created() && ctx.player_level() >= 39 {
                    ctx.start_quest();
                    if give_diamonds_of_level_39(ctx) {
                        htmltext = "30702-04a.htm".into();
                    }
                    ctx.give_items(BERNARD_INTRODUCTION, 1);
                }
            }
            "30626-03.htm" => {
                if ctx.is_cond(1) && ctx.has_quest_items(&[BERNARD_INTRODUCTION]) {
                    ctx.set_cond(2, true);
                    ctx.take_items(BERNARD_INTRODUCTION, -1);
                    ctx.give_items(HAMIL_LETTER_1, 1);
                }
            }
            "30626-07.htm" => {
                if ctx.is_cond(4) && ctx.quest_items_count(HUNTER_RUNE_1) >= 10 {
                    ctx.set_cond(5, true);
                    ctx.take_items(HUNTER_RUNE_1, 10);
                    ctx.give_items(HAMIL_LETTER_2, 1);
                }
            }
            "30653-02.htm" => {
                if ctx.is_cond(2) && ctx.has_quest_items(&[HAMIL_LETTER_1]) {
                    ctx.set_cond(3, true);
                    ctx.take_items(HAMIL_LETTER_1, -1);
                }
            }
            "30514-02.htm" => {
                if ctx.is_cond(5) && ctx.has_quest_items(&[HAMIL_LETTER_2]) {
                    ctx.set_cond(6, true);
                    ctx.take_items(HAMIL_LETTER_2, -1);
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
                let class_id = ctx.player_class_id();
                htmltext =
                    if class_id != ROGUE && class_id != ELVEN_SCOUT && class_id != ASSASSIN {
                        "30702-02.htm"
                    } else if ctx.player_level() < 39 {
                        "30702-01.htm"
                    } else {
                        "30702-03.htm"
                    }
                    .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    BERNARD => htmltext = "30702-05.htm".into(),
                    HAMIL => {
                        if cond == 1 {
                            htmltext = "30626-01.htm".into();
                        } else if cond == 2 || cond == 3 {
                            htmltext = "30626-04.htm".into();
                        } else if cond == 4 {
                            htmltext = "30626-05.htm".into();
                        } else if cond > 4 && cond < 8 {
                            htmltext = "30626-08.htm".into();
                        } else if cond == 8 {
                            htmltext = "30626-09.htm".into();
                            ctx.set_cond(9, true);
                            ctx.take_items(HUNTER_RUNE_2, 10);
                            ctx.give_items(HAMIL_LETTER_3, 1);
                        } else if cond > 8 && cond < 12 {
                            htmltext = "30626-10.htm".into();
                        } else if cond == 12 {
                            htmltext = "30626-11.htm".into();
                            ctx.set_cond(13, true);
                        } else if cond == 13 {
                            htmltext = "30626-12.htm".into();
                        } else if cond == 14 {
                            htmltext = "30626-13.htm".into();
                            ctx.take_items(BLOOD_OF_LIZARDMAN, -1);
                            ctx.take_items(CRESCENT_MOON_BOW, 1);
                            ctx.take_items(TALISMAN_OF_KADESH, -1);
                            ctx.give_items(MARK_OF_SAGITTARIUS, 1);
                            ctx.add_exp_and_sp(54726, 20250);
                            let player = ctx.player;
                            ctx.broadcast_social_action(player, 3);
                            ctx.exit_quest(false, true);
                        }
                    }
                    SIR_ARON_TANFORD => {
                        if cond == 2 {
                            htmltext = "30653-01.htm".into();
                        } else if cond > 2 {
                            htmltext = "30653-03.htm".into();
                        }
                    }
                    VOKIAN => {
                        if cond == 5 {
                            htmltext = "30514-01.htm".into();
                        } else if cond == 6 {
                            htmltext = "30514-03.htm".into();
                        } else if cond == 7 {
                            htmltext = "30514-04.htm".into();
                            ctx.set_cond(8, true);
                            ctx.take_items(TALISMAN_OF_SNAKE, -1);
                        } else if cond > 7 {
                            htmltext = "30514-05.htm".into();
                        }
                    }
                    GAUEN => {
                        if cond == 9 {
                            htmltext = "30717-01.htm".into();
                            ctx.set_cond(10, true);
                            ctx.take_items(HAMIL_LETTER_3, -1);
                        } else if cond == 10 {
                            htmltext = "30717-03.htm".into();
                        } else if cond == 11 {
                            htmltext = "30717-02.htm".into();
                            ctx.set_cond(12, true);
                            ctx.take_items(MANASHEN_HORN, -1);
                            ctx.take_items(MITHRIL_CLIP, -1);
                            ctx.take_items(REINFORCED_BOWSTRING, -1);
                            ctx.take_items(STAKATO_CHITIN, -1);
                            ctx.give_items(CRESCENT_MOON_BOW, 1);
                            ctx.give_items(WOODEN_ARROW, 10);
                        } else if cond > 11 {
                            htmltext = "30717-04.htm".into();
                        }
                    }
                    _ => {}
                }
            }
            state::COMPLETED => htmltext = ctx.already_completed_html(),
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_started() || !killer_is_in_range(ctx) {
            return;
        }
        match ctx.npc_id {
            ANT | ANT_CAPTAIN | ANT_OVERSEER | ANT_RECRUIT | ANT_PATROL | ANT_GUARD | NOBLE_ANT
            | NOBLE_ANT_LEADER => {
                if ctx.is_cond(3) && ctx.roll_bool() {
                    ctx.give_items(HUNTER_RUNE_1, 1);
                    if ctx.quest_items_count(HUNTER_RUNE_1) >= 10 {
                        ctx.set_cond(4, false);
                    } else {
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    }
                }
            }
            BREKA_ORC_SHAMAN | BREKA_ORC_OVERLORD => {
                if ctx.is_cond(6) && ctx.roll_bool() {
                    ctx.give_items(HUNTER_RUNE_2, 1);
                    if ctx.quest_items_count(HUNTER_RUNE_2) >= 10 {
                        ctx.set_cond(7, true);
                        ctx.give_items(TALISMAN_OF_SNAKE, 1);
                    } else {
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    }
                }
            }
            MARSH_STAKATO_WORKER | MARSH_STAKATO_SOLDIER | MARSH_STAKATO_DRONE => {
                bow_part(
                    ctx,
                    STAKATO_CHITIN,
                    &[MANASHEN_HORN, MITHRIL_CLIP, REINFORCED_BOWSTRING],
                );
            }
            MARSH_SPIDER => {
                bow_part(
                    ctx,
                    REINFORCED_BOWSTRING,
                    &[MANASHEN_HORN, MITHRIL_CLIP, STAKATO_CHITIN],
                );
            }
            ROAD_SCAVENGER => {
                bow_part(
                    ctx,
                    MITHRIL_CLIP,
                    &[MANASHEN_HORN, REINFORCED_BOWSTRING, STAKATO_CHITIN],
                );
            }
            MANASHEN_GARGOYLE => {
                bow_part(
                    ctx,
                    MANASHEN_HORN,
                    &[REINFORCED_BOWSTRING, MITHRIL_CLIP, STAKATO_CHITIN],
                );
            }
            LETO_LIZARDMAN
            | LETO_LIZARDMAN_ARCHER
            | LETO_LIZARDMAN_SOLDIER
            | LETO_LIZARDMAN_WARRIOR
            | LETO_LIZARDMAN_SHAMAN
            | LETO_LIZARDMAN_OVERLORD => {
                if ctx.is_cond(13) {
                    if (ctx.quest_items_count(BLOOD_OF_LIZARDMAN) - 120) * 5 > ctx.roll(100) as i64
                    {
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_BEFORE_BATTLE);
                        ctx.take_items(BLOOD_OF_LIZARDMAN, -1);
                        let player = ctx.player;
                        ctx.add_spawn_at_object(SERPENT_DEMON_KADESH, player, false, 300_000);
                    } else {
                        ctx.give_items(BLOOD_OF_LIZARDMAN, 1);
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    }
                }
            }
            SERPENT_DEMON_KADESH => {
                if ctx.is_cond(13) {
                    if ctx.equipped_weapon_id() == CRESCENT_MOON_BOW {
                        ctx.set_cond(14, true);
                        ctx.give_items(TALISMAN_OF_KADESH, 1);
                    } else {
                        let player = ctx.player;
                        ctx.add_spawn_at_object(SERPENT_DEMON_KADESH, player, false, 300_000);
                    }
                }
            }
            _ => {}
        }
    }
}
