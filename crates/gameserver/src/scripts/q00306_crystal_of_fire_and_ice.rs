//! Quest 306: Crystals of Fire and Ice.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPC
const KATERINA: i32 = 30004;
// Items
const FLAME_SHARD: i32 = 1020;
const ICE_SHARD: i32 = 1021;
const MIN_LEVEL: i32 = 17;
/// Droplist (npcId, itemId, chance of 1,000,000).
const DROPLIST: [(i32, i32, i32); 6] = [
    (20109, FLAME_SHARD, 300_000),
    (20110, ICE_SHARD, 300_000),
    (20112, FLAME_SHARD, 400_000),
    (20113, ICE_SHARD, 400_000),
    (20114, FLAME_SHARD, 500_000),
    (20115, ICE_SHARD, 500_000),
];

pub struct Q00306CrystalOfFireAndIce;

impl QuestScript for Q00306CrystalOfFireAndIce {
    fn id(&self) -> i32 {
        306
    }

    fn name(&self) -> &'static str {
        "Q00306_CrystalOfFireAndIce"
    }

    fn description(&self) -> &'static str {
        "Crystals of Fire and Ice"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00306_CrystalOfFireAndIce"
    }

    fn start_npcs(&self) -> &[i32] {
        &[KATERINA]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[KATERINA]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[20109, 20110, 20112, 20113, 20114, 20115]
    }

    fn quest_items(&self) -> &[i32] {
        &[FLAME_SHARD, ICE_SHARD]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return Some(event.to_string());
        }
        if event == "30004-03.htm" && ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
            ctx.start_quest();
        } else if event == "30004-06.htm" && ctx.is_started() {
            ctx.exit_quest(true, true);
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < MIN_LEVEL {
                    "30004-01.htm"
                } else {
                    "30004-02.htm"
                }
                .into();
            }
            state::STARTED => {
                let total_items =
                    ctx.quest_items_count(FLAME_SHARD) + ctx.quest_items_count(ICE_SHARD);
                if total_items == 0 {
                    htmltext = "30004-04.htm".into();
                } else {
                    htmltext = "30004-05.htm".into();
                    ctx.take_items(FLAME_SHARD, -1);
                    ctx.take_items(ICE_SHARD, -1);
                    let mut reward = total_items * 30;
                    if !ctx.alt_villages_rep_quest_reward() && total_items >= 10 {
                        reward += 5000;
                    }
                    ctx.give_adena(reward, true);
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
        if let Some(&(_, item, chance)) = DROPLIST.iter().find(|d| d.0 == ctx.npc_id)
            && ctx.roll(1_000_000) < chance
        {
            ctx.give_items(item, 1);
        }
    }
}
