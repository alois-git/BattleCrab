//! Quest 420: Little Wing.
//!
//! Cooper sends a level 35 player to Cronos for a list of materials for a plain or deluxe
//! fairy stone. Maria makes the stone from the materials and toad lord skins, and Byron
//! shows the way to the fairy Mimyu. One of five drakes or wyverns trades its scale for 20
//! eggs.
//!
//! Mimyu hatches one egg into a Dragonflute (Wind, Star or Twilight). The Fairy Dust of the
//! deluxe stone raises the odds.

use std::sync::atomic::{AtomicUsize, Ordering};

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const MARIA: i32 = 30608;
const CRONOS: i32 = 30610;
const BYRON: i32 = 30711;
const MIMYU: i32 = 30747;
const EXARION: i32 = 30748;
const ZWOV: i32 = 30749;
const KALIBRAN: i32 = 30750;
const SUZET: i32 = 30751;
const SHAMHAI: i32 = 30752;
const COOPER: i32 = 30829;
// Items
const FAIRY_DUST: i32 = 3499;
const FAIRY_STONE: i32 = 3816;
const DELUXE_FAIRY_STONE: i32 = 3817;
const FAIRY_STONE_LIST: i32 = 3818;
const DELUXE_FAIRY_STONE_LIST: i32 = 3819;
const TOAD_LORD_BACK_SKIN: i32 = 3820;
const JUICE_OF_MONKSHOOD: i32 = 3821;
const SCALE_OF_DRAKE_EXARION: i32 = 3822;
const EGG_OF_DRAKE_EXARION: i32 = 3823;
const SCALE_OF_DRAKE_ZWOV: i32 = 3824;
const EGG_OF_DRAKE_ZWOV: i32 = 3825;
const SCALE_OF_DRAKE_KALIBRAN: i32 = 3826;
const EGG_OF_DRAKE_KALIBRAN: i32 = 3827;
const SCALE_OF_WYVERN_SUZET: i32 = 3828;
const EGG_OF_WYVERN_SUZET: i32 = 3829;
const SCALE_OF_WYVERN_SHAMHAI: i32 = 3830;
const EGG_OF_WYVERN_SHAMHAI: i32 = 3831;
// Needed items
const COAL: i32 = 1870;
const CHARCOAL: i32 = 1871;
const SILVER_NUGGET: i32 = 1873;
const STONE_OF_PURITY: i32 = 1875;
const GEMSTONE_D: i32 = 2130;
const GEMSTONE_C: i32 = 2131;
// Rewards
const DRAGONFLUTE_OF_WIND: i32 = 3500;
const DRAGONFLUTE_OF_STAR: i32 = 3501;
const DRAGONFLUTE_OF_TWILIGHT: i32 = 3502;
const HATCHLING_SOFT_LEATHER: i32 = 3912;
const FOOD_FOR_HATCHLING: i32 = 4038;
// Mimyu's hiding places.
const LOCATIONS: [(i32, i32, i32); 3] = [
    (109816, 40854, -4640),
    (108940, 41615, -4643),
    (110395, 41625, -4642),
];
const MIN_LEVEL: i32 = 35;

/// Mimyu's next hiding place, the same for all players.
static MIMYU_COUNTER: AtomicUsize = AtomicUsize::new(0);

pub struct Q00420LittleWing;

/// Maria's material check for the plain or the deluxe stone.
fn check_items(ctx: &QuestCtx, deluxe: bool) -> bool {
    if ctx.quest_items_count(COAL) < 10 || ctx.quest_items_count(CHARCOAL) < 10 {
        return false;
    }
    if deluxe {
        ctx.quest_items_count(GEMSTONE_C) >= 1
            && ctx.quest_items_count(SILVER_NUGGET) >= 5
            && ctx.quest_items_count(STONE_OF_PURITY) >= 1
            && ctx.quest_items_count(TOAD_LORD_BACK_SKIN) >= 20
    } else {
        ctx.quest_items_count(GEMSTONE_D) >= 1
            && ctx.quest_items_count(SILVER_NUGGET) >= 3
            && ctx.quest_items_count(TOAD_LORD_BACK_SKIN) >= 10
    }
}

