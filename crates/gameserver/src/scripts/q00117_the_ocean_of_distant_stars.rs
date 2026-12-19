//! The Ocean of Distant Stars (117) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00117_TheOceanOfDistantStars/Q00117_TheOceanOfDistantStars.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const ABEY: i32 = 32053;
const GHOST: i32 = 32054;
const ANCIENT_GHOST: i32 = 32055;
const OBI: i32 = 32052;
const BOX: i32 = 32076;
// Monsters
const BANDIT_WARRIOR: i32 = 22023;
const BANDIT_INSPECTOR: i32 = 22024;
// Items
const GREY_STAR: i32 = 8495;
const ENGRAVED_HAMMER: i32 = 8488;

pub struct Q00117TheOceanOfDistantStars;

impl QuestScript for Q00117TheOceanOfDistantStars {
    fn id(&self) -> i32 {
        117
    }
    fn name(&self) -> &'static str {
        "Q00117_TheOceanOfDistantStars"
    }
    fn description(&self) -> &'static str {
        "The Ocean of Distant Stars"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00117_TheOceanOfDistantStars"
    }
    fn start_npcs(&self) -> &[i32] {
        &[ABEY]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[ABEY, ANCIENT_GHOST, GHOST, OBI, BOX]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[BANDIT_WARRIOR, BANDIT_INSPECTOR]
    }
    fn quest_items(&self) -> &[i32] {
        &[GREY_STAR, ENGRAVED_HAMMER]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "32053-02.htm" => {
                if ctx.is_created() && ctx.player_level() >= 39 {
                    ctx.start_quest();
                }
            }
            "32055-02.htm" => {
                if ctx.is_cond(1) {
                    ctx.set_cond(2, true);
                }
            }
            "32052-02.htm" => {
                if ctx.is_cond(2) {
                    ctx.set_cond(3, true);
                }
            }
            "32053-04.htm" => {
                if ctx.is_cond(3) {
                    ctx.set_cond(4, true);
                }
            }
            "32076-02.htm" => {
                if ctx.is_cond(4) {
                    ctx.set_cond(5, true);
                    ctx.give_items(ENGRAVED_HAMMER, 1);
                }
            }
            "32053-06.htm" => {
                if ctx.is_cond(5) {
                    ctx.set_cond(6, true);
                }
            }
            "32052-04.htm" => {
                if ctx.is_cond(6) {
                    ctx.set_cond(7, true);
                }
            }
            "32052-06.htm" => {
                if ctx.is_cond(8) && ctx.has_quest_items(&[GREY_STAR]) {
                    ctx.set_cond(9, true);
                    ctx.take_items(GREY_STAR, 1);
                }
            }
            "32055-04.htm" => {
                if ctx.is_cond(9) && ctx.has_quest_items(&[ENGRAVED_HAMMER]) {
                    ctx.set_cond(10, true);
                    ctx.take_items(ENGRAVED_HAMMER, -1);
                }
            }
            "32054-03.htm" => {
                if ctx.is_cond(10) {
                    ctx.give_adena(17647, true);
                    ctx.add_exp_and_sp(107387, 7369);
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
                htmltext = if ctx.player_level() < 39 {
                    "32053-00.htm"
                } else {
                    "32053-01.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    ANCIENT_GHOST => {
                        if cond == 1 {
                            htmltext = "32055-01.htm".into();
                        } else if cond > 1 && cond < 9 {
                            htmltext = "32055-02.htm".into();
                        } else if cond == 9 {
                            htmltext = "32055-03.htm".into();
                        } else if cond > 9 {
                            htmltext = "32055-05.htm".into();
                        }
                    }
                    OBI => {
                        if cond == 2 {
                            htmltext = "32052-01.htm".into();
                        } else if cond > 2 && cond < 6 {
                            htmltext = "32052-02.htm".into();
                        } else if cond == 6 {
                            htmltext = "32052-03.htm".into();
                        } else if cond == 7 {
                            htmltext = "32052-04.htm".into();
                        } else if cond == 8 {
                            htmltext = "32052-05.htm".into();
                        } else if cond > 8 {
                            htmltext = "32052-06.htm".into();
                        }
                    }
                    ABEY => {
                        if cond == 1 || cond == 2 {
                            htmltext = "32053-02.htm".into();
                        } else if cond == 3 {
                            htmltext = "32053-03.htm".into();
                        } else if cond == 4 {
                            htmltext = "32053-04.htm".into();
                        } else if cond == 5 {
                            htmltext = "32053-05.htm".into();
                        } else if cond > 5 {
                            htmltext = "32053-06.htm".into();
                        }
                    }
                    BOX => {
                        if cond == 4 {
                            htmltext = "32076-01.htm".into();
                        } else if cond > 4 {
                            htmltext = "32076-03.htm".into();
                        }
                    }
                    GHOST => {
                        if cond == 10 {
                            htmltext = "32054-01.htm".into();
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
        let killer = ctx.player;
        let Some(member) = ctx.random_party_member_state(7, 3) else {
            return;
        };
        if !ctx.in_party_range(killer, true) {
            return;
        }
        // As in CT_0: the star goes to the killer, the cond to the chosen member.
        if ctx.give_item_randomly(GREY_STAR, 1, 1, 0.2, true) {
            ctx.retarget(member);
            ctx.set_cond(8, false);
        }
    }
}
