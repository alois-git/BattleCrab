//! Test of the Champion (223) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00223_TestOfTheChampion/Q00223_TestOfTheChampion.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;
use crate::scripts::second_class_quest::{give_diamonds_of_level_39, killer_is_in_range};

// NPCs
const ASCALON: i32 = 30624;
const GROOT: i32 = 30093;
const MOUEN: i32 = 30196;
const MASON: i32 = 30625;
// Monsters
const HARPY: i32 = 20145;
const HARPY_MATRIARCH: i32 = 27088;
const MEDUSA: i32 = 20158;
const WINDSUS: i32 = 20553;
const ROAD_COLLECTOR: i32 = 27089;
const ROAD_SCAVENGER: i32 = 20551;
const LETO_LIZARDMAN: i32 = 20577;
const LETO_LIZARDMAN_ARCHER: i32 = 20578;
const LETO_LIZARDMAN_SOLDIER: i32 = 20579;
const LETO_LIZARDMAN_WARRIOR: i32 = 20580;
const LETO_LIZARDMAN_SHAMAN: i32 = 20581;
const LETO_LIZARDMAN_OVERLORD: i32 = 20582;
const BLOODY_AXE_ELITE: i32 = 20780;
// Items
const ASCALON_LETTER_1: i32 = 3277;
const MASON_LETTER: i32 = 3278;
const IRON_ROSE_RING: i32 = 3279;
const ASCALON_LETTER_2: i32 = 3280;
const WHITE_ROSE_INSIGNIA: i32 = 3281;
const GROOT_LETTER: i32 = 3282;
const ASCALON_LETTER_3: i32 = 3283;
const MOUEN_ORDER_1: i32 = 3284;
const MOUEN_ORDER_2: i32 = 3285;
const MOUEN_LETTER: i32 = 3286;
const HARPY_EGG: i32 = 3287;
const MEDUSA_VENOM: i32 = 3288;
const WINDSUS_BILE: i32 = 3289;
const BLOODY_AXE_HEAD: i32 = 3290;
const ROAD_RATMAN_HEAD: i32 = 3291;
const LETO_LIZARDMAN_FANG: i32 = 3292;
// Rewards
const MARK_OF_CHAMPION: i32 = 3276;
// PlayerClass ordinals
const WARRIOR: i32 = 1;
const ORC_RAIDER: i32 = 45;

pub struct Q00223TestOfTheChampion;

/// Spawn `npc_id` on the attacked NPC and set it running at the attacker
/// (`originalKiller`: the summon when a summon hit).
fn call_help(ctx: &mut QuestCtx, npc_id: i32) {
    let original_killer = ctx.killing_playable();
    let npc = ctx.npc;
    if let Some(helper) = ctx.add_spawn_at_object(npc_id, npc, true, 0) {
        ctx.npc_set_running(helper);
        ctx.npc_attack(helper, original_killer);
    }
}

/// `for (int i = 1; i < ((getRandom(10) < 7) ? 2 : 3); i++)`: the bound is
/// rolled again before every iteration, so one or two helpers spawn.
fn call_one_or_two(ctx: &mut QuestCtx, npc_id: i32) {
    let mut i = 1;
    while i < if ctx.roll(10) < 7 { 2 } else { 3 } {
        call_help(ctx, npc_id);
        i += 1;
    }
}

