//! Hiding Behind the Truth (25) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00025_HidingBehindTheTruth/Q00025_HidingBehindTheTruth.java`,
//! with the rules of aCis `Q025_HidingBehindTheTruth` and C4.
//!
//! The gem box is in the bookshelf the player opens last. All three shelves serve the
//! pages of 31535 for it.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const AGRIPEL: i32 = 31348;
const BENEDICT: i32 = 31349;
const WIZARD: i32 = 31522;
const TOMBSTONE: i32 = 31531;
const LIDIA: i32 = 31532;
const BOOKSHELF: i32 = 31533;
const BOOKSHELF2: i32 = 31534;
const BOOKSHELF3: i32 = 31535;
const BOOKSHELVES: [i32; 3] = [BOOKSHELF, BOOKSHELF2, BOOKSHELF3];
const COFFIN: i32 = 31536;
const TRIOLS_PAWN: i32 = 27218;

// Items
const EARRING_OF_BLESSING: i32 = 874;
const RING_OF_BLESSING: i32 = 905;
const NECKLACE_OF_BLESSING: i32 = 936;
const MAP_FOREST_OF_THE_DEAD: i32 = 7063;
const CONTRACT: i32 = 7066;
const DRESS: i32 = 7155;
const SUSPICIOUS_TOTEM: i32 = 7156;
const GEMSTONE_KEY: i32 = 7157;
const TOTEM_DOLL: i32 = 7158;

const PAWN_LIFE_MS: u64 = 120_000;
/// The pawn never dies: it gives up its doll at this HP.
const PAWN_SURRENDER_HP: f64 = 30.0;
const COFFIN_LOC: (i32, i32, i32) = (60104, -35820, -664);
const COFFIN_LIFE_MS: u64 = 20_000;
const REWARD_XP: i64 = 1_607_062;
/// How often Lidia only cries before she answers.
const LIDIAS_SOBS: i32 = 4;

/// Quest variable: the bookshelf with the gem box.
const GEM_BOX_SHELF: &str = "gem_box_shelf";
/// Quest variable: how often the player has waited for Lidia.
const SOBS_HEARD: &str = "sobs_heard";
/// NPC variable: the live NPC that this bookshelf or tombstone called last.
const CALLED_NPC: &str = "called_npc";

fn searched_shelf_var(shelf: i32) -> String {
    format!("searched_{shelf}")
}

fn pawn_loc(shelf: i32) -> (i32, i32, i32) {
    match shelf {
        BOOKSHELF => (47142, -35941, -1623),
        BOOKSHELF2 => (50055, -47020, -3396),
        _ => (59712, -47568, -2712),
    }
}

fn is_gem_box_shelf(ctx: &QuestCtx) -> bool {
    match ctx.get_int(GEM_BOX_SHELF) {
        // Players who called the pawn before all shelves counted: always the third.
        0 => ctx.cond() >= 7 && ctx.npc_id == BOOKSHELF3,
        shelf => ctx.npc_id == shelf,
    }
}

fn search_shelf(ctx: &mut QuestCtx) -> &'static str {
    let shelf = ctx.npc_id;
    let is_box_found = match ctx.cond() {
        6 if !ctx.is_set(GEM_BOX_SHELF) => {
            ctx.set_var(&searched_shelf_var(shelf), "1");
            let all_searched = BOOKSHELVES.iter().all(|&s| ctx.get_int(&searched_shelf_var(s)) == 1);
            if all_searched {
                ctx.set_var(GEM_BOX_SHELF, shelf.to_string());
                for shelf in BOOKSHELVES {
                    ctx.unset(&searched_shelf_var(shelf));
                }
                ctx.play_sound("AmdSound.dd_horror_02");
            }
            all_searched
        }
        6..=8 => is_gem_box_shelf(ctx),
        _ => false,
    };
    if is_box_found { "31535-02.htm" } else { "31533-02.htm" }
}

