//! Truth Beyond the Gate (636) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00636_TruthBeyondTheGate/Q00636_TruthBeyondTheGate.java`.
//!
//! Flauron's Visitor Mark turns into the Faded Visitor Mark (Q637's ticket)
//! when its holder steps onto the Pagan Temple's mark spot (script zone
//! 30100, `on_enter_zone`).

use crate::game_loop::quests::{QuestCtx, QuestScript};

// NPCs
const ELIYAH: i32 = 31329;
const FLAURON: i32 = 32010;
// Items
const VISITOR_MARK: i32 = 8064;
const FADED_VISITOR_MARK: i32 = 8065;
/// "Pagans mark" in `zones/custom_script.xml`.
const PAGANS_MARK_ZONE: i32 = 30100;
const MIN_LEVEL: i32 = 73;

pub struct Q00636TruthBeyondTheGate;

impl QuestScript for Q00636TruthBeyondTheGate {
    fn id(&self) -> i32 {
        636
    }

    fn name(&self) -> &'static str {
        "Q00636_TruthBeyondTheGate"
    }

    fn description(&self) -> &'static str {
        "Truth Beyond the Gate"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00636_TruthBeyondTheGate"
    }

    fn start_npcs(&self) -> &[i32] {
        &[ELIYAH]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[ELIYAH, FLAURON]
    }

    fn enter_zones(&self) -> &'static [i32] {
        &[PAGANS_MARK_ZONE]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return Some(event.to_string());
        }
        if event == "31329-04.htm" && ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
            ctx.start_quest();
        } else if event == "32010-02.htm" && ctx.is_started() {
            ctx.give_items(VISITOR_MARK, 1);
            ctx.unset("cond");
            ctx.exit_quest(true, true);
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        let npc_id = ctx.npc_id;
        let cond = ctx.cond();
        if cond == 0 && ctx.is_created() {
            if npc_id == ELIYAH {
                if ctx.player_level() >= MIN_LEVEL {
                    htmltext = "31329-02.htm".into();
                } else {
                    htmltext = "31329-01.htm".into();
                    ctx.exit_quest(true, false);
                }
            }
        } else if ctx.is_started() {
            if npc_id == ELIYAH {
                htmltext = "31329-05.htm".into();
            } else if npc_id == FLAURON {
                // The quest ends with the mark, so whoever still has it can ask for one.
                htmltext = "32010-01.htm".into();
                if cond == 1 {
                    ctx.set_cond(2, false);
                }
            }
        }
        Some(htmltext)
    }

    fn on_enter_zone(&self, ctx: &mut QuestCtx, _zone_id: i32) {
        if ctx.has_quest_items(&[VISITOR_MARK]) && ctx.take_items(VISITOR_MARK, 1) {
            ctx.give_items(FADED_VISITOR_MARK, 1);
        }
    }
}
