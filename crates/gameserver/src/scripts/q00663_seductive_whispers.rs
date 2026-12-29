//! Quest 663: Seductive Whispers.
//!
//! Wilbert's card game. Each draw is a Sun (1) or Moon (2) card with a number from 1 to 5,
//! stored in `stateEx` as suit * 10 + number. A draw wins if the suits are equal and the
//! numbers add up to 5, or if the suits differ and one of the cards is a 5.
//!
//! `state` holds the round in its tens and the step in its ones: 1 idle, 4 ready, 5 the
//! player's draw, 6 Wilbert's draw, 7 a round won. 1005 and 1006 are the practice game for
//! one bead.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const WILBERT: i32 = 30846;
// Items
const SPIRIT_BEAD: i32 = 8766;
const ADENA: i32 = 57;
const ENCHANT_WEAPON_A: i32 = 729;
const ENCHANT_ARMOR_A: i32 = 730;
const ENCHANT_WEAPON_B: i32 = 947;
const ENCHANT_ARMOR_B: i32 = 948;
const ENCHANT_WEAPON_C: i32 = 951;
const ENCHANT_WEAPON_D: i32 = 955;
const MIN_LEVEL: i32 = 50;
const RECIPES: [i32; 10] = [2353, 4963, 4967, 5000, 5001, 5002, 5004, 5005, 5006, 5007];
const BLADES: [i32; 10] = [2115, 4104, 4108, 4114, 4115, 4116, 4118, 4119, 4120, 4121];
// Monsters: every one drops a bead (chance 1,000,000 of 1,000,000).
const KILL_NPCS: [i32; 27] = [
    20674, 20678, 20954, 20955, 20956, 20957, 20958, 20959, 20960, 20961, 20962, 20963, 20974,
    20975, 20976, 20996, 20997, 20998, 20999, 21000, 21001, 21002, 21006, 21007, 21008, 21009,
    21010,
];

/// The card a `stateEx` value names, for the pages' card pictures.
fn card_pic(card: i32) -> String {
    match card {
        0 => "No such card".into(),
        11..=15 => format!("<font color=\"ff453d\"> Sun Card: {} </font>", card - 10),
        21..=25 => format!("<font color=\"fff802\"> Moon Card: {} </font>", card - 20),
        _ => "null".into(),
    }
}

/// The page with both cards filled in.
fn card_page(ctx: &QuestCtx, html: &str, old_card: i32, new_card: i32) -> String {
    ctx.get_htm(html)
        .replace("%card1pic%", &card_pic(old_card))
        .replace("%card2pic%", &card_pic(new_card))
        .replace("%name%", &ctx.player_name())
}

/// A draw: `(suit, number, card)` with suit 1–2 and number 1–5.
fn draw(ctx: &mut QuestCtx) -> (i32, i32, i32) {
    let suit = ctx.roll(2) + 1;
    let number = ctx.roll(5) + 1;
    (suit, number, suit * 10 + number)
}

/// The grand prize for winning round 7.
fn grand_prize(ctx: &mut QuestCtx) {
    ctx.reward_items(ADENA, 2384000);
    ctx.reward_items(ENCHANT_WEAPON_A, 1);
    ctx.reward_items(ENCHANT_ARMOR_A, 1);
    ctx.reward_items(ENCHANT_ARMOR_A, 1);
}

fn set_int(ctx: &mut QuestCtx, var: &str, value: i32) {
    ctx.set_var(var, value.to_string());
}

pub struct Q00663SeductiveWhispers;

impl QuestScript for Q00663SeductiveWhispers {
    fn id(&self) -> i32 {
        663
    }

