//! Merciless Punishment (107) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00107_MercilessPunishment/Q00107_MercilessPunishment.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const HATOS: i32 = 30568;
const PARUGON: i32 = 30580;
// Items
const HATOS_ORDER_1: i32 = 1553;
const HATOS_ORDER_2: i32 = 1554;
const HATOS_ORDER_3: i32 = 1555;
const LETTER_TO_HUMAN: i32 = 1557;
const LETTER_TO_DARKELF: i32 = 1556;
const LETTER_TO_ELF: i32 = 1558;
// Rewards
const BUTCHER_SWORD: i32 = 1510;
const SOULSHOT_FOR_BEGINNERS: i32 = 5789;
const ECHO_BATTLE: i32 = 4412;
const ECHO_LOVE: i32 = 4413;
const ECHO_SOLITUDE: i32 = 4414;
const ECHO_FEAST: i32 = 4415;
const ECHO_CELEBRATION: i32 = 4416;
const LESSER_HEALING_POTION: i32 = 1060;
// Monster
const BARANKAS_MESSENGER: i32 = 27041;

/// `PlayerVariables.NEWBIE_SHOTS_RECEIVED`.
const NEWBIE_SHOTS_RECEIVED: &str = "NEWBIE_SHOTS_RECEIVED";
/// `Race.ORC`.
const ORC: i32 = 3;

pub struct Q00107MercilessPunishment;

impl QuestScript for Q00107MercilessPunishment {
    fn id(&self) -> i32 {
        107
    }

    fn name(&self) -> &'static str {
        "Q00107_MercilessPunishment"
    }

    fn description(&self) -> &'static str {
        "Merciless Punishment"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00107_MercilessPunishment"
    }

    fn start_npcs(&self) -> &[i32] {
        &[HATOS]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[HATOS, PARUGON]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[BARANKAS_MESSENGER]
    }

    fn quest_items(&self) -> &[i32] {
        &[
            HATOS_ORDER_1,
            HATOS_ORDER_2,
            HATOS_ORDER_3,
            LETTER_TO_HUMAN,
            LETTER_TO_DARKELF,
            LETTER_TO_ELF,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        match event {
            "30568-03.htm" => {
                if ctx.is_created() && ctx.player_race() == ORC && ctx.player_level() >= 12 {
                    ctx.start_quest();
                    ctx.give_items(HATOS_ORDER_1, 1);
                }
            }
            "30568-06.htm" => {
                if ctx.is_started() {
                    ctx.exit_quest(true, true);
                }
            }
            "30568-07.htm" => {
                if ctx.is_cond(3) && ctx.has_quest_items(&[HATOS_ORDER_1]) {
                    ctx.set_cond(4, true);
                    ctx.take_items(HATOS_ORDER_1, -1);
                    ctx.give_items(HATOS_ORDER_2, 1);
                }
            }
            "30568-09.htm" => {
                if ctx.is_cond(5) && ctx.has_quest_items(&[HATOS_ORDER_2]) {
                    ctx.set_cond(6, true);
                    ctx.take_items(HATOS_ORDER_2, -1);
                    ctx.give_items(HATOS_ORDER_3, 1);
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
                htmltext = if ctx.player_race() != ORC {
                    "30568-00.htm"
                } else if ctx.player_level() < 12 {
                    "30568-01.htm"
                } else {
                    "30568-02.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    HATOS => {
                        if cond == 1 || cond == 2 {
                            htmltext = "30568-04.htm".into();
                        } else if cond == 3 {
                            htmltext = "30568-05.htm".into();
                        } else if cond == 4 || cond == 6 {
                            htmltext = "30568-09.htm".into();
                        } else if cond == 5 {
                            htmltext = "30568-08.htm".into();
                        } else if cond == 7 {
                            htmltext = "30568-10.htm".into();
                            ctx.take_items(HATOS_ORDER_3, -1);
                            ctx.take_items(LETTER_TO_DARKELF, -1);
                            ctx.take_items(LETTER_TO_HUMAN, -1);
                            ctx.take_items(LETTER_TO_ELF, -1);
                            ctx.give_items(BUTCHER_SWORD, 1);
                            ctx.give_items(LESSER_HEALING_POTION, 100);

                            // Give newbie reward if player is eligible
                            if ctx.is_newbie() {
                                let mut new_player_rewards_received =
                                    ctx.player_var_int(NEWBIE_SHOTS_RECEIVED, 0);
                                if new_player_rewards_received < 2 {
                                    ctx.tutorial_show_question_mark(26);
                                    ctx.play_tutorial_voice("tutorial_voice_026");
                                    ctx.give_items(SOULSHOT_FOR_BEGINNERS, 7000);
                                    new_player_rewards_received += 1;
                                    ctx.set_player_var_int(
                                        NEWBIE_SHOTS_RECEIVED,
                                        new_player_rewards_received,
                                    );
                                }
                            }

                            ctx.give_items(ECHO_BATTLE, 10);
                            ctx.give_items(ECHO_LOVE, 10);
                            ctx.give_items(ECHO_SOLITUDE, 10);
                            ctx.give_items(ECHO_FEAST, 10);
                            ctx.give_items(ECHO_CELEBRATION, 10);
                            let player = ctx.player;
                            ctx.broadcast_social_action(player, 3);
                            ctx.exit_quest(false, true);
                        }
                    }
                    PARUGON => {
                        htmltext = "30580-01.htm".into();
                        if cond == 1 {
                            ctx.set_cond(2, true);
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
        if !ctx.has_qs() || !ctx.is_started() {
            return;
        }

        let cond = ctx.cond();
        if cond == 2 {
            ctx.set_cond(3, true);
            ctx.give_items(LETTER_TO_HUMAN, 1);
        } else if cond == 4 {
            ctx.set_cond(5, true);
            ctx.give_items(LETTER_TO_DARKELF, 1);
        } else if cond == 6 {
            ctx.set_cond(7, true);
            ctx.give_items(LETTER_TO_ELF, 1);
        }
    }
}
