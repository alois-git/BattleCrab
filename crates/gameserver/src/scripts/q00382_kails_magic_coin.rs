//! Kail's Magic Coin (382) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00382_KailsMagicCoin/Q00382_KailsMagicCoin.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const VERGARA: i32 = 30687;
// Monsters
const FALLEN_ORC: i32 = 21017;
const FALLEN_ORC_ARCHER: i32 = 21019;
const FALLEN_ORC_SHAMAN: i32 = 21020;
const FALLEN_ORC_CAPTAIN: i32 = 21022;
// Items
const ROYAL_MEMBERSHIP: i32 = 5898;
const SILVER_BASILISK: i32 = 5961;
const GOLD_GOLEM: i32 = 5962;
const BLOOD_DRAGON: i32 = 5963;
const MIN_LEVEL: i32 = 55;

pub struct Q00382KailsMagicCoin;

impl QuestScript for Q00382KailsMagicCoin {
    fn id(&self) -> i32 {
        382
    }

    fn name(&self) -> &'static str {
        "Q00382_KailsMagicCoin"
    }

    fn description(&self) -> &'static str {
        "Kail's Magic Coin"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00382_KailsMagicCoin"
    }

    fn start_npcs(&self) -> &[i32] {
        &[VERGARA]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[VERGARA]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[FALLEN_ORC, FALLEN_ORC_ARCHER, FALLEN_ORC_SHAMAN, FALLEN_ORC_CAPTAIN]
    }

    fn quest_items(&self) -> &[i32] {
        &[SILVER_BASILISK, GOLD_GOLEM, BLOOD_DRAGON]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return Some(event.to_string());
        }
        if event == "30687-03.htm"
            && ctx.is_created()
            && ctx.player_level() >= MIN_LEVEL
            && ctx.has_quest_items(&[ROYAL_MEMBERSHIP])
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
                htmltext = if ctx.player_level() < MIN_LEVEL || !ctx.has_quest_items(&[ROYAL_MEMBERSHIP]) {
                    "30687-01.htm"
                } else {
                    "30687-02.htm"
                }
                .into();
            }
            state::STARTED => htmltext = "30687-04.htm".into(),
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_cond(1) || !ctx.has_quest_items(&[ROYAL_MEMBERSHIP]) {
            return;
        }
        if ctx.roll(10) < 1 {
            let coin = match ctx.npc_id {
                FALLEN_ORC => SILVER_BASILISK,
                FALLEN_ORC_ARCHER => GOLD_GOLEM,
                FALLEN_ORC_SHAMAN => BLOOD_DRAGON,
                _ => SILVER_BASILISK + ctx.roll(3),
            };
            ctx.give_items(coin, 1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}
