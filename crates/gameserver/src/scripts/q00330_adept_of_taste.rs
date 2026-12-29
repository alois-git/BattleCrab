//! Quest 330: Adept of Taste.
//!
//! Jonas's steak needs five ingredients from five villagers. Each is better if the player
//! brings its special form (white sap, golden honey, brown moss). The grade of the dish
//! depends on the number of special ingredients and on luck. Mirien reviews the dish, and
//! her review decides Jonas's reward.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const SONIA: i32 = 30062;
const GLYVKA: i32 = 30067;
const ROLLANT: i32 = 30069;
const JACOB: i32 = 30073;
const PANO: i32 = 30078;
const MIRIEN: i32 = 30461;
const JONAS: i32 = 30469;
// Monsters
const HOBGOBLIN: i32 = 20147;
const MANDRAGORA_SPROUT: i32 = 20154;
const MANDRAGORA_SAPLING: i32 = 20155;
const MANDRAGORA_BLOSSOM: i32 = 20156;
const BLOODY_BEE: i32 = 20204;
const MANDRAGORA_SPROUT_2: i32 = 20223;
const GRAY_ANT: i32 = 20226;
const GIANT_CRIMSON_ANT: i32 = 20228;
const STINGER_WASP: i32 = 20229;
const MONSTER_EYE_SEARCHER: i32 = 20265;
const MONSTER_EYE_GAZER: i32 = 20266;
// Items
const INGREDIENT_LIST: i32 = 1420;
const SONIA_BOTANY_BOOK: i32 = 1421;
const RED_MANDRAGORA_ROOT: i32 = 1422;
const WHITE_MANDRAGORA_ROOT: i32 = 1423;
const RED_MANDRAGORA_SAP: i32 = 1424;
const WHITE_MANDRAGORA_SAP: i32 = 1425;
const JACOB_INSECT_BOOK: i32 = 1426;
const NECTAR: i32 = 1427;
const ROYAL_JELLY: i32 = 1428;
const HONEY: i32 = 1429;
const GOLDEN_HONEY: i32 = 1430;
const PANO_CONTRACT: i32 = 1431;
const HOBGOBLIN_AMULET: i32 = 1432;
const DIONIAN_POTATO: i32 = 1433;
const GLYVKA_BOTANY_BOOK: i32 = 1434;
const GREEN_MARSH_MOSS: i32 = 1435;
const BROWN_MARSH_MOSS: i32 = 1436;
const GREEN_MOSS_BUNDLE: i32 = 1437;
const BROWN_MOSS_BUNDLE: i32 = 1438;
const ROLANT_CREATURE_BOOK: i32 = 1439;
const MONSTER_EYE_BODY: i32 = 1440;
const MONSTER_EYE_MEAT: i32 = 1441;
const JONAS_STEAK_DISH_1: i32 = 1442;
const JONAS_STEAK_DISH_5: i32 = 1446;
const MIRIEN_REVIEW_1: i32 = 1447;
const JONAS_SALAD_RECIPE: i32 = 1455;
const JONAS_SAUCE_RECIPE: i32 = 1456;
const JONAS_STEAK_RECIPE: i32 = 1457;
const MIN_LEVEL: i32 = 24;

/// The five dishes, worst to best, and the five reviews of them.
const DISHES: [i32; 5] = [1442, 1443, 1444, 1445, 1446];
const REVIEWS: [i32; 5] = [1447, 1448, 1449, 1450, 1451];

/// Per review: adena and recipe.
const REVIEW_REWARDS: [(i64, Option<i32>); 5] = [
    (10_000, None),
    (14_870, None),
    (6_490, Some(JONAS_SALAD_RECIPE)),
    (12_220, Some(JONAS_SAUCE_RECIPE)),
    (16_540, Some(JONAS_STEAK_RECIPE)),
];

/// Of 100: (first cut, second cut). Bees: nectar, then royal jelly.
/// Mandragoras: red root, then white root.
const CHANCES: [(i32, i32, i32); 6] = [
    (BLOODY_BEE, 80, 84),
    (STINGER_WASP, 92, 100),
    (MANDRAGORA_SPROUT_2, 70, 77),
    (MANDRAGORA_SPROUT, 70, 77),
    (MANDRAGORA_SAPLING, 77, 85),
    (MANDRAGORA_BLOSSOM, 87, 96),
];

/// The ingredients Jonas takes for the dish.
const INGREDIENTS: [i32; 9] = [
    INGREDIENT_LIST,
    RED_MANDRAGORA_SAP,
    WHITE_MANDRAGORA_SAP,
    HONEY,
    GOLDEN_HONEY,
    DIONIAN_POTATO,
    GREEN_MOSS_BUNDLE,
    BROWN_MOSS_BUNDLE,
    MONSTER_EYE_MEAT,
];

