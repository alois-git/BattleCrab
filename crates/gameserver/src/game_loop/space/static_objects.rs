//! Clicks on town maps, thrones and signboards — CT_0
//! `handlers/actions/click/StaticObjectClick.java`.

use crate::data::static_object_data::{SIGNBOARD, TOWN_MAP};
use crate::game_loop::combat::target;
use crate::game_loop::helpers;
use crate::model::static_object::StaticObj;
use crate::network::server_packets;
use crate::world::World;

const CRYSTAL_GOLEM_TOMB_SIGNBOARD: i32 = 24230101;

/// The first click selects the object. A second one reads the map or the
/// signboard, or walks to it from far away. A throne is only selected here:
/// the sit action is what uses it.
pub(crate) fn click_static_object(
    world: &mut World,
    client_id: u32,
    player: i32,
    static_object_id: i32,
    is_shift_click: bool,
) {
    if !target::is_targeting(world, player, static_object_id) {
        target::set_target(world, client_id, player, Some(static_object_id));
        return;
    }
    if is_shift_click {
        return;
    }
    let is_near = crate::geo::distance::within_2d(
        world,
        player,
        static_object_id,
        target::INTERACTION_DISTANCE,
    );
    if !is_near {
        crate::game_loop::combat::start_interact_intent(world, player, static_object_id);
        return;
    }
    let Some(template) = world
        .objects
        .get_component::<StaticObj>(&static_object_id)
        .and_then(|object| world.data.static_object_data.get(object.static_id))
    else {
        return;
    };
    match template.kind {
        TOWN_MAP => {
            let texture = format!("town_map.{}", template.map_texture);
            let packet = server_packets::show_town_map(&texture, template.map_x, template.map_y);
            helpers::send_to_client(world, client_id, packet);
        }
        SIGNBOARD => show_signboard(world, client_id, static_object_id, template.id),
        _ => {}
    }
}

fn show_signboard(world: &World, client_id: u32, static_object_id: i32, static_id: i32) {
    let page = if static_id == CRYSTAL_GOLEM_TOMB_SIGNBOARD {
        "data/html/signboard/tomb_of_crystalgolem.htm"
    } else {
        "data/html/signboard/pvp_signboard.htm"
    };
    let path = format!("{}{page}", world.data.root);
    let html = crate::data::htm_cache::read_htm_for_client(world, client_id, path)
        .unwrap_or_else(|| format!("<html><body>Signboard is missing:<br>{page}</body></html>"));
    helpers::send_npc_html(world, client_id, static_object_id, &html);
}
