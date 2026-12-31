//! The Broadcasting Towers, where players pay to watch from a fixed place, for example the
//! Coliseum. Only the pages for the Coliseum exist, so the sieges and the Oracle cannot be
//! watched.
//!
//! Watching an Olympiad match is something else, see `olympiad::observer`.

use crate::game_loop::helpers::{
    send_action_failed, send_message, send_sm_bare_to_client, send_to_client,
};
use crate::game_loop::space::position::maybe_position;
use crate::model::components::player::Observing;
use crate::network::server_packets::{self, sm_ids};
use crate::world::World;

/// The places as `(x, y, z, cost)`. The links use the position in this list, so the order
/// must not change.
const LOCATIONS: &[(i32, i32, i32, i64)] = &[
    // Gludio
    (-18347, 114000, -2360, 500),
    (-18347, 113255, -2447, 500),
    // Dion
    (22321, 155785, -2604, 500),
    (22321, 156492, -2627, 500),
    // Giran
    (112000, 144864, -2445, 500),
    (112657, 144864, -2525, 500),
    // Innadril
    (116260, 244600, -775, 500),
    (116260, 245264, -721, 500),
    // Oren
    (78100, 36950, -2242, 500),
    (78744, 36950, -2244, 500),
    // Aden
    (147457, 9601, -233, 500),
    (147457, 8720, -252, 500),
    // Goddard
    (147542, -43543, -1328, 500),
    (147465, -45259, -1328, 500),
    // Rune
    (20598, -49113, -300, 500),
    (18702, -49150, -600, 500),
    // Schuttgart
    (77541, -147447, 353, 500),
    (77541, -149245, 353, 500),
    // Coliseum (18, 19 and 20).
    (148416, 46724, -3000, 80),
    (149500, 46724, -3000, 80),
    (150511, 46724, -3000, 80),
    // Dusk (Seven Signs)
    (-77200, 88500, -4800, 500),
    (-75320, 87135, -4800, 500),
    (-76840, 85770, -4800, 500),
    (-76840, 85770, -4800, 500),
    (-79950, 85165, -4800, 500),
    // Dawn (Seven Signs)
    (-79185, 112725, -4300, 500),
    (-76175, 113330, -4300, 500),
    (-74305, 111965, -4300, 500),
    (-75915, 110600, -4300, 500),
    (-78930, 110005, -4300, 500),
];

/// Handles the links of a tower. `verb` is in small letters.
pub(crate) fn handle_bypass(
    world: &mut World,
    client_id: u32,
    player_oid: i32,
    npc_object_id: i32,
    verb: &str,
    args: &str,
) {
    // The request is forged if the NPC is not a tower.
    let is_tower = crate::game_loop::npc::npc_id_of(world, npc_object_id)
        .and_then(|id| world.data.npc_data.get(id))
        .is_some_and(|t| t.type_name == "BroadcastingTower");
    if !is_tower {
        return;
    }
    // A summon would be left behind by the teleport.
    if crate::game_loop::servitor::servitor_of(world, player_oid).is_some()
        || crate::game_loop::servitor::pet_of(world, player_oid).is_some()
    {
        send_sm_bare_to_client(
            world,
            client_id,
            sm_ids::YOU_MAY_NOT_OBSERVE_A_SIEGE_WITH_A_PET_OR_SERVITOR_SUMMONED,
        );
        return;
    }
    if world
        .objects
        .get_component::<crate::model::Player>(&player_oid)
        .is_some_and(|p| p.on_event)
    {
        send_message(world, client_id, "Cannot use while current Event");
        return;
    }

    let Some(param) = args
        .split_whitespace()
        .next()
        .and_then(|a| a.parse::<usize>().ok())
    else {
        return;
    };
    let Some(&(x, y, z, cost)) = LOCATIONS.get(param) else {
        return;
    };

    if verb == "observesiege"
        && crate::game_loop::siege::active_siege_castle_at(world, x, y, z).is_none()
    {
        send_sm_bare_to_client(
            world,
            client_id,
            sm_ids::OBSERVATION_IS_ONLY_POSSIBLE_DURING_A_SIEGE,
        );
        return;
    }

    do_observe(world, client_id, player_oid, x, y, z, cost);
}

/// Takes the fee and starts the watching. The client gets `ActionFailed` in any case.
fn do_observe(
    world: &mut World,
    client_id: u32,
    player_oid: i32,
    x: i32,
    y: i32,
    z: i32,
    cost: i64,
) {
    if reduce_adena(world, player_oid, cost) {
        enter_observer_mode(world, client_id, player_oid, x, y, z);
        crate::game_loop::items::handle_request_item_list(world, client_id);
    }
    send_action_failed(world, client_id);
}

fn enter_observer_mode(world: &mut World, client_id: u32, player_oid: i32, x: i32, y: i32, z: i32) {
    // The player comes back to this place.
    let Some(here) = maybe_position(world, player_oid) else {
        return;
    };
    world.objects.add_components(
        &player_oid,
        Observing {
            return_pos: (here.x, here.y, here.z),
        },
    );
    send_to_client(world, client_id, server_packets::observation_mode(x, y, z));
    crate::game_loop::death::teleport_player(world, player_oid, x, y, z);
    crate::game_loop::character::player_info::broadcast_user_info(world, player_oid);
}

/// `ObserverReturn` (0xC1): the player stops watching and goes back. Ignored if the player
/// does not watch.
pub(crate) fn handle_observer_return(world: &mut World, client_id: u32, player_oid: i32) {
    let Some(observing) = world
        .objects
        .get_component::<Observing>(&player_oid)
        .copied()
    else {
        return;
    };
    world.objects.remove_component::<Observing>(&player_oid);
    let (x, y, z) = observing.return_pos;
    crate::game_loop::combat::target::drop_target_notify(world, player_oid);
    crate::game_loop::death::teleport_player(world, player_oid, x, y, z);
    send_to_client(
        world,
        client_id,
        server_packets::observation_return(x, y, z),
    );
    crate::game_loop::character::player_info::broadcast_user_info(world, player_oid);
}

pub(crate) fn is_observing(world: &World, player_oid: i32) -> bool {
    world.objects.has_component::<Observing>(&player_oid)
}

fn reduce_adena(world: &mut World, player_oid: i32, count: i64) -> bool {
    use crate::data::item_data::ADENA_ID;
    use crate::model::inventory::Inventory;
    if count <= 0 {
        return true;
    }
    let enough = world
        .objects
        .get_component::<Inventory>(&player_oid)
        .is_some_and(|inv| inv.adena() >= count);
    if !enough {
        return false;
    }
    if let Some(inv) = world.objects.get_component_mut::<Inventory>(&player_oid) {
        inv.remove_item(ADENA_ID, count);
    }
    crate::game_loop::character::inventory::tell_items_are_gone(world, player_oid, ADENA_ID, count);
    true
}
