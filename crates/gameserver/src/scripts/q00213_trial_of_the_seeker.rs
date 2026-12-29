//! Trial of the Seeker (213) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00213_TrialOfTheSeeker/Q00213_TrialOfTheSeeker.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;
use crate::scripts::second_class_quest::{give_diamonds_of_level_35, killer_is_in_range};

// NPCs
const TERRY: i32 = 30064;
const DUFNER: i32 = 30106;
const BRUNON: i32 = 30526;
const VIKTOR: i32 = 30684;
const MARINA: i32 = 30715;
// Monsters
const NEER_GHOUL_BERSERKER: i32 = 20198;
const ANT_CAPTAIN: i32 = 20080;
const OL_MAHUM_CAPTAIN: i32 = 20211;
const TURAK_BUGBEAR_WARRIOR: i32 = 20249;
const TUREK_ORC_WARLORD: i32 = 20495;
const MEDUSA: i32 = 20158;
const ANT_WARRIOR_CAPTAIN: i32 = 20088;
const MARSH_STAKATO_DRONE: i32 = 20234;
const BREKA_ORC_OVERLORD: i32 = 20270;
const LETO_LIZARDMAN_WARRIOR: i32 = 20580;
// Items
const DUFNER_LETTER: i32 = 2647;
const TERRY_ORDER_1: i32 = 2648;
const TERRY_ORDER_2: i32 = 2649;
const TERRY_LETTER: i32 = 2650;
const VIKTOR_LETTER: i32 = 2651;
const HAWKEYE_LETTER: i32 = 2652;
const MYSTERIOUS_RUNESTONE: i32 = 2653;
const OL_MAHUM_RUNESTONE: i32 = 2654;
const TUREK_RUNESTONE: i32 = 2655;
const ANT_RUNESTONE: i32 = 2656;
const TURAK_BUGBEAR_RUNESTONE: i32 = 2657;
const TERRY_BOX: i32 = 2658;
const VIKTOR_REQUEST: i32 = 2659;
const MEDUSA_SCALES: i32 = 2660;
const SHILEN_RUNESTONE: i32 = 2661;
const ANALYSIS_REQUEST: i32 = 2662;
const MARINA_LETTER: i32 = 2663;
const EXPERIMENT_TOOLS: i32 = 2664;
const ANALYSIS_RESULT: i32 = 2665;
const TERRY_ORDER_3: i32 = 2666;
const LIST_OF_HOST: i32 = 2667;
const ABYSS_RUNESTONE_1: i32 = 2668;
const ABYSS_RUNESTONE_2: i32 = 2669;
const ABYSS_RUNESTONE_3: i32 = 2670;
const ABYSS_RUNESTONE_4: i32 = 2671;
const TERRY_REPORT: i32 = 2672;
// Rewards
const MARK_OF_SEEKER: i32 = 2673;
// `PlayerClass` ordinals.
const ROGUE: i32 = 7;
const ELVEN_SCOUT: i32 = 22;
const ASSASSIN: i32 = 35;

pub struct Q00213TrialOfTheSeeker;

