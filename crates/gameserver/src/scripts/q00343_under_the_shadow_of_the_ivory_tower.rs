//! Quest 343: Under the Shadow of the Ivory Tower.
//!
//! Mages collect nebulite orbs. Cema buys them, Icarus trades ectoplasm for prizes, and
//! Trumpin flips coins. Marsha plays rock-paper-scissors, at most 25 games. Hunting makes
//! more games possible.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};

// NPCs
const CEMA: i32 = 30834;
const ICARUS: i32 = 30835;
const MARSHA: i32 = 30934;
const TRUMPIN: i32 = 30935;
// Monsters
const MANASHEN_GARGOYLE: i32 = 20563;
const ENCHANTED_MONSTER_EYE: i32 = 20564;
const ENCHANTED_STONE_GOLEM: i32 = 20565;
const ENCHANTED_IRON_GOLEM: i32 = 20566;
// Items
const ORB: i32 = 4364;
const ECTOPLASM: i32 = 4365;
const MIN_LEVEL: i32 = 40;
const ORB_PRICE: i64 = 120;
const MAX_GAMES: i32 = 25;

/// The mage classes, the only ones the quest talks to.
const WIZARDS: [i32; 20] = [
    10, 11, 12, 13, 14, 25, 26, 27, 28, 38, 39, 40, 41, 94, 95, 96, 103, 104, 110, 111,
];

/// Pages shown as they are once the quest is started.
const STARTED_PAGES: [&str; 13] = [
    "30834-09.htm",
    "30834-09a.htm",
    "30834-09b.htm",
    "30834-10.htm",
    "30834-11a.htm",
    "30834-06a.htm",
    "30835-04.htm",
    "30835-05.htm",
    "30934-03a.htm",
    "30935-01.htm",
    "30935-01a.htm",
    "30935-01b.htm",
    "30935-02a.htm",
];

fn is_wizard(ctx: &QuestCtx) -> bool {
    WIZARDS.contains(&ctx.player_class_id())
}

/// `'a' + n` as a page suffix.
fn letter(n: i32) -> char {
    char::from(b'a' + n as u8)
}

fn give_icarus_reward(ctx: &mut QuestCtx) {
    let chance = ctx.roll(1000);
    let (item, count) = if chance < 120 {
        (955, 1) // Scroll: Enchant Weapon (Grade D)
    } else if chance < 170 {
        (951, 1) // Scroll: Enchant Weapon (Grade C)
    } else if chance < 330 {
        (2511, i64::from(ctx.roll(200) + 401)) // Spiritshot: C-grade
    } else if chance < 560 {
        (2510, i64::from(ctx.roll(200) + 401)) // Spiritshot: D-grade
    } else if chance < 562 {
        (316, 1) // Blood of Saints
    } else if chance < 579 {
        (630, 1) // Square Shield
    } else if chance < 580 {
        (188, 1) // Ghost Staff
    } else if chance < 582 {
        (885, 1) // Ring of Ages
    } else if chance < 583 {
        (103, 1) // Tower Shield
    } else if chance < 585 {
        (917, 1) // Necklace of Mermaid
    } else {
        (736, 1) // Scroll of Escape
    };
    ctx.give_items(item, count);
}

pub struct Q00343UnderTheShadowOfTheIvoryTower;

impl QuestScript for Q00343UnderTheShadowOfTheIvoryTower {
    fn id(&self) -> i32 {
        343
    }

