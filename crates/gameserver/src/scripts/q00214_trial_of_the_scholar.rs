//! Quest 214: Trial of the Scholar.
//!
//! The quest has a dead end, as in the original script. Casian's page `30612-04.htm` needs
//! condition 27, which only his page `30612-01.htm` sets. A player who already has
//! scripture chapters 1 to 3 on the first visit gets `30612-02.htm` instead and stays at
//! condition 26.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;
use crate::scripts::second_class_quest::{give_diamonds_of_level_35, killer_is_in_range};

// NPCs
const SYLVAIN: i32 = 30070;
const LUCAS: i32 = 30071;
const VALKON: i32 = 30103;
const DIETER: i32 = 30111;
const JUREK: i32 = 30115;
const EDROC: i32 = 30230;
const RAUT: i32 = 30316;
const POITAN: i32 = 30458;
const MIRIEN: i32 = 30461;
const MARIA: i32 = 30608;
const CRETA: i32 = 30609;
const CRONOS: i32 = 30610;
const TRIFF: i32 = 30611;
const CASIAN: i32 = 30612;
// Monsters
const MONSTER_EYE_DESTROYER: i32 = 20068;
const MEDUSA: i32 = 20158;
const GHOUL: i32 = 20201;
const SHACKLE_1: i32 = 20235;
const SHACKLE_2: i32 = 20279;
const BREKA_ORC_SHAMAN: i32 = 20269;
const FETTERED_SOUL: i32 = 20552;
const GRANDIS: i32 = 20554;
const ENCHANTED_GARGOYLE: i32 = 20567;
const LETO_LIZARDMAN_WARRIOR: i32 = 20580;
// Items
const MIRIEN_SIGIL_1: i32 = 2675;
const MIRIEN_SIGIL_2: i32 = 2676;
const MIRIEN_SIGIL_3: i32 = 2677;
const MIRIEN_INSTRUCTION: i32 = 2678;
const MARIA_LETTER_1: i32 = 2679;
const MARIA_LETTER_2: i32 = 2680;
const LUCAS_LETTER: i32 = 2681;
const LUCILLA_HANDBAG: i32 = 2682;
const CRETA_LETTER_1: i32 = 2683;
const CRETA_PAINTING_1: i32 = 2684;
const CRETA_PAINTING_2: i32 = 2685;
const CRETA_PAINTING_3: i32 = 2686;
const BROWN_SCROLL_SCRAP: i32 = 2687;
const CRYSTAL_OF_PURITY_1: i32 = 2688;
const HIGH_PRIEST_SIGIL: i32 = 2689;
const GRAND_MAGISTER_SIGIL: i32 = 2690;
const CRONOS_SIGIL: i32 = 2691;
const SYLVAIN_LETTER: i32 = 2692;
const SYMBOL_OF_SYLVAIN: i32 = 2693;
const JUREK_LIST: i32 = 2694;
const MONSTER_EYE_DESTROYER_SKIN: i32 = 2695;
const SHAMAN_NECKLACE: i32 = 2696;
const SHACKLE_SCALP: i32 = 2697;
const SYMBOL_OF_JUREK: i32 = 2698;
const CRONOS_LETTER: i32 = 2699;
const DIETER_KEY: i32 = 2700;
const CRETA_LETTER_2: i32 = 2701;
const DIETER_LETTER: i32 = 2702;
const DIETER_DIARY: i32 = 2703;
const RAUT_LETTER_ENVELOPE: i32 = 2704;
const TRIFF_RING: i32 = 2705;
const SCRIPTURE_CHAPTER_1: i32 = 2706;
const SCRIPTURE_CHAPTER_2: i32 = 2707;
const SCRIPTURE_CHAPTER_3: i32 = 2708;
const SCRIPTURE_CHAPTER_4: i32 = 2709;
const VALKON_REQUEST: i32 = 2710;
const POITAN_NOTES: i32 = 2711;
const STRONG_LIQUOR: i32 = 2713;
const CRYSTAL_OF_PURITY_2: i32 = 2714;
const CASIAN_LIST: i32 = 2715;
const GHOUL_SKIN: i32 = 2716;
const MEDUSA_BLOOD: i32 = 2717;
const FETTERED_SOUL_ICHOR: i32 = 2718;
const ENCHANTED_GARGOYLE_NAIL: i32 = 2719;
const SYMBOL_OF_CRONOS: i32 = 2720;
// Rewards
const MARK_OF_SCHOLAR: i32 = 2674;
// `PlayerClass` ordinals.
const WIZARD: i32 = 11;
const ELVEN_WIZARD: i32 = 26;
const DARK_WIZARD: i32 = 39;

