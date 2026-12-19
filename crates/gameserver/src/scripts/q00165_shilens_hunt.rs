//! Shilen's Hunt (165) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00165_ShilensHunt/Q00165_ShilensHunt.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

/// Nelsya.
const NELSYA: i32 = 30348;
// Items
const DARK_BEZOAR: i32 = 1160;
const LESSER_HEALING_POTION: i32 = 1060;
/// `Race.DARK_ELF`.
const DARK_ELF: i32 = 2;

/// `MONSTERS` (npc id → chance out of 3).
fn monsters(npc_id: i32) -> i32 {
    match npc_id {
        20456 => 3, // Ashen Wolf
        20529 => 1, // Young Brown Keltir
        20532 => 1, // Brown Keltir
        20536 => 2, // Elder Brown Keltir
        _ => 0,
    }
}

pub struct Q00165ShilensHunt;

impl QuestScript for Q00165ShilensHunt {
    fn id(&self) -> i32 {
        165
    }
    fn name(&self) -> &'static str {
        "Q00165_ShilensHunt"
    }
    fn description(&self) -> &'static str {
        "Shilen's Hunt"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00165_ShilensHunt"
    }
    fn start_npcs(&self) -> &[i32] {
        &[NELSYA]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[NELSYA]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[20456, 20529, 20532, 20536]
    }
    fn quest_items(&self) -> &[i32] {
        &[DARK_BEZOAR]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        if event == "30348-03.htm"
            && ctx.is_created()
            && ctx.player_race() == DARK_ELF
            && ctx.player_level() >= 3
        {
            ctx.start_quest();
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_race() != DARK_ELF {
                    "30348-00.htm"
                } else if ctx.player_level() < 3 {
                    "30348-01.htm"
                } else {
                    "30348-02.htm"
                }
                .into();
            }
            state::STARTED => {
                if ctx.quest_items_count(DARK_BEZOAR) >= 13 {
                    htmltext = "30348-05.htm".into();
                    ctx.take_items(DARK_BEZOAR, -1);
                    ctx.reward_items(LESSER_HEALING_POTION, 5);
                    ctx.add_exp_and_sp(1000, 0);
                    ctx.exit_quest(false, true);
                } else {
                    htmltext = "30348-04.htm".into();
                }
            }
            state::COMPLETED => htmltext = ctx.already_completed_html(),
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if ctx.has_qs() && ctx.is_cond(1) && ctx.roll(3) < monsters(ctx.npc_id) {
            ctx.give_items(DARK_BEZOAR, 1);
            if ctx.quest_items_count(DARK_BEZOAR) < 13 {
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            } else {
                ctx.set_cond(2, true);
            }
        }
    }
}