/// The runestone kills: when `cond_ok`, `item` is not held yet and
/// `getRandom(100) < 25`, give it; with every `others` held too → `cond`
/// (with sound), else ITEMGET.
fn runestone(ctx: &mut QuestCtx, cond_ok: bool, item: i32, others: &[i32], cond: i32) {
    if cond_ok && !ctx.has_quest_items(&[item]) && ctx.roll(100) < 25 {
        ctx.give_items(item, 1);
        if ctx.has_quest_items(others) {
            ctx.set_cond(cond, true);
        } else {
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}

impl QuestScript for Q00213TrialOfTheSeeker {
    fn id(&self) -> i32 {
        213
    }
    fn name(&self) -> &'static str {
        "Q00213_TrialOfTheSeeker"
    }
    fn description(&self) -> &'static str {
        "Trial of the Seeker"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00213_TrialOfTheSeeker"
    }
    fn start_npcs(&self) -> &[i32] {
        &[DUFNER]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[TERRY, DUFNER, BRUNON, VIKTOR, MARINA]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[
            NEER_GHOUL_BERSERKER,
            ANT_CAPTAIN,
            OL_MAHUM_CAPTAIN,
            TURAK_BUGBEAR_WARRIOR,
            TUREK_ORC_WARLORD,
            ANT_WARRIOR_CAPTAIN,
            MARSH_STAKATO_DRONE,
            BREKA_ORC_OVERLORD,
            LETO_LIZARDMAN_WARRIOR,
            MEDUSA,
        ]
    }
    fn quest_items(&self) -> &[i32] {
        &[
            DUFNER_LETTER,
            TERRY_ORDER_1,
            TERRY_ORDER_2,
            TERRY_LETTER,
            VIKTOR_LETTER,
            HAWKEYE_LETTER,
            MYSTERIOUS_RUNESTONE,
            OL_MAHUM_RUNESTONE,
            TUREK_RUNESTONE,
            ANT_RUNESTONE,
            TURAK_BUGBEAR_RUNESTONE,
            TERRY_BOX,
            VIKTOR_REQUEST,
            MEDUSA_SCALES,
            SHILEN_RUNESTONE,
            ANALYSIS_REQUEST,
            MARINA_LETTER,
            EXPERIMENT_TOOLS,
            ANALYSIS_RESULT,
            TERRY_ORDER_3,
            LIST_OF_HOST,
            ABYSS_RUNESTONE_1,
            ABYSS_RUNESTONE_2,
            ABYSS_RUNESTONE_3,
            ABYSS_RUNESTONE_4,
            TERRY_REPORT,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "30106-05.htm" => {
                if ctx.is_created() && ctx.player_level() >= 35 {
                    ctx.start_quest();
                    if give_diamonds_of_level_35(ctx) {
                        htmltext = "30106-05a.htm".into();
                    }
                    ctx.give_items(DUFNER_LETTER, 1);
                }
            }
            "30064-03.htm" => {
                if ctx.is_cond(1) && ctx.has_quest_items(&[DUFNER_LETTER]) {
                    ctx.set_cond(2, true);
                    ctx.take_items(DUFNER_LETTER, -1);
                    ctx.give_items(TERRY_ORDER_1, 1);
                }
            }
            "30064-06.htm" => {
                if ctx.is_cond(3) && ctx.has_quest_items(&[MYSTERIOUS_RUNESTONE, TERRY_ORDER_1]) {
                    ctx.set_cond(4, true);
                    ctx.take_items(MYSTERIOUS_RUNESTONE, -1);
                    ctx.take_items(TERRY_ORDER_1, -1);
                    ctx.give_items(TERRY_ORDER_2, 1);
                }
            }
            "30064-10.htm" => {
                if ctx.is_cond(5)
                    && ctx.has_quest_items(&[
                        ANT_RUNESTONE,
                        OL_MAHUM_RUNESTONE,
                        TURAK_BUGBEAR_RUNESTONE,
                        TUREK_RUNESTONE,
                        TERRY_ORDER_2,
                    ])
                {
                    ctx.set_cond(6, true);
                    ctx.take_items(ANT_RUNESTONE, -1);
                    ctx.take_items(OL_MAHUM_RUNESTONE, -1);
                    ctx.take_items(TURAK_BUGBEAR_RUNESTONE, -1);
                    ctx.take_items(TUREK_RUNESTONE, -1);
                    ctx.take_items(TERRY_ORDER_2, -1);
                    ctx.give_items(TERRY_BOX, 1);
                    ctx.give_items(TERRY_LETTER, 1);
                }
            }
            "30064-18.htm" => {
                if ctx.is_cond(14) && ctx.has_quest_items(&[ANALYSIS_RESULT]) {
                    if ctx.player_level() < 36 {
                        htmltext = "30064-17.htm".into();
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                        ctx.take_items(ANALYSIS_RESULT, -1);
                        ctx.give_items(TERRY_ORDER_3, 1);
                    } else {
                        ctx.set_cond(16, true);
                        ctx.take_items(ANALYSIS_RESULT, -1);
                        ctx.give_items(LIST_OF_HOST, 1);
                    }
                }
            }
            "30684-05.htm" => {
                if ctx.is_cond(6) && ctx.has_quest_items(&[TERRY_LETTER]) {
                    ctx.set_cond(7, true);
                    ctx.take_items(TERRY_LETTER, -1);
                    ctx.give_items(VIKTOR_LETTER, 1);
                }
            }
            "30684-11.htm" => {
                // Reached at step 6 by naming Hawkeye right away, or at step 8 after asking him, Terry's box is held on both paths.
                if (ctx.is_cond(6) || ctx.is_cond(8)) && ctx.has_quest_items(&[TERRY_BOX]) {
                    ctx.set_cond(9, true);
                    ctx.take_items(TERRY_LETTER, -1);
                    ctx.take_items(TERRY_BOX, -1);
                    ctx.take_items(HAWKEYE_LETTER, -1);
                    ctx.take_items(VIKTOR_LETTER, -1);
                    ctx.give_items(VIKTOR_REQUEST, 1);
                }
            }
            "30684-15.htm" => {
                if ctx.is_cond(10)
                    && ctx.has_quest_items(&[VIKTOR_REQUEST])
                    && ctx.quest_items_count(MEDUSA_SCALES) >= 10
                {
                    ctx.set_cond(11, true);
                    ctx.take_items(VIKTOR_REQUEST, -1);
                    ctx.take_items(MEDUSA_SCALES, 10);
                    ctx.give_items(ANALYSIS_REQUEST, 1);
                    ctx.give_items(SHILEN_RUNESTONE, 1);
                }
            }
            "30715-02.htm" => {
                if ctx.is_cond(11) && ctx.has_quest_items(&[SHILEN_RUNESTONE, ANALYSIS_REQUEST]) {
                    ctx.set_cond(12, true);
                    ctx.take_items(SHILEN_RUNESTONE, -1);
                    ctx.take_items(ANALYSIS_REQUEST, -1);
                    ctx.give_items(MARINA_LETTER, 1);
                }
            }
            "30715-05.htm" => {
                if ctx.is_cond(13) && ctx.has_quest_items(&[EXPERIMENT_TOOLS]) {
                    ctx.set_cond(14, true);
                    ctx.take_items(EXPERIMENT_TOOLS, -1);
                    ctx.give_items(ANALYSIS_RESULT, 1);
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
                let class = ctx.player_class_id();
                htmltext = if class == ROGUE || class == ELVEN_SCOUT || class == ASSASSIN {
                    if ctx.player_level() < 35 {
                        "30106-02.htm"
                    } else {
                        "30106-03.htm"
                    }
                } else {
                    "30106-00.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    DUFNER => {
                        if cond == 1 {
                            htmltext = "30106-06.htm".into();
                        } else if cond > 1 {
                            if !ctx.has_quest_items(&[TERRY_REPORT]) {
                                htmltext = "30106-07.htm".into();
                            } else {
                                htmltext = "30106-08.htm".into();
                                ctx.take_items(TERRY_REPORT, -1);
                                ctx.give_items(MARK_OF_SEEKER, 1);
                                ctx.add_exp_and_sp(72126, 11000);
                                let player = ctx.player;
                                ctx.broadcast_social_action(player, 3);
                                ctx.exit_quest(false, true);
                            }
                        }
                    }
                    TERRY => {
                        if cond == 1 {
                            htmltext = "30064-01.htm".into();
                        } else if cond == 2 {
                            htmltext = "30064-04.htm".into();
                        } else if cond == 3 {
                            htmltext = "30064-05.htm".into();
                        } else if cond == 4 {
                            htmltext = "30064-08.htm".into();
                        } else if cond == 5 {
                            htmltext = "30064-09.htm".into();
                        } else if cond == 6 {
                            htmltext = "30064-11.htm".into();
                        } else if cond == 7 {
                            htmltext = "30064-12.htm".into();
                            ctx.set_cond(8, true);
                            ctx.take_items(VIKTOR_LETTER, -1);
                            ctx.give_items(HAWKEYE_LETTER, 1);
                        } else if cond == 8 {
                            htmltext = "30064-13.htm".into();
                        } else if cond > 8 && cond < 14 {
                            htmltext = "30064-14.htm".into();
                        } else if cond == 14 {
                            if !ctx.has_quest_items(&[TERRY_ORDER_3]) {
                                htmltext = "30064-15.htm".into();
                            } else if ctx.player_level() < 36 {
                                htmltext = "30064-20.htm".into();
                            } else {
                                htmltext = "30064-21.htm".into();
                                ctx.set_cond(15, true);
                                ctx.take_items(TERRY_ORDER_3, -1);
                                ctx.give_items(LIST_OF_HOST, 1);
                            }
                        } else if cond == 15 || cond == 16 {
                            htmltext = "30064-22.htm".into();
                        } else if cond == 17 {
                            if !ctx.has_quest_items(&[TERRY_REPORT]) {
                                htmltext = "30064-23.htm".into();
                                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
                                ctx.take_items(LIST_OF_HOST, -1);
                                ctx.take_items(ABYSS_RUNESTONE_1, 1);
                                ctx.take_items(ABYSS_RUNESTONE_2, 1);
                                ctx.take_items(ABYSS_RUNESTONE_3, 1);
                                ctx.take_items(ABYSS_RUNESTONE_4, 1);
                                ctx.give_items(TERRY_REPORT, 1);
                            } else {
                                htmltext = "30064-24.htm".into();
                            }
                        }
                    }
                    VIKTOR => {
                        if cond == 6 {
                            htmltext = "30684-01.htm".into();
                        } else if cond == 7 {
                            htmltext = "30684-05.htm".into();
                        } else if cond == 8 {
                            htmltext = "30684-12.htm".into();
                        } else if cond == 9 {
                            htmltext = "30684-13.htm".into();
                        } else if cond == 10 {
                            htmltext = "30684-14.htm".into();
                        } else if cond == 11 {
                            htmltext = "30684-16.htm".into();
                        } else if cond > 11 {
                            htmltext = "30684-17.htm".into();
                        }
                    }
                    MARINA => {
                        if cond == 11 {
                            htmltext = "30715-01.htm".into();
                        } else if cond == 12 {
                            htmltext = "30715-03.htm".into();
                        } else if cond == 13 {
                            htmltext = "30715-04.htm".into();
                        } else if ctx.has_quest_items(&[ANALYSIS_RESULT]) {
                            htmltext = "30715-06.htm".into();
                        }
                    }
                    BRUNON => {
                        if cond == 12 {
                            htmltext = "30526-01.htm".into();
                            ctx.set_cond(13, true);
                            ctx.take_items(MARINA_LETTER, -1);
                            ctx.give_items(EXPERIMENT_TOOLS, 1);
                        } else if cond == 13 {
                            htmltext = "30526-02.htm".into();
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
        if !ctx.has_qs() || !ctx.is_started() || !killer_is_in_range(ctx) {
            return;
        }
        let c4 = ctx.is_cond(4);
        let c15 = ctx.is_cond(15) || ctx.is_cond(16);
        match ctx.npc_id {
            NEER_GHOUL_BERSERKER => {
                if ctx.is_cond(2) && ctx.roll(100) < 10 {
                    ctx.give_items(MYSTERIOUS_RUNESTONE, 1);
                    ctx.set_cond(3, true);
                }
            }
            ANT_CAPTAIN => runestone(
                ctx,
                c4,
                ANT_RUNESTONE,
                &[OL_MAHUM_RUNESTONE, TURAK_BUGBEAR_RUNESTONE, TUREK_RUNESTONE],
                5,
            ),
            OL_MAHUM_CAPTAIN => runestone(
                ctx,
                c4,
                OL_MAHUM_RUNESTONE,
                &[ANT_RUNESTONE, TURAK_BUGBEAR_RUNESTONE, TUREK_RUNESTONE],
                5,
            ),
            TURAK_BUGBEAR_WARRIOR => runestone(
                ctx,
                c4,
                TURAK_BUGBEAR_RUNESTONE,
                &[ANT_RUNESTONE, OL_MAHUM_RUNESTONE, TUREK_RUNESTONE],
                5,
            ),
            TUREK_ORC_WARLORD => runestone(
                ctx,
                c4,
                TUREK_RUNESTONE,
                &[ANT_RUNESTONE, OL_MAHUM_RUNESTONE, TURAK_BUGBEAR_RUNESTONE],
                5,
            ),
            MEDUSA => {
                if ctx.is_cond(9) && ctx.roll(100) < 30 {
                    ctx.give_items(MEDUSA_SCALES, 1);
                    if ctx.quest_items_count(MEDUSA_SCALES) >= 10 {
                        ctx.set_cond(10, true);
                    } else {
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    }
                }
            }
            MARSH_STAKATO_DRONE => runestone(
                ctx,
                c15,
                ABYSS_RUNESTONE_1,
                &[ABYSS_RUNESTONE_2, ABYSS_RUNESTONE_3, ABYSS_RUNESTONE_4],
                17,
            ),
            BREKA_ORC_OVERLORD => runestone(
                ctx,
                c15,
                ABYSS_RUNESTONE_2,
                &[ABYSS_RUNESTONE_1, ABYSS_RUNESTONE_3, ABYSS_RUNESTONE_4],
                17,
            ),
            ANT_WARRIOR_CAPTAIN => runestone(
                ctx,
                c15,
                ABYSS_RUNESTONE_3,
                &[ABYSS_RUNESTONE_1, ABYSS_RUNESTONE_2, ABYSS_RUNESTONE_4],
                17,
            ),
            LETO_LIZARDMAN_WARRIOR => runestone(
                ctx,
                c15,
                ABYSS_RUNESTONE_4,
                &[ABYSS_RUNESTONE_1, ABYSS_RUNESTONE_2, ABYSS_RUNESTONE_3],
                17,
            ),
            _ => {}
        }
    }
}
