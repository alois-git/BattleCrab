//! Status of the Beacon Tower (113) — batch 1 placeholder, CT_0 port pending
//! (`dist/game/data/scripts/quests/Q00113_StatusOfTheBeaconTower/Q00113_StatusOfTheBeaconTower.java`).

use crate::game_loop::quests::{QuestCtx, QuestScript};

pub struct Q00113StatusOfTheBeaconTower;

impl QuestScript for Q00113StatusOfTheBeaconTower {
    fn id(&self) -> i32 {
        113
    }

    fn name(&self) -> &'static str {
        "Q00113_StatusOfTheBeaconTower"
    }

    fn description(&self) -> &'static str {
        "Status of the Beacon Tower"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00113_StatusOfTheBeaconTower"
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