/// Mimyu goes to the next of her three hiding places.
fn mimyu_hides(ctx: &mut QuestCtx) -> Option<String> {
    let counter = MIMYU_COUNTER.fetch_add(1, Ordering::Relaxed) + 1;
    let (x, y, z) = LOCATIONS[counter % 3];
    let npc = ctx.npc;
    ctx.npc_teleport(npc, x, y, z);
    None
}

/// Hatches the first egg in the list that the player holds into a flute. Each egg has its
/// own chances out of 100 for Wind and Star. The rest is Twilight.
fn give_random_pet(ctx: &mut QuestCtx, has_fairy_dust: bool) {
    let chance = ctx.roll(100);
    // (egg, [wind, star] cut-offs with Fairy Dust, the same without)
    let eggs = [
        (EGG_OF_DRAKE_EXARION, (45, 75), (50, 85)),
        (EGG_OF_WYVERN_SUZET, (55, 85), (65, 95)),
        (EGG_OF_DRAKE_KALIBRAN, (60, 90), (70, 100)),
        (EGG_OF_WYVERN_SHAMHAI, (70, 100), (85, 100)),
        (EGG_OF_DRAKE_ZWOV, (90, 100), (100, 100)),
    ];
    let mut pet = DRAGONFLUTE_OF_TWILIGHT;
    if let Some(&(egg, with_dust, without_dust)) = eggs.iter().find(|e| ctx.has_quest_items(&[e.0]))
    {
        ctx.take_items(egg, 1);
        let (wind, star) = if has_fairy_dust {
            with_dust
        } else {
            without_dust
        };
        if chance < wind {
            pet = DRAGONFLUTE_OF_WIND;
        } else if chance < star {
            pet = DRAGONFLUTE_OF_STAR;
        }
    }
    ctx.give_items(pet, 1);
}

/// One more of `item`, up to `max`: the item-get sound, the middle one at max.
fn give_counted(ctx: &mut QuestCtx, item: i32, max: i64) {
    ctx.give_items(item, 1);
    if ctx.quest_items_count(item) < max {
        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
    } else {
        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
    }
}

/// A drake or wyvern taking the Juice of Monkshood for its scale (cond 5).
fn trade_juice_for_scale(ctx: &mut QuestCtx, scale: i32) {
    if !ctx.is_cond(5) || !ctx.has_quest_items(&[JUICE_OF_MONKSHOOD]) {
        return;
    }
    ctx.set_cond(6, true);
    ctx.take_items(JUICE_OF_MONKSHOOD, -1);
    ctx.give_items(scale, 1);
}

/// A drake or wyvern's cond 5–7 pages: `[cond 5, under 20 eggs, done,
/// cond 7]`. At 20 eggs it takes 19 of them and the scale.
fn keeper_talk(
    ctx: &mut QuestCtx,
    cond: i32,
    egg: i32,
    scale: i32,
    pages: [&'static str; 4],
) -> Option<&'static str> {
    match cond {
        5 => Some(pages[0]),
        6 if ctx.quest_items_count(egg) < 20 => Some(pages[1]),
        6 => {
            ctx.set_cond(7, true);
            ctx.take_items(egg, 19);
            ctx.take_items(scale, -1);
            Some(pages[2])
        }
        7 => Some(pages[3]),
        _ => None,
    }
}

impl QuestScript for Q00420LittleWing {
    fn id(&self) -> i32 {
        420
    }

