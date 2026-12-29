//! The Other Side of Truth (115) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00115_TheOtherSideOfTruth/Q00115_TheOtherSideOfTruth.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const MISA: i32 = 32018;
const SUSPICIOUS: i32 = 32019;
const RAFFORTY: i32 = 32020;
const KIERRE: i32 = 32022;
const SCULPTURES: [i32; 4] = [32021, 32077, 32078, 32079];
// Items
const LETTER: i32 = 8079;
const LETTER2: i32 = 8080;
const TABLET: i32 = 8081;
const REPORT: i32 = 8082;

pub struct Q00115TheOtherSideOfTruth;

impl Q00115TheOtherSideOfTruth {
    fn is_searched(ctx: &QuestCtx, sculpture: i32) -> bool {
        ctx.get_int(&sculpture.to_string()) == 1
    }

    fn mark_searched(ctx: &mut QuestCtx) {
        ctx.set_var(&ctx.npc_id.to_string(), "1");
    }

    /// How many of the sculptures other than this one are searched. The first two
    /// hide nothing, the third has the tablet under it, the fourth the writing.
    fn others_searched(ctx: &QuestCtx) -> usize {
        SCULPTURES
            .into_iter()
            .filter(|&sculpture| sculpture != ctx.npc_id && Self::is_searched(ctx, sculpture))
            .count()
    }

    /// Whether this sculpture has the tablet under it, still to be taken or left.
    fn has_tablet(ctx: &QuestCtx) -> bool {
        ctx.is_cond(7) && !Self::is_searched(ctx, ctx.npc_id) && Self::others_searched(ctx) == 2
    }

    fn search_sculpture(ctx: &mut QuestCtx) -> &'static str {
        if Self::others_searched(ctx) == 3 {
            "Sculpture-06.htm"
        } else if Self::is_searched(ctx, ctx.npc_id) {
            "Sculpture-02.htm"
        } else if Self::has_tablet(ctx) {
            "Sculpture-03.htm"
        } else {
            Self::mark_searched(ctx);
            "Sculpture-01.htm"
        }
    }

    fn finish(ctx: &mut QuestCtx) {
        ctx.exit_quest(false, true);
        ctx.give_adena(115673, true);
        ctx.add_exp_and_sp(493595, 40442);
    }
}

