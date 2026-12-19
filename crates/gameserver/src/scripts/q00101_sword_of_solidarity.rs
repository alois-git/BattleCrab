//! Sword of Solidarity (101) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00101_SwordOfSolidarity/Q00101_SwordOfSolidarity.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const ROIEN: i32 = 30008;
const ALTRAN: i32 = 30283;

// Items
const BROKEN_SWORD_HANDLE: i32 = 739;
const BROKEN_BLADE_BOTTOM: i32 = 740;
const BROKEN_BLADE_TOP: i32 = 741;
const ROIENS_LETTER: i32 = 796;
const DIR_TO_RUINS: i32 = 937;
const ALTRANS_NOTE: i32 = 742;
const SWORD_OF_SOLIDARITY: i32 = 738;
const SPIRITSHOT_FOR_BEGINNERS: i32 = 5790;
const SOULSHOT_FOR_BEGINNERS: i32 = 5789;
const LESSER_HEALING_POT: i32 = 1060;
const ECHO_BATTLE: i32 = 4412;
const ECHO_LOVE: i32 = 4413;
const ECHO_SOLITUDE: i32 = 4414;
const ECHO_FEAST: i32 = 4415;
const ECHO_CELEBRATION: i32 = 4416;

/// `PlayerVariables.NEWBIE_SHOTS_RECEIVED`.
const NEWBIE_SHOTS_RECEIVED: &str = "NEWBIE_SHOTS_RECEIVED";
/// `Race.HUMAN`.
const HUMAN: i32 = 0;

pub struct Q00101SwordOfSolidarity;

impl QuestScript for Q00101SwordOfSolidarity {
    fn id(&self) -> i32 {
        101
    }

    fn name(&self) -> &'static str {
        "Q00101_SwordOfSolidarity"
    }

    fn description(&self) -> &'static str {
        "Sword of Solidarity"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00101_SwordOfSolidarity"
    }

    fn start_npcs(&self) -> &[i32] {
        &[ROIEN]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[ROIEN, ALTRAN]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[20361, 20362]
    }

    fn quest_items(&self) -> &[i32] {
        &[BROKEN_SWORD_HANDLE, BROKEN_BLADE_BOTTOM, BROKEN_BLADE_TOP]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        match event {
            "30008-03.htm" => {
                if ctx.is_created() && ctx.player_race() == HUMAN && ctx.player_level() >= 9 {
                    ctx.start_quest();
                    ctx.give_items(ROIENS_LETTER, 1);
                }
            }
            "30283-02.htm" => {
                if ctx.is_cond(1) && ctx.has_quest_items(&[ROIENS_LETTER]) {
                    ctx.set_cond(2, true);
                    ctx.take_items(ROIENS_LETTER, -1);
                    ctx.give_items(DIR_TO_RUINS, 1);
                }
            }
            "30283-06.htm" => {
                if ctx.is_cond(5) && ctx.has_quest_items(&[BROKEN_SWORD_HANDLE]) {
                    ctx.take_items(BROKEN_SWORD_HANDLE, -1);
                    ctx.give_items(SWORD_OF_SOLIDARITY, 1);
                    ctx.give_items(LESSER_HEALING_POT, 100);

                    // Give newbie reward if player is eligible
                    if ctx.is_newbie() {
                        let mut new_player_rewards_received =
                            ctx.player_var_int(NEWBIE_SHOTS_RECEIVED, 0);
                        if new_player_rewards_received < 2 {
                            ctx.tutorial_show_question_mark(26);
                            if ctx.is_mage_class() {
                                ctx.play_tutorial_voice("tutorial_voice_027");
                                ctx.give_items(SPIRITSHOT_FOR_BEGINNERS, 3000);
                                new_player_rewards_received += 1;
                                ctx.set_player_var_int(
                                    NEWBIE_SHOTS_RECEIVED,
                                    new_player_rewards_received,
                                );
                            } else {
                                ctx.play_tutorial_voice("tutorial_voice_026");
                                ctx.give_items(SOULSHOT_FOR_BEGINNERS, 7000);
                                new_player_rewards_received += 1;
                                ctx.set_player_var_int(
                                    NEWBIE_SHOTS_RECEIVED,
                                    new_player_rewards_received,
                                );
                            }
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
            _ => {}
        }

        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();

        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_race() != HUMAN {
                    "30008-01a.htm"
                } else if ctx.player_level() < 9 {
                    "30008-01.htm"
                } else {
                    "30008-02.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    ROIEN => {
                        if cond == 1 {
                            htmltext = "30008-04.htm".into();
                        } else if cond == 2 {
                            htmltext = "30008-03a.htm".into();
                        } else if cond == 3 {
                            htmltext = "30008-06.htm".into();
                        } else if cond == 4 {
                            htmltext = "30008-05.htm".into();
                            ctx.set_cond(5, true);
                            ctx.take_items(ALTRANS_NOTE, -1);
                            ctx.give_items(BROKEN_SWORD_HANDLE, 1);
                        } else if cond == 5 {
                            htmltext = "30008-05a.htm".into();
                        }
                    }
                    ALTRAN => {
                        if cond == 1 {
                            htmltext = "30283-01.htm".into();
                        } else if cond == 2 {
                            htmltext = "30283-03.htm".into();
                        } else if cond == 3 {
                            htmltext = "30283-04.htm".into();
                            ctx.set_cond(4, true);
                            ctx.take_items(DIR_TO_RUINS, -1);
                            ctx.take_items(BROKEN_BLADE_TOP, -1);
                            ctx.take_items(BROKEN_BLADE_BOTTOM, -1);
                            ctx.give_items(ALTRANS_NOTE, 1);
                        } else if cond == 4 {
                            htmltext = "30283-04a.htm".into();
                        } else if cond == 5 {
                            htmltext = "30283-05.htm".into();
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
        if !(ctx.has_qs() && ctx.is_cond(2) && ctx.roll(5) == 0) {
            return;
        }
        if !ctx.has_quest_items(&[BROKEN_BLADE_TOP]) {
            ctx.give_items(BROKEN_BLADE_TOP, 1);
            if ctx.has_quest_items(&[BROKEN_BLADE_BOTTOM]) {
                ctx.set_cond(3, true);
            } else {
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            }
        } else if !ctx.has_quest_items(&[BROKEN_BLADE_BOTTOM]) {
            ctx.give_items(BROKEN_BLADE_BOTTOM, 1);
            if ctx.has_quest_items(&[BROKEN_BLADE_TOP]) {
                ctx.set_cond(3, true);
            } else {
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            }
        }
    }
}
