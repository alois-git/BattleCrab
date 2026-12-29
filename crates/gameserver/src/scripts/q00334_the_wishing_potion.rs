//! Quest 334: The Wishing Potion.
//!
//! Matild teaches the potion: condition 2 with the secret book, 3 while the player hunts
//! the eight ingredients, 4 when all are there. Brewing sets condition 0, but the quest
//! stays started. Every potion then grants one of four wishes, and some of them summon
//! monsters. Those monsters give their rewards at any condition.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// Monsters summoned by wishes
const GRIMA: i32 = 27135;
const SUCCUBUS_OF_SEDUCTION: i32 = 27136;
const GREAT_DEMON_KING: i32 = 27138;
const SECRET_KEEPER_TREE: i32 = 27139;
const SANCHES: i32 = 27153;
const BONAPARTERIUS: i32 = 27154;
const RAMSEBALIUS: i32 = 27155;
// NPCs
const TORAI: i32 = 30557;
const ALCHEMIST_MATILD: i32 = 30738;
const RUPINA: i32 = 30742;
const WISDOM_CHEST: i32 = 30743;
// Monsters
const WHISPERING_WIND: i32 = 20078;
const ANT_SOLDIER: i32 = 20087;
const ANT_WARRIOR_CAPTAIN: i32 = 20088;
const SILENOS: i32 = 20168;
const TYRANT: i32 = 20192;
const TYRANT_KINGPIN: i32 = 20193;
const AMBER_BASILISK: i32 = 20199;
const HORROR_MIST_RIPPER: i32 = 20227;
const TURAK_BUGBEAR: i32 = 20248;
const TURAK_BUGBEAR_WARRIOR: i32 = 20249;
const GLASS_JAGUAR: i32 = 20250;
// Items
const NECKLACE_OF_GRACE: i32 = 931;
const DEMONS_TUNIC_FABRIC: i32 = 1979;
const DEMONS_STOCKINGS_PATTERN: i32 = 1980;
const DEMONS_BOOTS_FABRIC: i32 = 2952;
const DEMONS_GLOVES_FABRIC: i32 = 2953;
const WISH_POTION: i32 = 3467;
const ANCIENT_CROWN: i32 = 3468;
const CERTIFICATE_OF_ROYALTY: i32 = 3469;
const ALCHEMY_TEXT: i32 = 3678;
const SECRET_BOOK: i32 = 3679;
const POTION_RECIPE_1: i32 = 3680;
const POTION_RECIPE_2: i32 = 3681;
const MATILDS_ORB: i32 = 3682;
const FORBIDDEN_LOVE_SCROLL: i32 = 3683;
const HEART_OF_PAAGRIO: i32 = 3943;
const AMBER_SCALE: i32 = 3684;
const WIND_SOULSTONE: i32 = 3685;
const GLASS_EYE: i32 = 3686;
const HORROR_ECTOPLASM: i32 = 3687;
const SILENOS_HORN: i32 = 3688;
const ANT_SOLDIER_APHID: i32 = 3689;
const TYRANTS_CHITIN: i32 = 3690;
const BUGBEAR_BLOOD: i32 = 3691;
const MUSICAL_SCORE_THEME_OF_LOVE: i32 = 4408;
const MUSICAL_SCORE_THEME_OF_BATTLE: i32 = 4409;
const WISDOM_CHEST_DESPAWN_DELAY_MS: u64 = 120_000;
const MIN_LEVEL: i32 = 30;

