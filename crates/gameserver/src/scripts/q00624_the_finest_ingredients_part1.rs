//! The Finest Ingredients - Part 1 (624) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00624_TheFinestIngredientsPart1/Q00624_TheFinestIngredientsPart1.java`.
//!
//! One departure from CT_0: after a kill, Java checks the party member's
//! new item against the *killer's* other two counts for cond 2, so a party
//! member could stall at 50/50/50. The port checks the member's own counts
//! (the same for a solo player).

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const JEREMY: i32 = 31521;
// Monsters
const NEPENTHES: i32 = 21319;
const ATROX: i32 = 21321;
const ATROXSPAWN: i32 = 21317;
const BANDERSNATCH: i32 = 21314;
// Items
const TRUNK_OF_NEPENTHES: i32 = 7202;
const FOOT_OF_BANDERSNATCHLING: i32 = 7203;
const SECRET_SPICE: i32 = 7204;
const ICE_CRYSTAL: i32 = 7080;
const SOY_SAUCE_JAR: i32 = 7205;
const ITEMS: [i32; 3] = [TRUNK_OF_NEPENTHES, FOOT_OF_BANDERSNATCHLING, SECRET_SPICE];
const MIN_LEVEL: i32 = 73;

/// Kill: one `item` for a random party member at cond 1 until it has
/// `needed`; cond 2 once all three are at `needed`.
fn collect(ctx: &mut QuestCtx, item: i32, needed: i64) {
    let Some(member) = ctx.random_party_member_state(1, 3) else {
        return;
    };
    ctx.retarget(member);
    if ctx.quest_items_count(item) < needed {
        ctx.give_items(item, 1);
        if ITEMS.iter().all(|&i| ctx.quest_items_count(i) >= needed) {
            ctx.set_cond(2, true);
        } else {
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}

pub struct Q00624TheFinestIngredientsPart1;

impl QuestScript for Q00624TheFinestIngredientsPart1 {
    fn id(&self) -> i32 {
        624
    }

    fn name(&self) -> &'static str {
        "Q00624_TheFinestIngredientsPart1"
    }

    fn description(&self) -> &'static str {
        "The Finest Ingredients - Part 1"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00624_TheFinestIngredientsPart1"
    }

    fn start_npcs(&self) -> &[i32] {
        &[JEREMY]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[JEREMY]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[NEPENTHES, ATROX, ATROXSPAWN, BANDERSNATCH]
    }

    fn quest_items(&self) -> &[i32] {
        &[TRUNK_OF_NEPENTHES, FOOT_OF_BANDERSNATCHLING, SECRET_SPICE]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        if event == "31521-02.htm" && ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
            ctx.start_quest();
        } else if event == "31521-05.htm" {
            if ITEMS.iter().all(|&i| ctx.quest_items_count(i) >= 50) {
                for item in ITEMS {
                    ctx.take_items(item, -1);
                }
                ctx.give_items(ICE_CRYSTAL, 1);
                ctx.give_items(SOY_SAUCE_JAR, 1);
                ctx.exit_quest(true, true);
            } else {
                ctx.set_cond(1, false);
                htmltext = "31521-07.htm".into();
            }
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < MIN_LEVEL { "31521-03.htm" } else { "31521-01.htm" }.into();
            }
            state::STARTED => match ctx.cond() {
                1 => htmltext = "31521-06.htm".into(),
                2 => {
                    htmltext = if ITEMS.iter().all(|&i| ctx.quest_items_count(i) >= 50) { "31521-04.htm" } else { "31521-07.htm" }.into();
                }
                _ => {}
            },
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        match ctx.npc_id {
            NEPENTHES => collect(ctx, TRUNK_OF_NEPENTHES, 50),
            ATROX | ATROXSPAWN => collect(ctx, SECRET_SPICE, 50),
            BANDERSNATCH => collect(ctx, FOOT_OF_BANDERSNATCHLING, 50),
            _ => {}
        }
    }
}
