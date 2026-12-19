//! Blood Fiend (164) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00164_BloodFiend/Q00164_BloodFiend.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

/// Creamees.
const CREAMEES: i32 = 30149;
/// Kirunak.
const KIRUNAK: i32 = 27021;
// Item
const KIRUNAK_SKULL: i32 = 1044;
/// `Race.DARK_ELF`.
const DARK_ELF: i32 = 2;

pub struct Q00164BloodFiend;

impl QuestScript for Q00164BloodFiend {
    fn id(&self) -> i32 {
        164
    }
    fn name(&self) -> &'static str {
        "Q00164_BloodFiend"
    }
    fn description(&self) -> &'static str {
        "Blood Fiend"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00164_BloodFiend"
    }
    fn start_npcs(&self) -> &[i32] {
        &[CREAMEES]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[CREAMEES]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[KIRUNAK]
    }
    fn quest_items(&self) -> &[i32] {
        &[KIRUNAK_SKULL]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        if event == "30149-04.htm"
            && ctx.is_created()
            && ctx.player_race() != DARK_ELF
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
                htmltext = if ctx.player_race() == DARK_ELF {
                    "30149-00.htm"
                } else if ctx.player_level() < 21 {
                    "30149-02.htm"
                } else {
                    "30149-03.htm"
                }
                .into();
            }
            state::STARTED => {
                if ctx.has_quest_items(&[KIRUNAK_SKULL]) {
                    htmltext = "30149-06.htm".into();
                    ctx.take_items(KIRUNAK_SKULL, -1);
                    ctx.give_adena(42130, true);
                    ctx.exit_quest(false, true);
                } else {
                    htmltext = "30149-05.htm".into();
                }
            }
            state::COMPLETED => htmltext = ctx.already_completed_html(),
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if ctx.has_qs() && ctx.is_cond(1) {
            ctx.npc_say_text("I have fulfilled my contract with Trader Creamees.");
            ctx.give_items(KIRUNAK_SKULL, 1);
            ctx.set_cond(2, true);
        }
    }
}
