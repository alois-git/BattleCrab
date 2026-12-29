//! Quest 218: Testimony of Life.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;
use crate::scripts::second_class_quest::{give_diamonds_of_level_37, killer_is_in_range};

// NPCs
const ASTERIOS: i32 = 30154;
const PUSHKIN: i32 = 30300;
const THALIA: i32 = 30371;
const ADONIUS: i32 = 30375;
const ARKENIA: i32 = 30419;
const CARDIEN: i32 = 30460;
const ISAEL: i32 = 30655;
// Items
const TALINS_SPEAR: i32 = 3026;
const CARDIEN_LETTER: i32 = 3141;
const CAMOMILE_CHARM: i32 = 3142;
const HIERARCH_LETTER: i32 = 3143;
const MOONFLOWER_CHARM: i32 = 3144;
const GRAIL_DIAGRAM: i32 = 3145;
const THALIA_LETTER_1: i32 = 3146;
const THALIA_LETTER_2: i32 = 3147;
const THALIA_INSTRUCTIONS: i32 = 3148;
const PUSHKIN_LIST: i32 = 3149;
const PURE_MITHRIL_CUP: i32 = 3150;
const ARKENIA_CONTRACT: i32 = 3151;
const ARKENIA_INSTRUCTIONS: i32 = 3152;
const ADONIUS_LIST: i32 = 3153;
const ANDARIEL_SCRIPTURE_COPY: i32 = 3154;
const STARDUST: i32 = 3155;
const ISAEL_INSTRUCTIONS: i32 = 3156;
const ISAEL_LETTER: i32 = 3157;
const GRAIL_OF_PURITY: i32 = 3158;
const TEARS_OF_UNICORN: i32 = 3159;
const WATER_OF_LIFE: i32 = 3160;
const PURE_MITHRIL_ORE: i32 = 3161;
const ANT_SOLDIER_ACID: i32 = 3162;
const WYRM_TALON: i32 = 3163;
const SPIDER_ICHOR: i32 = 3164;
const HARPY_DOWN: i32 = 3165;
const TALINS_PIECES: [i32; 6] = [3166, 3167, 3168, 3169, 3170, 3171];
// Rewards
const MARK_OF_LIFE: i32 = 3140;
const ELF: i32 = 1;

pub struct Q00218TestimonyOfLife;

/// Gives one `item` for a kill. The caller has checked its limit. When the player has
/// everything in `full`, the quest goes to `cond`.
fn collect(ctx: &mut QuestCtx, item: i32, full: &[(i32, i64)], cond: i32) {
    ctx.give_items(item, 1);
    if full.iter().all(|&(id, n)| ctx.quest_items_count(id) >= n) {
        ctx.set_cond(cond, true);
    } else {
        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
    }
}