/// Spellbooks and amulets granted by a wish of wisdom, one from each table.
const WISDOM_TABLE_1: [i32; 34] = [
    3081, 3076, 3075, 3074, 4917, 3077, 3080, 3079, 3078, 4928, 4931, 4932, 5013, 3067, 3064, 3061,
    3062, 3058, 4206, 3065, 3060, 3063, 4208, 3057, 3059, 3066, 4911, 4918, 3092, 3039, 4922, 3091,
    3093, 3431,
];
const WISDOM_TABLE_2: [i32; 34] = [
    3430, 3429, 3073, 3941, 3071, 3069, 3072, 4200, 3068, 3070, 4912, 3100, 3101, 3098, 3094, 3102,
    4913, 3095, 3096, 3097, 3099, 3085, 3086, 3082, 4907, 3088, 4207, 3087, 3084, 3083, 4929, 4933,
    4919, 3045,
];
const WISDOM_TABLE_3: [i32; 33] = [
    4923, 4201, 4914, 3942, 3090, 4909, 3089, 4930, 4934, 4920, 3041, 4924, 3114, 3105, 3110, 3104,
    3113, 3103, 4204, 3108, 4926, 3112, 3107, 4205, 3109, 3111, 3106, 4925, 3117, 3115, 3118, 3116,
    4927,
];
const DEMON_SET_PARTS: [i32; 4] = [
    DEMONS_TUNIC_FABRIC,
    DEMONS_STOCKINGS_PATTERN,
    DEMONS_BOOTS_FABRIC,
    DEMONS_GLOVES_FABRIC,
];
const WISH_MONSTER_STAY_MS: u64 = 200_000;
const RUPINA_STAY_MS: u64 = 120_000;
/// The wish whose monsters or visitor can still pay the player. It is cleared by the reward.
const OPEN_WISH: &str = "wish";
const WISH_OF_LOVE: i32 = 1;
const WISH_OF_WEALTH: i32 = 2;
const WISH_OF_KINGSHIP: i32 = 3;

/// The ingredients, all needed for cond 4.
const INGREDIENTS: [i32; 8] = [
    AMBER_SCALE,
    WIND_SOULSTONE,
    GLASS_EYE,
    HORROR_ECTOPLASM,
    SILENOS_HORN,
    ANT_SOLDIER_APHID,
    TYRANTS_CHITIN,
    BUGBEAR_BLOOD,
];

/// The cond a drop needs, the cond it moves to (0 = none), the monster, the
/// item and its chance of 100. Each item is held at most once.
const DROPLIST_COND: [(i32, i32, i32, i32, i32); 12] = [
    (1, 2, SECRET_KEEPER_TREE, SECRET_BOOK, 100),
    (3, 0, AMBER_BASILISK, AMBER_SCALE, 10),
    (3, 0, WHISPERING_WIND, WIND_SOULSTONE, 10),
    (3, 0, GLASS_JAGUAR, GLASS_EYE, 10),
    (3, 0, HORROR_MIST_RIPPER, HORROR_ECTOPLASM, 10),
    (3, 0, SILENOS, SILENOS_HORN, 10),
    (3, 0, ANT_SOLDIER, ANT_SOLDIER_APHID, 10),
    (3, 0, ANT_WARRIOR_CAPTAIN, ANT_SOLDIER_APHID, 10),
    (3, 0, TYRANT, TYRANTS_CHITIN, 10),
    (3, 0, TYRANT_KINGPIN, TYRANTS_CHITIN, 10),
    (3, 0, TURAK_BUGBEAR, BUGBEAR_BLOOD, 10),
    (3, 0, TURAK_BUGBEAR_WARRIOR, BUGBEAR_BLOOD, 10),
];

const NO_ITEMS_HTML: &str = "<html><head><body>You don't have required items</body></html>";

/// Sets cond 4 when every ingredient is held, otherwise cond 3.
fn check_ingredients(ctx: &mut QuestCtx) -> bool {
    let all = ctx.has_quest_items(&INGREDIENTS);
    ctx.set_cond(if all { 4 } else { 3 }, true);
    all
}

fn give_random_entry(ctx: &mut QuestCtx, table: &[i32]) {
    let index = ctx.roll(table.len() as i32) as usize;
    ctx.give_items(table[index], 1);
}

fn give_wisdom(ctx: &mut QuestCtx) {
    give_random_entry(ctx, &WISDOM_TABLE_1);
    give_random_entry(ctx, &WISDOM_TABLE_2);
    give_random_entry(ctx, &WISDOM_TABLE_3);
    if ctx.roll(3) == 0 {
        ctx.give_items(HEART_OF_PAAGRIO, 1);
    }
}