    fn name(&self) -> &'static str {
        "Q00663_SeductiveWhispers"
    }

    fn description(&self) -> &'static str {
        "Seductive Whispers"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00663_SeductiveWhispers"
    }

    fn start_npcs(&self) -> &[i32] {
        &[WILBERT]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[WILBERT]
    }

    fn kill_npcs(&self) -> &[i32] {
        &KILL_NPCS
    }

    fn quest_items(&self) -> &[i32] {
        &[SPIRIT_BEAD]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        let state = ctx.get_int("state");
        match event {
            "30846-03.htm" => {
                if ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
                    ctx.start_quest();
                    set_int(ctx, "state", 1);
                }
            }
            "30846-09.htm" => {
                if state % 10 <= 4 {
                    if state / 10 < 1 {
                        if ctx.quest_items_count(SPIRIT_BEAD) >= 50 {
                            ctx.take_items(SPIRIT_BEAD, 50);
                            set_int(ctx, "state", 5);
                        } else {
                            htmltext = "30846-10.htm".into();
                        }
                    } else {
                        set_int(ctx, "state", state / 10 * 10 + 5);
                        set_int(ctx, "stateEx", 0);
                        htmltext = "30846-09a.htm".into();
                    }
                }
            }
            "30846-14.htm" => {
                if state % 10 == 5 && state / 1000 == 0 {
                    let held = ctx.get_int("stateEx");
                    let (held_number, held_suit) = (held % 10, held / 10);
                    let (suit, number, card) = draw(ctx);
                    let round = state / 10;
                    let wins = if suit == held_suit {
                        let sum = number + held_number;
                        sum % 5 == 0 && sum != 10
                    } else {
                        number == 5 || held_number == 5
                    };
                    if wins {
                        if state % 100 / 10 >= 7 {
                            set_int(ctx, "state", 4);
                            set_int(ctx, "stateEx", 0);
                            grand_prize(ctx);
                            htmltext = card_page(ctx, "30846-14.htm", held, card);
                        } else {
                            set_int(ctx, "state", state / 10 * 10 + 7);
                            htmltext = card_page(ctx, "30846-13.htm", held, card)
                                .replace("%wincount%", &(round + 1).to_string());
                        }
                    } else {
                        set_int(ctx, "state", state / 10 * 10 + 6);
                        set_int(ctx, "stateEx", card);
                        htmltext = card_page(ctx, "30846-12.htm", held, card);
                    }
                }
            }
            "30846-19.htm" => {
                if state % 10 == 6 && state / 1000 == 0 {
                    let held = ctx.get_int("stateEx");
                    let (held_number, held_suit) = (held % 10, held / 10);
                    let (suit, number, card) = draw(ctx);
                    if suit == held_suit {
                        // This adds the suit instead of the number, as in the original
                        // script.
                        let sum = suit + held_number;
                        if sum % 5 == 0 && sum != 10 {
                            set_int(ctx, "state", 1);
                            set_int(ctx, "stateEx", 0);
                            htmltext = card_page(ctx, "30846-19.htm", held, card);
                        } else {
                            set_int(ctx, "state", state / 10 * 10 + 5);
                            set_int(ctx, "stateEx", card);
                            htmltext = card_page(ctx, "30846-18.htm", held, card);
                        }
                    } else if number == 5 || held_number == 5 {
                        set_int(ctx, "state", 1);
                        set_int(ctx, "stateEx", 0);
                        htmltext = card_page(ctx, "30846-19.htm", held, card);
                    } else {
                        set_int(ctx, "state", state / 10 * 10 + 5);
                        set_int(ctx, "stateEx", card);
                        htmltext = card_page(ctx, "30846-18.htm", held, card);
                    }
                }
            }
            "30846-20.htm" => {
                if state % 10 == 7 && state / 1000 == 0 {
                    set_int(ctx, "state", (state / 10 + 1) * 10 + 4);
                    set_int(ctx, "stateEx", 0);
                }
            }
            "30846-21.htm" => {
                if ctx.is_started() && state % 10 == 7 && state / 1000 == 0 {
                    match state / 10 {
                        0 => ctx.reward_items(ADENA, 40000),
                        1 => ctx.reward_items(ADENA, 80000),
                        2 => {
                            ctx.reward_items(ADENA, 110000);
                            ctx.reward_items(ENCHANT_WEAPON_D, 1);
                        }
                        3 => {
                            ctx.reward_items(ADENA, 199000);
                            ctx.reward_items(ENCHANT_WEAPON_C, 1);
                        }
                        4 => {
                            ctx.reward_items(ADENA, 388000);
                            let recipe = RECIPES[ctx.roll(RECIPES.len() as i32) as usize];
                            ctx.reward_items(recipe, 1);
                        }
                        5 => {
                            ctx.reward_items(ADENA, 675000);
                            let blade = BLADES[ctx.roll(BLADES.len() as i32) as usize];
                            ctx.reward_items(blade, 1);
                        }
                        6 => {
                            ctx.reward_items(ADENA, 1284000);
                            ctx.reward_items(ENCHANT_WEAPON_B, 1);
                            ctx.reward_items(ENCHANT_ARMOR_B, 1);
                            ctx.reward_items(ENCHANT_WEAPON_B, 1);
                            ctx.reward_items(ENCHANT_ARMOR_B, 1);
                        }
                        _ => {}
                    }
                    set_int(ctx, "state", 1);
                    set_int(ctx, "stateEx", 0);
                }
            }
            "30846-22.htm" => {
                if state % 10 == 1 {
                    if ctx.has_quest_items(&[SPIRIT_BEAD]) {
                        set_int(ctx, "state", 1005);
                        ctx.take_items(SPIRIT_BEAD, 1);
                    } else {
                        htmltext = "30846-22a.htm".into();
                    }
                }
            }
            "30846-25.htm" | "30846-29.htm" => {
                // The practice game: 1005 is the player's draw, 1006 Wilbert's.
                let players_draw = event == "30846-25.htm";
                if state == if players_draw { 1005 } else { 1006 } {
                    let held = ctx.get_int("stateEx");
                    let (held_number, held_suit) = (held % 10, held / 10);
                    let (suit, number, card) = draw(ctx);
                    let (win_page, lose_page, next) = if players_draw {
                        ("30846-25.htm", "30846-24.htm", 1006)
                    } else {
                        ("30846-29.htm", "30846-28.htm", 1005)
                    };
                    let (wins, paid) = if suit == held_suit {
                        let sum = number + held_number;
                        let five = sum % 5 == 0 && sum != 10;
                        (five, five)
                    } else if players_draw {
                        // This tests the held suit instead of the number, as in the
                        // original script.
                        let five = number == 5 || held_suit == 5;
                        (five, five)
                    } else {
                        // Wilbert's other-suit five ends the game unpaid.
                        (number == 5 || held_number == 5, false)
                    };
                    if wins {
                        set_int(ctx, "state", 1);
                        set_int(ctx, "stateEx", 0);
                        if paid {
                            ctx.reward_items(ADENA, 800);
                            htmltext = card_page(ctx, win_page, held, card)
                                .replace("%card1%", &held_number.to_string());
                        } else {
                            htmltext = card_page(ctx, win_page, held, card);
                        }
                    } else {
                        set_int(ctx, "state", next);
                        set_int(ctx, "stateEx", card);
                        htmltext = card_page(ctx, lose_page, held, card);
                    }
                }
            }
            "30846-30.htm" => {
                if ctx.is_started() {
                    ctx.exit_quest(true, true);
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
                htmltext = if ctx.player_level() < MIN_LEVEL {
                    "30846-02.htm"
                } else {
                    "30846-01.htm"
                }
                .into()
            }
            state::STARTED => {
                let state = ctx.get_int("state");
                if state < 4 {
                    htmltext = if ctx.has_quest_items(&[SPIRIT_BEAD]) {
                        "30846-05.htm"
                    } else {
                        "30846-04.htm"
                    }
                    .into();
                } else if state % 10 == 4 {
                    htmltext = "30846-05a.htm".into();
                } else if state % 10 == 5 {
                    htmltext = "30846-11.htm".into();
                } else if state % 10 == 6 {
                    htmltext = "30846-15.htm".into();
                } else if state % 10 == 7 {
                    if state % 100 / 10 >= 7 {
                        grand_prize(ctx);
                        htmltext = "30846-17.htm".into();
                    } else {
                        htmltext = ctx
                            .get_htm("30846-16.htm")
                            .replace("%wincount%", &(state / 10 + 1).to_string());
                    }
                } else if state == 1005 {
                    htmltext = "30846-23.htm".into();
                } else if state == 1006 {
                    htmltext = "30846-26.htm".into();
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let Some(member) = ctx.random_party_member_state(-1, 3) else {
            return;
        };
        ctx.retarget(member);
        if ctx.is_started() && ctx.roll(1_000_000) < 1_000_000 {
            ctx.give_items(SPIRIT_BEAD, 1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}
