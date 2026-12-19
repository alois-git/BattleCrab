//! Miner's Favor (5) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00005_MinersFavor/Q00005_MinersFavor.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const BOLTER: i32 = 30554;
const SHARI: i32 = 30517;
const GARITA: i32 = 30518;
const REED: i32 = 30520;
const BRUNON: i32 = 30526;
// Items
const BOLTERS_LIST: i32 = 1547;
const MINING_BOOTS: i32 = 1548;
const MINERS_PICK: i32 = 1549;
const BOOMBOOM_POWDER: i32 = 1550;
const REDSTONE_BEER: i32 = 1551;
const BOLTERS_SMELLY_SOCKS: i32 = 1552;
// Reward
const NECKLACE: i32 = 906;

pub struct Q00005MinersFavor;

/// Hand out one of the four errand items; cond 2 once the other three are
/// held too, else the item-get sound.
fn give_errand_item(ctx: &mut QuestCtx, item: i32, others: &[i32]) {
    ctx.give_items(item, 1);
    if ctx.has_quest_items(others) {
        ctx.set_cond(2, true);
    } else {
        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
    }
}

impl QuestScript for Q00005MinersFavor {
    fn id(&self) -> i32 {
        5
    }

    fn name(&self) -> &'static str {
        "Q00005_MinersFavor"
    }

    fn description(&self) -> &'static str {
        "Miner's Favor"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00005_MinersFavor"
    }

    fn start_npcs(&self) -> &[i32] {
        &[BOLTER]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[BOLTER, SHARI, GARITA, REED, BRUNON]
    }

    fn quest_items(&self) -> &[i32] {
        &[
            BOLTERS_LIST,
            MINING_BOOTS,
            MINERS_PICK,
            BOOMBOOM_POWDER,
            REDSTONE_BEER,
            BOLTERS_SMELLY_SOCKS,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        if event == "30554-03.htm" && ctx.is_created() && ctx.player_level() >= 2 {
            ctx.start_quest();
            ctx.give_items(BOLTERS_LIST, 1);
            ctx.give_items(BOLTERS_SMELLY_SOCKS, 1);
        } else if event == "30526-02.htm"
            && ctx.is_cond(1)
            && ctx.has_quest_items(&[BOLTERS_SMELLY_SOCKS])
        {
            ctx.take_items(BOLTERS_SMELLY_SOCKS, -1);
            give_errand_item(ctx, MINERS_PICK, &[MINING_BOOTS, BOOMBOOM_POWDER, REDSTONE_BEER]);
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < 2 {
                    "30554-01.htm"
                } else {
                    "30554-02.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    BOLTER => {
                        if cond == 1 {
                            htmltext = "30554-04.htm".into();
                        } else if cond == 2 {
                            htmltext = "30554-06.htm".into();
                            ctx.take_items(BOLTERS_LIST, -1);
                            ctx.take_items(BOOMBOOM_POWDER, -1);
                            ctx.take_items(MINERS_PICK, -1);
                            ctx.take_items(MINING_BOOTS, -1);
                            ctx.take_items(REDSTONE_BEER, -1);
                            ctx.give_items(NECKLACE, 1);
                            ctx.exit_quest(false, true);
                        }
                    }
                    SHARI => {
                        if cond == 1 && !ctx.has_quest_items(&[BOOMBOOM_POWDER]) {
                            htmltext = "30517-01.htm".into();
                            give_errand_item(
                                ctx,
                                BOOMBOOM_POWDER,
                                &[MINING_BOOTS, MINERS_PICK, REDSTONE_BEER],
                            );
                        } else {
                            htmltext = "30517-02.htm".into();
                        }
                    }
                    GARITA => {
                        if cond == 1 && !ctx.has_quest_items(&[MINING_BOOTS]) {
                            htmltext = "30518-01.htm".into();
                            give_errand_item(
                                ctx,
                                MINING_BOOTS,
                                &[MINERS_PICK, BOOMBOOM_POWDER, REDSTONE_BEER],
                            );
                        } else {
                            htmltext = "30518-02.htm".into();
                        }
                    }
                    REED => {
                        if cond == 1 && !ctx.has_quest_items(&[REDSTONE_BEER]) {
                            htmltext = "30520-01.htm".into();
                            give_errand_item(
                                ctx,
                                REDSTONE_BEER,
                                &[MINING_BOOTS, MINERS_PICK, BOOMBOOM_POWDER],
                            );
                        } else {
                            htmltext = "30520-02.htm".into();
                        }
                    }
                    BRUNON => {
                        htmltext = if cond == 1 && !ctx.has_quest_items(&[MINERS_PICK]) {
                            "30526-01.htm"
                        } else {
                            "30526-03.htm"
                        }
                        .into();
                    }
                    _ => {}
                }
            }
            state::COMPLETED => htmltext = ctx.already_completed_html(),
            _ => {}
        }
        Some(htmltext)
    }
}
