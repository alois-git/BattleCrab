//! Quest 648: An Ice Merchant's Dream.
//!
//! Rafforty buys or trades the ice crystals. At the Ice Shelf a player can carve a Silver
//! Ice Crystal into a Black one.
//!
//! `exCond` holds the target in its tens digit (1 to 4) and the strokes so far in its ones
//! digit (chisel 1, hammer 2). The carving succeeds if the ones digit plus the value of the
//! final tool (knife 0, file 2) equals the tens digit.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const RAFFORTY: i32 = 32020;
const ICE_SHELF: i32 = 32023;
// Items
const SILVER_HEMOCYTE: i32 = 8057;
const SILVER_ICE_CRYSTAL: i32 = 8077;
const BLACK_ICE_CRYSTAL: i32 = 8078;
const MIN_LEVEL: i32 = 53;
const THE_OTHER_SIDE_OF_TRUTH: &str = "Q00115_TheOtherSideOfTruth";
/// `32020-17<key>`: price item, count, reward.
const REWARDS: [(char, i32, i64, i32); 7] = [
    ('a', SILVER_ICE_CRYSTAL, 23, 1894), // Crafted Leather
    ('b', SILVER_ICE_CRYSTAL, 6, 1881),  // Coarse Bone Powder
    ('c', SILVER_ICE_CRYSTAL, 8, 1880),  // Steel
    ('d', BLACK_ICE_CRYSTAL, 1800, 729), // Scroll: Enchant Weapon (A-Grade)
    ('e', BLACK_ICE_CRYSTAL, 240, 730),  // Scroll: Enchant Armor (A-Grade)
    ('f', BLACK_ICE_CRYSTAL, 500, 947),  // Scroll: Enchant Weapon (B-Grade)
    ('g', BLACK_ICE_CRYSTAL, 80, 948),   // Scroll: Enchant Armor (B-Grade)
];
/// Monster, silver crystal chance and hemocyte chance (cond 2), of
/// 1,000,000.
const CHANCES: [(i32, i32, i32); 16] = [
    (22080, 285000, 48000), // Massive Maze Bandersnatch
    (22081, 443000, 0),     // Lost Watcher
    (22082, 510000, 0),     // Elder Lost Watcher
    (22084, 477000, 49000), // Panthera
    (22085, 420000, 43000), // Lost Gargoyle
    (22086, 490000, 50000), // Lost Gargoyle Youngling
    (22087, 787000, 81000), // Pronghorn Spirit
    (22088, 480000, 49000), // Pronghorn
    (22089, 550000, 56000), // Ice Tarantula
    (22090, 570000, 58000), // Frost Tarantula
    (22092, 623000, 0),     // Frost Iron Golem
    (22093, 910000, 93000), // Lost Buffalo
    (22094, 553000, 57000), // Frost Buffalo
    (22096, 593000, 61000), // Ursus
    (22097, 693000, 71000), // Lost Yeti
    (22098, 717000, 74000), // Frost Yeti
];
const KILL_NPCS: [i32; 16] = {
    let mut ids = [0; 16];
    let mut i = 0;
    while i < 16 {
        ids[i] = CHANCES[i].0;
        i += 1;
    }
    ids
};

pub struct Q00648AnIceMerchantsDream;

impl QuestScript for Q00648AnIceMerchantsDream {
    fn id(&self) -> i32 {
        648
    }