    fn name(&self) -> &'static str {
        "Q00343_UnderTheShadowOfTheIvoryTower"
    }

    fn description(&self) -> &'static str {
        "Under the Shadow of the Ivory Tower"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00343_UnderTheShadowOfTheIvoryTower"
    }

    fn start_npcs(&self) -> &[i32] {
        &[CEMA]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[CEMA, ICARUS, MARSHA, TRUMPIN]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[
            MANASHEN_GARGOYLE,
            ENCHANTED_MONSTER_EYE,
            ENCHANTED_STONE_GOLEM,
            ENCHANTED_IRON_GOLEM,
        ]
    }

    fn quest_items(&self) -> &[i32] {
        &[ORB]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() || !is_wizard(ctx) {
            return None;
        }
        let started = ctx.is_started();
        let htmltext: String = match event {
            "30834-04.htm" | "30834-04a.htm" => {
                if !ctx.is_created() || ctx.player_level() < MIN_LEVEL {
                    return None;
                }
                event.into()
            }
            "accept" => {
                if !ctx.is_created() || ctx.player_level() < MIN_LEVEL {
                    return None;
                }
                ctx.start_quest();
                ctx.set_var("games", "0");
                "30834-05.htm".into()
            }
            "sell" => {
                if !started {
                    return None;
                }
                let orbs = ctx.quest_items_count(ORB);
                if orbs < 1 {
                    "30834-08a.htm".into()
                } else {
                    ctx.take_items(ORB, -1);
                    ctx.give_adena(orbs * ORB_PRICE, true);
                    "30834-08.htm".into()
                }
            }
            "quit" => {
                if !started {
                    return None;
                }
                ctx.exit_quest(true, true);
                "30834-11.htm".into()
            }
            "give" => {
                if !started {
                    return None;
                }
                if !ctx.has_quest_items(&[ECTOPLASM]) {
                    "30835-02.htm".into()
                } else {
                    ctx.take_items(ECTOPLASM, 1);
                    give_icarus_reward(ctx);
                    "30835-03.htm".into()
                }
            }
            "play" => {
                if !started {
                    return None;
                }
                if ctx.get_int("games") >= MAX_GAMES {
                    "30934-05.htm".into()
                } else if ctx.quest_items_count(ORB) < 10 {
                    "30934-06.htm".into()
                } else {
                    ctx.take_items(ORB, 10);
                    ctx.set_var("hand", "3");
                    "30934-07.htm".into()
                }
            }
            "start" => {
                // Marsha shows a hint about her hand, true or not.
                if !started || ctx.get_int("hand") != 3 {
                    return None;
                }
                let chance = ctx.roll(100);
                let hint = ctx.roll(3);
                let suffix = letter(hint);
                if chance < 20 {
                    let games = ctx.get_int("games") + 4;
                    ctx.set_var("games", games.to_string());
                    ctx.set_var("hand", hint.to_string());
                    format!("30934-08{suffix}.htm")
                } else if chance < 50 {
                    let games = ctx.get_int("games") + 4;
                    ctx.set_var("games", games.to_string());
                    let hand = if ctx.roll_bool() {
                        hint
                    } else {
                        (hint + 1) % 3
                    };
                    ctx.set_var("hand", hand.to_string());
                    format!("30934-09{suffix}.htm")
                } else {
                    let hand = ctx.roll(3);
                    ctx.set_var("hand", hand.to_string());
                    "30934-10.htm".into()
                }
            }
            "scissors" | "rock" | "paper" => {
                let hand = ctx.get_int("hand");
                if !started || hand > 2 {
                    return None;
                }
                let choice = match event {
                    "scissors" => 0,
                    "rock" => 1,
                    _ => 2,
                };
                if hand == choice {
                    ctx.give_items(ORB, 10);
                } else if hand == (choice + 2) % 3 {
                    ctx.give_items(ORB, 20);
                }
                ctx.set_var("hand", "4");
                format!("30934-{}{}.htm", 11 + choice, letter(hand))
            }
            "flip" => {
                if !started {
                    return None;
                }
                if ctx.quest_items_count(ORB) < 10 {
                    "30935-03.htm".into()
                } else {
                    let coin = ctx.roll(2);
                    ctx.set_var("coin", coin.to_string());
                    "30935-04.htm".into()
                }
            }
            "heads" | "tails" => {
                let coin = ctx.get_int("coin");
                if !started || coin > 1 || !ctx.is_set("coin") {
                    return None;
                }
                if ctx.quest_items_count(ORB) < 10 {
                    return Some("30935-03.htm".into());
                }
                ctx.set_var("coin", "2");
                let heads = event == "heads";
                if coin != if heads { 0 } else { 1 } {
                    ctx.take_items(ORB, 10);
                    ctx.set_var("streak", "0");
                    return Some(
                        if heads {
                            "30935-06.htm"
                        } else {
                            "30935-07.htm"
                        }
                        .into(),
                    );
                }
                let streak = ctx.get_int("streak");
                let base = if heads { "30935-05" } else { "30935-08" };
                if streak >= 4 {
                    ctx.give_items(ORB, 310);
                    ctx.set_var("streak", "0");
                    format!("{base}d.htm")
                } else {
                    ctx.set_var("streak", (streak + 1).to_string());
                    if streak == 0 {
                        format!("{base}.htm")
                    } else {
                        format!("{base}{}.htm", letter(streak - 1))
                    }
                }
            }
            "collect" => {
                let streak = ctx.get_int("streak");
                if !started || streak < 1 {
                    return None;
                }
                const PRIZES: [i64; 4] = [10, 30, 70, 150];
                ctx.give_items(ORB, PRIZES[(streak - 1).min(3) as usize]);
                ctx.set_var("streak", "0");
                ctx.set_var("coin", "2");
                if streak == 1 {
                    "30935-09.htm".into()
                } else {
                    format!("30935-09{}.htm", letter(streak - 2))
                }
            }
            "again" => {
                if !started {
                    return None;
                }
                ctx.set_var("streak", "0");
                "30935-10.htm".into()
            }
            _ if STARTED_PAGES.contains(&event) => {
                if !started {
                    return None;
                }
                event.into()
            }
            _ => return None,
        };
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        ctx.ensure_qs();
        let mut htmltext = ctx.no_quest_html();
        let wizard = is_wizard(ctx);
        let started = ctx.is_started();
        match ctx.npc_id {
            CEMA => {
                if ctx.is_created() {
                    htmltext = if !wizard {
                        "30834-01.htm"
                    } else if ctx.player_level() < MIN_LEVEL {
                        "30834-02.htm"
                    } else {
                        "30834-03.htm"
                    }
                    .into();
                } else if started {
                    htmltext = if ctx.has_quest_items(&[ORB]) {
                        "30834-07.htm"
                    } else {
                        "30834-06.htm"
                    }
                    .into();
                }
            }
            ICARUS if started && wizard => htmltext = "30835-01.htm".into(),
            MARSHA if started && wizard => {
                if ctx.get_int("games") == 0 {
                    ctx.set_var("games", "1");
                    htmltext = "30934-03.htm".into();
                } else {
                    htmltext = "30934-04.htm".into();
                }
            }
            TRUMPIN if started && wizard => {
                ctx.set_var("streak", "0");
                htmltext = "30935-01.htm".into();
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_cond(1) {
            return;
        }
        if !is_wizard(ctx) || ctx.roll_bool() {
            return;
        }
        ctx.give_items(ORB, 1);
        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        let games = ctx.get_int("games");
        if games > 1 && ctx.roll(100) < 10 {
            ctx.set_var("games", (games - 1).to_string());
        }
    }
}
