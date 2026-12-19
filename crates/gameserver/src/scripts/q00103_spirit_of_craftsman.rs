//! Spirit of Craftsman (103) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00103_SpiritOfCraftsman/Q00103_SpiritOfCraftsman.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const KARROD: i32 = 30307;
const CECKTINON: i32 = 30132;
const HARNE: i32 = 30144;
// Items
const KARROD_LETTER: i32 = 968;
const CECKTINON_VOUCHER_1: i32 = 969;
const CECKTINON_VOUCHER_2: i32 = 970;
const SOUL_CATCHER: i32 = 971;
const PRESERVING_OIL: i32 = 972;
const ZOMBIE_HEAD: i32 = 973;
const STEELBENDER_HEAD: i32 = 974;
const BONE_FRAGMENT: i32 = 1107;
// Rewards
const SPIRITSHOT_NO_GRADE: i32 = 2509;
const SOULSHOT_NO_GRADE: i32 = 1835;
const BLOODSABER: i32 = 975;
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
/// `Race.DARK_ELF`.
const DARK_ELF: i32 = 2;

pub struct Q00103SpiritOfCraftsman;

impl QuestScript for Q00103SpiritOfCraftsman {
    fn id(&self) -> i32 {
        103
    }

    fn name(&self) -> &'static str {
        "Q00103_SpiritOfCraftsman"
    }

    fn description(&self) -> &'static str {
        "Spirit of Craftsman"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00103_SpiritOfCraftsman"
    }

    fn start_npcs(&self) -> &[i32] {
        &[KARROD]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[KARROD, CECKTINON, HARNE]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[20015, 20020, 20455, 20517, 20518]
    }

    fn quest_items(&self) -> &[i32] {
        &[
            KARROD_LETTER,
            CECKTINON_VOUCHER_1,
            CECKTINON_VOUCHER_2,
            BONE_FRAGMENT,
            SOUL_CATCHER,
            PRESERVING_OIL,
            ZOMBIE_HEAD,
            STEELBENDER_HEAD,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        if event == "30307-05.htm"
            && ctx.is_created()
            && ctx.player_race() == DARK_ELF
            && ctx.player_level() >= 11
        {
            ctx.start_quest();
            ctx.give_items(KARROD_LETTER, 1);
        }

        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();

        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_race() != DARK_ELF {
                    "30307-00.htm"
                } else if ctx.player_level() < 11 {
                    "30307-02.htm"
                } else {
                    "30307-03.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    KARROD => {
                        if cond < 8 {
                            htmltext = "30307-06.htm".into();
                        } else if cond == 8 {
                            htmltext = "30307-07.htm".into();
                            ctx.take_items(STEELBENDER_HEAD, -1);
                            ctx.give_items(BLOODSABER, 1);
                            ctx.reward_items(LESSER_HEALING_POT, 100);
                            if ctx.is_mage_class() {
                                ctx.give_items(SPIRITSHOT_NO_GRADE, 500);
                            } else {
                                ctx.give_items(SOULSHOT_NO_GRADE, 1000);
                            }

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
                    CECKTINON => {
                        if cond == 1 {
                            htmltext = "30132-01.htm".into();
                            ctx.set_cond(2, true);
                            ctx.take_items(KARROD_LETTER, -1);
                            ctx.give_items(CECKTINON_VOUCHER_1, 1);
                        } else if cond > 1 && cond < 5 {
                            htmltext = "30132-02.htm".into();
                        } else if cond == 5 {
                            htmltext = "30132-03.htm".into();
                            ctx.set_cond(6, true);
                            ctx.take_items(SOUL_CATCHER, -1);
                            ctx.give_items(PRESERVING_OIL, 1);
                        } else if cond == 6 {
                            htmltext = "30132-04.htm".into();
                        } else if cond == 7 {
                            htmltext = "30132-05.htm".into();
                            ctx.set_cond(8, true);
                            ctx.take_items(ZOMBIE_HEAD, -1);
                            ctx.give_items(STEELBENDER_HEAD, 1);
                        } else if cond == 8 {
                            htmltext = "30132-06.htm".into();
                        }
                    }
                    HARNE => {
                        if cond == 2 {
                            htmltext = "30144-01.htm".into();
                            ctx.set_cond(3, true);
                            ctx.take_items(CECKTINON_VOUCHER_1, -1);
                            ctx.give_items(CECKTINON_VOUCHER_2, 1);
                        } else if cond == 3 {
                            htmltext = "30144-02.htm".into();
                        } else if cond == 4 {
                            htmltext = "30144-03.htm".into();
                            ctx.set_cond(5, true);
                            ctx.take_items(CECKTINON_VOUCHER_2, -1);
                            ctx.take_items(BONE_FRAGMENT, 10);
                            ctx.give_items(SOUL_CATCHER, 1);
                        } else if cond == 5 {
                            htmltext = "30144-04.htm".into();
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
        // final QuestState qs = getRandomPartyMemberState(killer, -1, 3, npc);
        let Some(member) = ctx.random_party_member_state(-1, 3) else {
            return;
        };
        // The helper picks the party member that gets the drop, so every step
        // below has to address that same player.
        ctx.retarget(member);
        match ctx.npc_id {
            20015 | 20020 => {
                if ctx.has_quest_items(&[PRESERVING_OIL]) && ctx.roll(10) < 5 {
                    ctx.give_items(ZOMBIE_HEAD, 1);
                    ctx.take_items(PRESERVING_OIL, -1);
                    ctx.set_cond(7, true);
                }
            }
            20517 | 20518 | 20455 => {
                if ctx.has_quest_items(&[CECKTINON_VOUCHER_2])
                    && ctx.give_item_randomly(BONE_FRAGMENT, 1, 10, 1.0, true)
                {
                    ctx.set_cond(4, true);
                }
            }
            _ => {}
        }
    }
}
