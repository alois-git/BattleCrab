//! Commands to create, give and destroy items.

use crate::game_loop::character::inventory;
use crate::game_loop::helpers::nth_arg;
use crate::game_loop::helpers::player_name_or_empty;
use crate::game_loop::helpers::send_to_client;
use crate::model::inventory::{Inventory, ItemChange};
use crate::world::World;

use super::send_message;
use crate::game_loop::combat::target;
/// `//create_item [id] [num]`: creates an item for the GM and opens `itemcreation.htm`.
/// Without an id it only opens the page.
pub(super) fn admin_create_item(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) {
    if matches!(args.len(), 1 | 2) {
        match parse_id_count(args) {
            Some((id, num)) => create_item(world, client_id, object_id, object_id, id, num),
            None => send_message(world, client_id, "Specify a valid number."),
        }
    }
    super::menu::show_admin_html(world, client_id, "itemcreation.htm");
}

/// Items that do not stack take a slot each, so at most 10 are created at once. More of
/// them are usually an id and a count in the wrong order.
fn refuse_many_unstackable(world: &World, gm_client: u32, item_id: i32, count: i64) -> bool {
    let is_refused = count > 10
        && world
            .data
            .item_data
            .get(item_id)
            .is_some_and(|template| !template.is_stackable);
    if is_refused {
        send_message(
            world,
            gm_client,
            "This item does not stack - Creation aborted.",
        );
    }
    is_refused
}

/// Gives an item to the target and tells both players.
fn create_item(world: &mut World, gm_client: u32, gm_oid: i32, target: i32, id: i32, num: i64) {
    let Some(template) = world.data.item_data.get(id) else {
        send_message(world, gm_client, "This item doesn't exist.");
        return;
    };
    let name = template.name.clone();
    if refuse_many_unstackable(world, gm_client, id, num) {
        return;
    }
    if inventory::add_inventory_item(world, target, id, num).is_none() {
        return;
    }
    if target != gm_oid
        && let Some(tcid) = super::helpers::client_for_player(world, target)
    {
        send_message(
            world,
            tcid,
            &format!("Admin spawned {num} {name} in your inventory."),
        );
    }
    if let Some(tcid) = super::helpers::client_for_player(world, target)
        && let Some(inv) = world.objects.get_component::<Inventory>(&target)
    {
        let list = crate::network::enter_world::item_list(inv, &world.data, false);
        send_to_client(world, tcid, list);
    }
    let target_name = player_name_or_empty(world, target);
    send_message(
        world,
        gm_client,
        &format!("You have spawned {num} {name}({id}) in {target_name} inventory."),
    );
}

/// `<id> [num]`. `None` if one of them is not a number.
fn parse_id_count(args: &[&str]) -> Option<(i32, i64)> {
    let id = args.first()?.parse::<i32>().ok()?;
    let num = match args.get(1) {
        Some(s) => s.parse::<i64>().ok()?,
        None => 1,
    };
    Some((id, num))
}

/// `//give_item_target <id> [count]`: gives an item to the target or the GM.
pub(super) fn admin_give_item_target(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    args: &[&str],
) {
    let (Some(item_id), count) = parse_item_args(args) else {
        send_message(world, client_id, "Usage: //give_item_target <id> [count]");
        return;
    };
    if world.data.item_data.get(item_id).is_none() {
        send_message(
            world,
            client_id,
            &format!("Item id {item_id} does not exist."),
        );
        return;
    }
    if refuse_many_unstackable(world, client_id, item_id, count) {
        return;
    }
    let target = target::current_player(world, object_id).unwrap_or(object_id);
    let Some(tcid) = super::helpers::client_for_player(world, target) else {
        return;
    };
    inventory::give_item_with_earned_message(world, tcid, target, item_id, count);
}

