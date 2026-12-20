//! Selina AI — CT_0 port of `dist/game/data/scripts/ai/others/Selina/Selina.java`.
//!
//! The Golden Ram mercenaries' healer (31556) sells buffs for Golden Ram
//! Coins; the coins are taken once her cast lands.

use crate::game_loop::quests::{QuestCtx, QuestScript};

const SELINA: i32 = 31556;
const GOLDEN_RAM_BADGE_RECRUIT: i32 = 7246;
const GOLDEN_RAM_BADGE_SOLDIER: i32 = 7247;
const GOLDEN_RAM_COIN: i32 = 7251;

/// `(skill id, skill level, coin cost)`.
const BUFFS: [(i32, i32, i64); 8] = [
    (4359, 2, 2), // Focus
    (4360, 2, 2), // Death Whisper
    (4345, 3, 3), // Might
    (4355, 2, 3), // Acumen
    (4352, 1, 3), // Berserker Spirit
    (4354, 2, 3), // Vampiric Rage
    (4356, 1, 6), // Empower
    (4357, 2, 6), // Haste
];

fn buff(skill_id: i32) -> Option<(i32, i32, i64)> {
    BUFFS.into_iter().find(|b| b.0 == skill_id)
}

pub struct Selina;

impl QuestScript for Selina {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "Selina"
    }
    fn html_dir(&self) -> &'static str {
        "ai/others/Selina"
    }
    fn start_npcs(&self) -> &[i32] {
        &[SELINA]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[SELINA]
    }
    fn first_talk_npcs(&self) -> &[i32] {
        &[SELINA]
    }
    fn spell_finished_npcs(&self) -> &[i32] {
        &[SELINA]
    }
    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        match event.parse::<i32>().ok().and_then(buff) {
            Some((skill, level, cost)) => {
                if ctx.quest_items_count(GOLDEN_RAM_COIN) >= cost {
                    let (npc, player) = (ctx.npc, ctx.player);
                    ctx.npc_cast(npc, player, skill, level);
                    return None;
                }
            }
            None => tracing::warn!("Selina AI: player {} sent invalid bypass: {event}", ctx.player),
        }
        Some("31556-02.html".into())
    }

    fn on_first_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        Some(
            if ctx.has_quest_items(&[GOLDEN_RAM_BADGE_SOLDIER]) {
                "31556-08.html"
            } else if ctx.has_quest_items(&[GOLDEN_RAM_BADGE_RECRUIT]) {
                "31556-01.html"
            } else {
                "31556-09.html"
            }
            .into(),
        )
    }

    fn on_spell_finished(&self, ctx: &mut QuestCtx, skill_id: i32) {
        if ctx.player != 0
            && let Some((_, _, cost)) = buff(skill_id)
        {
            ctx.take_items(GOLDEN_RAM_COIN, cost);
        }
    }
}
