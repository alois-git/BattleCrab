//! Quest 662: A Game of Cards.
//!
//! Klump's card game. For 50 Red Gems the player gets five cards with 14 possible faces,
//! turns them over one at a time and is paid for pairs, triples and fours.
//!
//! `state` packs cards 1 to 4 with two digits each, card 1 in the lowest. `stateEx` packs
//! card 5 and, in its hundreds, a bit mask of the cards turned over so far.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const KLUMP: i32 = 30845;
// Items
const RED_GEM: i32 = 8765;
const EW_S: i32 = 959;
const EW_A: i32 = 729;
const EW_B: i32 = 947;
const EW_C: i32 = 951;
const EW_D: i32 = 955;
const EA_D: i32 = 956;
const ZIGGO_GEMSTONE: i32 = 8868;
const MIN_LEVEL: i32 = 61;
/// The card faces; 0 is a face-down card.
const CARDS: [&str; 15] = [
    "?", "!", "=", "T", "V", "O", "P", "S", "E", "H", "A", "R", "D", "I", "N",
];
/// Monster and its gem chance of 1,000,000.
const CHANCES: [(i32, i32); 40] = [
    (18001, 500000), // Blood Queen
    (20672, 350000), // Trives
    (20673, 350000), // Falibati
    (20674, 350000), // Doom Knight
    (20677, 350000), // Tulben
    (20955, 350000), // Ghostly Warrior
    (20958, 350000), // Death Agent
    (20959, 350000), // Dark Guard
    (20961, 350000), // Bloody Knight
    (20962, 350000), // Bloody Priest
    (20965, 350000), // Chimera Piece
    (20966, 350000), // Changed Creation
    (20968, 350000), // Nonexistant Man
    (20972, 350000), // Shaman of Ancient Times
    (20973, 350000), // Forgotten Ancient People
    (21002, 350000), // Doom Scout
    (21004, 350000), // Dismal Pole
    (21006, 350000), // Doom Servant
    (21008, 350000), // Doom Archer
    (21010, 350000), // Doom Warrior
    (21109, 350000), // Hames Orc Scout
    (21112, 350000), // Hames Orc Footman
    (21114, 350000), // Cursed Guardian
    (21116, 350000), // Hames Orc Overlord
    (21278, 350000), // Antelope
    (21279, 350000), // Antelope
    (21280, 350000), // Antelope
    (21281, 350000), // Antelope
    (21286, 350000), // Buffalo
    (21287, 350000), // Buffalo
    (21288, 350000), // Buffalo
    (21289, 350000), // Buffalo
    (21508, 350000), // Splinter Stakato
    (21510, 350000), // Splinter Stakato Soldier
    (21513, 350000), // Needle Stakato
    (21515, 350000), // Needle Stakato Soldier
    (21520, 350000), // Eye of Splendor
    (21526, 350000), // Wisdom of Splendor
    (21530, 350000), // Victory of Splendor
    (21535, 350000), // Signet of Splendor
];
const KILL_NPCS: [i32; 40] = {
    let mut ids = [0; 40];
    let mut i = 0;
    while i < 40 {
        ids[i] = CHANCES[i].0;
        i += 1;
    }
    ids
};

/// A face from 1 to 14, from a roll of 1 to 70.
fn deal_card(ctx: &mut QuestCtx) -> i32 {
    let card = ctx.roll(70) + 1;
    if card >= 57 {
        card - 56
    } else if card >= 43 {
        card - 42
    } else if card >= 29 {
        card - 28
    } else if card >= 15 {
        card - 14
    } else {
        card
    }
}

/// The five cards (unpacked from `state`/`stateEx`) and the turned mask.
fn unpack(state: i32, state_ex: i32) -> ([i32; 5], i32) {
    let cards = [
        state % 100,
        (state % 10000) / 100,
        (state % 1000000) / 10000,
        (state % 100000000) / 1000000,
        state_ex % 100,
    ];
    (cards, state_ex / 100)
}