/// Triol's Pawn guards the box: one per bookshelf at a time, called again as often as
/// needed.
fn touch_gem_box(ctx: &mut QuestCtx) -> &'static str {
    if ctx.has_quest_items(&[TOTEM_DOLL]) {
        return "31535-04.htm";
    }
    let live_pawn = ctx.npc_var_int(CALLED_NPC);
    if !ctx.is_oid_dead(live_pawn) {
        return if ctx.script_value_of(live_pawn) == ctx.player {
            "31535-07.htm"
        } else {
            "31535-08.htm"
        };
    }
    let (x, y, z) = pawn_loc(ctx.npc_id);
    if let Some(pawn) = ctx.add_spawn(TRIOLS_PAWN, x, y, z, -1, false, PAWN_LIFE_MS) {
        let player = ctx.player;
        ctx.set_npc_var_int(CALLED_NPC, pawn);
        ctx.set_script_value_of(pawn, player);
        ctx.broadcast_npc_text(pawn, "That box was sealed by my master. Don't touch it!");
        ctx.npc_set_running(pawn);
        ctx.npc_attack(pawn, player);
    }
    ctx.set_cond(7, true);
    "31535-03.htm"
}

fn dig_out_the_coffin(ctx: &mut QuestCtx) {
    if ctx.is_cond(11) {
        ctx.set_cond(12, true);
    }
    if ctx.is_oid_dead(ctx.npc_var_int(CALLED_NPC)) {
        let (x, y, z) = COFFIN_LOC;
        if let Some(coffin) = ctx.add_spawn(COFFIN, x, y, z, -1, false, COFFIN_LIFE_MS) {
            ctx.set_npc_var_int(CALLED_NPC, coffin);
        }
    }
}

fn finish(ctx: &mut QuestCtx, second_jewel: i32, count: i64) {
    ctx.give_items(EARRING_OF_BLESSING, 1);
    ctx.give_items(second_jewel, count);
    ctx.take_items(MAP_FOREST_OF_THE_DEAD, -1);
    ctx.add_exp_and_sp(REWARD_XP, 0);
    ctx.unset("cond");
    ctx.exit_quest(false, true);
}

pub struct Q00025HidingBehindTheTruth;

impl QuestScript for Q00025HidingBehindTheTruth {
    fn id(&self) -> i32 {
        25
    }

