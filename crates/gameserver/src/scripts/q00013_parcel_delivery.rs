//! Parcel Delivery (13) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00013_ParcelDelivery/Q00013_ParcelDelivery.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const FUNDIN: i32 = 31274;
const VULCAN: i32 = 31539;
// Item
const PACKAGE: i32 = 7263;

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
        &[FUNDIN]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[FUNDIN, VULCAN]
    }

    fn quest_items(&self) -> &[i32] {
        &[PACKAGE]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        if event == "31274-2.htm" && ctx.is_created() && ctx.player_level() >= 74 {
            ctx.start_quest();
            ctx.give_items(PACKAGE, 1);
        } else if event == "31539-1.htm" && ctx.is_started() && ctx.has_quest_items(&[PACKAGE]) {
            ctx.take_items(PACKAGE, -1);
            ctx.give_adena(82656, true);
            ctx.exit_quest(false, true);
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < 74 {
                    "31274-1.htm"
                } else {
                    "31274-0.htm"
                }
                .into();
            }
            state::STARTED => match ctx.npc_id {
                FUNDIN => htmltext = "31274-2.htm".into(),
                VULCAN => htmltext = "31539-0.htm".into(),
                _ => {}
            },
            state::COMPLETED => htmltext = ctx.already_completed_html(),
            _ => {}
        }
        Some(htmltext)
    }
}