    fn name(&self) -> &'static str {
        "Q00420_LittleWing"
    }

    fn description(&self) -> &'static str {
        "Little Wing"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00420_LittleWing"
    }

    fn start_npcs(&self) -> &[i32] {
        &[COOPER, MIMYU]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[
            MARIA, CRONOS, BYRON, MIMYU, EXARION, ZWOV, KALIBRAN, SUZET, SHAMHAI, COOPER,
        ]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[
            20202, 20231, 20233, 20270, 20551, 20580, 20589, 20590, 20591, 20592, 20593, 20594,
            20595, 20596, 20597, 20598, 20599,
        ]
    }

    fn quest_items(&self) -> &[i32] {
        &[
            FAIRY_STONE,
            DELUXE_FAIRY_STONE,
            FAIRY_STONE_LIST,
            DELUXE_FAIRY_STONE_LIST,
            TOAD_LORD_BACK_SKIN,
            JUICE_OF_MONKSHOOD,
            SCALE_OF_DRAKE_EXARION,
            EGG_OF_DRAKE_EXARION,
            SCALE_OF_DRAKE_ZWOV,
            EGG_OF_DRAKE_ZWOV,
            SCALE_OF_DRAKE_KALIBRAN,
            EGG_OF_DRAKE_KALIBRAN,
            SCALE_OF_WYVERN_SUZET,
            EGG_OF_WYVERN_SUZET,
            SCALE_OF_WYVERN_SHAMHAI,
            EGG_OF_WYVERN_SHAMHAI,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        // Mimyu offers these links at condition 7. Without the check, any player who sent
        // one would get a Dragonflute.
        if matches!(event, "30747-12.htm" | "30747-13.htm" | "30747-14.htm") && !ctx.is_cond(7) {
            return None;
        }
        match event {
            "30829-02.htm" => {
                if ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
                    ctx.start_quest();
                }
            }
            "30610-05.htm" | "30610-06.htm" | "30610-12.htm" | "30610-13.htm" => {
                let is_replacement = matches!(event, "30610-12.htm" | "30610-13.htm");
                let may_order = if is_replacement {
                    ctx.get_int("deluxestone") == 2
                } else {
                    ctx.is_cond(1)
                };
                if may_order {
                    ctx.set_cond(2, true);
                    if is_replacement {
                        ctx.set_var("deluxestone", "1");
                    }
                    let list = if matches!(event, "30610-05.htm" | "30610-12.htm") {
                        FAIRY_STONE_LIST
                    } else {
                        DELUXE_FAIRY_STONE_LIST
                    };
                    ctx.give_items(list, 1);
                }
            }
            "30608-03.htm" => {
                if ctx.is_cond(2) && ctx.has_quest_items(&[FAIRY_STONE_LIST]) {
                    if !check_items(ctx, false) {
                        // The materials went away (traded or dropped) before the click.
                        htmltext = "30608-01.htm".into();
                    } else {
                        ctx.take_items(COAL, 10);
                        ctx.take_items(CHARCOAL, 10);
                        ctx.take_items(GEMSTONE_D, 1);
                        ctx.take_items(SILVER_NUGGET, 3);
                        ctx.take_items(TOAD_LORD_BACK_SKIN, -1);
                        ctx.take_items(FAIRY_STONE_LIST, -1);
                        ctx.give_items(FAIRY_STONE, 1);
                    }
                }
            }
            "30608-05.htm" => {
                if ctx.is_cond(2) && ctx.has_quest_items(&[DELUXE_FAIRY_STONE_LIST]) {
                    if !check_items(ctx, true) {
                        htmltext = "30608-01.htm".into();
                    } else {
                        ctx.take_items(COAL, 10);
                        ctx.take_items(CHARCOAL, 10);
                        ctx.take_items(GEMSTONE_C, 1);
                        ctx.take_items(STONE_OF_PURITY, 1);
                        ctx.take_items(SILVER_NUGGET, 5);
                        ctx.take_items(TOAD_LORD_BACK_SKIN, -1);
                        ctx.take_items(DELUXE_FAIRY_STONE_LIST, -1);
                        ctx.give_items(DELUXE_FAIRY_STONE, 1);
                    }
                }
            }
            "30711-03.htm" => {
                ctx.set_cond(4, true);
                if ctx.has_quest_items(&[DELUXE_FAIRY_STONE]) {
                    htmltext = "30711-04.htm".into();
                }
            }
            "30747-02.htm" => {
                if ctx.is_cond(4) && ctx.has_quest_items(&[FAIRY_STONE]) {
                    ctx.set_var("mimyu", "1");
                    ctx.take_items(FAIRY_STONE, -1);
                }
            }
            "30747-04.htm" => {
                if ctx.is_cond(4) && ctx.has_quest_items(&[DELUXE_FAIRY_STONE]) {
                    ctx.set_var("mimyu", "1");
                    ctx.take_items(DELUXE_FAIRY_STONE, -1);
                    ctx.give_items(FAIRY_DUST, 1);
                }
            }
            "30747-07.htm" => {
                if ctx.is_cond(4) {
                    ctx.set_cond(5, true);
                    ctx.give_items(JUICE_OF_MONKSHOOD, 1);
                }
            }
            "30747-12.htm" => {
                if !ctx.has_quest_items(&[FAIRY_DUST]) {
                    htmltext = "30747-15.htm".into();
                    give_random_pet(ctx, false);
                    ctx.exit_quest(true, true);
                }
            }
            "30747-13.htm" => {
                let dust = ctx.has_quest_items(&[FAIRY_DUST]);
                give_random_pet(ctx, dust);
                ctx.exit_quest(true, true);
            }
            "30747-14.htm" => {
                if ctx.has_quest_items(&[FAIRY_DUST]) {
                    ctx.take_items(FAIRY_DUST, 1);
                    give_random_pet(ctx, true);
                    if ctx.roll(20) == 1 {
                        ctx.give_items(HATCHLING_SOFT_LEATHER, 1);
                    } else {
                        htmltext = "30747-14t.htm".into();
                        ctx.give_items(FOOD_FOR_HATCHLING, 20);
                    }
                    ctx.exit_quest(true, true);
                } else {
                    htmltext = "30747-13.htm".into();
                }
            }
            "30748-02.htm" => trade_juice_for_scale(ctx, SCALE_OF_DRAKE_EXARION),
            "30749-02.htm" => trade_juice_for_scale(ctx, SCALE_OF_DRAKE_ZWOV),
            "30750-02.htm" => trade_juice_for_scale(ctx, SCALE_OF_DRAKE_KALIBRAN),
            "30751-03.htm" => trade_juice_for_scale(ctx, SCALE_OF_WYVERN_SUZET),
            "30752-02.htm" => trade_juice_for_scale(ctx, SCALE_OF_WYVERN_SHAMHAI),
            "30750-05.htm" => {
                if ctx.is_cond(6)
                    && ctx.has_quest_items(&[SCALE_OF_DRAKE_KALIBRAN])
                    && ctx.quest_items_count(EGG_OF_DRAKE_KALIBRAN) >= 19
                {
                    ctx.set_cond(7, true);
                    ctx.take_items(EGG_OF_DRAKE_KALIBRAN, 19);
                    ctx.take_items(SCALE_OF_DRAKE_KALIBRAN, -1);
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
            state::CREATED => match ctx.npc_id {
                COOPER => {
                    htmltext = if ctx.player_level() >= MIN_LEVEL {
                        "30829-01.htm"
                    } else {
                        "30829-03.htm"
                    }
                    .into();
                }
                MIMYU => return mimyu_hides(ctx),
                _ => {}
            },
            state::STARTED => {
                let cond = ctx.cond();
                let page: Option<&str> = match ctx.npc_id {
                    COOPER => Some("30829-04.htm"),
                    CRONOS => {
                        let deluxestone = ctx.get_int("deluxestone");
                        if cond == 1 {
                            Some("30610-01.htm")
                        } else if deluxestone == 2 {
                            Some("30610-10.htm")
                        } else if cond == 2 {
                            if ctx.has_at_least_one_quest_item(&[FAIRY_STONE, DELUXE_FAIRY_STONE]) {
                                if deluxestone == 1 {
                                    Some("30610-14.htm")
                                } else {
                                    ctx.set_cond(3, true);
                                    Some("30610-08.htm")
                                }
                            } else {
                                Some("30610-07.htm")
                            }
                        } else if cond == 3 {
                            Some("30610-09.htm")
                        } else if cond == 4
                            && ctx.has_at_least_one_quest_item(&[FAIRY_STONE, DELUXE_FAIRY_STONE])
                        {
                            Some("30610-11.htm")
                        } else {
                            None
                        }
                    }
                    MARIA => {
                        if ctx.has_at_least_one_quest_item(&[FAIRY_STONE, DELUXE_FAIRY_STONE]) {
                            Some("30608-06.htm")
                        } else if cond == 2 && ctx.has_quest_items(&[FAIRY_STONE_LIST]) {
                            Some(if check_items(ctx, false) {
                                "30608-02.htm"
                            } else {
                                "30608-01.htm"
                            })
                        } else if cond == 2 && ctx.has_quest_items(&[DELUXE_FAIRY_STONE_LIST]) {
                            Some(if check_items(ctx, true) {
                                "30608-04.htm"
                            } else {
                                "30608-01.htm"
                            })
                        } else {
                            None
                        }
                    }
                    BYRON => {
                        let deluxestone = ctx.get_int("deluxestone");
                        if deluxestone == 1 {
                            let stone_page = if ctx.has_quest_items(&[FAIRY_STONE]) {
                                Some("30711-05.htm")
                            } else if ctx.has_quest_items(&[DELUXE_FAIRY_STONE]) {
                                Some("30711-06.htm")
                            } else {
                                None
                            };
                            if let Some(p) = stone_page {
                                ctx.set_cond(4, true);
                                ctx.unset("deluxestone");
                                Some(p)
                            } else {
                                Some("30711-10.htm")
                            }
                        } else if deluxestone == 2 {
                            Some("30711-09.htm")
                        } else if cond == 3 {
                            Some("30711-01.htm")
                        } else if cond == 4 && ctx.has_quest_items(&[FAIRY_STONE]) {
                            Some("30711-07.htm")
                        } else if cond == 4 && ctx.has_quest_items(&[DELUXE_FAIRY_STONE]) {
                            Some("30711-08.htm")
                        } else {
                            None
                        }
                    }
                    MIMYU => match cond {
                        4 => {
                            if ctx.get_int("mimyu") == 1 {
                                Some("30747-06.htm")
                            } else if ctx.has_quest_items(&[FAIRY_STONE]) {
                                Some("30747-01.htm")
                            } else if ctx.has_quest_items(&[DELUXE_FAIRY_STONE]) {
                                Some("30747-03.htm")
                            } else {
                                None
                            }
                        }
                        5 => Some("30747-08.htm"),
                        6 => {
                            let eggs: i64 = [
                                EGG_OF_DRAKE_EXARION,
                                EGG_OF_DRAKE_ZWOV,
                                EGG_OF_DRAKE_KALIBRAN,
                                EGG_OF_WYVERN_SUZET,
                                EGG_OF_WYVERN_SHAMHAI,
                            ]
                            .iter()
                            .map(|&e| ctx.quest_items_count(e))
                            .sum();
                            Some(if eggs < 20 {
                                "30747-09.htm"
                            } else {
                                "30747-10.htm"
                            })
                        }
                        7 => Some("30747-11.htm"),
                        _ => return mimyu_hides(ctx),
                    },
                    EXARION => keeper_talk(
                        ctx,
                        cond,
                        EGG_OF_DRAKE_EXARION,
                        SCALE_OF_DRAKE_EXARION,
                        [
                            "30748-01.htm",
                            "30748-03.htm",
                            "30748-04.htm",
                            "30748-05.htm",
                        ],
                    ),
                    ZWOV => keeper_talk(
                        ctx,
                        cond,
                        EGG_OF_DRAKE_ZWOV,
                        SCALE_OF_DRAKE_ZWOV,
                        [
                            "30749-01.htm",
                            "30749-03.htm",
                            "30749-04.htm",
                            "30749-05.htm",
                        ],
                    ),
                    SUZET => keeper_talk(
                        ctx,
                        cond,
                        EGG_OF_WYVERN_SUZET,
                        SCALE_OF_WYVERN_SUZET,
                        [
                            "30751-01.htm",
                            "30751-04.htm",
                            "30751-05.htm",
                            "30751-06.htm",
                        ],
                    ),
                    SHAMHAI => keeper_talk(
                        ctx,
                        cond,
                        EGG_OF_WYVERN_SHAMHAI,
                        SCALE_OF_WYVERN_SHAMHAI,
                        [
                            "30752-01.htm",
                            "30752-03.htm",
                            "30752-04.htm",
                            "30752-05.htm",
                        ],
                    ),
                    // Kalibran keeps the eggs count for its own `30750-05` bypass.
                    KALIBRAN => match cond {
                        5 => Some("30750-01.htm"),
                        6 => Some(if ctx.quest_items_count(EGG_OF_DRAKE_KALIBRAN) < 20 {
                            "30750-03.htm"
                        } else {
                            "30750-04.htm"
                        }),
                        7 => Some("30750-06.htm"),
                        _ => None,
                    },
                    _ => None,
                };
                if let Some(page) = page {
                    htmltext = page.into();
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_started() {
            return;
        }
        match ctx.npc_id {
            // Toad Lord.
            20231 => {
                if ctx.has_quest_items(&[FAIRY_STONE_LIST]) {
                    if ctx.quest_items_count(TOAD_LORD_BACK_SKIN) < 10 && ctx.roll(10) < 3 {
                        give_counted(ctx, TOAD_LORD_BACK_SKIN, 10);
                    }
                } else if ctx.has_quest_items(&[DELUXE_FAIRY_STONE_LIST])
                    && ctx.quest_items_count(TOAD_LORD_BACK_SKIN) < 20
                    && ctx.roll(10) < 3
                {
                    give_counted(ctx, TOAD_LORD_BACK_SKIN, 20);
                }
            }
            20580 => egg_drop(
                ctx,
                SCALE_OF_DRAKE_EXARION,
                EGG_OF_DRAKE_EXARION,
                "If the eggs get taken, we're dead!",
            ),
            20233 => {
                if ctx.has_quest_items(&[SCALE_OF_DRAKE_ZWOV])
                    && ctx.quest_items_count(EGG_OF_DRAKE_ZWOV) < 20
                    && ctx.roll(10) < 5
                {
                    give_counted(ctx, EGG_OF_DRAKE_ZWOV, 20);
                }
            }
            20551 => egg_drop(
                ctx,
                SCALE_OF_DRAKE_KALIBRAN,
                EGG_OF_DRAKE_KALIBRAN,
                "Hey! Everybody watch the eggs!",
            ),
            20270 => egg_drop(
                ctx,
                SCALE_OF_WYVERN_SUZET,
                EGG_OF_WYVERN_SUZET,
                "I thought I'd caught one share... Whew!",
            ),
            20202 => {
                if ctx.has_quest_items(&[SCALE_OF_WYVERN_SHAMHAI])
                    && ctx.quest_items_count(EGG_OF_WYVERN_SHAMHAI) < 20
                    && ctx.roll(10) < 5
                {
                    give_counted(ctx, EGG_OF_WYVERN_SHAMHAI, 20);
                }
            }
            // The Hatu and the other Dragon Valley mobs break the deluxe stone.
            20589..=20599 => {
                if ctx.has_quest_items(&[DELUXE_FAIRY_STONE]) && ctx.roll(100) < 30 {
                    ctx.set_var("deluxestone", "2");
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
                    ctx.take_items(DELUXE_FAIRY_STONE, -1);
                    ctx.npc_say_text("The stone... the Elven stone... broke...");
                }
            }
            _ => {}
        }
    }
}

/// An egg (half the time, with the scale, under 20); otherwise the mob cries.
fn egg_drop(ctx: &mut QuestCtx, scale: i32, egg: i32, cry: &str) {
    if !ctx.has_quest_items(&[scale]) || ctx.quest_items_count(egg) >= 20 {
        return;
    }
    if ctx.roll(10) < 5 {
        give_counted(ctx, egg, 20);
    } else {
        ctx.npc_say_text(cry);
    }
}
