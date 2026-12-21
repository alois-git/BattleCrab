//! CT_0 `ai/others/VillageMaster/ClanMaster`: the clan menu of every village
//! master. The pages send the clan commands as events of this script
//! (`Script ClanMaster create_clan <name>`); the work is in
//! [`crate::game_loop::clans`].

use crate::game_loop::clans;
use crate::game_loop::quests::{QuestCtx, QuestScript};

use super::VILLAGE_MASTERS as NPCS;

/// The pages only a clan leader may open, and what anyone else gets.
const LEADER_REQUIRED: [(&str, &str); 11] = [
    ("9000-03.htm", "9000-03-no.htm"),
    ("9000-04.htm", "9000-04-no.htm"),
    ("9000-05.htm", "9000-05-no.htm"),
    ("9000-07.htm", "9000-07-no.htm"),
    ("9000-12a.htm", "9000-07-no.htm"),
    ("9000-12b.htm", "9000-07-no.htm"),
    ("9000-13a.htm", "9000-07-no.htm"),
    ("9000-13b.htm", "9000-07-no.htm"),
    ("9000-14a.htm", "9000-07-no.htm"),
    ("9000-14b.htm", "9000-07-no.htm"),
    ("9000-15.htm", "9000-07-no.htm"),
];

pub struct ClanMaster;

impl QuestScript for ClanMaster {
    fn id(&self) -> i32 {
        -1
    }

    fn name(&self) -> &'static str {
        "ClanMaster"
    }

    fn html_dir(&self) -> &'static str {
        "ai/others/VillageMaster/ClanMaster"
    }

    fn start_npcs(&self) -> &[i32] {
        &NPCS
    }

    fn talk_npcs(&self) -> &[i32] {
        &NPCS
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        Some("9000-01.htm".to_string())
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if clan_command(ctx, event) {
            return None;
        }
        if let Some((_, no)) = LEADER_REQUIRED.iter().find(|(page, _)| *page == event)
            && !ctx.is_clan_leader()
        {
            return Some(no.to_string());
        }
        Some(event.to_string())
    }
}

/// Runs `event` when it is a clan command; `false` when it is a page.
fn clan_command(ctx: &mut QuestCtx, event: &str) -> bool {
    let mut words = event.split(' ');
    let command = words.next().unwrap_or("");
    let first = words.next().unwrap_or("");
    let second = words.next().unwrap_or("");
    let (client_id, player, npc) = (ctx.client_id, ctx.player, ctx.npc);
    let world = &mut *ctx.world;
    match command {
        "create_clan" => clans::handle_create_clan(world, client_id, player, first, second),
        "create_academy" => clans::handle_create_academy(world, client_id, player, first),
        "rename_pledge" => clans::handle_rename_pledge(world, client_id, player, first, second),
        "create_royal" => clans::handle_create_royal(world, client_id, player, first, second),
        "create_knight" => clans::handle_create_knight(world, client_id, player, first, second),
        "assign_subpl_leader" => {
            clans::handle_assign_subpledge_leader(world, client_id, player, first, second);
        }
        "dissolve_clan" => clans::handle_dissolve_clan(world, client_id, player),
        "change_clan_leader" => {
            clans::handle_change_clan_leader(world, client_id, player, npc, first);
        }
        "cancel_clan_leader_change" => {
            clans::handle_cancel_clan_leader_change(world, client_id, player, npc);
        }
        "recover_clan" => clans::handle_recover_clan(world, client_id, player),
        "increase_clan_level" => clans::handle_increase_clan_level(world, client_id, player),
        "learn_clan_skills" => clans::show_pledge_skill_list(world, client_id, player),
        _ => return false,
    }
    true
}
