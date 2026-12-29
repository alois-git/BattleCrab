//! Relics of the Old Empire (619) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00619_RelicsOfTheOldEmpire/Q00619_RelicsOfTheOldEmpire.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const GHOST_OF_ADVENTURER: i32 = 31538;
// Items
const RELICS: i32 = 7254;
const ENTRANCE: i32 = 7075;
const MIN_LEVEL: i32 = 74;
/// A random recipe for 1000 relics.
const RECIPES: [i32; 10] = [6881, 6883, 6885, 6887, 6891, 6893, 6895, 6897, 6899, 7580];
/// Monster, then the roll (of 100) below which it gives `high` relics,
/// else `low` (0 = none).
const RELIC_DROPS: [(i32, i32, i64, i64); 124] = [
    (18120, 38, 2, 1),
    (18121, 31, 2, 1),
    (18122, 100, 1, 1),
    (18123, 38, 2, 1),
    (18124, 31, 2, 1),
    (18125, 100, 1, 1),
    (18126, 38, 2, 1),
    (18127, 31, 2, 1),
    (18128, 100, 1, 1),
    (18129, 38, 2, 1),
    (18130, 31, 2, 1),
    (18131, 100, 1, 1),
    (18132, 41, 2, 1),
    (18133, 30, 2, 1),
    (18134, 98, 1, 0),
    (18135, 30, 2, 1),
    (18136, 30, 2, 1),
    (18137, 96, 1, 0),
    (18138, 29, 2, 1),
    (18139, 27, 2, 1),
    (18140, 28, 2, 1),
    (18141, 64, 1, 0),
    (18142, 64, 1, 0),
    (18143, 64, 1, 0),
    (18144, 64, 1, 0),
    (18145, 53, 1, 0),
    (18146, 56, 1, 0),
    (18147, 51, 1, 0),
    (18148, 60, 1, 0),
    (18149, 53, 1, 0),
    (18166, 99, 1, 0),
    (18167, 98, 1, 0),
    (18168, 1, 2, 1),
    (18169, 97, 1, 0),
    (18170, 97, 1, 0),
    (18171, 1, 2, 1),
    (18172, 96, 1, 0),
    (18173, 100, 1, 1),
    (18174, 32, 2, 1),
    (18175, 1, 2, 1),
    (18176, 100, 1, 1),
    (18177, 32, 2, 1),
    (18178, 1, 2, 1),
    (18179, 100, 1, 1),
    (18180, 32, 2, 1),
    (18181, 1, 2, 1),
    (18182, 100, 1, 1),
    (18183, 32, 2, 1),
    (18184, 1, 2, 1),
    (18185, 33, 2, 1),
    (18186, 34, 2, 1),
    (18187, 30, 2, 1),
    (18188, 98, 1, 0),
    (18189, 30, 2, 1),
    (18190, 30, 2, 1),
    (18191, 96, 1, 0),
    (18192, 29, 2, 1),
    (18193, 27, 2, 1),
    (18194, 28, 2, 1),
    (18195, 98, 1, 0),
    (18212, 10, 6, 5),
    (18213, 10, 6, 5),
    (18214, 10, 6, 5),
    (18215, 10, 6, 5),
    (18216, 10, 6, 5),
    (18217, 10, 6, 5),
    (18218, 10, 6, 5),
    (18219, 10, 6, 5),
    (18220, 34, 2, 1),
    (18221, 38, 2, 1),
    (18222, 31, 2, 1),
    (18223, 98, 1, 0),
    (18224, 32, 2, 1),
    (18225, 31, 2, 1),
    (18226, 96, 1, 0),
    (18227, 66, 2, 1),
    (18228, 25, 2, 1),
    (18229, 28, 2, 1),
    (18230, 53, 1, 0),
    (21396, 36, 1, 0),
    (21397, 39, 1, 0),
    (21398, 48, 1, 0),
    (21399, 62, 1, 0),
    (21400, 42, 1, 0),
    (21401, 48, 1, 0),
    (21402, 47, 1, 0),
    (21403, 49, 1, 0),
    (21404, 34, 1, 0),
    (21405, 36, 1, 0),
    (21406, 61, 1, 0),
    (21407, 60, 1, 0),
    (21408, 70, 1, 0),
    (21409, 70, 1, 0),
    (21410, 45, 1, 0),
    (21411, 46, 1, 0),
    (21412, 52, 1, 0),
    (21413, 52, 1, 0),
    (21414, 51, 1, 0),
    (21415, 51, 1, 0),
    (21416, 83, 1, 0),
    (21417, 83, 1, 0),
    (21418, 43, 1, 0),
    (21419, 36, 1, 0),
    (21420, 63, 1, 0),
    (21421, 53, 1, 0),
    (21422, 68, 1, 0),
    (21423, 69, 1, 0),
    (21424, 89, 1, 0),
    (21425, 69, 1, 0),
    (21426, 38, 1, 0),
    (21427, 49, 1, 0),
    (21428, 55, 1, 0),
    (21429, 65, 1, 0),
    (21430, 70, 1, 0),
    (21431, 91, 1, 0),
    (21432, 56, 2, 1),
    (21433, 66, 1, 0),
    (21434, 35, 2, 1),
    (21435, 67, 1, 0),
    (21436, 67, 1, 0),
    (21437, 17, 1, 0),
    (21798, 36, 1, 0),
    (21799, 52, 1, 0),
    (21800, 31, 1, 0),
];