/// The cond-6 trophies: below 30, one more; all three at 30 → cond 7.
fn cond6_trophy(ctx: &mut QuestCtx, item: i32) {
    if ctx.is_cond(6) && ctx.roll_bool() && ctx.quest_items_count(item) < 30 {
        ctx.give_items(item, 1);
        if [HARPY_EGG, MEDUSA_VENOM, WINDSUS_BILE]
            .iter()
            .all(|&id| ctx.quest_items_count(id) >= 30)
        {
            ctx.set_cond(7, true);
        } else {
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}

/// An uncapped 100-piece collection on `cond` → `next_cond`.
fn hundred(ctx: &mut QuestCtx, cond: i32, item: i32, next_cond: i32) {
    if ctx.is_cond(cond) {
        ctx.give_items(item, 1);
        if ctx.quest_items_count(item) >= 100 {
            ctx.set_cond(next_cond, true);
        } else {
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}

impl QuestScript for Q00223TestOfTheChampion {
    fn id(&self) -> i32 {
        223
    }
    fn name(&self) -> &'static str {
        "Q00223_TestOfTheChampion"
    }
    fn description(&self) -> &'static str {
        "Test of the Champion"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00223_TestOfTheChampion"
    }
    fn start_npcs(&self) -> &[i32] {
        &[ASCALON]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[ASCALON, GROOT, MOUEN, MASON]
    }
    fn attack_npcs(&self) -> &[i32] {
        &[HARPY, ROAD_SCAVENGER, BLOODY_AXE_ELITE]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[
            HARPY,
            MEDUSA,
            HARPY_MATRIARCH,
            ROAD_COLLECTOR,
            ROAD_SCAVENGER,
            WINDSUS,
            LETO_LIZARDMAN,
            LETO_LIZARDMAN_ARCHER,
            LETO_LIZARDMAN_SOLDIER,
            LETO_LIZARDMAN_WARRIOR,
            LETO_LIZARDMAN_SHAMAN,
            LETO_LIZARDMAN_OVERLORD,
            BLOODY_AXE_ELITE,
        ]
    }
    fn quest_items(&self) -> &[i32] {
        &[
            MASON_LETTER,
            MEDUSA_VENOM,
            WINDSUS_BILE,
            WHITE_ROSE_INSIGNIA,
            HARPY_EGG,
            GROOT_LETTER,
            MOUEN_LETTER,
            ASCALON_LETTER_1,
            IRON_ROSE_RING,
            BLOODY_AXE_HEAD,
            ASCALON_LETTER_2,
            ASCALON_LETTER_3,
            MOUEN_ORDER_1,
            ROAD_RATMAN_HEAD,
            MOUEN_ORDER_2,
            LETO_LIZARDMAN_FANG,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "30624-06.htm" => {
                if ctx.is_created() && ctx.player_level() >= 39 {
                    ctx.start_quest();
                    if give_diamonds_of_level_39(ctx) {
                        htmltext = "30624-06a.htm".into();
                    }
                    ctx.give_items(ASCALON_LETTER_1, 1);
                }
            }
            "30624-10.htm" => {
                if ctx.is_started() && ctx.has_quest_items(&[MASON_LETTER]) {
                    ctx.set_cond(5, true);
                    ctx.take_items(MASON_LETTER, -1);
                    ctx.give_items(ASCALON_LETTER_2, 1);
                }
            }
            "30624-14.htm" => {
                if ctx.is_started() && ctx.has_quest_items(&[GROOT_LETTER]) {
                    ctx.set_cond(9, true);
                    ctx.take_items(GROOT_LETTER, -1);
                    ctx.give_items(ASCALON_LETTER_3, 1);
                }
            }
            "30625-03.htm" => {
                if ctx.is_cond(1) && ctx.has_quest_items(&[ASCALON_LETTER_1]) {
                    ctx.set_cond(2, true);
                    ctx.take_items(ASCALON_LETTER_1, -1);
                    ctx.give_items(IRON_ROSE_RING, 1);
                }
            }
            "30093-02.htm" => {
                if ctx.is_cond(5) && ctx.has_quest_items(&[ASCALON_LETTER_2]) {
                    ctx.set_cond(6, true);
                    ctx.take_items(ASCALON_LETTER_2, -1);
                    ctx.give_items(WHITE_ROSE_INSIGNIA, 1);
                }
            }
            "30196-03.htm" => {
                if ctx.is_cond(9) && ctx.has_quest_items(&[ASCALON_LETTER_3]) {
                    ctx.set_cond(10, true);
                    ctx.take_items(ASCALON_LETTER_3, -1);
                    ctx.give_items(MOUEN_ORDER_1, 1);
                }
            }
            "30196-06.htm" => {
                if ctx.is_cond(11) && ctx.has_quest_items(&[MOUEN_ORDER_1, ROAD_RATMAN_HEAD]) {
                    ctx.set_cond(12, true);
                    ctx.take_items(MOUEN_ORDER_1, -1);
                    ctx.take_items(ROAD_RATMAN_HEAD, 1);
                    ctx.give_items(MOUEN_ORDER_2, 1);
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
                let player_class = ctx.player_class_id();
                htmltext = if player_class != WARRIOR && player_class != ORC_RAIDER {
                    "30624-01.htm"
                } else if ctx.player_level() < 39 {
                    "30624-02.htm"
                } else if player_class == WARRIOR {
                    "30624-03.htm"
                } else {
                    "30624-04.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    ASCALON => {
                        if cond == 1 {
                            htmltext = "30624-07.htm".into();
                        } else if cond < 4 {
                            htmltext = "30624-08.htm".into();
                        } else if cond == 4 {
                            htmltext = "30624-09.htm".into();
                        } else if cond == 5 {
                            htmltext = "30624-11.htm".into();
                        } else if cond > 5 && cond < 8 {
                            htmltext = "30624-12.htm".into();
                        } else if cond == 8 {
                            htmltext = "30624-13.htm".into();
                        } else if cond == 9 {
                            htmltext = "30624-15.htm".into();
                        } else if cond > 9 && cond < 14 {
                            htmltext = "30624-16.htm".into();
                        } else if cond == 14 {
                            htmltext = "30624-17.htm".into();
                            ctx.take_items(MOUEN_LETTER, -1);
                            ctx.give_items(MARK_OF_CHAMPION, 1);
                            ctx.add_exp_and_sp(117454, 25000);
                            let player = ctx.player;
                            ctx.broadcast_social_action(player, 3);
                            ctx.exit_quest(false, true);
                        }
                    }
                    MASON => {
                        if cond == 1 {
                            htmltext = "30625-01.htm".into();
                        } else if cond == 2 {
                            htmltext = "30625-04.htm".into();
                        } else if cond == 3 {
                            htmltext = "30625-05.htm".into();
                            ctx.set_cond(4, true);
                            ctx.take_items(BLOODY_AXE_HEAD, -1);
                            ctx.take_items(IRON_ROSE_RING, -1);
                            ctx.give_items(MASON_LETTER, 1);
                        } else if cond == 4 {
                            htmltext = "30625-06.htm".into();
                        } else if cond > 4 {
                            htmltext = "30625-07.htm".into();
                        }
                    }
                    GROOT => {
                        if cond == 5 {
                            htmltext = "30093-01.htm".into();
                        } else if cond == 6 {
                            htmltext = "30093-03.htm".into();
                        } else if cond == 7 {
                            htmltext = "30093-04.htm".into();
                            ctx.set_cond(8, true);
                            ctx.take_items(WHITE_ROSE_INSIGNIA, -1);
                            ctx.take_items(HARPY_EGG, -1);
                            ctx.take_items(MEDUSA_VENOM, -1);
                            ctx.take_items(WINDSUS_BILE, -1);
                            ctx.give_items(GROOT_LETTER, 1);
                        } else if cond == 8 {
                            htmltext = "30093-05.htm".into();
                        } else if cond > 8 {
                            htmltext = "30093-06.htm".into();
                        }
                    }
                    MOUEN => {
                        if cond == 9 {
                            htmltext = "30196-01.htm".into();
                        } else if cond == 10 {
                            htmltext = "30196-04.htm".into();
                        } else if cond == 11 {
                            htmltext = "30196-05.htm".into();
                        } else if cond == 12 {
                            htmltext = "30196-07.htm".into();
                        } else if cond == 13 {
                            htmltext = "30196-08.htm".into();
                            ctx.set_cond(14, true);
                            ctx.take_items(LETO_LIZARDMAN_FANG, -1);
                            ctx.take_items(MOUEN_ORDER_2, -1);
                            ctx.give_items(MOUEN_LETTER, 1);
                        } else if cond > 13 {
                            htmltext = "30196-09.htm".into();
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

    fn on_attack(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() {
            return;
        }
        match ctx.npc_id {
            // Possibility to call another Bloody Axe Elite on the first hit.
            BLOODY_AXE_ELITE => {
                if ctx.is_cond(2) && ctx.npc_script_value() != 1 {
                    if ctx.roll_bool() {
                        call_help(ctx, BLOODY_AXE_ELITE);
                    }
                    ctx.set_npc_script_value(1);
                }
            }
            // Possibility to spawn an HARPY _MATRIARCH.
            HARPY => {
                if ctx.is_cond(6) && ctx.roll_bool() && ctx.npc_script_value() != 1 {
                    // Spawn one or two matriarchs.
                    call_one_or_two(ctx, HARPY_MATRIARCH);
                    ctx.set_npc_script_value(1);
                }
            }
            // Possibility to spawn a Road Collector.
            ROAD_SCAVENGER => {
                if ctx.is_cond(10) && ctx.roll_bool() && ctx.npc_script_value() != 1 {
                    // Spawn one or two collectors.
                    call_one_or_two(ctx, ROAD_COLLECTOR);
                    ctx.set_npc_script_value(1);
                }
            }
            _ => {}
        }
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_started() || !killer_is_in_range(ctx) {
            return;
        }
        let npc_id = ctx.npc_id;
        match npc_id {
            BLOODY_AXE_ELITE => hundred(ctx, 2, BLOODY_AXE_HEAD, 3),
            HARPY | HARPY_MATRIARCH => cond6_trophy(ctx, HARPY_EGG),
            MEDUSA => cond6_trophy(ctx, MEDUSA_VENOM),
            WINDSUS => cond6_trophy(ctx, WINDSUS_BILE),
            ROAD_COLLECTOR | ROAD_SCAVENGER => hundred(ctx, 10, ROAD_RATMAN_HEAD, 11),
            LETO_LIZARDMAN
            | LETO_LIZARDMAN_ARCHER
            | LETO_LIZARDMAN_SOLDIER
            | LETO_LIZARDMAN_WARRIOR
            | LETO_LIZARDMAN_SHAMAN
            | LETO_LIZARDMAN_OVERLORD => {
                if ctx.is_cond(12)
                    && ctx.quest_items_count(LETO_LIZARDMAN_FANG) < 100
                    && ctx.roll(1_000_000) < 500_000 + 100_000 * (npc_id - 20577)
                {
                    ctx.give_items(LETO_LIZARDMAN_FANG, 1);
                    if ctx.quest_items_count(LETO_LIZARDMAN_FANG) >= 100 {
                        ctx.set_cond(13, true);
                    } else {
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    }
                }
            }
            _ => {}
        }
    }
}