/// Fill the table's `%FontColorN%`/`%CellN%`: face-down cards show `?` in
/// yellow, turned ones their face in red.
fn show_cards(mut html: String, cards: [i32; 5], turned: i32) -> String {
    for (i, &card) in cards.iter().enumerate() {
        let bit = 1 << i;
        let up = turned % (bit * 2) >= bit;
        let face = if up {
            CARDS.get(card as usize).copied().unwrap_or("null")
        } else {
            CARDS[0]
        };
        html = html
            .replace(
                &format!("%FontColor{}%", i + 1),
                if up { "ff6f6f" } else { "ffff00" },
            )
            .replace(&format!("%Cell{}%", i + 1), face);
    }
    html
}

/// The score of the hand. Each card that matches card 1 counts 10. A later match counts 1
/// if card 1 has already matched something, 10 otherwise. Each card counts only once. `i8`
/// holds the cards already matched.
fn score(cards: [i32; 5]) -> i32 {
    let [i1, i2, i3, i4, i5] = cards;
    let (mut i6, mut i8) = (0, 0);
    if !cards.iter().all(|c| (1..=14).contains(c)) {
        return 0;
    }
    if i1 == i2 {
        i6 += 10;
        i8 += 8;
    }
    if i1 == i3 {
        i6 += 10;
        i8 += 4;
    }
    if i1 == i4 {
        i6 += 10;
        i8 += 2;
    }
    if i1 == i5 {
        i6 += 10;
        i8 += 1;
    }
    if i6 % 100 < 10 {
        if i8 % 16 < 8 {
            if i8 % 8 < 4 && i2 == i3 {
                i6 += 10;
                i8 += 4;
            }
            if i8 % 4 < 2 && i2 == i4 {
                i6 += 10;
                i8 += 2;
            }
            if i8 % 2 < 1 && i2 == i5 {
                i6 += 10;
                i8 += 1;
            }
        }
    } else if i6 % 10 == 0 && i8 % 16 < 8 {
        if i8 % 8 < 4 && i2 == i3 {
            i6 += 1;
            i8 += 4;
        }
        if i8 % 4 < 2 && i2 == i4 {
            i6 += 1;
            i8 += 2;
        }
        if i8 % 2 < 1 && i2 == i5 {
            i6 += 1;
            i8 += 1;
        }
    }
    if i6 % 100 < 10 {
        if i8 % 8 < 4 {
            if i8 % 4 < 2 && i3 == i4 {
                i6 += 10;
                i8 += 2;
            }
            if i8 % 2 < 1 && i3 == i5 {
                i6 += 10;
                i8 += 1;
            }
        }
    } else if i6 % 10 == 0 && i8 % 8 < 4 {
        if i8 % 4 < 2 && i3 == i4 {
            i6 += 1;
            i8 += 2;
        }
        if i8 % 2 < 1 && i3 == i5 {
            i6 += 1;
            i8 += 1;
        }
    }
    if i6 % 100 < 10 {
        if i8 % 4 < 2 && i8 % 2 < 1 && i4 == i5 {
            i6 += 10;
        }
    } else if i6 % 10 == 0 && i8 % 4 < 2 && i8 % 2 < 1 && i4 == i5 {
        i6 += 1;
    }
    i6
}

pub struct Q00662AGameOfCards;

impl QuestScript for Q00662AGameOfCards {
    fn id(&self) -> i32 {
        662
    }

