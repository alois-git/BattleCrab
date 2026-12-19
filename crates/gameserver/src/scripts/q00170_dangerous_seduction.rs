//! Dangerous Seduction (170) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00170_DangerousSeduction/Q00170_DangerousSeduction.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

/// Vellior.
const VELLIOR: i32 = 30305;
/// Merkenis.
const MERKENIS: i32 = 27022;
// Item
const NIGHTMARE_CRYSTAL: i32 = 1046;
/// `Race.DARK_ELF`.
const DARK_ELF: i32 = 2;

pub struct Q00170DangerousSeduction;

impl QuestScript for Q00170DangerousSeduction {
    fn id(&self) -> i32 {
        170
    }
    fn name(&self) -> &'static str {
        "Q00170_DangerousSeduction"
    }
    fn description(&self) -> &'static str {
        "Dangerous Seduction"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00170_DangerousSeduction"
    }
    fn start_npcs(&self) -> &[i32] {
        &[VELLIOR]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[VELLIOR]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[MERKENIS]
    }
    fn quest_items(&self) -> &[i32] {
        &[NIGHTMARE_CRYSTAL]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        if event == "30305-04.htm"
            && ctx.is_created()
            && ctx.player_race() == DARK_ELF
            && ctx.player_level() >= 21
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
                    "30305-00.htm"
                } else if ctx.player_level() < 21 {
                    "30305-02.htm"
                } else {
                    "30305-03.htm"
                }
                .into();
            }
            state::STARTED => {
                if ctx.has_quest_items(&[NIGHTMARE_CRYSTAL]) {
                    htmltext = "30305-06.htm".into();
                    ctx.take_items(NIGHTMARE_CRYSTAL, -1);
                    ctx.give_adena(102680, true);
                    ctx.exit_quest(false, true);
                } else {
                    htmltext = "30305-05.htm".into();
                }
            }
            state::COMPLETED => htmltext = ctx.already_completed_html(),
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if ctx.has_qs() && ctx.is_cond(1) {
            ctx.set_cond(2, true);
            ctx.give_items(NIGHTMARE_CRYSTAL, 1);
            ctx.npc_say_text("Send my soul to Lich King Icarus...");
        }
    }
}
