//! Exchanges a Pet Exchange Ticket for the collar of a baby pet, at a Pet Manager.

use crate::game_loop::character::inventory;
use crate::game_loop::helpers::send_npc_html;
use crate::model::inventory::Inventory;
use crate::world::World;
use tracing::warn;

/// `(button, ticket, collar)`.
const EXCHANGE: [(i32, i32, i32); 3] = [(1, 7585, 6650), (2, 7583, 6648), (3, 7584, 6649)];

/// Shows the page that says no. There is no other message.
fn refuse(world: &mut World, client_id: u32, npc_object_id: i32, file: &str) {
    let html = crate::data::htm_cache::read_htm_for_client(
        world,
        client_id,
        format!("{}data/html/{file}", world.data.root),
    )
    .map(|c| c.replace("%objectId%", &npc_object_id.to_string()))
    .unwrap_or_default();
    send_npc_html(world, client_id, npc_object_id, &html);
}

/// Reads the number from a command such as `evolve 3`.
fn button_of(command: &str) -> Option<i32> {
    command
        .split_whitespace()
        .nth(1)
        .and_then(|t| t.parse::<i32>().ok())
}

/// Takes the ticket and gives the collar.
pub(crate) fn handle_exchange(
    world: &mut World,
    client_id: u32,
    player_oid: i32,
    npc_object_id: i32,
    command: &str,
) {
    let Some(button) = button_of(command) else {
        warn!("PetManager: bad exchange command [{command}].");
        return;
    };
    let Some(&(_, ticket, collar)) = EXCHANGE.iter().find(|(b, ..)| *b == button) else {
        return;
    };
    let has_ticket = world
        .objects
        .get_component::<Inventory>(&player_oid)
        .is_some_and(|inv| inv.count_of(ticket) >= 1);
    if !has_ticket {
        refuse(
            world,
            client_id,
            npc_object_id,
            "petmanager/exchange_no.htm",
        );
        return;
    }
    if let Some(inv) = world.objects.get_component_mut::<Inventory>(&player_oid) {
        inv.remove_item(ticket, 1);
    }
    let _ = inventory::add_inventory_item(world, player_oid, collar, 1);
    inventory::send_inventory_item_list(world, player_oid);
}