pub struct Q00214TrialOfTheScholar;

/// Gives one `item` while the player has fewer than `limit`. When the player has everything
/// in `full`, the quest goes to `cond`.
fn collect(ctx: &mut QuestCtx, item: i32, limit: i64, full: &[(i32, i64)], cond: i32) {
    if ctx.quest_items_count(item) < limit {
        ctx.give_items(item, 1);
        if full.iter().all(|&(id, n)| ctx.quest_items_count(id) >= n) {
            ctx.set_cond(cond, true);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
        } else {
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}

impl QuestScript for Q00214TrialOfTheScholar {
    fn id(&self) -> i32 {
        214
    }
    fn name(&self) -> &'static str {
        "Q00214_TrialOfTheScholar"
    }
    fn description(&self) -> &'static str {
        "Trial of the Scholar"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00214_TrialOfTheScholar"
    }
    fn start_npcs(&self) -> &[i32] {
        &[MIRIEN]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[
            MIRIEN, SYLVAIN, LUCAS, VALKON, DIETER, JUREK, EDROC, RAUT, POITAN, MARIA, CRETA,
            CRONOS, TRIFF, CASIAN,
        ]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[
            MONSTER_EYE_DESTROYER,
            MEDUSA,
            GHOUL,
            SHACKLE_1,
            SHACKLE_2,
            BREKA_ORC_SHAMAN,
            FETTERED_SOUL,
            GRANDIS,
            ENCHANTED_GARGOYLE,
            LETO_LIZARDMAN_WARRIOR,
        ]
    }
    fn quest_items(&self) -> &[i32] {
        &[
            MIRIEN_SIGIL_1,
            MIRIEN_SIGIL_2,
            MIRIEN_SIGIL_3,
            MIRIEN_INSTRUCTION,
            MARIA_LETTER_1,
            MARIA_LETTER_2,
            LUCAS_LETTER,
            LUCILLA_HANDBAG,
            CRETA_LETTER_1,
            CRETA_PAINTING_1,
            CRETA_PAINTING_2,
            CRETA_PAINTING_3,
            BROWN_SCROLL_SCRAP,
            CRYSTAL_OF_PURITY_1,
            HIGH_PRIEST_SIGIL,
            GRAND_MAGISTER_SIGIL,
            CRONOS_SIGIL,
            SYLVAIN_LETTER,
            SYMBOL_OF_SYLVAIN,
            JUREK_LIST,
            MONSTER_EYE_DESTROYER_SKIN,
            SHAMAN_NECKLACE,
            SHACKLE_SCALP,
            SYMBOL_OF_JUREK,
            CRONOS_LETTER,
            DIETER_KEY,
            CRETA_LETTER_2,
            DIETER_LETTER,
            DIETER_DIARY,
            RAUT_LETTER_ENVELOPE,
            TRIFF_RING,
            SCRIPTURE_CHAPTER_1,
            SCRIPTURE_CHAPTER_2,
            SCRIPTURE_CHAPTER_3,
            SCRIPTURE_CHAPTER_4,
            VALKON_REQUEST,
            POITAN_NOTES,
            STRONG_LIQUOR,
            CRYSTAL_OF_PURITY_2,
            CASIAN_LIST,
            GHOUL_SKIN,
            MEDUSA_BLOOD,
            FETTERED_SOUL_ICHOR,
            ENCHANTED_GARGOYLE_NAIL,
            SYMBOL_OF_CRONOS,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "30461-04.htm" => {
                if ctx.is_created() && ctx.player_level() >= 35 {
                    ctx.start_quest();
                    if give_diamonds_of_level_35(ctx) {
                        htmltext = "30461-04a.htm".into();
                    }
                    ctx.give_items(MIRIEN_SIGIL_1, 1);
                }
            }
            "30461-09.htm" => {
                if ctx.is_started() {
                    if ctx.player_level() < 36 {
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                        ctx.give_items(MIRIEN_INSTRUCTION, 1);
                    } else {
                        htmltext = "30461-10.htm".into();
                        ctx.set_cond(19, true);
                        ctx.take_items(MIRIEN_SIGIL_2, -1);
                        ctx.take_items(SYMBOL_OF_JUREK, -1);
                        ctx.give_items(MIRIEN_SIGIL_3, 1);
                    }
                }
            }
            "30070-02.htm" => {
                if ctx.is_cond(1) {
                    ctx.set_cond(2, true);
                    ctx.give_items(HIGH_PRIEST_SIGIL, 1);
                    ctx.give_items(SYLVAIN_LETTER, 1);
                }
            }
            "30608-02.htm" => {
                if ctx.is_cond(2) && ctx.has_quest_items(&[SYLVAIN_LETTER]) {
                    ctx.set_cond(3, true);
                    ctx.take_items(SYLVAIN_LETTER, -1);
                    ctx.give_items(MARIA_LETTER_1, 1);
                }
            }
            "30608-08.htm" => {
                if ctx.is_cond(6) && ctx.has_quest_items(&[CRETA_LETTER_1]) {
                    ctx.set_cond(7, true);
                    ctx.take_items(CRETA_LETTER_1, -1);
                    ctx.give_items(LUCILLA_HANDBAG, 1);
                }
            }
            "30608-14.htm" => {
                if ctx.is_cond(12) && ctx.has_quest_items(&[CRETA_PAINTING_3]) {
                    ctx.set_cond(13, true);
                    ctx.take_items(BROWN_SCROLL_SCRAP, -1);
                    ctx.take_items(CRETA_PAINTING_3, -1);
                    ctx.give_items(CRYSTAL_OF_PURITY_1, 1);
                }
            }
            "30115-03.htm" => {
                if ctx.is_cond(15) {
                    ctx.set_cond(16, true);
                    ctx.give_items(GRAND_MAGISTER_SIGIL, 1);
                    ctx.give_items(JUREK_LIST, 1);
                }
            }
            "30071-04.htm" => {
                if ctx.is_cond(9) && ctx.has_quest_items(&[CRETA_PAINTING_2]) {
                    ctx.set_cond(10, true);
                    ctx.take_items(CRETA_PAINTING_2, -1);
                    ctx.give_items(CRETA_PAINTING_3, 1);
                }
            }
            "30609-05.htm" => {
                if ctx.is_cond(5) && ctx.has_quest_items(&[MARIA_LETTER_2]) {
                    ctx.set_cond(6, true);
                    ctx.take_items(MARIA_LETTER_2, -1);
                    ctx.give_items(CRETA_LETTER_1, 1);
                }
            }
            "30609-09.htm" => {
                if ctx.is_cond(7) && ctx.has_quest_items(&[LUCILLA_HANDBAG]) {
                    ctx.set_cond(8, true);
                    ctx.take_items(LUCILLA_HANDBAG, -1);
                    ctx.give_items(CRETA_PAINTING_1, 1);
                }
            }
            "30609-14.htm" => {
                if ctx.is_cond(21) && ctx.has_quest_items(&[DIETER_KEY]) {
                    ctx.set_cond(22, true);
                    ctx.take_items(DIETER_KEY, -1);
                    ctx.give_items(CRETA_LETTER_2, 1);
                }
            }
            "30610-10.htm" => {
                if ctx.is_cond(19) {
                    ctx.set_cond(20, true);
                    ctx.give_items(CRONOS_LETTER, 1);
                    ctx.give_items(CRONOS_SIGIL, 1);
                }
            }
            "30610-14.htm" => {
                if ctx.is_cond(30)
                    && ctx.has_quest_items(&[
                        CRONOS_SIGIL,
                        DIETER_DIARY,
                        SCRIPTURE_CHAPTER_1,
                        SCRIPTURE_CHAPTER_2,
                        SCRIPTURE_CHAPTER_3,
                        SCRIPTURE_CHAPTER_4,
                        TRIFF_RING,
                    ])
                {
                    ctx.set_cond(31, true);
                    ctx.take_items(CRONOS_SIGIL, -1);
                    ctx.take_items(DIETER_DIARY, -1);
                    ctx.take_items(SCRIPTURE_CHAPTER_1, -1);
                    ctx.take_items(SCRIPTURE_CHAPTER_2, -1);
                    ctx.take_items(SCRIPTURE_CHAPTER_3, -1);
                    ctx.take_items(SCRIPTURE_CHAPTER_4, -1);
                    ctx.take_items(TRIFF_RING, -1);
                    ctx.give_items(SYMBOL_OF_CRONOS, 1);
                }
            }
            "30111-05.htm" => {
                if ctx.is_cond(20) && ctx.has_quest_items(&[CRONOS_LETTER]) {
                    ctx.set_cond(21, true);
                    ctx.take_items(CRONOS_LETTER, -1);
                    ctx.give_items(DIETER_KEY, 1);
                }
            }
            "30111-09.htm" => {
                if ctx.is_cond(22) && ctx.has_quest_items(&[CRETA_LETTER_2]) {
                    ctx.set_cond(23, true);
                    ctx.take_items(CRETA_LETTER_2, -1);
                    ctx.give_items(DIETER_DIARY, 1);
                    ctx.give_items(DIETER_LETTER, 1);
                }
            }
            "30230-02.htm" => {
                if ctx.is_cond(23) && ctx.has_quest_items(&[DIETER_LETTER]) {
                    ctx.set_cond(24, true);
                    ctx.take_items(DIETER_LETTER, -1);
                    ctx.give_items(RAUT_LETTER_ENVELOPE, 1);
                }
            }
            "30316-02.htm" => {
                if ctx.is_cond(24) && ctx.has_quest_items(&[RAUT_LETTER_ENVELOPE]) {
                    ctx.set_cond(25, true);
                    ctx.take_items(RAUT_LETTER_ENVELOPE, -1);
                    ctx.give_items(SCRIPTURE_CHAPTER_1, 1);
                    ctx.give_items(STRONG_LIQUOR, 1);
                }
            }
            "30611-04.htm" => {
                if ctx.is_cond(25) && ctx.has_quest_items(&[STRONG_LIQUOR]) {
                    ctx.set_cond(26, true);
                    ctx.take_items(STRONG_LIQUOR, -1);
                    ctx.give_items(TRIFF_RING, 1);
                }
            }
            "30103-04.htm" => {
                if ctx.is_started() && !ctx.has_quest_items(&[VALKON_REQUEST]) {
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    ctx.give_items(VALKON_REQUEST, 1);
                }
            }
            "30612-04.htm" => {
                if ctx.is_cond(26) || ctx.is_cond(27) {
                    ctx.set_cond(28, true);
                    ctx.give_items(CASIAN_LIST, 1);
                }
            }
            "30612-07.htm" => {
                if ctx.is_cond(29) && ctx.has_quest_items(&[CASIAN_LIST]) {
                    ctx.set_cond(30, true);
                    ctx.take_items(CASIAN_LIST, -1);
                    ctx.take_items(ENCHANTED_GARGOYLE_NAIL, -1);
                    ctx.take_items(FETTERED_SOUL_ICHOR, -1);
                    ctx.take_items(GHOUL_SKIN, -1);
                    ctx.take_items(MEDUSA_BLOOD, -1);
                    ctx.take_items(POITAN_NOTES, -1);
                    ctx.give_items(SCRIPTURE_CHAPTER_4, 1);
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
                htmltext = if class != WIZARD && class != ELVEN_WIZARD && class != DARK_WIZARD {
                    "30461-01.htm"
                } else if ctx.player_level() < 35 {
                    "30461-02.htm"
                } else {
                    "30461-03.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    MIRIEN => {
                        if cond < 14 {
                            htmltext = "30461-05.htm".into();
                        } else if cond == 14 {
                            htmltext = "30461-06.htm".into();
                            ctx.set_cond(15, true);
                            ctx.take_items(MIRIEN_SIGIL_1, -1);
                            ctx.take_items(SYMBOL_OF_SYLVAIN, -1);
                            ctx.give_items(MIRIEN_SIGIL_2, 1);
                        } else if cond > 14 && cond < 18 {
                            htmltext = "30461-07.htm".into();
                        } else if cond == 18 {
                            if !ctx.has_quest_items(&[MIRIEN_INSTRUCTION]) {
                                htmltext = "30461-08.htm".into();
                            } else if ctx.player_level() < 36 {
                                htmltext = "30461-11.htm".into();
                            } else {
                                htmltext = "30461-12.htm".into();
                                ctx.set_cond(19, true);
                                ctx.take_items(MIRIEN_INSTRUCTION, -1);
                                ctx.take_items(MIRIEN_SIGIL_2, -1);
                                ctx.take_items(SYMBOL_OF_JUREK, -1);
                                ctx.give_items(MIRIEN_SIGIL_3, 1);
                            }
                        } else if cond > 18 && cond < 31 {
                            htmltext = "30461-13.htm".into();
                        } else if cond == 31 {
                            htmltext = "30461-14.htm".into();
                            ctx.take_items(MIRIEN_SIGIL_3, -1);
                            ctx.take_items(SYMBOL_OF_CRONOS, -1);
                            ctx.give_items(MARK_OF_SCHOLAR, 1);
                            ctx.add_exp_and_sp(80265, 30000);
                            let player = ctx.player;
                            ctx.broadcast_social_action(player, 3);
                            ctx.exit_quest(false, true);
                        }
                    }
                    SYLVAIN => {
                        if cond == 1 {
                            htmltext = "30070-01.htm".into();
                        } else if cond < 13 {
                            htmltext = "30070-03.htm".into();
                        } else if cond == 13 {
                            htmltext = "30070-04.htm".into();
                            ctx.set_cond(14, true);
                            ctx.take_items(CRYSTAL_OF_PURITY_1, -1);
                            ctx.take_items(HIGH_PRIEST_SIGIL, -1);
                            ctx.give_items(SYMBOL_OF_SYLVAIN, 1);
                        } else if cond == 14 {
                            htmltext = "30070-05.htm".into();
                        } else if cond > 14 {
                            htmltext = "30070-06.htm".into();
                        }
                    }
                    MARIA => {
                        if cond == 2 {
                            htmltext = "30608-01.htm".into();
                        } else if cond == 3 {
                            htmltext = "30608-03.htm".into();
                        } else if cond == 4 {
                            htmltext = "30608-04.htm".into();
                            ctx.set_cond(5, true);
                            ctx.take_items(LUCAS_LETTER, -1);
                            ctx.give_items(MARIA_LETTER_2, 1);
                        } else if cond == 5 {
                            htmltext = "30608-05.htm".into();
                        } else if cond == 6 {
                            htmltext = "30608-06.htm".into();
                        } else if cond == 7 {
                            htmltext = "30608-09.htm".into();
                        } else if cond == 8 {
                            htmltext = "30608-10.htm".into();
                            ctx.set_cond(9, true);
                            ctx.take_items(CRETA_PAINTING_1, -1);
                            ctx.give_items(CRETA_PAINTING_2, 1);
                        } else if cond == 9 {
                            htmltext = "30608-11.htm".into();
                        } else if cond == 10 {
                            htmltext = "30608-12.htm".into();
                            ctx.set_cond(11, true);
                        } else if cond == 11 {
                            htmltext = "30608-12.htm".into();
                        } else if cond == 12 {
                            htmltext = "30608-13.htm".into();
                        } else if cond == 13 {
                            htmltext = "30608-15.htm".into();
                        } else if ctx
                            .has_at_least_one_quest_item(&[SYMBOL_OF_SYLVAIN, MIRIEN_SIGIL_2])
                        {
                            htmltext = "30608-16.htm".into();
                        } else if cond > 18 {
                            if !ctx.has_quest_items(&[VALKON_REQUEST]) {
                                htmltext = "30608-17.htm".into();
                            } else {
                                htmltext = "30608-18.htm".into();
                                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                                ctx.take_items(VALKON_REQUEST, -1);
                                ctx.give_items(CRYSTAL_OF_PURITY_2, 1);
                            }
                        }
                    }
                    JUREK => {
                        if cond == 15 {
                            htmltext = "30115-01.htm".into();
                        } else if cond == 16 {
                            htmltext = "30115-04.htm".into();
                        } else if cond == 17 {
                            htmltext = "30115-05.htm".into();
                            ctx.set_cond(18, true);
                            ctx.take_items(GRAND_MAGISTER_SIGIL, -1);
                            ctx.take_items(JUREK_LIST, -1);
                            ctx.take_items(MONSTER_EYE_DESTROYER_SKIN, -1);
                            ctx.take_items(SHACKLE_SCALP, -1);
                            ctx.take_items(SHAMAN_NECKLACE, -1);
                            ctx.give_items(SYMBOL_OF_JUREK, 1);
                        } else if cond == 18 {
                            htmltext = "30115-06.htm".into();
                        } else if cond > 18 {
                            htmltext = "30115-07.htm".into();
                        }
                    }
                    LUCAS => {
                        if cond == 3 {
                            htmltext = "30071-01.htm".into();
                            ctx.set_cond(4, true);
                            ctx.take_items(MARIA_LETTER_1, -1);
                            ctx.give_items(LUCAS_LETTER, 1);
                        } else if cond > 3 && cond < 9 {
                            htmltext = "30071-02.htm".into();
                        } else if cond == 9 {
                            htmltext = "30071-03.htm".into();
                        } else if cond == 10 || cond == 11 {
                            htmltext = "30071-05.htm".into();
                        } else if cond == 12 {
                            htmltext = "30071-06.htm".into();
                        } else if cond > 12 {
                            htmltext = "30071-07.htm".into();
                        }
                    }
                    CRETA => {
                        if cond == 5 {
                            htmltext = "30609-01.htm".into();
                        } else if cond == 6 {
                            htmltext = "30609-06.htm".into();
                        } else if cond == 7 {
                            htmltext = "30609-07.htm".into();
                        } else if cond > 7 && cond < 13 {
                            htmltext = "30609-10.htm".into();
                        } else if (13..19).contains(&cond) {
                            htmltext = "30609-11.htm".into();
                        } else if cond == 21 {
                            htmltext = "30609-12.htm".into();
                        } else if cond > 21 {
                            htmltext = "30609-15.htm".into();
                        }
                    }
                    CRONOS => {
                        if cond == 19 {
                            htmltext = "30610-01.htm".into();
                        } else if cond > 19 && cond < 30 {
                            htmltext = "30610-11.htm".into();
                        } else if cond == 30 {
                            htmltext = "30610-12.htm".into();
                        } else if cond == 31 {
                            htmltext = "30610-15.htm".into();
                        }
                    }
                    DIETER => {
                        if cond == 20 {
                            htmltext = "30111-01.htm".into();
                        } else if cond == 21 {
                            htmltext = "30111-06.htm".into();
                        } else if cond == 22 {
                            htmltext = "30111-07.htm".into();
                        } else if cond == 23 {
                            htmltext = "30111-10.htm".into();
                        } else if cond == 24 {
                            htmltext = "30111-11.htm".into();
                        } else if cond > 24 && cond < 31 {
                            htmltext = if !ctx.has_quest_items(&[
                                SCRIPTURE_CHAPTER_1,
                                SCRIPTURE_CHAPTER_2,
                                SCRIPTURE_CHAPTER_3,
                                SCRIPTURE_CHAPTER_4,
                            ]) {
                                "30111-12.htm"
                            } else {
                                "30111-13.htm"
                            }
                            .into();
                        } else if cond == 31 {
                            htmltext = "30111-15.htm".into();
                        }
                    }
                    EDROC => {
                        if cond == 23 {
                            htmltext = "30230-01.htm".into();
                        } else if cond == 24 {
                            htmltext = "30230-03.htm".into();
                        } else if cond > 24 {
                            htmltext = "30230-04.htm".into();
                        }
                    }
                    RAUT => {
                        if cond == 24 {
                            htmltext = "30316-01.htm".into();
                        } else if cond == 25 {
                            htmltext = "30316-04.htm".into();
                        } else if cond > 25 {
                            htmltext = "30316-05.htm".into();
                        }
                    }
                    TRIFF => {
                        if cond == 25 {
                            htmltext = "30611-01.htm".into();
                        } else if cond > 25 {
                            htmltext = "30611-05.htm".into();
                        }
                    }
                    VALKON => {
                        if ctx.has_quest_items(&[TRIFF_RING]) {
                            if !ctx.has_quest_items(&[SCRIPTURE_CHAPTER_2]) {
                                if !ctx.has_quest_items(&[VALKON_REQUEST]) {
                                    if !ctx.has_quest_items(&[CRYSTAL_OF_PURITY_2]) {
                                        htmltext = "30103-01.htm".into();
                                    } else {
                                        htmltext = "30103-06.htm".into();
                                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                                        ctx.take_items(CRYSTAL_OF_PURITY_2, -1);
                                        ctx.give_items(SCRIPTURE_CHAPTER_2, 1);
                                    }
                                } else {
                                    htmltext = "30103-05.htm".into();
                                }
                            } else {
                                htmltext = "30103-07.htm".into();
                            }
                        }
                    }
                    POITAN => {
                        if cond == 26 || cond == 27 {
                            if !ctx.has_quest_items(&[POITAN_NOTES]) {
                                htmltext = "30458-01.htm".into();
                                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                                ctx.give_items(POITAN_NOTES, 1);
                            } else {
                                htmltext = "30458-02.htm".into();
                            }
                        } else if cond == 28 || cond == 29 {
                            htmltext = "30458-03.htm".into();
                        } else if cond == 30 {
                            htmltext = "30458-04.htm".into();
                        }
                    }
                    CASIAN => {
                        if (cond == 26 || cond == 27) && ctx.has_quest_items(&[POITAN_NOTES]) {
                            if ctx.has_quest_items(&[
                                SCRIPTURE_CHAPTER_1,
                                SCRIPTURE_CHAPTER_2,
                                SCRIPTURE_CHAPTER_3,
                            ]) {
                                htmltext = "30612-02.htm".into();
                            } else {
                                htmltext = "30612-01.htm".into();
                                if cond == 26 {
                                    ctx.set_cond(27, true);
                                }
                            }
                        } else if cond == 28 {
                            htmltext = "30612-05.htm".into();
                        } else if cond == 29 {
                            htmltext = "30612-06.htm".into();
                        } else if cond == 30 {
                            htmltext = "30612-08.htm".into();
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
        let jurek = [
            (SHACKLE_SCALP, 2),
            (MONSTER_EYE_DESTROYER_SKIN, 5),
            (SHAMAN_NECKLACE, 5),
        ];
        let casian = [
            (GHOUL_SKIN, 10),
            (MEDUSA_BLOOD, 12),
            (FETTERED_SOUL_ICHOR, 5),
            (ENCHANTED_GARGOYLE_NAIL, 5),
        ];
        match ctx.npc_id {
            LETO_LIZARDMAN_WARRIOR => {
                if ctx.is_cond(11) && ctx.roll_bool() {
                    ctx.give_items(BROWN_SCROLL_SCRAP, 1);
                    if ctx.quest_items_count(BROWN_SCROLL_SCRAP) >= 5 {
                        ctx.set_cond(12, true);
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
                    } else {
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    }
                }
            }
            SHACKLE_1 | SHACKLE_2 => {
                if ctx.is_cond(16) && ctx.quest_items_count(SHACKLE_SCALP) < 2 && ctx.roll_bool() {
                    collect(ctx, SHACKLE_SCALP, 2, &jurek, 17);
                }
            }
            MONSTER_EYE_DESTROYER => {
                if ctx.is_cond(16)
                    && ctx.quest_items_count(MONSTER_EYE_DESTROYER_SKIN) < 5
                    && ctx.roll_bool()
                {
                    collect(ctx, MONSTER_EYE_DESTROYER_SKIN, 5, &jurek, 17);
                }
            }
            BREKA_ORC_SHAMAN => {
                if ctx.is_cond(16) && ctx.quest_items_count(SHAMAN_NECKLACE) < 5 && ctx.roll_bool()
                {
                    collect(ctx, SHAMAN_NECKLACE, 5, &jurek, 17);
                }
            }
            GRANDIS => {
                if ctx.has_quest_items(&[TRIFF_RING])
                    && !ctx.has_quest_items(&[SCRIPTURE_CHAPTER_3])
                    && ctx.roll(100) < 30
                {
                    ctx.give_items(SCRIPTURE_CHAPTER_3, 1);
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
                }
            }
            GHOUL => {
                if ctx.is_cond(28) {
                    collect(ctx, GHOUL_SKIN, 10, &casian, 29);
                }
            }
            MEDUSA => {
                if ctx.is_cond(28) {
                    collect(ctx, MEDUSA_BLOOD, 12, &casian, 29);
                }
            }
            FETTERED_SOUL => {
                if ctx.is_cond(28) {
                    collect(ctx, FETTERED_SOUL_ICHOR, 5, &casian, 29);
                }
            }
            ENCHANTED_GARGOYLE => {
                if ctx.is_cond(28) {
                    collect(ctx, ENCHANTED_GARGOYLE_NAIL, 5, &casian, 29);
                }
            }
            _ => {}
        }
    }
}
