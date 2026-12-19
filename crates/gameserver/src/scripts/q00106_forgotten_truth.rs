//! Forgotten Truth (106) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00106_ForgottenTruth/Q00106_ForgottenTruth.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const THIFIELL: i32 = 30358;
const KARTIA: i32 = 30133;
// Items
const ONYX_TALISMAN_1: i32 = 984;
const ONYX_TALISMAN_2: i32 = 985;
const ANCIENT_SCROLL: i32 = 986;
const ANCIENT_CLAY_TABLET: i32 = 987;
const KARTIA_TRANSLATION: i32 = 988;
// Rewards
const SPIRITSHOT_NO_GRADE: i32 = 2509;
const SOULSHOT_NO_GRADE: i32 = 1835;
const ELDRITCH_DAGGER: i32 = 989;
const SPIRITSHOT_FOR_BEGINNERS: i32 = 5790;
const SOULSHOT_FOR_BEGINNERS: i32 = 5789;
const ECHO_BATTLE: i32 = 4412;
const ECHO_LOVE: i32 = 4413;
const ECHO_SOLITUDE: i32 = 4414;
const ECHO_FEAST: i32 = 4415;
const ECHO_CELEBRATION: i32 = 4416;
const LESSER_HEALING_POTION: i32 = 1060;
// Monster
const TUMRAN_ORC_BRIGAND: i32 = 27070;

/// `PlayerVariables.NEWBIE_SHOTS_RECEIVED`.
const NEWBIE_SHOTS_RECEIVED: &str = "NEWBIE_SHOTS_RECEIVED";
/// `Race.DARK_ELF`.
const DARK_ELF: i32 = 2;

pub struct Q00106ForgottenTruth;

impl QuestScript for Q00106ForgottenTruth {
    fn id(&self) -> i32 {
        106
    }

    fn name(&self) -> &'static str {
        "Q00106_ForgottenTruth"
    }

    fn description(&self) -> &'static str {
        "Forgotten Truth"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00106_ForgottenTruth"
    }

    fn start_npcs(&self) -> &[i32] {
        &[THIFIELL]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[THIFIELL, KARTIA]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[TUMRAN_ORC_BRIGAND]
    }

    fn quest_items(&self) -> &[i32] {
        &[
            ONYX_TALISMAN_1,
            ONYX_TALISMAN_2,
            ANCIENT_SCROLL,
            ANCIENT_CLAY_TABLET,
            KARTIA_TRANSLATION,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        if event == "30358-05.htm"
            && ctx.is_created()
            && ctx.player_race() == DARK_ELF
            && ctx.player_level() >= 10
        {
            ctx.start_quest();
            ctx.give_items(ONYX_TALISMAN_1, 1);
        }

        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();

        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_race() != DARK_ELF {
                    "30358-00.htm"
                } else if ctx.player_level() < 10 {
                    "30358-02.htm"
                } else {
                    "30358-03.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    THIFIELL => {
                        if cond == 1 || cond == 2 || cond == 3 {
                            htmltext = "30358-06.htm".into();
                        } else if cond == 4 {
                            htmltext = "30358-07.htm".into();
                            ctx.take_items(KARTIA_TRANSLATION, -1);
                            ctx.give_items(ELDRITCH_DAGGER, 1);
                            ctx.give_items(LESSER_HEALING_POTION, 100);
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
                    KARTIA => {
                        if cond == 1 {
                            htmltext = "30133-01.htm".into();
                            ctx.set_cond(2, true);
                            ctx.take_items(ONYX_TALISMAN_1, -1);
                            ctx.give_items(ONYX_TALISMAN_2, 1);
                        } else if cond == 2 {
                            htmltext = "30133-02.htm".into();
                        } else if cond == 3 {
                            htmltext = "30133-03.htm".into();
                            ctx.set_cond(4, true);
                            ctx.take_items(ONYX_TALISMAN_2, -1);
                            ctx.take_items(ANCIENT_SCROLL, -1);
                            ctx.take_items(ANCIENT_CLAY_TABLET, -1);
                            ctx.give_items(KARTIA_TRANSLATION, 1);
                        } else if cond == 4 {
                            htmltext = "30133-04.htm".into();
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
        let player = ctx.player;
        if ctx.has_qs()
            && ctx.is_cond(2)
            && ctx.in_party_range(player, true)
            && ctx.roll(100) < 20
            && ctx.has_quest_items(&[ONYX_TALISMAN_2])
        {
            if !ctx.has_quest_items(&[ANCIENT_SCROLL]) {
                ctx.give_items(ANCIENT_SCROLL, 1);
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
            } else if !ctx.has_quest_items(&[ANCIENT_CLAY_TABLET]) {
                ctx.set_cond(3, true);
                ctx.give_items(ANCIENT_CLAY_TABLET, 1);
            }
        }
    }
}
