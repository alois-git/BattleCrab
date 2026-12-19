//! Last Imperial Prince (119) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00119_LastImperialPrince/Q00119_LastImperialPrince.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const NAMELESS_SPIRIT: i32 = 31453;
const DEVORIN: i32 = 32009;
// Item
const ANTIQUE_BROOCH: i32 = 7262;

pub struct Q00119LastImperialPrince;

impl QuestScript for Q00119LastImperialPrince {
    fn id(&self) -> i32 {
        119
    }
    fn name(&self) -> &'static str {
        "Q00119_LastImperialPrince"
    }
    fn description(&self) -> &'static str {
        "Last Imperial Prince"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00119_LastImperialPrince"
    }
    fn start_npcs(&self) -> &[i32] {
        &[NAMELESS_SPIRIT]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[NAMELESS_SPIRIT, DEVORIN]
    }
    fn quest_items(&self) -> &[i32] {
        &[ANTIQUE_BROOCH]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "31453-04.htm" => {
                if ctx.is_created() && ctx.player_level() >= 74 {
                    if ctx.has_quest_items(&[ANTIQUE_BROOCH]) {
                        ctx.start_quest();
                    } else {
                        htmltext = "31453-04b.htm".into();
                        ctx.exit_quest(true, false);
                    }
                }
            }
            "32009-02.htm" => {
                if !ctx.has_quest_items(&[ANTIQUE_BROOCH]) {
                    htmltext = "32009-02a.htm".into();
                }
            }
            "32009-03.htm" => {
                if ctx.is_cond(1) && ctx.has_quest_items(&[ANTIQUE_BROOCH]) {
                    ctx.set_cond(2, true);
                }
            }
            "31453-07.htm" => {
                if ctx.is_cond(2) {
                    ctx.give_adena(68787, true);
                    ctx.exit_quest(false, true);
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
                htmltext = if !ctx.has_quest_items(&[ANTIQUE_BROOCH]) || ctx.player_level() < 74 {
                    "31453-00a.htm"
                } else {
                    "31453-01.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    NAMELESS_SPIRIT => {
                        if cond == 1 {
                            htmltext = "31453-04a.htm".into();
                        } else if cond == 2 {
                            htmltext = "31453-05.htm".into();
                        }
                    }
                    DEVORIN => {
                        if cond == 1 {
                            htmltext = "32009-01.htm".into();
                        } else if cond == 2 {
                            htmltext = "32009-04.htm".into();
                        }
                    }
                    _ => {}
                }
            }
            state::COMPLETED => htmltext = "31453-00b.htm".into(),
            _ => {}
        }
        Some(htmltext)
    }
}
