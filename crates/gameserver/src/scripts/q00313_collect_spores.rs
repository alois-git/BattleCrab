//! Quest 313: Collect Spores.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const HERBIEL: i32 = 30150;
// Monster
const SPORE_FUNGUS: i32 = 20509;
// Item
const SPORE_SAC: i32 = 1118;
const MIN_LEVEL: i32 = 8;

pub struct Q00313CollectSpores;

impl QuestScript for Q00313CollectSpores {
    fn id(&self) -> i32 {
        313
    }

    fn name(&self) -> &'static str {
        "Q00313_CollectSpores"
    }

    fn description(&self) -> &'static str {
        "Collect Spores"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00313_CollectSpores"
    }

    fn start_npcs(&self) -> &[i32] {
        &[HERBIEL]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[HERBIEL]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[SPORE_FUNGUS]
    }

    fn quest_items(&self) -> &[i32] {
        &[SPORE_SAC]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if ctx.has_qs()
            && event == "30150-05.htm"
            && ctx.is_created()
            && ctx.player_level() >= MIN_LEVEL
        {
            ctx.start_quest();
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < MIN_LEVEL {
                    "30150-02.htm"
                } else {
                    "30150-03.htm"
                }
                .into();
            }
            state::STARTED => {
                if ctx.is_cond(1) {
                    htmltext = "30150-06.htm".into();
                } else {
                    htmltext = "30150-07.htm".into();
                    ctx.take_items(SPORE_SAC, -1);
                    ctx.give_adena(3500, true);
                    ctx.exit_quest(true, true);
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_cond(1) {
            return;
        }
        if ctx.roll(10) < 4 {
            ctx.give_items(SPORE_SAC, 1);
            if ctx.quest_items_count(SPORE_SAC) < 10 {
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            } else {
                ctx.set_cond(2, true);
            }
        }
    }
}
