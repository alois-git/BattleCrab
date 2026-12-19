//! Parcel Delivery (13) — batch 1 placeholder, CT_0 port pending
//! (`dist/game/data/scripts/quests/Q00013_ParcelDelivery/Q00013_ParcelDelivery.java`).

use crate::game_loop::quests::{QuestCtx, QuestScript};

pub struct Q00013ParcelDelivery;

impl QuestScript for Q00013ParcelDelivery {
    fn id(&self) -> i32 {
        13
    }

    fn name(&self) -> &'static str {
        "Q00013_ParcelDelivery"
    }

    fn description(&self) -> &'static str {
        "Parcel Delivery"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00013_ParcelDelivery"
    }

    fn start_npcs(&self) -> &[i32] {
        &[]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[]
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        Some(ctx.no_quest_html())
    }
}