/// `//give_item_to_all <id> [count]`: gives an item to everyone online.
pub(super) fn admin_give_item_to_all(world: &mut World, client_id: u32, args: &[&str]) {
    let (Some(item_id), count) = parse_item_args(args) else {
        send_message(world, client_id, "Usage: //give_item_to_all <id> [count]");
        return;
    };
    if world.data.item_data.get(item_id).is_none() {
        send_message(
            world,
            client_id,
            &format!("Item id {item_id} does not exist."),
        );
        return;
    }
    if refuse_many_unstackable(world, client_id, item_id, count) {
        return;
    }
    let recipients: Vec<(u32, i32)> = world.in_game_clients().collect();
    let count_given = recipients.len();
    for (cid, oid) in recipients {
        inventory::give_item_with_earned_message(world, cid, oid, item_id, count);
    }
    send_message(
        world,
        client_id,
        &format!("Gave item {item_id} to {count_given} player(s)."),
    );
}

/// `//create_coin <name> [amount]`: creates a coin by its name for the GM.
pub(super) fn admin_create_coin(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) {
    let Some(name) = args.first() else {
        send_message(world, client_id, "Usage: //create_coin <name> [amount]");
        return;
    };
    let Some(item_id) = coin_id(name) else {
        send_message(world, client_id, "Unknown coin name.");
        return;
    };
    let count = nth_arg::<i64>(args, 1).unwrap_or(1).max(1);
    inventory::give_item_with_earned_message(world, client_id, object_id, item_id, count);
}

/// The item ids of the coins that a GM can name.
fn coin_id(name: &str) -> Option<i32> {
    Some(match name.to_lowercase().as_str() {
        "adena" => 57,
        "ancientadena" => 5575,
        "festivaladena" => 6673,
        "blueeva" => 4355,
        "goldeinhasad" => 4356,
        "silvershilen" => 4357,
        "bloodypaagrio" => 4358,
        "fantasyislecoin" => 13067,
        _ => return None,
    })
}

/// `//itemcreate` and `//enchant`: opens their page.
pub(super) fn admin_item_menu(world: &mut World, client_id: u32, page: &str) {
    super::menu::show_admin_html(world, client_id, page);
}

/// `//destroy_items`: empties the inventory of the GM. Only the `all` forms also take what
/// the GM wears.
pub(super) fn admin_destroy_items(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    include_equipped: bool,
) {
    let changes: Vec<ItemChange> = {
        let Some(inv) = world.objects.get_component::<Inventory>(&object_id) else {
            return;
        };
        let targets: Vec<(i32, i64)> = inv
            .items()
            .iter()
            .filter(|it| include_equipped || inv.paperdoll_slot_of(it.object_id).is_none())
            .map(|it| (it.object_id, it.count))
            .collect();
        let Some(inv) = world.objects.get_component_mut::<Inventory>(&object_id) else {
            return;
        };
        targets
            .into_iter()
            .filter_map(|(oid, count)| inv.remove_by_object_id(oid, count))
            .collect()
    };
    if changes.is_empty() {
        send_message(world, client_id, "No items to destroy.");
        return;
    }
    let changes_cnt = changes.len();
    inventory::send_inventory_update(world, object_id, changes);
    // What the GM wears may be gone, and only this packet shows it to the GM's own client.
    if include_equipped {
        crate::game_loop::items::refresh_equip_state(world, client_id, object_id);
    }
    crate::game_loop::character::player_info::broadcast_user_info(world, object_id);
    send_message(
        world,
        client_id,
        &format!("Destroyed {} item(s).", changes_cnt),
    );
}