fn has_all_ingredients(ctx: &QuestCtx) -> bool {
    ctx.has_quest_items(&[DIONIAN_POTATO, MONSTER_EYE_MEAT])
        && ctx.has_at_least_one_quest_item(&[WHITE_MANDRAGORA_SAP, RED_MANDRAGORA_SAP])
        && ctx.has_at_least_one_quest_item(&[GOLDEN_HONEY, HONEY])
        && ctx.has_at_least_one_quest_item(&[BROWN_MOSS_BUNDLE, GREEN_MOSS_BUNDLE])
}

/// Take `takes` and give `gives` with the item-get sound.
fn exchange(ctx: &mut QuestCtx, takes: &[i32], gives: i32) {
    for &item in takes {
        ctx.take_items(item, -1);
    }
    ctx.give_items(gives, 1);
    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
}

/// Hand out `book` once (`-01`), the item-get sound with it.
fn give_book(ctx: &mut QuestCtx, book: i32) {
    ctx.give_items(book, 1);
    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
}

/// One more of `item` below `max`, with the item-get sound.
fn give_below(ctx: &mut QuestCtx, item: i32, count: i64, max: i64) {
    if ctx.quest_items_count(item) < max {
        ctx.give_items(item, count);
        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
    }
}

pub struct Q00330AdeptOfTaste;

impl Q00330AdeptOfTaste {
    fn talk_jonas(ctx: &mut QuestCtx) -> Option<String> {
        if ctx.has_quest_items(&[INGREDIENT_LIST]) {
            if !has_all_ingredients(ctx) {
                return Some("30469-04.htm".into());
            }
            let special = (ctx.quest_items_count(WHITE_MANDRAGORA_SAP)
                + ctx.quest_items_count(GOLDEN_HONEY)
                + ctx.quest_items_count(BROWN_MOSS_BUNDLE)) as i32;
            let (page, dish) = if ctx.roll_bool() {
                (
                    format!("30469-05t{}.htm", special + 2),
                    JONAS_STEAK_DISH_1 + 1 + special,
                )
            } else {
                (
                    format!("30469-05t{}.htm", special + 1),
                    JONAS_STEAK_DISH_1 + special,
                )
            };
            ctx.play_sound(if dish == JONAS_STEAK_DISH_5 {
                QuestSound::ITEMSOUND_QUEST_JACKPOT
            } else {
                QuestSound::ITEMSOUND_QUEST_ITEMGET
            });
            for item in INGREDIENTS {
                ctx.take_items(item, -1);
            }
            ctx.give_items(dish, 1);
            return Some(page);
        }
        if ctx.has_at_least_one_quest_item(&DISHES) {
            return Some("30469-06.htm".into());
        }
        let grade = REVIEWS
            .iter()
            .position(|&review| ctx.has_quest_items(&[review]))?;
        let (adena, recipe) = REVIEW_REWARDS[grade];
        ctx.take_items(REVIEWS[grade], -1);
        ctx.give_adena(adena, true);
        if let Some(recipe) = recipe {
            ctx.give_items(recipe, 1);
        }
        ctx.exit_quest(true, true);
        Some(format!("30469-06t{}.htm", grade + 1))
    }

    fn talk_mirien(ctx: &mut QuestCtx) -> Option<String> {
        if ctx.has_quest_items(&[INGREDIENT_LIST]) {
            return Some("30461-01.htm".into());
        }
        if let Some(grade) = DISHES.iter().position(|&dish| ctx.has_quest_items(&[dish])) {
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            ctx.take_items(DISHES[grade], 1);
            ctx.give_items(MIRIEN_REVIEW_1 + grade as i32, 1);
            return Some(format!("30461-02t{}.htm", grade + 1));
        }
        ctx.has_at_least_one_quest_item(&REVIEWS)
            .then(|| "30461-04.htm".into())
    }

    /// Sonia or Glyvka: a book, then 40 roots or 20 mosses, both kinds counted
    /// together. Only white roots or brown mosses make the special ingredient;
    /// from a mix the player asks for the plain one on page `-03`, or hunts on.
    fn talk_botanist(
        ctx: &mut QuestCtx,
        npc_id: i32,
        done: [i32; 2],
        book: i32,
        plain: i32,
        special: i32,
        need: i64,
        special_result: i32,
    ) -> String {
        let page = |n: &str| format!("{npc_id}-{n}.htm");
        if ctx.has_at_least_one_quest_item(&done) {
            return page("07");
        }
        if !ctx.has_quest_items(&[book]) {
            give_book(ctx, book);
            return page("01");
        }
        if ctx.quest_items_count_sum(&[plain, special]) < need {
            page("02")
        } else if ctx.quest_items_count(special) >= need {
            exchange(ctx, &[book, plain, special], special_result);
            page("06")
        } else {
            page("03")
        }
    }

