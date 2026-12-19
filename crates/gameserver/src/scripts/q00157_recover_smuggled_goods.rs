//! Recover Smuggled Goods (157) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00157_RecoverSmuggledGoods/Q00157_RecoverSmuggledGoods.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

/// Wilford.
const WILFORD: i32 = 30005;
/// Toad.
const TOAD: i32 = 20121;
// Item
const ADAMANTITE_ORE: i32 = 1024;
// Reward
const BUCKLER: i32 = 20;

pub struct Q00157RecoverSmuggledGoods;

impl QuestScript for Q00157RecoverSmuggledGoods {
    fn id(&self) -> i32 {
        157
    }
    fn name(&self) -> &'static str {
        "Q00157_RecoverSmuggledGoods"
    }
    fn description(&self) -> &'static str {
        "Recover Smuggled Goods"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00157_RecoverSmuggledGoods"
    }
    fn start_npcs(&self) -> &[i32] {
        &[WILFORD]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[WILFORD]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[TOAD]
    }
    fn quest_items(&self) -> &[i32] {
        &[ADAMANTITE_ORE]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        if event == "30005-05.htm" && ctx.is_created() && ctx.player_level() >= 5 {
            ctx.start_quest();
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < 5 {
                    "30005-02.htm"
                } else {
                    "30005-03.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                if cond == 1 {
                    htmltext = "30005-06.htm".into();
                } else if cond == 2 {
                    htmltext = "30005-07.htm".into();
                    ctx.take_items(ADAMANTITE_ORE, -1);
                    ctx.give_items(BUCKLER, 1);
                    ctx.exit_quest(false, true);
                }
            }
            state::COMPLETED => htmltext = ctx.already_completed_html(),
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if ctx.has_qs()
            && ctx.is_cond(1)
            && ctx.roll(10) < 4
            && ctx.quest_items_count(ADAMANTITE_ORE) < 20
        {
            ctx.give_items(ADAMANTITE_ORE, 1);
            if ctx.quest_items_count(ADAMANTITE_ORE) >= 20 {
                ctx.set_cond(2, true);
            } else {
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            }
        }
    }
}