/// `//delete_item <objectId> [count]`: destroys a stack or a part of it. The number is the
/// object id of the item and not its item id. A count of 0 means the whole stack. The owner
/// must be online.
pub(super) fn admin_delete_item(world: &mut World, client_id: u32, args: &[&str]) {
    let Some(item_oid) = nth_arg::<i32>(args, 0) else {
        send_message(world, client_id, "Usage: //delete_item <objectId> [count]");
        return;
    };
    let requested = nth_arg::<i64>(args, 1).unwrap_or(1);
    let players: Vec<i32> = world.in_game_player_oids().collect();
    let owned = players.into_iter().find_map(|oid| {
        let inv = world.objects.get_component::<Inventory>(&oid)?;
        let stack = inv.by_object_id(item_oid)?;
        Some((oid, stack.count))
    });
    let Some((owner, stack_count)) = owned else {
        send_message(
            world,
            client_id,
            &format!("No online player owns item object {item_oid}."),
        );
        return;
    };
    let count = if requested <= 0 {
        stack_count
    } else {
        requested.min(stack_count)
    };
    let Some(change) = inventory::remove_inventory_item_change(world, owner, item_oid, count)
    else {
        send_message(world, client_id, "Item could not be destroyed.");
        return;
    };
    // The owner gets the change, and the GM the new list.
    inventory::send_inventory_update(world, owner, vec![change]);
    let limit = crate::game_loop::stats::weight::inventory_limit(world, owner);
    if let Some(inv) = world.objects.get_component::<Inventory>(&owner) {
        let name = player_name_or_empty(world, owner);
        let pkt = crate::network::enter_world::gm_view_item_list(&name, inv, &world.data, limit);
        send_to_client(world, client_id, pkt);
    }
    crate::game_loop::character::player_info::broadcast_user_info(world, owner);
    send_message(world, client_id, "Item deleted.");
}

/// `//delete_quest_item <itemId> [count] [charName]`: destroys items with this item id.
/// Without a count it takes all of them, and without a name they come from the target or
/// the GM.
///
/// It also works for items that are not quest items, because many items for quests are not
/// marked as such.
pub(super) fn admin_delete_quest_item(
    world: &mut World,
    client_id: u32,
    gm_oid: i32,
    args: &[&str],
) {
    let Some(item_id) = nth_arg::<i32>(args, 0) else {
        send_message(
            world,
            client_id,
            "Usage: //delete_quest_item <itemId> [count] [charName] (no count = all)",
        );
        return;
    };
    // `[count] [name]`, either omitted: a numeric second token is the count.
    let (count_arg, name_arg) = match (args.get(1), args.get(2)) {
        (Some(a), Some(b)) => (a.parse::<i64>().ok(), Some(*b)),
        (Some(a), None) => match a.parse::<i64>() {
            Ok(n) => (Some(n), None),
            Err(_) => (None, Some(*a)),
        },
        _ => (None, None),
    };
    let target = match name_arg {
        Some(name) => match super::find_online_player(world, name) {
            Some(oid) => oid,
            None => {
                send_message(world, client_id, &format!("Player '{name}' is not online."));
                return;
            }
        },
        None => target::current_player(world, gm_oid).unwrap_or(gm_oid),
    };
    let held = world
        .objects
        .get_component::<Inventory>(&target)
        .map(|inv| inv.count_of(item_id))
        .unwrap_or(0);
    let name = player_name_or_empty(world, target);
    if held <= 0 {
        send_message(
            world,
            client_id,
            &format!("{name} holds no item {item_id}."),
        );
        return;
    }
    // Without a count, or with 0 or less, all of them go.
    let count = match count_arg {
        Some(n) if n > 0 => n.min(held),
        _ => held,
    };
    // The player may be wearing the item, so the stats and the look can change.
    let changes = crate::game_loop::items::destroy_item_by_id(world, target, item_id, count);
    if changes.is_empty() {
        send_message(world, client_id, "Item could not be destroyed.");
        return;
    }
    inventory::send_inventory_update(world, target, changes);
    let limit = crate::game_loop::stats::weight::inventory_limit(world, target);
    if let Some(inv) = world.objects.get_component::<Inventory>(&target) {
        let pkt = crate::network::enter_world::gm_view_item_list(&name, inv, &world.data, limit);
        send_to_client(world, client_id, pkt);
    }
    crate::game_loop::character::player_info::broadcast_user_info(world, target);
    send_message(
        world,
        client_id,
        &format!(
            "Destroyed {count} of item {item_id} on {name} ({} left).",
            held - count
        ),
    );
}

/// `<id> [count]`. The count is 1 if it is missing.
fn parse_item_args(args: &[&str]) -> (Option<i32>, i64) {
    let item_id = nth_arg::<i32>(args, 0);
    let count = nth_arg::<i64>(args, 1).unwrap_or(1).max(1);
    (item_id, count)
}
