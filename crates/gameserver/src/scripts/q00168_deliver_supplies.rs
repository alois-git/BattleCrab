//! Deliver Supplies (168) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00168_DeliverSupplies/Q00168_DeliverSupplies.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const JENNA: i32 = 30349;
const ROSELYN: i32 = 30355;
const KRISTIN: i32 = 30357;
const HARANT: i32 = 30360;
// Items
const JENNA_LETTER: i32 = 1153;
const SENTRY_BLADE_1: i32 = 1154;
const SENTRY_BLADE_2: i32 = 1155;
const SENTRY_BLADE_3: i32 = 1156;
const OLD_BRONZE_SWORD: i32 = 1157;
/// `Race.DARK_ELF`.
const DARK_ELF: i32 = 2;

pub struct Q00168DeliverSupplies;

impl Q00168DeliverSupplies {
    /// Roselyn / Kristin: trade a sentry blade for an old bronze sword.
    fn trade_blade(ctx: &mut QuestCtx, cond: i32, blade: i32, ok: &str, no: &str) -> String {
        let mut htmltext = ctx.no_quest_html();
        if cond == 3 {
            if ctx.has_quest_items(&[blade]) {
                htmltext = ok.into();
                ctx.take_items(blade, -1);
                ctx.give_items(OLD_BRONZE_SWORD, 1);
                if ctx.quest_items_count(OLD_BRONZE_SWORD) >= 2 {
                    ctx.set_cond(4, true);
                }
            } else {
                htmltext = no.into();
            }
        } else if cond == 4 {
            htmltext = no.into();
        }
        htmltext
    }
}

impl QuestScript for Q00168DeliverSupplies {
    fn id(&self) -> i32 {
        168
    }
    fn name(&self) -> &'static str {
        "Q00168_DeliverSupplies"
    }
    fn description(&self) -> &'static str {
        "Deliver Supplies"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00168_DeliverSupplies"
    }
    fn start_npcs(&self) -> &[i32] {
        &[JENNA]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[JENNA, ROSELYN, KRISTIN, HARANT]
    }
    fn quest_items(&self) -> &[i32] {
        &[
            JENNA_LETTER,
            SENTRY_BLADE_1,
            SENTRY_BLADE_2,
            SENTRY_BLADE_3,
            OLD_BRONZE_SWORD,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        if event == "30349-03.htm"
            && ctx.is_created()
            && ctx.player_race() == DARK_ELF
            && ctx.player_level() >= 3
        {
            ctx.start_quest();
            ctx.give_items(JENNA_LETTER, 1);
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_race() != DARK_ELF {
                    "30349-00.htm"
                } else if ctx.player_level() < 3 {
                    "30349-01.htm"
                } else {
                    "30349-02.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    JENNA => {
                        if cond == 1 {
                            htmltext = "30349-04.htm".into();
                        } else if cond == 2 {
                            htmltext = "30349-05.htm".into();
                            ctx.set_cond(3, true);
                            ctx.take_items(SENTRY_BLADE_1, -1);
                        } else if cond == 3 {
                            htmltext = "30349-07.htm".into();
                        } else if cond == 4 {
                            htmltext = "30349-06.htm".into();
                            ctx.take_items(OLD_BRONZE_SWORD, 2);
                            ctx.give_adena(820, true);
                            ctx.exit_quest(false, true);
                        }
                    }
                    HARANT => {
                        if cond == 1 {
                            htmltext = "30360-01.htm".into();
                            ctx.set_cond(2, true);
                            ctx.take_items(JENNA_LETTER, -1);
                            ctx.give_items(SENTRY_BLADE_1, 1);
                            ctx.give_items(SENTRY_BLADE_2, 1);
                            ctx.give_items(SENTRY_BLADE_3, 1);
                        } else if cond == 2 {
                            htmltext = "30360-02.htm".into();
                        }
                    }
                    ROSELYN => {
                        htmltext = Self::trade_blade(
                            ctx,
                            cond,
                            SENTRY_BLADE_2,
                            "30355-01.htm",
                            "30355-02.htm",
                        )
                    }
                    KRISTIN => {
                        htmltext = Self::trade_blade(
                            ctx,
                            cond,
                            SENTRY_BLADE_3,
                            "30357-01.htm",
                            "30357-02.htm",
                        )
                    }
                    _ => {}
                }
            }
            state::COMPLETED => htmltext = ctx.already_completed_html(),
            _ => {}
        }
        Some(htmltext)
    }
}