/// Imperial Tomb monsters 21396–21437 and 21798–21800, and the treasure
/// chests 18120–18256.
const SEPULCHER_NPCS: std::ops::RangeInclusive<i32> = 18120..=18256;
const KILL_NPCS: [i32; 182] = {
    let mut ids = [0; 182];
    let mut i = 0;
    while i < 42 {
        ids[i] = 21396 + i as i32;
        i += 1;
    }
    ids[42] = 21798;
    ids[43] = 21799;
    ids[44] = 21800;
    let mut j = 0;
    while j < 137 {
        ids[45 + j] = 18120 + j as i32;
        j += 1;
    }
    ids
};

pub struct Q00619RelicsOfTheOldEmpire;

impl QuestScript for Q00619RelicsOfTheOldEmpire {
    fn id(&self) -> i32 {
        619
    }

    fn name(&self) -> &'static str {
        "Q00619_RelicsOfTheOldEmpire"
    }

    fn description(&self) -> &'static str {
        "Relics of the Old Empire"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00619_RelicsOfTheOldEmpire"
    }

    fn start_npcs(&self) -> &[i32] {
        &[GHOST_OF_ADVENTURER]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[GHOST_OF_ADVENTURER]
    }

    fn kill_npcs(&self) -> &[i32] {
        &KILL_NPCS
    }

    fn quest_items(&self) -> &[i32] {
        &[RELICS]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "31538-03.htm" => {
                if ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
                    ctx.start_quest();
                }
            }
            "31538-09.htm" => {
                if ctx.quest_items_count(RELICS) >= 1000 {
                    ctx.take_items(RELICS, 1000);
                    let recipe = RECIPES[ctx.roll(RECIPES.len() as i32) as usize];
                    ctx.give_items(recipe, 1);
                } else {
                    htmltext = "31538-06.htm".into();
                }
            }
            "31538-10.htm" => {
                if ctx.is_started() {
                    ctx.exit_quest(true, true);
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
                htmltext = if ctx.player_level() < MIN_LEVEL { "31538-02.htm" } else { "31538-01.htm" }.into();
            }
            state::STARTED => {
                htmltext = if ctx.quest_items_count(RELICS) >= 1000 {
                    "31538-04.htm"
                } else if ctx.has_quest_items(&[ENTRANCE]) {
                    "31538-06.htm"
                } else {
                    "31538-07.htm"
                }
                .into();
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let Some(member) = ctx.random_party_member_state(-1, 3) else {
            return;
        };
        let npc_id = ctx.npc_id;
        let drop = RELIC_DROPS.iter().find(|d| d.0 == npc_id).copied();
        ctx.retarget(member);
        let Some((_, below, high, low)) = drop else {
            // Victims, charms, statues and the reward chest of the sepulchers.
            if SEPULCHER_NPCS.contains(&npc_id) {
                return;
            }
            ctx.give_item_randomly(RELICS, 1, 0, 1.0, true);
            if ctx.roll(100) < 30 {
                ctx.give_item_randomly(ENTRANCE, 1, 0, 1.0, true);
            }
            return;
        };
        let count = if ctx.roll(100) < below { high } else { low };
        if count > 0 {
            ctx.give_items(RELICS, count);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
        if npc_id >= 21396 && ctx.roll(30) == 0 {
            ctx.give_items(ENTRANCE, 1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}
