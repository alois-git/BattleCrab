//! The festival witch: leaving early, and making the festival harder.

use super::guide::show_page;
use super::{is_in_hall, run};
use crate::game_loop::party;
use crate::model::festival::RoomKey;
use crate::world::World;

/// Answers a link of the witch's pages.
pub(super) fn answer(
    world: &mut World,
    key: RoomKey,
    witch: i32,
    client_id: u32,
    player: i32,
    choice: &str,
) -> bool {
    if !matches!(choice, "Leave" | "LeaveNow" | "Harder" | "HarderNow") {
        return false;
    }
    if !is_in_hall(world, player, key) {
        return true;
    }
    let Some(members) = party::party_members(world, player) else {
        if choice == "Leave" {
            run::send_out(world, key, player);
        }
        return true;
    };
    let page = if members[0] != player {
        "witch_only_the_leader"
    } else {
        match choice {
            "Leave" => "witch_leave",
            "Harder" => "witch_harder",
            "LeaveNow" => {
                run::give_up(world, key);
                "witch_prepares_teleport"
            }
            _ if run::call_supporter(world, key) => return true,
            _ => "witch_refuses",
        }
    };
    show_page(world, key, witch, client_id, player, page);
    true
}
