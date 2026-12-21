//! CT_0 `ai/others/VillageMaster/AllianceMaster`: the alliance menu of every
//! village master (`create_ally <name>`, `dissolve_ally`). Every page but
//! the menu needs a clan.

use crate::game_loop::clans;
use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::network::server_packets::sm_ids;

use super::VILLAGE_MASTERS as NPCS;

const MENU: &str = "9001-01.htm";
const NEED_CLAN: &str = "9001-04.htm";

pub struct AllianceMaster;

impl QuestScript for AllianceMaster {
    fn id(&self) -> i32 {
        -1
    }

    fn name(&self) -> &'static str {
        "AllianceMaster"
    }

    fn html_dir(&self) -> &'static str {
        "ai/others/VillageMaster/AllianceMaster"
    }

    fn start_npcs(&self) -> &[i32] {
        &NPCS
    }

    fn talk_npcs(&self) -> &[i32] {
        &NPCS
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        Some(MENU.to_string())
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut words = event.split(' ');
        match words.next().unwrap_or("") {
            "create_ally" => {
                let name = words.next().unwrap_or("");
                if name.is_empty() {
                    ctx.send_sm(sm_ids::INCORRECT_ALLIANCE_NAME_PLEASE_TRY_AGAIN);
                } else {
                    clans::handle_create_ally(ctx.world, ctx.client_id, ctx.player, name);
                }
                return None;
            }
            "dissolve_ally" => {
                clans::handle_dissolve_ally(ctx.world, ctx.client_id, ctx.player);
                return None;
            }
            _ => {}
        }
        if event != MENU && !ctx.has_clan() {
            return Some(NEED_CLAN.to_string());
        }
        Some(event.to_string())
    }
}
