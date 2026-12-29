//! Quest 623: The Finest Food.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const JEREMY: i32 = 31521;
// Monsters
const FLAVA: i32 = 21316;
const BUFFALO: i32 = 21315;
const ANTELOPE: i32 = 21318;
// Items
const LEAF_OF_FLAVA: i32 = 7199;
const BUFFALO_MEAT: i32 = 7200;
const ANTELOPE_HORN: i32 = 7201;
const ITEMS: [i32; 3] = [LEAF_OF_FLAVA, BUFFALO_MEAT, ANTELOPE_HORN];
const MIN_LEVEL: i32 = 71;

/// Kill: one `item` for a random party member at cond 1 until it has
/// `needed`; cond 2 once all three are at `needed`.
fn collect(ctx: &mut QuestCtx, item: i32, needed: i64) {
    let Some(member) = ctx.random_party_member_state(1, 3) else {
        return;
    };
    ctx.retarget(member);
    if ctx.quest_items_count(item) < needed {
        ctx.give_items(item, 1);
        if ITEMS.iter().all(|&i| ctx.quest_items_count(i) >= needed) {
            ctx.set_cond(2, true);
        } else {
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}

pub struct Q00623TheFinestFood;

impl QuestScript for Q00623TheFinestFood {
    fn id(&self) -> i32 {
        623
    }

    fn name(&self) -> &'static str {
        "Q00623_TheFinestFood"
    }

    fn description(&self) -> &'static str {
        "The Finest Food"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00623_TheFinestFood"
    }

    fn start_npcs(&self) -> &[i32] {
        &[JEREMY]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[JEREMY]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[FLAVA, BUFFALO, ANTELOPE]
    }

    fn quest_items(&self) -> &[i32] {
        &[LEAF_OF_FLAVA, BUFFALO_MEAT, ANTELOPE_HORN]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        if event == "31521-02.htm" && ctx.is_created() {
            if ctx.player_level() >= MIN_LEVEL {
                ctx.start_quest();
            } else {
                htmltext = "31521-03.htm".into();
            }
        } else if event == "31521-05.htm" && ctx.is_cond(2) {
            for item in ITEMS {
                ctx.take_items(item, -1);
            }
            let luck = ctx.roll(100);
            if luck < 12 {
                ctx.give_adena(25000, true);
                ctx.give_items(6849, 1);
            } else if luck < 24 {
                ctx.give_adena(65000, true);
                ctx.give_items(6847, 1);
            } else if luck < 34 {
                ctx.give_adena(25000, true);
                ctx.give_items(6851, 1);
            } else {
                ctx.give_adena(73000, true);
                ctx.add_exp_and_sp(230000, 18250);
            }
            ctx.exit_quest(true, true);
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => htmltext = "31521-01.htm".into(),
            state::STARTED => match ctx.cond() {
                1 => htmltext = "31521-06.htm".into(),
                2 => {
                    htmltext = if ITEMS.iter().all(|&i| ctx.quest_items_count(i) >= 100) {
                        "31521-04.htm"
                    } else {
                        "31521-07.htm"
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
        match ctx.npc_id {
            FLAVA => collect(ctx, LEAF_OF_FLAVA, 100),
            BUFFALO => collect(ctx, BUFFALO_MEAT, 100),
            ANTELOPE => collect(ctx, ANTELOPE_HORN, 100),
            _ => {}
        }
    }
}