    /// Pano or Rollant: a contract / book, then `need` of `item`.
    fn talk_collector(
        ctx: &mut QuestCtx,
        npc_id: i32,
        done: i32,
        book: i32,
        item: i32,
        need: i64,
    ) -> String {
        let page = |n: &str| format!("{npc_id}-{n}.htm");
        if ctx.has_quest_items(&[done]) {
            return page("04");
        }
        if !ctx.has_quest_items(&[book]) {
            give_book(ctx, book);
            return page("01");
        }
        if ctx.quest_items_count(item) < need {
            page("02")
        } else {
            exchange(ctx, &[book, item], done);
            page("03")
        }
    }
}

impl QuestScript for Q00330AdeptOfTaste {
    fn id(&self) -> i32 {
        330
    }

    fn name(&self) -> &'static str {
        "Q00330_AdeptOfTaste"
    }

    fn description(&self) -> &'static str {
        "Adept of Taste"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00330_AdeptOfTaste"
    }

    fn start_npcs(&self) -> &[i32] {
        &[JONAS]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[JONAS, SONIA, GLYVKA, ROLLANT, JACOB, PANO, MIRIEN]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[
            HOBGOBLIN,
            MANDRAGORA_SPROUT,
            MANDRAGORA_SAPLING,
            MANDRAGORA_BLOSSOM,
            BLOODY_BEE,
            MANDRAGORA_SPROUT_2,
            GRAY_ANT,
            GIANT_CRIMSON_ANT,
            STINGER_WASP,
            MONSTER_EYE_SEARCHER,
            MONSTER_EYE_GAZER,
        ]
    }

    fn quest_items(&self) -> &[i32] {
        &[
            INGREDIENT_LIST,
            RED_MANDRAGORA_SAP,
            WHITE_MANDRAGORA_SAP,
            HONEY,
            GOLDEN_HONEY,
            DIONIAN_POTATO,
            GREEN_MOSS_BUNDLE,
            BROWN_MOSS_BUNDLE,
            MONSTER_EYE_MEAT,
            1447,
            1448,
            1449,
            1450,
            1451,
            1442,
            1443,
            1444,
            1445,
            1446,
            SONIA_BOTANY_BOOK,
            RED_MANDRAGORA_ROOT,
            WHITE_MANDRAGORA_ROOT,
            JACOB_INSECT_BOOK,
            NECTAR,
            ROYAL_JELLY,
            PANO_CONTRACT,
            HOBGOBLIN_AMULET,
            GLYVKA_BOTANY_BOOK,
            GREEN_MARSH_MOSS,
            BROWN_MARSH_MOSS,
            ROLANT_CREATURE_BOOK,
            MONSTER_EYE_BODY,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return Some(event.to_string());
        }
        let started = ctx.is_started();
        match event {
            "30469-03.htm" => {
                if ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
                    ctx.start_quest();
                    ctx.give_items(INGREDIENT_LIST, 1);
                }
            }
            "30062-05.htm" if started && ctx.has_quest_items(&[SONIA_BOTANY_BOOK]) => {
                exchange(
                    ctx,
                    &[
                        SONIA_BOTANY_BOOK,
                        RED_MANDRAGORA_ROOT,
                        WHITE_MANDRAGORA_ROOT,
                    ],
                    RED_MANDRAGORA_SAP,
                );
            }
            "30073-05.htm" if started && ctx.has_quest_items(&[JACOB_INSECT_BOOK]) => {
                exchange(ctx, &[JACOB_INSECT_BOOK, NECTAR, ROYAL_JELLY], HONEY);
            }
            "30067-05.htm" if started && ctx.has_quest_items(&[GLYVKA_BOTANY_BOOK]) => {
                exchange(
                    ctx,
                    &[GLYVKA_BOTANY_BOOK, GREEN_MARSH_MOSS, BROWN_MARSH_MOSS],
                    GREEN_MOSS_BUNDLE,
                );
            }
            _ => {}
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let no_quest = ctx.no_quest_html();
        ctx.ensure_qs();
        let htmltext = match ctx.state() {
            state::CREATED => Some(
                if ctx.player_level() < MIN_LEVEL {
                    "30469-01.htm"
                } else {
                    "30469-02.htm"
                }
                .into(),
            ),
            state::STARTED => match ctx.npc_id {
                JONAS => Self::talk_jonas(ctx),
                MIRIEN => Self::talk_mirien(ctx),
                SONIA => Some(Self::talk_botanist(
                    ctx,
                    SONIA,
                    [RED_MANDRAGORA_SAP, WHITE_MANDRAGORA_SAP],
                    SONIA_BOTANY_BOOK,
                    RED_MANDRAGORA_ROOT,
                    WHITE_MANDRAGORA_ROOT,
                    40,
                    WHITE_MANDRAGORA_SAP,
                )),
                GLYVKA => Some(Self::talk_botanist(
                    ctx,
                    GLYVKA,
                    [GREEN_MOSS_BUNDLE, BROWN_MOSS_BUNDLE],
                    GLYVKA_BOTANY_BOOK,
                    GREEN_MARSH_MOSS,
                    BROWN_MARSH_MOSS,
                    20,
                    BROWN_MOSS_BUNDLE,
                )),
                JACOB => Some(if ctx.has_at_least_one_quest_item(&[HONEY, GOLDEN_HONEY]) {
                    "30073-07.htm".into()
                } else if !ctx.has_quest_items(&[JACOB_INSECT_BOOK]) {
                    give_book(ctx, JACOB_INSECT_BOOK);
                    "30073-01.htm".into()
                } else if ctx.quest_items_count(NECTAR) < 20 {
                    "30073-02.htm".into()
                } else if ctx.quest_items_count(ROYAL_JELLY) < 10 {
                    "30073-03.htm".into()
                } else {
                    exchange(ctx, &[JACOB_INSECT_BOOK, NECTAR, ROYAL_JELLY], GOLDEN_HONEY);
                    "30073-06.htm".into()
                }),
                PANO => Some(Self::talk_collector(
                    ctx,
                    PANO,
                    DIONIAN_POTATO,
                    PANO_CONTRACT,
                    HOBGOBLIN_AMULET,
                    30,
                )),
                ROLLANT => Some(Self::talk_collector(
                    ctx,
                    ROLLANT,
                    MONSTER_EYE_MEAT,
                    ROLANT_CREATURE_BOOK,
                    MONSTER_EYE_BODY,
                    30,
                )),
                _ => None,
            },
            _ => None,
        };
        Some(htmltext.unwrap_or(no_quest))
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_started() {
            return;
        }
        let npc_id = ctx.npc_id;
        let chances = CHANCES
            .iter()
            .find(|c| c.0 == npc_id)
            .map_or((0, 0), |c| (c.1, c.2));
        match npc_id {
            MONSTER_EYE_SEARCHER => {
                if ctx.has_quest_items(&[ROLANT_CREATURE_BOOK])
                    && ctx.quest_items_count(MONSTER_EYE_BODY) < 30
                    && ctx.roll(100) < 97
                {
                    let count = if ctx.roll(97) < 77 { 2 } else { 3 };
                    ctx.give_items(MONSTER_EYE_BODY, count);
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                }
            }
            MONSTER_EYE_GAZER => {
                if ctx.has_quest_items(&[ROLANT_CREATURE_BOOK])
                    && ctx.quest_items_count(MONSTER_EYE_BODY) < 30
                {
                    let count = if ctx.roll(10) < 7 { 1 } else { 2 };
                    ctx.give_items(MONSTER_EYE_BODY, count);
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                }
            }
            GRAY_ANT => {
                if ctx.has_quest_items(&[GLYVKA_BOTANY_BOOK]) {
                    let item = if ctx.roll(96) < 87 {
                        GREEN_MARSH_MOSS
                    } else {
                        BROWN_MARSH_MOSS
                    };
                    if ctx.quest_items_count(item) < 20 && ctx.roll(100) < 96 {
                        ctx.give_items(item, 1);
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    }
                }
            }
            GIANT_CRIMSON_ANT => {
                if ctx.has_quest_items(&[GLYVKA_BOTANY_BOOK]) {
                    let item = if ctx.roll(10) < 9 {
                        GREEN_MARSH_MOSS
                    } else {
                        BROWN_MARSH_MOSS
                    };
                    give_below(ctx, item, 1, 20);
                }
            }
            HOBGOBLIN => {
                if ctx.has_quest_items(&[PANO_CONTRACT]) {
                    give_below(ctx, HOBGOBLIN_AMULET, 1, 30);
                }
            }
            BLOODY_BEE | STINGER_WASP => {
                if ctx.has_quest_items(&[JACOB_INSECT_BOOK]) {
                    let random = ctx.roll(100);
                    if random < chances.0 {
                        give_below(ctx, NECTAR, 1, 20);
                    } else if random < chances.1 {
                        give_below(ctx, ROYAL_JELLY, 1, 10);
                    }
                }
            }
            _ => {
                if ctx.has_quest_items(&[SONIA_BOTANY_BOOK]) {
                    let random = ctx.roll(100);
                    if random < chances.1 {
                        let item = if random < chances.0 {
                            RED_MANDRAGORA_ROOT
                        } else {
                            WHITE_MANDRAGORA_ROOT
                        };
                        give_below(ctx, item, 1, 40);
                    }
                }
            }
        }
    }
}
