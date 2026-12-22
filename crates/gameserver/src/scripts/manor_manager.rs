//! CT_0 `ai/others/ManorManager`: the chat window and help pages of the
//! town Manor Managers. Their `manor_menu_select` buttons (seed purchase,
//! crop sales, the info windows) are served by `game_loop::manor`.

use crate::game_loop::quests::{QuestCtx, QuestScript};

const MANOR_MANAGERS: [i32; 13] = [
    35644, 35645, 35319, 35366, 35512, 35558, 35229, 35230, 35231, 35277, 35103, 35145, 35187,
];

pub struct ManorManager;

impl QuestScript for ManorManager {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "ManorManager"
    }
    fn html_dir(&self) -> &'static str {
        "ai/others/ManorManager"
    }
    fn start_npcs(&self) -> &[i32] {
        &MANOR_MANAGERS
    }
    fn talk_npcs(&self) -> &[i32] {
        &MANOR_MANAGERS
    }
    fn first_talk_npcs(&self) -> &[i32] {
        &MANOR_MANAGERS
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_event(&self, _ctx: &mut QuestCtx, event: &str) -> Option<String> {
        match event {
            "manager-help-01.htm" | "manager-help-02.htm" | "manager-help-03.htm" => {
                Some(event.into())
            }
            _ => None,
        }
    }

    fn on_first_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        if !ctx.world.cfg.general.allow_manor {
            // As in CT_0 the page's `%npcname%` stays unfilled.
            return Some(ctx.get_htm("data/html/npcdefault.htm"));
        }
        let castle_id = ctx.npc_template_param_i32("manor_id", -1);
        if !ctx.is_gm() && ctx.is_clan_leader() && castle_id == ctx.clan_castle_id() {
            return Some("manager-lord.htm".into());
        }
        Some("manager.htm".into())
    }
}
