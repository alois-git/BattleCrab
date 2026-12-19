//! Sea of Spores Fever (102) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00102_SeaOfSporesFever/Q00102_SeaOfSporesFever.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const ALBERIUS: i32 = 30284;
const COBENDELL: i32 = 30156;
const BERROS: i32 = 30217;
const VELTRESS: i32 = 30219;
const RAYEN: i32 = 30221;
const GARTRANDELL: i32 = 30285;
// Items
const ALBERIUS_LETTER: i32 = 964;
const EVERGREEN_AMULET: i32 = 965;
const DRYAD_TEARS: i32 = 966;
const ALBERIUS_LIST: i32 = 746;
const COBENDELL_MEDICINE_1: i32 = 1130;
const COBENDELL_MEDICINE_2: i32 = 1131;
const COBENDELL_MEDICINE_3: i32 = 1132;
const COBENDELL_MEDICINE_4: i32 = 1133;
const COBENDELL_MEDICINE_5: i32 = 1134;
// Rewards
const SPIRITSHOT_NO_GRADE: i32 = 2509;
const SOULSHOT_NO_GRADE: i32 = 1835;
const SWORD_OF_SENTINEL: i32 = 743;
const STAFF_OF_SENTINEL: i32 = 744;
const LESSER_HEALING_POT: i32 = 1060;
const ECHO_BATTLE: i32 = 4412;
const ECHO_LOVE: i32 = 4413;
const ECHO_SOLITUDE: i32 = 4414;
const ECHO_FEAST: i32 = 4415;
const ECHO_CELEBRATION: i32 = 4416;
// Newbie Rewards
const SPIRITSHOT_FOR_BEGINNERS: i32 = 5790;
const SOULSHOT_FOR_BEGINNERS: i32 = 5789;

/// `PlayerVariables.NEWBIE_SHOTS_RECEIVED`.
const NEWBIE_SHOTS_RECEIVED: &str = "NEWBIE_SHOTS_RECEIVED";
/// `Race.ELF`.
const ELF: i32 = 1;

pub struct Q00102SeaOfSporesFever;

impl Q00102SeaOfSporesFever {
    /// Java `checkItem(st, itemId)`.
    fn check_item(ctx: &mut QuestCtx, item_id: i32) {
        if ctx.has_quest_items(&[item_id]) {
            ctx.take_items(item_id, 1);
            let medicines_left = ctx.get_int("medicines") - 1;
            if medicines_left == 0 {
                ctx.set_cond(6, true);
            } else {
                ctx.set_var("medicines", medicines_left.to_string());
            }
        }
    }
}

impl QuestScript for Q00102SeaOfSporesFever {
    fn id(&self) -> i32 {
        102
    }

    fn name(&self) -> &'static str {
        "Q00102_SeaOfSporesFever"
    }

    fn description(&self) -> &'static str {
        "Sea of Spores Fever"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00102_SeaOfSporesFever"
    }

    fn start_npcs(&self) -> &[i32] {
        &[ALBERIUS]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[ALBERIUS, COBENDELL, BERROS, RAYEN, GARTRANDELL, VELTRESS]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[20013, 20019]
    }

    fn quest_items(&self) -> &[i32] {
        &[
            ALBERIUS_LETTER,
            EVERGREEN_AMULET,
            DRYAD_TEARS,
            COBENDELL_MEDICINE_1,
            COBENDELL_MEDICINE_2,
            COBENDELL_MEDICINE_3,
            COBENDELL_MEDICINE_4,
            COBENDELL_MEDICINE_5,
            ALBERIUS_LIST,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        if event == "30284-02.htm"
            && ctx.is_created()
            && ctx.player_race() == ELF
            && ctx.player_level() >= 12
        {
            ctx.start_quest();
            ctx.give_items(ALBERIUS_LETTER, 1);
        }

        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();

        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_race() != ELF {
                    "30284-00.htm"
                } else if ctx.player_level() < 12 {
                    "30284-08.htm"
                } else {
                    "30284-07.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    ALBERIUS => {
                        if cond == 1 {
                            htmltext = "30284-03.htm".into();
                        } else if cond == 2 || cond == 3 {
                            htmltext = "30284-09.htm".into();
                        } else if cond == 4 {
                            htmltext = "30284-04.htm".into();
                            ctx.set_cond(5, true);
                            ctx.set_var("medicines", "4");
                            ctx.take_items(COBENDELL_MEDICINE_1, -1);
                            ctx.give_items(ALBERIUS_LIST, 1);
                        } else if cond == 5 {
                            htmltext = "30284-05.htm".into();
                        } else if cond == 6 {
                            htmltext = "30284-06.htm".into();
                            ctx.take_items(ALBERIUS_LIST, -1);
                            if ctx.is_mage_class() {
                                ctx.give_items(STAFF_OF_SENTINEL, 1);
                                ctx.reward_items(SPIRITSHOT_NO_GRADE, 500);
                            } else {
                                ctx.give_items(SWORD_OF_SENTINEL, 1);
                                ctx.reward_items(SOULSHOT_NO_GRADE, 1000);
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

                            ctx.give_items(LESSER_HEALING_POT, 100);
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
                    COBENDELL => {
                        if cond == 1 {
                            htmltext = "30156-03.htm".into();
                            ctx.set_cond(2, true);
                            ctx.take_items(ALBERIUS_LETTER, -1);
                            ctx.give_items(EVERGREEN_AMULET, 1);
                        } else if cond == 2 {
                            htmltext = "30156-04.htm".into();
                        } else if cond == 5 {
                            htmltext = "30156-07.htm".into();
                        } else if cond == 3 {
                            htmltext = "30156-05.htm".into();
                            ctx.set_cond(4, true);
                            ctx.take_items(DRYAD_TEARS, -1);
                            ctx.take_items(EVERGREEN_AMULET, -1);
                            ctx.give_items(COBENDELL_MEDICINE_1, 1);
                            ctx.give_items(COBENDELL_MEDICINE_2, 1);
                            ctx.give_items(COBENDELL_MEDICINE_3, 1);
                            ctx.give_items(COBENDELL_MEDICINE_4, 1);
                            ctx.give_items(COBENDELL_MEDICINE_5, 1);
                        } else if cond == 4 {
                            htmltext = "30156-06.htm".into();
                        }
                    }
                    BERROS => {
                        if cond == 5 {
                            htmltext = "30217-01.htm".into();
                            Self::check_item(ctx, COBENDELL_MEDICINE_2);
                        }
                    }
                    VELTRESS => {
                        if cond == 5 {
                            htmltext = "30219-01.htm".into();
                            Self::check_item(ctx, COBENDELL_MEDICINE_3);
                        }
                    }
                    RAYEN => {
                        if cond == 5 {
                            htmltext = "30221-01.htm".into();
                            Self::check_item(ctx, COBENDELL_MEDICINE_4);
                        }
                    }
                    GARTRANDELL => {
                        if cond == 5 {
                            htmltext = "30285-01.htm".into();
                            Self::check_item(ctx, COBENDELL_MEDICINE_5);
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
        if ctx.has_qs() && ctx.is_cond(2) && ctx.roll(10) < 3 {
            ctx.give_items(DRYAD_TEARS, 1);
            if ctx.quest_items_count(DRYAD_TEARS) < 10 {
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            } else {
                ctx.set_cond(3, true);
            }
        }
    }
}
