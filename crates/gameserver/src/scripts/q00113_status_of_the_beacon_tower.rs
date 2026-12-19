//! Status of the Beacon Tower (113) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00113_StatusOfTheBeaconTower/Q00113_StatusOfTheBeaconTower.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const MOIRA: i32 = 31979;
const TORRANT: i32 = 32016;
// Item
const BOX: i32 = 8086;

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
        &[MOIRA]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[MOIRA, TORRANT]
    }

    fn quest_items(&self) -> &[i32] {
        &[BOX]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        if event == "31979-02.htm" && ctx.is_created() && ctx.player_level() >= 40 {
            ctx.start_quest();
            ctx.give_items(BOX, 1);
        } else if event == "32016-02.htm" && ctx.has_quest_items(&[BOX]) {
            if !ctx.is_cond(1) {
                return Some(htmltext);
            }
            ctx.take_items(BOX, -1);
            ctx.give_adena(21578, true);
            ctx.add_exp_and_sp(76665, 5333);
            ctx.exit_quest(false, true);
        }

        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();

        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < 40 {
                    "31979-00.htm"
                } else {
                    "31979-01.htm"
                }
                .into();
            }
            state::STARTED => match ctx.npc_id {
                MOIRA => htmltext = "31979-03.htm".into(),
                TORRANT => htmltext = "32016-01.htm".into(),
                _ => {}
            },
            state::COMPLETED => htmltext = ctx.already_completed_html(),
            _ => {}
        }

        Some(htmltext)
    }
}
