//! Sweetest Venom (324) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00324_SweetestVenom/Q00324_SweetestVenom.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const ASTARON: i32 = 30351;
// Monsters
const PROWLER: i32 = 20034;
const VENOMOUS_SPIDER: i32 = 20038;
const ARACHNID_TRACKER: i32 = 20043;
// Item
const VENOM_SAC: i32 = 1077;
const MIN_LEVEL: i32 = 18;

/// Drop chances, of 1,000,000.
fn chance(npc_id: i32) -> i32 {
    match npc_id {
        PROWLER => 220_000,
        VENOMOUS_SPIDER => 230_000,
        _ => 250_000,
    }
}

pub struct Q00324SweetestVenom;

impl QuestScript for Q00324SweetestVenom {
    fn id(&self) -> i32 {
        324
    }

    fn name(&self) -> &'static str {
        "Q00324_SweetestVenom"
    }

    fn description(&self) -> &'static str {
        "Sweetest Venom"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00324_SweetestVenom"
    }

    fn start_npcs(&self) -> &[i32] {
        &[ASTARON]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[ASTARON]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[PROWLER, VENOMOUS_SPIDER, ARACHNID_TRACKER]
    }

    fn quest_items(&self) -> &[i32] {
        &[VENOM_SAC]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return Some(event.to_string());
        }
        if event == "30351-04.htm"
            && ctx.is_created()
            && ctx.player_level() >= MIN_LEVEL
        {
            ctx.start_quest();
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < MIN_LEVEL { "30351-02.htm" } else { "30351-03.htm" }.into();
            }
            state::STARTED => {
                if ctx.is_cond(1) {
                    htmltext = "30351-05.htm".into();
                } else {
                    htmltext = "30351-06.htm".into();
                    ctx.take_items(VENOM_SAC, -1);
                    ctx.give_adena(5810, true);
                    ctx.exit_quest(true, true);
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_cond(1) {
            return;
        }
        if ctx.roll(1_000_000) < chance(ctx.npc_id) {
            ctx.give_items(VENOM_SAC, 1);
            if ctx.quest_items_count(VENOM_SAC) < 10 {
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            } else {
                ctx.set_cond(2, true);
            }
        }
    }
}