fn summon_for_wish(ctx: &mut QuestCtx, wish: i32, npc_id: i32, count: usize, stay_ms: u64) {
    ctx.set_var(OPEN_WISH, wish.to_string());
    let player = ctx.player;
    for _ in 0..count {
        ctx.add_spawn_at_object(npc_id, player, false, stay_ms);
    }
}

fn pay_wish(ctx: &mut QuestCtx) {
    ctx.unset(OPEN_WISH);
    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
}

/// One of the kings fell: the next one comes, or the wish pays a Demon set part.
fn next_king_or_demon_part(ctx: &mut QuestCtx, next_king: i32) {
    if ctx.roll(2) == 0 {
        let player = ctx.player;
        ctx.add_spawn_at_object(next_king, player, false, WISH_MONSTER_STAY_MS);
    } else {
        give_random_entry(ctx, &DEMON_SET_PARTS);
        pay_wish(ctx);
    }
}

pub struct Q00334TheWishingPotion;

impl QuestScript for Q00334TheWishingPotion {
    fn id(&self) -> i32 {
        334
    }

    fn name(&self) -> &'static str {
        "Q00334_TheWishingPotion"
    }

    fn description(&self) -> &'static str {
        "The Wishing Potion"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00334_TheWishingPotion"
    }

    fn start_npcs(&self) -> &[i32] {
        &[ALCHEMIST_MATILD]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[ALCHEMIST_MATILD, TORAI, WISDOM_CHEST, RUPINA]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[
            SECRET_KEEPER_TREE,
            AMBER_BASILISK,
            WHISPERING_WIND,
            GLASS_JAGUAR,
            HORROR_MIST_RIPPER,
            SILENOS,
            ANT_SOLDIER,
            ANT_WARRIOR_CAPTAIN,
            TYRANT,
            TYRANT_KINGPIN,
            TURAK_BUGBEAR,
            TURAK_BUGBEAR_WARRIOR,
            GRIMA,
            SUCCUBUS_OF_SEDUCTION,
            SANCHES,
            BONAPARTERIUS,
            RAMSEBALIUS,
            GREAT_DEMON_KING,
        ]
    }

    fn quest_items(&self) -> &[i32] {
        &[
            ALCHEMY_TEXT,
            SECRET_BOOK,
            POTION_RECIPE_1,
            POTION_RECIPE_2,
            AMBER_SCALE,
            WIND_SOULSTONE,
            GLASS_EYE,
            HORROR_ECTOPLASM,
            SILENOS_HORN,
            ANT_SOLDIER_APHID,
            TYRANTS_CHITIN,
            BUGBEAR_BLOOD,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        let has_potion = ctx.quest_items_count(WISH_POTION) >= 1;
        match event {
            "30738-03.htm" => {
                if ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
                    ctx.start_quest();
                    ctx.give_items(ALCHEMY_TEXT, 1);
                }
            }
            "30738-06.htm" => {
                if !has_potion {
                    ctx.take_items(ALCHEMY_TEXT, -1);
                    ctx.take_items(SECRET_BOOK, -1);
                    for recipe in [POTION_RECIPE_1, POTION_RECIPE_2] {
                        if ctx.quest_items_count(recipe) == 0 {
                            ctx.give_items(recipe, 1);
                        }
                    }
                    if ctx.quest_items_count(MATILDS_ORB) != 0 {
                        htmltext = "30738-12.htm".into();
                    }
                    ctx.set_cond(3, false);
                } else if ctx.quest_items_count(MATILDS_ORB) >= 1 {
                    htmltext = "30738-13.htm".into();
                }
            }
            "30738-10.htm" => {
                if check_ingredients(ctx) {
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_FINISH);
                    for item in [ALCHEMY_TEXT, SECRET_BOOK, POTION_RECIPE_1, POTION_RECIPE_2] {
                        ctx.take_items(item, -1);
                    }
                    for item in INGREDIENTS {
                        ctx.take_items(item, -1);
                    }
                    if ctx.quest_items_count(MATILDS_ORB) == 0 {
                        ctx.give_items(MATILDS_ORB, 1);
                    }
                    ctx.give_items(WISH_POTION, 1);
                    ctx.set_cond(0, false);
                } else {
                    htmltext = NO_ITEMS_HTML.into();
                }
            }
            "30738-14.htm" => {
                if has_potion {
                    htmltext = "30738-15.htm".into();
                }
            }
            // The wish of love.
            "30738-16.htm" => {
                if has_potion {
                    ctx.take_items(WISH_POTION, 1);
                    if ctx.roll(100) < 50 {
                        summon_for_wish(
                            ctx,
                            WISH_OF_LOVE,
                            SUCCUBUS_OF_SEDUCTION,
                            3,
                            WISH_MONSTER_STAY_MS,
                        );
                    } else {
                        summon_for_wish(ctx, WISH_OF_LOVE, RUPINA, 1, RUPINA_STAY_MS);
                    }
                } else {
                    htmltext = "30738-14.htm".into();
                }
            }
            // The wish of wealth.
            "30738-17.htm" => {
                if has_potion {
                    ctx.take_items(WISH_POTION, 1);
                    let wish_chance = ctx.roll(100) + 1;
                    if wish_chance <= 33 {
                        summon_for_wish(ctx, WISH_OF_WEALTH, GRIMA, 3, WISH_MONSTER_STAY_MS);
                    } else {
                        ctx.give_adena(10000, true);
                    }
                } else {
                    htmltext = "30738-14.htm".into();
                }
            }
            // The wish to be king.
            "30738-18.htm" => {
                if has_potion {
                    ctx.take_items(WISH_POTION, 1);
                    let wish_chance = ctx.roll(100) + 1;
                    if wish_chance <= 33 {
                        ctx.give_items(CERTIFICATE_OF_ROYALTY, 1);
                    } else if wish_chance >= 66 {
                        ctx.give_items(ANCIENT_CROWN, 1);
                    } else {
                        summon_for_wish(ctx, WISH_OF_KINGSHIP, SANCHES, 1, WISH_MONSTER_STAY_MS);
                    }
                } else {
                    htmltext = "30738-14.htm".into();
                }
            }
            // The wish of wisdom.
            "30738-19.htm" => {
                if has_potion {
                    ctx.take_items(WISH_POTION, 1);
                    if ctx.roll(3) == 0 {
                        give_wisdom(ctx);
                    } else {
                        let player = ctx.player;
                        ctx.add_spawn_at_object(
                            WISDOM_CHEST,
                            player,
                            false,
                            WISDOM_CHEST_DESPAWN_DELAY_MS,
                        );
                        ctx.set_var("wisdom", "1");
                    }
                } else {
                    htmltext = "30738-14.htm".into();
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        let cond = if ctx.state() == state::CREATED {
            0
        } else {
            ctx.cond()
        };
        match ctx.npc_id {
            ALCHEMIST_MATILD => match cond {
                0 => {
                    if ctx.player_level() < MIN_LEVEL {
                        htmltext = "30738-21.htm".into();
                        ctx.exit_quest(true, false);
                    } else if ctx.quest_items_count(MATILDS_ORB) == 0 {
                        htmltext = "30738-01.htm".into();
                    } else if ctx.quest_items_count(WISH_POTION) == 0 {
                        // A repeat after an abort starts from a new quest state,
                        // which has to be started before the cond applies.
                        ctx.set_state(state::STARTED);
                        ctx.set_cond(3, false);
                        for recipe in [POTION_RECIPE_1, POTION_RECIPE_2] {
                            if ctx.quest_items_count(recipe) == 0 {
                                ctx.give_items(recipe, 1);
                            }
                        }
                        htmltext = "30738-12.htm".into();
                    } else {
                        htmltext = "30738-11.htm".into();
                    }
                }
                1 => {
                    if ctx.quest_items_count(ALCHEMY_TEXT) >= 1 {
                        htmltext = "30738-04.htm".into();
                    }
                }
                2 => {
                    if ctx.quest_items_count(SECRET_BOOK) >= 1
                        && ctx.quest_items_count(ALCHEMY_TEXT) >= 1
                    {
                        htmltext = "30738-05.htm".into();
                    }
                }
                4 => {
                    htmltext = if check_ingredients(ctx) {
                        "30738-08.htm"
                    } else {
                        "30738-07.htm"
                    }
                    .into();
                }
                _ => {}
            },
            TORAI => {
                if ctx.quest_items_count(FORBIDDEN_LOVE_SCROLL) >= 1 {
                    ctx.take_items(FORBIDDEN_LOVE_SCROLL, 1);
                    ctx.give_adena(500_000, true);
                    htmltext = "30557-01.htm".into();
                }
            }
            WISDOM_CHEST => {
                // Only the player whose wish summoned the chest can open it.
                if ctx.get_int("wisdom") == 1 {
                    ctx.unset("wisdom");
                    let page = match ctx.roll(10) {
                        0 | 1 => "30743-01.htm",
                        2 | 3 => "30743-02.htm",
                        4 | 5 => "30743-03.htm",
                        6 => "30743-04.htm",
                        7 | 8 => "30743-05.htm",
                        _ => "30743-06.htm",
                    };
                    htmltext = page.into();
                    give_wisdom(ctx);
                    ctx.give_items(MUSICAL_SCORE_THEME_OF_LOVE, 1);
                    ctx.give_items(MUSICAL_SCORE_THEME_OF_BATTLE, 1);
                    ctx.delete_npc();
                }
            }
            RUPINA => {
                if ctx.get_int(OPEN_WISH) == WISH_OF_LOVE {
                    if ctx.roll(100) < 4 {
                        ctx.give_items(NECKLACE_OF_GRACE, 1);
                        htmltext = "30742-01.htm".into();
                    } else {
                        give_random_entry(ctx, &DEMON_SET_PARTS);
                        htmltext = "30742-02.htm".into();
                    }
                    pay_wish(ctx);
                    ctx.delete_npc();
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() {
            return;
        }
        let npc_id = ctx.npc_id;
        let cond = ctx.cond();
        for &(need_cond, next_cond, monster, item, chance) in &DROPLIST_COND {
            if cond == need_cond
                && npc_id == monster
                && ctx.roll(100) < chance
                && ctx.quest_items_count(item) < 1
            {
                ctx.give_items(item, 1);
                if cond == 3 {
                    check_ingredients(ctx);
                }
                if next_cond != 0 && next_cond != cond {
                    ctx.set_cond(next_cond, false);
                    ctx.set_state(state::STARTED);
                }
            }
        }
        let open_wish = ctx.get_int(OPEN_WISH);
        match npc_id {
            SUCCUBUS_OF_SEDUCTION if open_wish == WISH_OF_LOVE => {
                if !ctx.has_quest_items(&[FORBIDDEN_LOVE_SCROLL]) && ctx.roll(1000) < 28 {
                    ctx.give_items(FORBIDDEN_LOVE_SCROLL, 1);
                    pay_wish(ctx);
                }
            }
            GRIMA if open_wish == WISH_OF_WEALTH => {
                if ctx.roll(1000) < 33 {
                    let adena = if ctx.roll(1000) == 0 {
                        100_000_000
                    } else {
                        900_000
                    };
                    ctx.give_adena(adena, false);
                    pay_wish(ctx);
                }
            }
            SANCHES if open_wish == WISH_OF_KINGSHIP => next_king_or_demon_part(ctx, BONAPARTERIUS),
            BONAPARTERIUS if open_wish == WISH_OF_KINGSHIP => {
                next_king_or_demon_part(ctx, RAMSEBALIUS)
            }
            RAMSEBALIUS if open_wish == WISH_OF_KINGSHIP => {
                next_king_or_demon_part(ctx, GREAT_DEMON_KING)
            }
            GREAT_DEMON_KING if open_wish == WISH_OF_KINGSHIP => {
                ctx.give_adena(1_406_956, false);
                pay_wish(ctx);
            }
            _ => {}
        }
    }
}
