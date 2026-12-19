//! Deliver Goods (153) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00153_DeliverGoods/Q00153_DeliverGoods.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const JACKSON: i32 = 30002;
const SILVIA: i32 = 30003;
const ARNOLD: i32 = 30041;
const RANT: i32 = 30054;
// Items
const DELIVERY_LIST: i32 = 1012;
const HEAVY_WOOD_BOX: i32 = 1013;
const CLOTH_BUNDLE: i32 = 1014;
const CLAY_POT: i32 = 1015;
const JACKSON_RECEIPT: i32 = 1016;
const SILVIA_RECEIPT: i32 = 1017;
const RANT_RECEIPT: i32 = 1018;
// Rewards
const SOULSHOT_NO_GRADE: i32 = 1835;
const RING_OF_KNOWLEDGE: i32 = 875;

pub struct Q00153DeliverGoods;

impl QuestScript for Q00153DeliverGoods {
    fn id(&self) -> i32 {
        153
    }
    fn name(&self) -> &'static str {
        "Q00153_DeliverGoods"
    }
    fn description(&self) -> &'static str {
        "Deliver Goods"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00153_DeliverGoods"
    }
    fn start_npcs(&self) -> &[i32] {
        &[ARNOLD]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[JACKSON, SILVIA, ARNOLD, RANT]
    }
    fn quest_items(&self) -> &[i32] {
        &[
            DELIVERY_LIST,
            HEAVY_WOOD_BOX,
            CLOTH_BUNDLE,
            CLAY_POT,
            JACKSON_RECEIPT,
            SILVIA_RECEIPT,
            RANT_RECEIPT,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        if event == "30041-02.htm" && ctx.is_created() && ctx.player_level() >= 2 {
            ctx.start_quest();
            ctx.give_items(DELIVERY_LIST, 1);
            ctx.give_items(CLAY_POT, 1);
            ctx.give_items(CLOTH_BUNDLE, 1);
            ctx.give_items(HEAVY_WOOD_BOX, 1);
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < 2 {
                    "30041-00.htm"
                } else {
                    "30041-01.htm"
                }
                .into();
            }
            state::STARTED => match ctx.npc_id {
                ARNOLD => {
                    if ctx.is_cond(1) {
                        htmltext = "30041-03.htm".into();
                    } else if ctx.is_cond(2) {
                        htmltext = "30041-04.htm".into();
                        ctx.take_items(DELIVERY_LIST, -1);
                        ctx.take_items(JACKSON_RECEIPT, -1);
                        ctx.take_items(SILVIA_RECEIPT, -1);
                        ctx.take_items(RANT_RECEIPT, -1);
                        ctx.give_items(RING_OF_KNOWLEDGE, 1);
                        ctx.give_items(RING_OF_KNOWLEDGE, 1);
                        ctx.add_exp_and_sp(600, 0);
                        ctx.exit_quest(false, true);
                    }
                }
                JACKSON => {
                    if ctx.has_quest_items(&[HEAVY_WOOD_BOX]) {
                        htmltext = "30002-01.htm".into();
                        ctx.take_items(HEAVY_WOOD_BOX, -1);
                        ctx.give_items(JACKSON_RECEIPT, 1);
                        if ctx.has_quest_items(&[SILVIA_RECEIPT, RANT_RECEIPT]) {
                            ctx.set_cond(2, true);
                        } else {
                            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                        }
                    } else {
                        htmltext = "30002-02.htm".into();
                    }
                }
                SILVIA => {
                    if ctx.has_quest_items(&[CLOTH_BUNDLE]) {
                        htmltext = "30003-01.htm".into();
                        ctx.take_items(CLOTH_BUNDLE, -1);
                        ctx.give_items(SILVIA_RECEIPT, 1);
                        ctx.give_items(SOULSHOT_NO_GRADE, 3);
                        if ctx.has_quest_items(&[JACKSON_RECEIPT, RANT_RECEIPT]) {
                            ctx.set_cond(2, true);
                        } else {
                            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                        }
                    } else {
                        htmltext = "30003-02.htm".into();
                    }
                }
                RANT => {
                    if ctx.has_quest_items(&[CLAY_POT]) {
                        htmltext = "30054-01.htm".into();
                        ctx.take_items(CLAY_POT, -1);
                        ctx.give_items(RANT_RECEIPT, 1);
                        if ctx.has_quest_items(&[JACKSON_RECEIPT, SILVIA_RECEIPT]) {
                            ctx.set_cond(2, true);
                        } else {
                            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                        }
                    } else {
                        htmltext = "30054-02.htm".into();
                    }
                }
                _ => {}
            },
            state::COMPLETED => htmltext = ctx.already_completed_html(),
            _ => {}
        }
        Some(htmltext)
    }
}