impl QuestScript for Q00115TheOtherSideOfTruth {
    fn id(&self) -> i32 {
        115
    }
    fn name(&self) -> &'static str {
        "Q00115_TheOtherSideOfTruth"
    }
    fn description(&self) -> &'static str {
        "The Other Side of Truth"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00115_TheOtherSideOfTruth"
    }
    fn start_npcs(&self) -> &[i32] {
        &[RAFFORTY]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[
            RAFFORTY, MISA, SCULPTURES[0], SCULPTURES[1], SCULPTURES[2], SCULPTURES[3], KIERRE,
        ]
    }
    fn quest_items(&self) -> &[i32] {
        &[LETTER, LETTER2, TABLET, REPORT]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "32018-04.htm" => {
                if ctx.is_cond(6) && ctx.has_quest_items(&[LETTER2]) {
                    ctx.set_cond(7, true);
                    ctx.take_items(LETTER2, -1);
                }
            }
            "32020-02.htm" => {
                if ctx.is_created() && ctx.player_level() >= 53 {
                    ctx.start_quest();
                }
            }
            "32020-05.htm" => {
                if ctx.is_cond(2) && ctx.has_quest_items(&[LETTER]) {
                    ctx.set_cond(3, true);
                    ctx.take_items(LETTER, -1);
                }
            }
            "32020-06.htm" | "32020-08a.htm" => {
                if ctx.is_started() {
                    ctx.exit_quest(true, true);
                }
            }
            "32020-08.htm" | "32020-07a.htm" => {
                if ctx.is_cond(3) {
                    ctx.set_cond(4, true);
                }
            }
            "32020-12.htm" => {
                if ctx.is_cond(4) {
                    ctx.set_cond(5, true);
                }
            }
            "32020-16.htm" => {
                if ctx.is_cond(9) && ctx.has_quest_items(&[REPORT]) {
                    ctx.set_cond(10, true);
                    ctx.take_items(REPORT, -1);
                }
            }
            "32020-18.htm" => {
                if ctx.is_cond(10) || ctx.is_cond(12) {
                    if ctx.quest_items_count(TABLET) == 0 {
                        ctx.set_cond(11, true);
                        htmltext = "32020-19.htm".into();
                    } else {
                        Self::finish(ctx);
                    }
                }
            }
            "32020-19.htm" => {
                if ctx.is_cond(10) {
                    if ctx.has_quest_items(&[TABLET]) {
                        htmltext = "32020-21.htm".into();
                        Self::finish(ctx);
                    } else {
                        ctx.set_cond(11, true);
                    }
                }
            }
            "32022-02.htm" => {
                if ctx.is_cond(8) {
                    ctx.set_cond(9, true);
                    if let Some(man) =
                        ctx.add_spawn(SUSPICIOUS, 104562, -107598, -3688, 0, false, 4000)
                    {
                        ctx.broadcast_npc_text(man, "We meet again.");
                        let player = ctx.player;
                        ctx.start_script_timer("2", 3700, man, player, false);
                    }
                    ctx.give_items(REPORT, 1);
                }
            }
            "Sculpture-04.htm" => {
                if Self::has_tablet(ctx) {
                    Self::mark_searched(ctx);
                    ctx.give_items(TABLET, 1);
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                }
                htmltext = "Sculpture-09.htm".into();
            }
            "Sculpture-04a.htm" => {
                if ctx.is_cond(7) && Self::others_searched(ctx) == 3 {
                    ctx.set_cond(8, true);
                    if let Some(man) =
                        ctx.add_spawn(SUSPICIOUS, 117890, -126478, -2584, 0, false, 4000)
                    {
                        ctx.broadcast_npc_text(man, "This looks like the right place...");
                        let player = ctx.player;
                        ctx.start_script_timer("1", 3700, man, player, false);
                    }
                    htmltext = "Sculpture-04.htm".into();
                }
            }
            "Sculpture-05.htm" => {
                if Self::has_tablet(ctx) {
                    Self::mark_searched(ctx);
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        match name {
            "1" => ctx.npc_say_text("I see someone. Is this fate?"),
            "2" => ctx.npc_say_text(
                "Don't bother trying to find out more about me. Follow your own destiny.",
            ),
            _ => {}
        }
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        ctx.ensure_qs();
        let mut htmltext = ctx.no_quest_html();
        let state = ctx.state();
        let npc_id = ctx.npc_id;
        let cond = ctx.cond();
        if state == state::COMPLETED {
            htmltext = ctx.already_completed_html();
        } else if npc_id == RAFFORTY {
            if state == state::CREATED {
                if ctx.player_level() >= 53 {
                    htmltext = "32020-01.htm".into();
                } else {
                    htmltext = "32020-00.htm".into();
                    ctx.exit_quest(true, false);
                }
            } else if cond == 1 {
                htmltext = "32020-03.htm".into();
            } else if cond == 2 {
                htmltext = "32020-04.htm".into();
            } else if cond == 3 {
                htmltext = "32020-05.htm".into();
            } else if cond == 4 {
                htmltext = "32020-11.htm".into();
            } else if cond == 5 {
                htmltext = "32020-13.htm".into();
                ctx.give_items(LETTER2, 1);
                ctx.set_cond(6, true);
            } else if cond == 6 {
                htmltext = "32020-14.htm".into();
            } else if cond == 9 {
                htmltext = "32020-15.htm".into();
            } else if cond == 10 {
                htmltext = "32020-17.htm".into();
            } else if cond == 11 {
                htmltext = "32020-20.htm".into();
            } else if cond == 12 {
                htmltext = "32020-18.htm".into();
                Self::finish(ctx);
            }
        } else if npc_id == MISA {
            if cond == 1 {
                htmltext = "32018-01.htm".into();
                ctx.give_items(LETTER, 1);
                ctx.set_cond(2, true);
            } else if cond == 2 {
                htmltext = "32018-02.htm".into();
            } else if cond == 6 {
                htmltext = "32018-03.htm".into();
            } else if cond == 7 {
                htmltext = "32018-05.htm".into();
            }
        } else if SCULPTURES.contains(&npc_id) {
            if cond == 7 {
                htmltext = Self::search_sculpture(ctx).into();
            } else if (8..=10).contains(&cond) {
                htmltext = "Sculpture-04.htm".into();
            } else if cond == 11 {
                ctx.give_items(TABLET, 1);
                ctx.set_cond(12, true);
                htmltext = "Sculpture-07.htm".into();
            } else if cond == 12 {
                htmltext = "Sculpture-08.htm".into();
            }
        } else if npc_id == KIERRE {
            if cond == 8 {
                htmltext = "32022-01.htm".into();
            } else if cond == 9 {
                htmltext = "32022-03.htm".into();
            }
        }
        Some(htmltext)
    }
}