    fn name(&self) -> &'static str {
        "Q00662_AGameOfCards"
    }

    fn description(&self) -> &'static str {
        "A Game of Cards"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00662_AGameOfCards"
    }

    fn start_npcs(&self) -> &[i32] {
        &[KLUMP]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[KLUMP]
    }

    fn kill_npcs(&self) -> &[i32] {
        &KILL_NPCS
    }

    fn quest_items(&self) -> &[i32] {
        &[RED_GEM]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        let state = ctx.get_int("state");
        let state_ex = ctx.get_int("stateEx");
        let fresh_table = state == 0 && state_ex == 0;
        match event {
            "30845-03.htm" => {
                if ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
                    ctx.start_quest();
                    ctx.set_var("state", "0");
                    ctx.set_var("stateEx", "0");
                }
            }
            "30845-04.htm" => {
                if fresh_table && ctx.quest_items_count(RED_GEM) >= 50 {
                    htmltext = "30845-05.htm".into();
                }
            }
            "30845-07.htm" => {
                if ctx.is_started() {
                    ctx.exit_quest(true, true);
                }
            }
            "30845-11.htm" => {
                if fresh_table && ctx.quest_items_count(RED_GEM) >= 50 {
                    let cards: Vec<i32> = (0..5).map(|_| deal_card(ctx)).collect();
                    let packed = cards[3] * 1000000 + cards[2] * 10000 + cards[1] * 100 + cards[0];
                    ctx.set_var("state", packed.to_string());
                    ctx.set_var("stateEx", cards[4].to_string());
                    ctx.take_items(RED_GEM, 50);
                }
            }
            "First" | "Second" | "Third" | "Fourth" | "Fifth" => {
                let (cards, mut turned) = unpack(state, state_ex);
                let card = ["First", "Second", "Third", "Fourth", "Fifth"]
                    .iter()
                    .position(|&e| e == event)
                    .unwrap_or(0);
                let bit = 1 << card;
                if turned % (bit * 2) < bit {
                    turned += bit;
                }
                if turned % 32 < 31 {
                    ctx.set_var("stateEx", (turned * 100 + cards[4]).to_string());
                    htmltext = ctx.get_htm("30845-12.htm");
                } else {
                    let page = match score(cards) {
                        40 => {
                            ctx.give_items(ZIGGO_GEMSTONE, 43);
                            ctx.give_items(EW_S, 3);
                            ctx.give_items(EW_A, 1);
                            Some("30845-13.htm")
                        }
                        30 => {
                            ctx.give_items(EW_S, 2);
                            ctx.give_items(EW_C, 2);
                            Some("30845-14.htm")
                        }
                        21 | 12 => {
                            ctx.give_items(EW_A, 1);
                            ctx.give_items(EW_B, 2);
                            ctx.give_items(EW_D, 1);
                            Some("30845-15.htm")
                        }
                        20 => {
                            ctx.give_items(EW_C, 2);
                            Some("30845-16.htm")
                        }
                        11 => {
                            ctx.give_items(EW_C, 1);
                            Some("30845-17.htm")
                        }
                        10 => {
                            ctx.give_items(EA_D, 2);
                            Some("30845-18.htm")
                        }
                        0 => Some("30845-19.htm"),
                        _ => None,
                    };
                    if let Some(page) = page {
                        htmltext = ctx.get_htm(page);
                    }
                    ctx.set_var("state", "0");
                    ctx.set_var("stateEx", "0");
                }
                htmltext = show_cards(htmltext, cards, turned);
            }
            "30845-20.htm" => {
                if ctx.quest_items_count(RED_GEM) < 50 {
                    htmltext = "30845-21.htm".into();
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
                    "30845-02.htm"
                } else {
                    "30845-01.htm"
                }
                .into()
            }
            state::STARTED => {
                let state = ctx.get_int("state");
                let state_ex = ctx.get_int("stateEx");
                if state == 0 && state_ex == 0 {
                    htmltext = if ctx.quest_items_count(RED_GEM) < 50 {
                        "30845-04.htm"
                    } else {
                        "30845-05.htm"
                    }
                    .into();
                } else if state != 0 && state_ex != 0 {
                    let (cards, turned) = unpack(state, state_ex);
                    htmltext = show_cards(ctx.get_htm("30845-11a.htm"), cards, turned);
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
        if !ctx.is_started() {
            return;
        }
        let chance = CHANCES
            .iter()
            .find(|c| c.0 == ctx.npc_id)
            .map_or(0, |c| c.1);
        if ctx.roll(1_000_000) < chance {
            ctx.give_items(RED_GEM, 1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}