    fn name(&self) -> &'static str {
        "Q00025_HidingBehindTheTruth"
    }

    fn description(&self) -> &'static str {
        "Hiding Behind the Truth"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00025_HidingBehindTheTruth"
    }

    fn start_npcs(&self) -> &[i32] {
        &[BENEDICT]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[
            AGRIPEL, BENEDICT, BOOKSHELF, BOOKSHELF2, BOOKSHELF3, WIZARD, LIDIA, TOMBSTONE, COFFIN,
        ]
    }

    fn attack_npcs(&self) -> &[i32] {
        &[TRIOLS_PAWN]
    }

    fn quest_items(&self) -> &[i32] {
        &[SUSPICIOUS_TOTEM, GEMSTONE_KEY, TOTEM_DOLL, DRESS]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        match event {
            "31349-02.htm" => {
                if ctx.is_created()
                    && ctx.player_level() >= 66
                    && ctx.other_quest_completed("Q00024_InhabitantsOfTheForestOfTheDead")
                {
                    ctx.start_quest();
                }
            }
            "31349-03.htm" => {
                if ctx.quest_items_count(SUSPICIOUS_TOTEM) > 0 {
                    htmltext = "31349-05.htm".into();
                } else if ctx.is_cond(1) {
                    ctx.set_cond(2, true);
                }
            }
            "31349-10.htm" => {
                if (1..=3).contains(&ctx.cond()) && ctx.has_quest_items(&[SUSPICIOUS_TOTEM]) {
                    ctx.set_cond(4, true);
                }
            }
            "31348-02.htm" => {
                if ctx.is_cond(4) && ctx.has_quest_items(&[SUSPICIOUS_TOTEM]) {
                    ctx.take_items(SUSPICIOUS_TOTEM, -1);
                }
            }
            "31348-07.htm" => {
                if ctx.is_cond(4) {
                    ctx.set_cond(5, true);
                    ctx.give_items(GEMSTONE_KEY, 1);
                }
            }
            "31522-04.htm" => {
                if ctx.is_cond(5) {
                    ctx.set_cond(6, true);
                }
            }
            "31533-02.htm" | "31534-02.htm" | "31535-02.htm" => {
                htmltext = search_shelf(ctx).into();
            }
            "31535-03.htm" => {
                let is_box_open = (6..=8).contains(&ctx.cond()) && is_gem_box_shelf(ctx);
                htmltext = if is_box_open { touch_gem_box(ctx) } else { "31535-06.htm" }.into();
            }
            "31535-05.htm" => {
                if ctx.is_cond(8) && is_gem_box_shelf(ctx) && ctx.has_quest_items(&[GEMSTONE_KEY]) {
                    ctx.give_items(CONTRACT, 1);
                    ctx.take_items(GEMSTONE_KEY, -1);
                    ctx.set_cond(9, true);
                }
            }
            "31532-02.htm" => {
                if ctx.is_cond(10) && ctx.has_quest_items(&[CONTRACT]) {
                    ctx.take_items(CONTRACT, -1);
                }
            }
            "31532-06.htm" => {
                if ctx.is_cond(10) {
                    ctx.set_cond(11, true);
                }
            }
            "31531-02.htm" => {
                if ctx.is_cond(11) || ctx.is_cond(12) {
                    dig_out_the_coffin(ctx);
                }
            }
            "31532-09.htm" | "31532-11.htm" => {
                let sobs = ctx.get_int(SOBS_HEARD);
                if ctx.is_cond(14) && sobs < LIDIAS_SOBS {
                    ctx.set_var(SOBS_HEARD, (sobs + 1).to_string());
                    ctx.play_sound("ChrSound.FDElf_Cry");
                    htmltext = "31532-10.htm".into();
                } else {
                    htmltext = "31532-11.htm".into();
                }
            }
            "31532-18.htm" => {
                if ctx.is_cond(14) {
                    ctx.set_cond(15, true);
                }
            }
            "31522-12.htm" => {
                if ctx.is_cond(15) {
                    ctx.set_cond(16, true);
                }
            }
            "31348-10.htm" => {
                if ctx.is_cond(16) && ctx.has_quest_items(&[TOTEM_DOLL]) {
                    ctx.take_items(TOTEM_DOLL, -1);
                }
            }
            "31348-15.htm" => {
                if ctx.is_cond(16) {
                    ctx.set_cond(17, true);
                }
            }
            "31348-16.htm" => {
                if ctx.is_cond(16) {
                    ctx.set_cond(18, true);
                }
            }
            "31532-20.htm" => {
                if ctx.is_cond(17) {
                    finish(ctx, RING_OF_BLESSING, 2);
                }
            }
            "31522-15.htm" => {
                if ctx.is_cond(18) {
                    finish(ctx, NECKLACE_OF_BLESSING, 1);
                }
            }
            _ => {}
        }

        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();

        let npc_id = ctx.npc_id;
        let id = ctx.state();
        let cond = ctx.cond();
        if id == state::COMPLETED {
            htmltext = ctx.already_completed_html();
        } else if id == state::CREATED {
            if npc_id == BENEDICT {
                htmltext = if ctx.other_quest_completed("Q00024_InhabitantsOfTheForestOfTheDead")
                    && ctx.player_level() >= 66
                {
                    "31349-01.htm"
                } else {
                    "31349-00.htm"
                }
                .into();
            }
        } else if id == state::STARTED {
            if npc_id == BENEDICT {
                if cond == 1 {
                    htmltext = "31349-02.htm".into();
                } else if cond == 2 || cond == 3 {
                    htmltext = "31349-04.htm".into();
                } else if cond == 4 {
                    htmltext = "31349-10.htm".into();
                }
            } else if npc_id == WIZARD {
                if (1..=3).contains(&cond) {
                    if ctx.has_quest_items(&[SUSPICIOUS_TOTEM]) {
                        htmltext = "31522-02.htm".into();
                    } else {
                        htmltext = "31522-01.htm".into();
                        ctx.set_cond(3, true);
                        ctx.give_items(SUSPICIOUS_TOTEM, 1);
                    }
                } else if cond == 5 {
                    htmltext = "31522-03.htm".into();
                } else if cond == 6 {
                    htmltext = "31522-04.htm".into();
                } else if cond == 9 {
                    htmltext = "31522-05.htm".into();
                    ctx.set_cond(10, true);
                } else if cond == 10 {
                    htmltext = "31522-05.htm".into();
                } else if cond == 15 {
                    htmltext = "31522-06.htm".into();
                } else if cond == 16 {
                    htmltext = "31522-13.htm".into();
                } else if cond == 17 {
                    htmltext = "31522-16.htm".into();
                } else if cond == 18 {
                    htmltext = "31522-14.htm".into();
                }
            } else if npc_id == AGRIPEL {
                if cond == 4 {
                    htmltext = "31348-01.htm".into();
                } else if cond == 5 {
                    htmltext = "31348-08.htm".into();
                } else if cond == 16 {
                    htmltext = "31348-09.htm".into();
                } else if cond == 17 {
                    // 17 names Hardin and 18 Lidia; cond 17 is the choice of Lidia.
                    htmltext = "31348-18.htm".into();
                } else if cond == 18 {
                    htmltext = "31348-17.htm".into();
                }
            } else if BOOKSHELVES.contains(&npc_id) {
                if cond == 6 && !ctx.is_set(GEM_BOX_SHELF) {
                    htmltext = if ctx.get_int(&searched_shelf_var(npc_id)) == 0 {
                        format!("{npc_id}-01.htm")
                    } else {
                        "31533-02.htm".into()
                    };
                } else if (6..=8).contains(&cond) {
                    htmltext = search_shelf(ctx).into();
                } else if cond >= 9 {
                    htmltext = "31535-06.htm".into();
                }
            } else if npc_id == LIDIA {
                if cond == 10 {
                    htmltext = "31532-01.htm".into();
                } else if cond == 11 || cond == 12 {
                    htmltext = "31532-06.htm".into();
                } else if cond == 13 {
                    htmltext = "31532-07.htm".into();
                    ctx.set_cond(14, false);
                    ctx.take_items(DRESS, -1);
                } else if cond == 14 {
                    htmltext = "31532-08.htm".into();
                } else if cond == 15 {
                    htmltext = "31532-18.htm".into();
                } else if cond == 17 {
                    htmltext = "31532-19.htm".into();
                } else if cond == 18 {
                    htmltext = "31532-21.htm".into();
                }
            } else if npc_id == TOMBSTONE {
                if cond == 11 || cond == 12 {
                    htmltext = "31531-01.htm".into();
                } else if cond == 13 {
                    htmltext = "31531-03.htm".into();
                }
            } else if npc_id == COFFIN && cond == 12 {
                htmltext = "31536-01.htm".into();
                ctx.give_items(DRESS, 1);
                ctx.set_cond(13, true);
                ctx.delete_npc();
            }
        }

        Some(htmltext)
    }

    fn on_attack(&self, ctx: &mut QuestCtx) {
        let is_callers_own_hit = !ctx.attack_is_summon() && ctx.npc_script_value() == ctx.player;
        if is_callers_own_hit
            && ctx.has_qs()
            && ctx.is_cond(7)
            && ctx.npc_current_hp(ctx.npc) <= PAWN_SURRENDER_HP
        {
            ctx.set_cond(8, true);
            ctx.npc_say_text(
                "You've ended my immortal life! You're protected by the feudal lord, aren't you?",
            );
            ctx.give_items(TOTEM_DOLL, 1);
            ctx.delete_npc();
        }
    }
}
