//! Quest 640: The Zero Hour.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPC
const KAHMAN: i32 = 31554;
// Item
const FANG_OF_STAKATO: i32 = 8085;
const DROP_CHANCE: i32 = 40;
const MIN_LEVEL: i32 = 66;
const DROP_RADIUS: i32 = 1500;
const IN_SEARCH_OF_THE_NEST: &str = "Q00109_InSearchOfTheNest";
/// Reward bypass "0".."8": fangs asked, item, count.
const REWARDS: [(i64, i32, i64); 9] = [
    (12, 4042, 1),
    (6, 4043, 1),
    (6, 4044, 1),
    (81, 1887, 10),
    (33, 1888, 5),
    (30, 1889, 10),
    (150, 5550, 10),
    (131, 1890, 10),
    (123, 1893, 5),
];
// Monsters: the Stakato Nest.
const KILL_NPCS: [i32; 15] = [
    22105, 22106, 22107, 22108, 22109, 22110, 22111, 22113, 22114, 22115, 22116, 22117, 22118,
    22119, 22121,
];

pub struct Q00640TheZeroHour;

impl QuestScript for Q00640TheZeroHour {
    fn id(&self) -> i32 {
        640
    }

    fn name(&self) -> &'static str {
        "Q00640_TheZeroHour"
    }

    fn description(&self) -> &'static str {
        "The Zero Hour"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00640_TheZeroHour"
    }

    fn start_npcs(&self) -> &[i32] {
        &[KAHMAN]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[KAHMAN]
    }

    fn kill_npcs(&self) -> &[i32] {
        &KILL_NPCS
    }

    fn quest_items(&self) -> &[i32] {
        &[FANG_OF_STAKATO]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        if event == "31554-02.htm" && ctx.is_created() {
            ctx.start_quest();
        } else if event == "31554-05.htm" {
            if !ctx.has_quest_items(&[FANG_OF_STAKATO]) {
                htmltext = "31554-06.htm".into();
            }
        } else if event == "31554-08.htm" && ctx.is_started() {
            ctx.exit_quest(true, true);
        } else if let Ok(index) = event.parse::<usize>() {
            // Nothing happens for an unknown reward.
            let &(fangs, item, count) = REWARDS.get(index)?;
            if ctx.quest_items_count(FANG_OF_STAKATO) >= fangs {
                htmltext = "31554-09.htm".into();
                ctx.take_items(FANG_OF_STAKATO, fangs);
                ctx.reward_items(item, count);
            } else {
                htmltext = "31554-06.htm".into();
            }
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < MIN_LEVEL {
                    "31554-00.htm"
                } else if ctx.other_quest_completed(IN_SEARCH_OF_THE_NEST) {
                    "31554-01.htm"
                } else {
                    "31554-10.htm"
                }
                .into();
            }
            state::STARTED => {
                htmltext = if ctx.has_quest_items(&[FANG_OF_STAKATO]) {
                    "31554-04.htm"
                } else {
                    "31554-03.htm"
                }
                .into()
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let killer = ctx.player;
        for member in ctx.party_or_self() {
            ctx.retarget(member);
            if ctx.has_qs()
                && ctx.is_cond(1)
                && ctx.within_3d_of_npc(member, DROP_RADIUS)
                && ctx.roll(100) < DROP_CHANCE
            {
                ctx.give_item_randomly(FANG_OF_STAKATO, 1, 0, 1.0, true);
            }
        }
        ctx.retarget(killer);
    }
}
