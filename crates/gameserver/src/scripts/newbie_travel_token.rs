//! Newbie Travel Token AI — CT_0 port of
//! `dist/game/data/scripts/ai/others/NewbieTravelToken/NewbieTravelToken.java`.
//!
//! The Newbie Guides teleport a level 20 or lower character to another
//! starter village for one Newbie Travel Token (`Script NewbieTravelToken
//! <guide id>`).

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::network::server_packets::sm_ids;

const NEWBIE_TRAVEL_TOKEN: i32 = 8542;
const MAX_LEVEL: i32 = 20;

/// Each guide's village, where a token sends the player.
const DATA: [(i32, (i32, i32, i32)); 5] = [
    (30600, (9716, 15502, -4500)),      // Dark Elven Village
    (30601, (115120, -178112, -916)),   // Dwarven Village
    (30599, (46890, 51531, -2976)),     // Elven Village
    (30602, (-45186, -112459, -236)),   // Orc Village
    (30598, (-84141, 244623, -3729)),   // Talking Island
];
const NPCS: [i32; 5] = [30600, 30601, 30599, 30602, 30598];

pub struct NewbieTravelToken;

impl QuestScript for NewbieTravelToken {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "NewbieTravelToken"
    }
    fn html_dir(&self) -> &'static str {
        "ai/others/NewbieTravelToken"
    }
    fn start_npcs(&self) -> &[i32] {
        &NPCS
    }
    fn talk_npcs(&self) -> &[i32] {
        &NPCS
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if let Ok(npc_id) = event.parse::<i32>()
            && let Some(&(_, (x, y, z))) = DATA.iter().find(|d| d.0 == npc_id)
        {
            if ctx.has_quest_items(&[NEWBIE_TRAVEL_TOKEN]) {
                ctx.take_items(NEWBIE_TRAVEL_TOKEN, 1);
                ctx.teleport_to(x, y, z);
            } else {
                ctx.send_sm(sm_ids::INCORRECT_ITEM_COUNT);
            }
            return None;
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        Some(if ctx.player_level() > MAX_LEVEL {
            "cant-travel.htm".into()
        } else {
            format!("{}.htm", ctx.npc_id)
        })
    }
}