impl QuestScript for Q00218TestimonyOfLife {
    fn id(&self) -> i32 {
        218
    }
    fn name(&self) -> &'static str {
        "Q00218_TestimonyOfLife"
    }
    fn description(&self) -> &'static str {
        "Testimony of Life"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00218_TestimonyOfLife"
    }
    fn start_npcs(&self) -> &[i32] {
        &[CARDIEN]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[ASTERIOS, PUSHKIN, THALIA, ADONIUS, ARKENIA, CARDIEN, ISAEL]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[
            20145, 20176, 20233, 27077, 20550, 20581, 20582, 20082, 20084, 20086, 20087, 20088,
        ]
    }
    fn quest_items(&self) -> &[i32] {
        &[
            TALINS_SPEAR,
            CARDIEN_LETTER,
            CAMOMILE_CHARM,
            HIERARCH_LETTER,
            MOONFLOWER_CHARM,
            GRAIL_DIAGRAM,
            THALIA_LETTER_1,
            THALIA_LETTER_2,
            THALIA_INSTRUCTIONS,
            PUSHKIN_LIST,
            PURE_MITHRIL_CUP,
            ARKENIA_CONTRACT,
            ARKENIA_INSTRUCTIONS,
            ADONIUS_LIST,
            ANDARIEL_SCRIPTURE_COPY,
            STARDUST,
            ISAEL_INSTRUCTIONS,
            ISAEL_LETTER,
            GRAIL_OF_PURITY,
            TEARS_OF_UNICORN,
            WATER_OF_LIFE,
            PURE_MITHRIL_ORE,
            ANT_SOLDIER_ACID,
            WYRM_TALON,
            SPIDER_ICHOR,
            HARPY_DOWN,
            3166,
            3167,
            3168,
            3169,
            3170,
            3171,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "30460-04.htm" => {
                if ctx.is_created() && ctx.player_level() >= 37 && ctx.player_class_level() == 1 {
                    ctx.start_quest();
                    if give_diamonds_of_level_37(ctx) {
                        htmltext = "30460-04a.htm".into();
                    }
                    ctx.give_items(CARDIEN_LETTER, 1);
                }
            }
            "30154-07.htm" => {
                if ctx.is_cond(1) && ctx.has_quest_items(&[CARDIEN_LETTER]) {
                    ctx.set_cond(2, true);
                    ctx.take_items(CARDIEN_LETTER, -1);
                    ctx.give_items(HIERARCH_LETTER, 1);
                    ctx.give_items(MOONFLOWER_CHARM, 1);
                }
            }
            "30371-03.htm" => {
                if ctx.is_cond(2) && ctx.has_quest_items(&[HIERARCH_LETTER]) {
                    ctx.set_cond(3, true);
                    ctx.take_items(HIERARCH_LETTER, -1);
                    ctx.give_items(GRAIL_DIAGRAM, 1);
                }
            }
            "30371-11.htm" => {
                if ctx.is_started() && ctx.has_quest_items(&[STARDUST]) {
                    ctx.take_items(STARDUST, -1);
                    if ctx.player_level() < 38 {
                        htmltext = "30371-10.htm".into();
                        ctx.set_cond(13, true);
                        ctx.give_items(THALIA_INSTRUCTIONS, 1);
                    } else {
                        ctx.set_cond(14, true);
                        ctx.give_items(THALIA_LETTER_2, 1);
                    }
                }
            }
            "30300-06.htm" => {
                if ctx.is_cond(3) && ctx.has_quest_items(&[GRAIL_DIAGRAM]) {
                    ctx.set_cond(4, true);
                    ctx.take_items(GRAIL_DIAGRAM, -1);
                    ctx.give_items(PUSHKIN_LIST, 1);
                }
            }
            "30300-10.htm" => {
                if ctx.is_cond(5) && ctx.has_quest_items(&[PUSHKIN_LIST]) {
                    ctx.set_cond(6, true);
                    ctx.take_items(PUSHKIN_LIST, -1);
                    ctx.take_items(ANT_SOLDIER_ACID, -1);
                    ctx.take_items(PURE_MITHRIL_ORE, -1);
                    ctx.take_items(WYRM_TALON, -1);
                    ctx.give_items(PURE_MITHRIL_CUP, 1);
                }
            }
            "30419-04.htm" => {
                if ctx.is_started() && ctx.has_quest_items(&[THALIA_LETTER_1]) {
                    ctx.set_cond(8, true);
                    ctx.take_items(THALIA_LETTER_1, -1);
                    ctx.give_items(ARKENIA_CONTRACT, 1);
                    ctx.give_items(ARKENIA_INSTRUCTIONS, 1);
                }
            }
            "30375-02.htm" => {
                if ctx.is_started() && ctx.has_quest_items(&[ARKENIA_INSTRUCTIONS]) {
                    ctx.set_cond(9, true);
                    ctx.take_items(ARKENIA_INSTRUCTIONS, -1);
                    ctx.give_items(ADONIUS_LIST, 1);
                }
            }
            "30655-02.htm" => {
                if ctx.is_started() && ctx.has_quest_items(&[THALIA_LETTER_2]) {
                    ctx.set_cond(15, true);
                    ctx.take_items(THALIA_LETTER_2, -1);
                    ctx.give_items(ISAEL_INSTRUCTIONS, 1);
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
                htmltext = if ctx.player_race() != ELF {
                    "30460-01.htm"
                } else if ctx.player_level() < 37 || ctx.player_class_level() != 1 {
                    "30460-02.htm"
                } else {
                    "30460-03.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    ASTERIOS => {
                        if cond == 1 {
                            htmltext = "30154-01.htm".into();
                        } else if cond == 2 {
                            htmltext = "30154-08.htm".into();
                        } else if cond == 20 {
                            htmltext = "30154-09.htm".into();
                            ctx.set_cond(21, true);
                            ctx.take_items(MOONFLOWER_CHARM, -1);
                            ctx.take_items(WATER_OF_LIFE, -1);
                            ctx.give_items(CAMOMILE_CHARM, 1);
                        } else if cond == 21 {
                            htmltext = "30154-10.htm".into();
                        }
                    }
                    PUSHKIN => {
                        if cond == 3 {
                            htmltext = "30300-01.htm".into();
                        } else if cond == 4 {
                            htmltext = "30300-07.htm".into();
                        } else if cond == 5 {
                            htmltext = "30300-08.htm".into();
                        } else if cond == 6 {
                            htmltext = "30300-11.htm".into();
                        } else if cond > 6 {
                            htmltext = "30300-12.htm".into();
                        }
                    }
                    THALIA => {
                        if cond == 2 {
                            htmltext = "30371-01.htm".into();
                        } else if cond == 3 {
                            htmltext = "30371-04.htm".into();
                        } else if cond > 3 && cond < 6 {
                            htmltext = "30371-05.htm".into();
                        } else if cond == 6 {
                            htmltext = "30371-06.htm".into();
                            ctx.set_cond(7, true);
                            ctx.take_items(PURE_MITHRIL_CUP, -1);
                            ctx.give_items(THALIA_LETTER_1, 1);
                        } else if cond == 7 {
                            htmltext = "30371-07.htm".into();
                        } else if cond > 7 && cond < 12 {
                            htmltext = "30371-08.htm".into();
                        } else if cond == 12 {
                            htmltext = "30371-09.htm".into();
                        } else if cond == 13 {
                            if ctx.player_level() < 38 {
                                htmltext = "30371-12.htm".into();
                            } else {
                                htmltext = "30371-13.htm".into();
                                ctx.set_cond(14, true);
                                ctx.take_items(THALIA_INSTRUCTIONS, -1);
                                ctx.give_items(THALIA_LETTER_2, 1);
                            }
                        } else if cond == 14 {
                            htmltext = "30371-14.htm".into();
                        } else if cond > 14 && cond < 17 {
                            htmltext = "30371-15.htm".into();
                        } else if cond == 17 {
                            htmltext = "30371-16.htm".into();
                            ctx.set_cond(18, true);
                            ctx.take_items(ISAEL_LETTER, -1);
                            ctx.give_items(GRAIL_OF_PURITY, 1);
                        } else if cond == 18 {
                            htmltext = "30371-17.htm".into();
                        } else if cond == 19 {
                            htmltext = "30371-18.htm".into();
                            ctx.set_cond(20, true);
                            ctx.take_items(TEARS_OF_UNICORN, -1);
                            ctx.give_items(WATER_OF_LIFE, 1);
                        } else if cond > 19 {
                            htmltext = "30371-19.htm".into();
                        }
                    }
                    ADONIUS => {
                        if cond == 8 {
                            htmltext = "30375-01.htm".into();
                        } else if cond == 9 {
                            htmltext = "30375-03.htm".into();
                        } else if cond == 10 {
                            htmltext = "30375-04.htm".into();
                            ctx.set_cond(11, true);
                            ctx.take_items(ADONIUS_LIST, -1);
                            ctx.take_items(HARPY_DOWN, -1);
                            ctx.take_items(SPIDER_ICHOR, -1);
                            ctx.give_items(ANDARIEL_SCRIPTURE_COPY, 1);
                        } else if cond == 11 {
                            htmltext = "30375-05.htm".into();
                        } else if cond > 11 {
                            htmltext = "30375-06.htm".into();
                        }
                    }
                    ARKENIA => {
                        if cond == 7 {
                            htmltext = "30419-01.htm".into();
                        } else if cond > 7 && cond < 11 {
                            htmltext = "30419-05.htm".into();
                        } else if cond == 11 {
                            htmltext = "30419-06.htm".into();
                            ctx.set_cond(12, true);
                            ctx.take_items(ANDARIEL_SCRIPTURE_COPY, -1);
                            ctx.take_items(ARKENIA_CONTRACT, -1);
                            ctx.give_items(STARDUST, 1);
                        } else if cond == 12 {
                            htmltext = "30419-07.htm".into();
                        } else if cond > 12 {
                            htmltext = "30419-08.htm".into();
                        }
                    }
                    CARDIEN => {
                        if cond == 1 {
                            htmltext = "30460-05.htm".into();
                        } else if cond > 1 && cond < 21 {
                            htmltext = "30460-06.htm".into();
                        } else if cond == 21 {
                            htmltext = "30460-07.htm".into();
                            ctx.take_items(CAMOMILE_CHARM, -1);
                            ctx.give_items(MARK_OF_LIFE, 1);
                            ctx.add_exp_and_sp(104591, 11250);
                            let player = ctx.player;
                            ctx.broadcast_social_action(player, 3);
                            ctx.exit_quest(false, true);
                        }
                    }
                    ISAEL => {
                        if cond == 14 {
                            htmltext = "30655-01.htm".into();
                        } else if cond == 15 {
                            htmltext = "30655-03.htm".into();
                        } else if cond == 16 {
                            if ctx.has_quest_items(&TALINS_PIECES) {
                                htmltext = "30655-04.htm".into();
                                ctx.set_cond(17, true);
                                for item_id in TALINS_PIECES {
                                    ctx.take_items(item_id, 1);
                                }
                                ctx.take_items(ISAEL_INSTRUCTIONS, -1);
                                ctx.give_items(ISAEL_LETTER, 1);
                                ctx.give_items(TALINS_SPEAR, 1);
                            } else {
                                htmltext = "30655-03.htm".into();
                            }
                        } else if cond == 17 {
                            htmltext = "30655-05.htm".into();
                        } else if cond > 17 {
                            htmltext = "30655-06.htm".into();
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
        match ctx.npc_id {
            20550 => {
                if ctx.is_cond(4) && ctx.quest_items_count(PURE_MITHRIL_ORE) < 10 && ctx.roll_bool()
                {
                    collect(
                        ctx,
                        PURE_MITHRIL_ORE,
                        &[
                            (PURE_MITHRIL_ORE, 10),
                            (WYRM_TALON, 20),
                            (ANT_SOLDIER_ACID, 20),
                        ],
                        5,
                    );
                }
            }
            20176 => {
                if ctx.is_cond(4) && ctx.quest_items_count(WYRM_TALON) < 20 && ctx.roll_bool() {
                    collect(
                        ctx,
                        WYRM_TALON,
                        &[
                            (WYRM_TALON, 20),
                            (PURE_MITHRIL_ORE, 10),
                            (ANT_SOLDIER_ACID, 20),
                        ],
                        5,
                    );
                }
            }
            20082 | 20084 | 20086 | 20087 | 20088 => {
                if ctx.is_cond(4)
                    && ctx.quest_items_count(ANT_SOLDIER_ACID) < 20
                    && ctx.roll(10) < 8
                {
                    collect(
                        ctx,
                        ANT_SOLDIER_ACID,
                        &[
                            (ANT_SOLDIER_ACID, 20),
                            (PURE_MITHRIL_ORE, 10),
                            (WYRM_TALON, 20),
                        ],
                        5,
                    );
                }
            }
            20233 => {
                if ctx.is_cond(9) && ctx.quest_items_count(SPIDER_ICHOR) < 20 && ctx.roll_bool() {
                    collect(
                        ctx,
                        SPIDER_ICHOR,
                        &[(SPIDER_ICHOR, 20), (HARPY_DOWN, 20)],
                        10,
                    );
                }
            }
            20145 => {
                if ctx.is_cond(9) && ctx.quest_items_count(HARPY_DOWN) < 20 && ctx.roll_bool() {
                    collect(ctx, HARPY_DOWN, &[(HARPY_DOWN, 20), (SPIDER_ICHOR, 20)], 10);
                }
            }
            27077 => {
                if ctx.is_cond(18) && ctx.equipped_weapon_id() == TALINS_SPEAR {
                    ctx.set_cond(19, true);
                    ctx.take_items(GRAIL_OF_PURITY, -1);
                    ctx.take_items(TALINS_SPEAR, 1);
                    ctx.give_items(TEARS_OF_UNICORN, 1);
                }
            }
            20581 | 20582 => {
                if ctx.is_cond(15) && ctx.roll_bool() {
                    if let Some(missing) = TALINS_PIECES
                        .into_iter()
                        .find(|&id| !ctx.has_quest_items(&[id]))
                    {
                        ctx.give_items(missing, 1);
                    }
                    if ctx.has_quest_items(&TALINS_PIECES) {
                        ctx.set_cond(16, true);
                    } else {
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    }
                }
            }
            _ => {}
        }
    }
}
