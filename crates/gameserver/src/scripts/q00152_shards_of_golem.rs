//! Shards of Golem (152) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00152_ShardsOfGolem/Q00152_ShardsOfGolem.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const HARRIS: i32 = 30035;
const ALTRAN: i32 = 30283;
// Monster
const STONE_GOLEM: i32 = 20016;
// Items
const HARRIS_RECEIPT_1: i32 = 1008;
const HARRIS_RECEIPT_2: i32 = 1009;
const GOLEM_SHARD: i32 = 1010;
const TOOL_BOX: i32 = 1011;
// Reward
const WOODEN_BREASTPLATE: i32 = 23;

pub struct Q00152ShardsOfGolem;

impl QuestScript for Q00152ShardsOfGolem {
    fn id(&self) -> i32 {
        152
    }
    fn name(&self) -> &'static str {
        "Q00152_ShardsOfGolem"
    }
    fn description(&self) -> &'static str {
        "Shards of Golem"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00152_ShardsOfGolem"
    }
    fn start_npcs(&self) -> &[i32] {
        &[HARRIS]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[HARRIS, ALTRAN]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[STONE_GOLEM]
    }
    fn quest_items(&self) -> &[i32] {
        &[HARRIS_RECEIPT_1, HARRIS_RECEIPT_2, GOLEM_SHARD, TOOL_BOX]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        if event == "30035-02.htm" && ctx.is_created() && ctx.player_level() >= 10 {
            ctx.start_quest();
            ctx.give_items(HARRIS_RECEIPT_1, 1);
        } else if event == "30283-02.htm"
            && ctx.is_cond(1)
            && ctx.has_quest_items(&[HARRIS_RECEIPT_1])
        {
            ctx.set_cond(2, true);
            ctx.take_items(HARRIS_RECEIPT_1, -1);
            ctx.give_items(HARRIS_RECEIPT_2, 1);
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < 10 {
                    "30035-01a.htm"
                } else {
                    "30035-01.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    HARRIS => {
                        if cond < 4 {
                            htmltext = "30035-03.htm".into();
                        } else if cond == 4 {
                            htmltext = "30035-04.htm".into();
                            ctx.take_items(HARRIS_RECEIPT_2, -1);
                            ctx.take_items(TOOL_BOX, -1);
                            ctx.give_items(WOODEN_BREASTPLATE, 1);
                            ctx.add_exp_and_sp(5000, 0);
                            ctx.exit_quest(false, true);
                        }
                    }
                    ALTRAN => {
                        if cond == 1 {
                            htmltext = "30283-01.htm".into();
                        } else if cond == 2 {
                            htmltext = "30283-03.htm".into();
                        } else if cond == 3 {
                            htmltext = "30283-04.htm".into();
                            ctx.set_cond(4, true);
                            ctx.take_items(GOLEM_SHARD, -1);
                            ctx.give_items(TOOL_BOX, 1);
                        } else if cond == 4 {
                            htmltext = "30283-05.htm".into();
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
        if ctx.has_qs()
            && ctx.is_cond(2)
            && ctx.roll(100) < 30
            && ctx.quest_items_count(GOLEM_SHARD) < 5
        {
            ctx.give_items(GOLEM_SHARD, 1);
            if ctx.quest_items_count(GOLEM_SHARD) >= 5 {
                ctx.set_cond(3, true);
            } else {
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            }
        }
    }
}
