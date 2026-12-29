//! Quest 247: Possessor of a Precious Soul - 4.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const CARADINE: i32 = 31740;
const LADY_OF_THE_LAKE: i32 = 31745;
// Items
const CARADINE_LETTER: i32 = 7679;
const NOBLESS_TIARA: i32 = 7694;

pub struct Q00247PossessorOfAPreciousSoul4;

impl QuestScript for Q00247PossessorOfAPreciousSoul4 {
    fn id(&self) -> i32 {
        247
    }
    fn name(&self) -> &'static str {
        "Q00247_PossessorOfAPreciousSoul4"
    }
    fn description(&self) -> &'static str {
        "Possessor of a Precious Soul - 4"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00247_PossessorOfAPreciousSoul4"
    }
    fn start_npcs(&self) -> &[i32] {
        &[CARADINE]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[CARADINE, LADY_OF_THE_LAKE]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "31740-03.htm" => {
                if ctx.is_created()
                    && ctx.is_subclass_active()
                    && ctx.player_level() >= 75
                    && ctx.has_quest_items(&[CARADINE_LETTER])
                {
                    ctx.start_quest();
                    ctx.take_items(CARADINE_LETTER, 1);
                }
            }
            "TELEPORT" => {
                if ctx.is_started() {
                    ctx.set_cond(2, false);
                    ctx.teleport_to(143209, 43968, -3038);
                }
            }
            "31745-05.htm" => {
                if ctx.is_started()
                    && ctx.is_cond(2)
                    && ctx.is_subclass_active()
                    && ctx.player_level() >= 75
                {
                    ctx.set_noble(true);
                    ctx.give_items(NOBLESS_TIARA, 1);
                    ctx.add_exp_and_sp(93836, 0);
                    let player = ctx.player;
                    ctx.broadcast_social_action(player, 3);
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
                if ctx.has_quest_items(&[CARADINE_LETTER]) {
                    htmltext = if !ctx.is_subclass_active() || ctx.player_level() < 75 {
                        "31740-02.htm"
                    } else {
                        "31740-01.htm"
                    }
                    .into();
                }
            }
            state::STARTED => {
                if !ctx.is_subclass_active() {
                    return Some(htmltext);
                }
                let cond = ctx.cond();
                match ctx.npc_id {
                    CARADINE => {
                        if cond == 1 {
                            htmltext = "31740-04.htm".into();
                        } else if cond == 2 {
                            htmltext = "31740-06.htm".into();
                        }
                    }
                    LADY_OF_THE_LAKE => {
                        if cond == 2 {
                            htmltext = if ctx.player_level() < 75 {
                                "31745-06.htm"
                            } else {
                                "31745-01.htm"
                            }
                            .into();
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
}