    fn name(&self) -> &'static str {
        "Q00648_AnIceMerchantsDream"
    }

    fn description(&self) -> &'static str {
        "An Ice Merchant's Dream"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00648_AnIceMerchantsDream"
    }

    fn start_npcs(&self) -> &[i32] {
        &[RAFFORTY, ICE_SHELF]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[RAFFORTY, ICE_SHELF]
    }

    fn kill_npcs(&self) -> &[i32] {
        &KILL_NPCS
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "32020-04.htm" => {
                if ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
                    ctx.start_quest();
                }
            }
            "32020-05.htm" => {
                if ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
                    ctx.set_state(state::STARTED);
                    ctx.set_cond(2, false);
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ACCEPT);
                }
            }
            "32020-14.htm" | "32020-15.htm" => {
                let black = ctx.quest_items_count(BLACK_ICE_CRYSTAL);
                let silver = ctx.quest_items_count(SILVER_ICE_CRYSTAL);
                if silver + black > 0 {
                    ctx.take_items(BLACK_ICE_CRYSTAL, -1);
                    ctx.take_items(SILVER_ICE_CRYSTAL, -1);
                    ctx.give_adena(silver * 300 + black * 1200, true);
                } else {
                    htmltext = "32020-16a.htm".into();
                }
            }
            "32020-20.htm" | "32020-22.htm" => ctx.exit_quest(true, true),
            _ if event.starts_with("32020-17") => {
                // Nothing happens for an unknown reward.
                let key = event.chars().nth(8)?;
                let &(_, price, count, reward) = REWARDS.iter().find(|r| r.0 == key)?;
                if ctx.quest_items_count(price) >= count {
                    ctx.take_items(price, count);
                    ctx.reward_items(reward, 1);
                } else {
                    htmltext = "32020-15a.htm".into();
                }
            }
            "32023-05.htm" => {
                if ctx.get_int("exCond") == 0 {
                    let target = (ctx.roll(4) + 1) * 10;
                    ctx.set_var("exCond", target.to_string());
                }
            }
            _ if event.starts_with("32023-06-") => {
                let ex_cond = ctx.get_int("exCond");
                if ex_cond > 0 {
                    htmltext = "32023-06.htm".into();
                    let stroke = if event.ends_with("chisel") { 1 } else { 2 };
                    ctx.set_var("exCond", (ex_cond + stroke).to_string());
                    ctx.play_sound(QuestSound::ITEMSOUND_BROKEN_KEY);
                    ctx.take_items(SILVER_ICE_CRYSTAL, 1);
                }
            }
            _ if event.starts_with("32023-07-") => {
                let ex_cond = ctx.get_int("exCond");
                if ex_cond > 0 {
                    let target = ex_cond / 10;
                    let finish = if event.ends_with("knife") { 0 } else { 2 };
                    if target == ex_cond - target * 10 + finish {
                        htmltext = "32023-07.htm".into();
                        ctx.play_sound(QuestSound::ITEMSOUND_ENCHANT_SUCCESS);
                        ctx.reward_items(BLACK_ICE_CRYSTAL, 1);
                    } else {
                        htmltext = "32023-08.htm".into();
                        ctx.play_sound(QuestSound::ITEMSOUND_ENCHANT_FAILED);
                    }
                    ctx.set_var("exCond", "0");
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        let rafforty = ctx.npc_id == RAFFORTY;
        match ctx.state() {
            state::CREATED => {
                htmltext = if !rafforty {
                    "32023-01.htm"
                } else if ctx.player_level() < MIN_LEVEL {
                    "32020-01.htm"
                } else if ctx.other_quest_completed(THE_OTHER_SIDE_OF_TRUTH) {
                    "32020-02.htm"
                } else {
                    "32020-03.htm"
                }
                .into();
            }
            state::STARTED => {
                if rafforty {
                    let has_crystal =
                        ctx.has_at_least_one_quest_item(&[SILVER_ICE_CRYSTAL, BLACK_ICE_CRYSTAL]);
                    if ctx.other_quest_completed(THE_OTHER_SIDE_OF_TRUTH) {
                        htmltext = if has_crystal {
                            "32020-11.htm"
                        } else {
                            "32020-09.htm"
                        }
                        .into();
                        if ctx.is_cond(1) {
                            ctx.set_cond(2, true);
                        }
                    } else {
                        htmltext = if has_crystal {
                            "32020-10.htm"
                        } else {
                            "32020-08.htm"
                        }
                        .into();
                    }
                } else if !ctx.has_quest_items(&[SILVER_ICE_CRYSTAL]) {
                    htmltext = "32023-02.htm".into();
                } else if ctx.get_int("exCond") % 10 == 0 {
                    htmltext = "32023-03.htm".into();
                    ctx.set_var("exCond", "0");
                } else {
                    htmltext = "32023-04.htm".into();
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
        let Some(&(_, silver, hemocyte)) = CHANCES.iter().find(|c| c.0 == ctx.npc_id) else {
            return;
        };
        if ctx.roll(1_000_000) < silver {
            ctx.give_items(SILVER_ICE_CRYSTAL, 1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
        if ctx.is_cond(2) && hemocyte > 0 && ctx.roll(1_000_000) < hemocyte {
            ctx.give_items(SILVER_HEMOCYTE, 1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}
