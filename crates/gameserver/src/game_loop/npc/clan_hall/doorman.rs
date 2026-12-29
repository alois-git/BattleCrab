//! The doorman in front of a clan hall opens and closes it for the owner's clan.

use super::{Talk, is_besieged};
use crate::game_loop::clans::hall_ownership::open_close_hall_doors;
use crate::game_loop::clans::{clan_of_or_zero, has_clan_privilege};
use crate::model::clan::CH_OPEN_DOOR;
use crate::world::World;

/// The doormen of the Aden clan halls also lend wyverns.
const HALLS_WITH_WYVERNS: std::ops::RangeInclusive<i32> = 36..=41;

pub(super) fn show_first_page(world: &World, talk: Talk) {
    let hall_id = talk.hall_id(world);
    let Some(hall) = hall_id.and_then(|id| world.clan_halls.get(&id)) else {
        return;
    };
    let Some(owner) = world.clans.get(&hall.owner_id) else {
        let values = [("%hallname%", hall.name.clone())];
        return talk.show_page(world, "clanHallDoorman/emptyowner.htm", &values);
    };
    let page = if !may_open_doors(world, talk, hall.id) {
        "clanHallDoorman/doorman-no.htm"
    } else if HALLS_WITH_WYVERNS.contains(&hall.id) {
        "clanHallDoorman/doorman2.htm"
    } else {
        "clanHallDoorman/doorman1.htm"
    };
    let leader = owner.members.iter().find(|m| m.char_id == owner.leader_id);
    let values = [
        (
            "%leadername%",
            leader.map(|m| m.name.clone()).unwrap_or_default(),
        ),
        ("%clanname%", owner.name.clone()),
    ];
    talk.show_page(world, page, &values);
}

fn may_open_doors(world: &World, talk: Talk, hall_id: i32) -> bool {
    let owner_id = world.clan_halls.get(&hall_id).map_or(0, |h| h.owner_id);
    owner_id != 0
        && clan_of_or_zero(world, talk.player) == owner_id
        && has_clan_privilege(world, talk.player, CH_OPEN_DOOR)
}

pub(super) fn run_command(world: &mut World, talk: Talk, command: &str) -> bool {
    let page = match command {
        "open_doors" => "clanHallDoorman/doorman-opened.htm",
        "close_doors" => "clanHallDoorman/doorman-closed.htm",
        "Chat" => {
            show_first_page(world, talk);
            return true;
        }
        _ => return false,
    };
    let Some(hall_id) = talk.hall_id(world) else {
        return true;
    };
    if may_open_doors(world, talk, hall_id) && !is_besieged(world, hall_id) {
        open_close_hall_doors(world, hall_id, command == "open_doors");
        talk.show_page(world, page, &[]);
    }
    true
}
