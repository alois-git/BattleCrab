//! Packet handlers: item list, use-item entry, destroy, crystallize and
//! inventory-order save.

use super::cursed_weapon_blocks_equip;
use super::finish_equip_change;
use super::ground_items::{discard_refusal_message, is_too_busy_to_discard};
use super::unequip_if_worn;
use super::use_equipable_item;
use crate::game_loop::character::inventory;
use crate::game_loop::character::inventory::add_inventory_item;
use crate::game_loop::helpers::send_action_failed;
use crate::game_loop::helpers::send_to_client;
use crate::model::inventory::Inventory;
use crate::network::client_packets as cp;
use crate::network::enter_world as ew;
use crate::network::server_packets;
use crate::network::server_packets::SmParam;
use crate::network::server_packets::sm_ids;
use crate::world::World;
/// `RequestItemList`: the client opens the inventory window.
pub(crate) fn handle_request_item_list(world: &mut World, client_id: u32) {
    let Some(object_id) = world.player_oid(client_id) else {
        return;
    };
    // While a shop or warehouse opens, the client asks for the list although nobody opened
    // the inventory. An answer would show the inventory over that window.
    if world.inventory_blocked.contains(&object_id) {
        return;
    }
    let Some(inventory) = world.objects.get_component::<Inventory>(&object_id) else {
        return;
    };
    send_to_client(
        world,
        client_id,
        ew::item_list(inventory, &world.data, true),
    );
}

/// `UseItem`: a double click on an item. Weapons and armor are put on or taken off,
/// everything else is used.
pub(crate) fn handle_use_item(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(pkt) = cp::items::UseItem::read(body) else {
        return;
    };
    let Some(object_id) = world.player_oid(client_id) else {
        return;
    };
    if crate::game_loop::helpers::player(world, object_id).is_some_and(|p| p.store_type != 0) {
        crate::game_loop::helpers::send_sm_and_action_failed(
            world,
            client_id,
            sm_ids::ITEMS_ARE_NOT_AVAILABLE_FOR_A_PRIVATE_STORE_OR_PRIVATE_MANUFACTURE,
            &[],
        );
        return;
    }
    if crate::game_loop::commerce::trade::is_trading(world, object_id) {
        crate::game_loop::helpers::send_sm_and_action_failed(
            world,
            client_id,
            sm_ids::YOU_CANNOT_PICK_UP_OR_USE_ITEMS_WHILE_TRADING,
            &[],
        );
        return;
    }
    if crate::game_loop::helpers::is_dead(world, object_id)
        || crate::game_loop::client::actions::is_fake_death(world, object_id)
        || crate::game_loop::skills::abnormal::is_blocked_from_actions(world, object_id)
        || crate::game_loop::skills::abnormal::is_control_blocked(world, object_id)
    {
        send_action_failed(world, client_id);
        return;
    }
    // An item can always be taken off, even if the player does not meet its conditions any
    // more.
    if !item_is_equipped(world, object_id, pkt.object_id)
        && !condition_allows(world, object_id, pkt.object_id, true)
    {
        return;
    }
    // Only fishing shots can be used while fishing.
    if crate::game_loop::activities::fishing::is_fishing(world, object_id) {
        let item_id = world
            .objects
            .get_component::<Inventory>(&object_id)
            .and_then(|inv| inv.by_object_id(pkt.object_id).map(|it| it.item_id));
        if item_id.is_some_and(|id| !crate::game_loop::activities::fishing::is_fishing_shot(id)) {
            crate::game_loop::helpers::send_sm_bare_to_client(
                world,
                client_id,
                crate::network::server_packets::sm_ids::YOU_CANNOT_DO_THAT_WHILE_FISHING_3,
            );
            return;
        }
    }
    if cursed_weapon_blocks_equip(world, object_id, pkt.object_id) {
        return;
    }
    use_equipable_item(world, client_id, object_id, pkt.object_id);
}

/// `RequestUnEquipItem`: takes off the item in a slot.
pub(crate) fn handle_request_un_equip_item(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(body_part) = cp::session::read_char_slot(body) else {
        return;
    };
    let Some(object_id) = world.player_oid(client_id) else {
        return;
    };
    let names_weapon_hand = matches!(
        body_part,
        crate::data::item_data::SLOT_R_HAND | crate::data::item_data::SLOT_LR_HAND
    );
    // A cursed weapon cannot be taken off.
    if names_weapon_hand
        && world
            .objects
            .get_component::<crate::model::Player>(&object_id)
            .is_some_and(|p| p.cursed_weapon_equipped_id != 0)
    {
        return;
    }
    if crate::game_loop::activities::fishing::is_fishing(world, object_id) {
        crate::game_loop::helpers::send_sm_bare_to_client(
            world,
            client_id,
            sm_ids::YOU_CANNOT_DO_THAT_WHILE_FISHING_2,
        );
        return;
    }
    let is_casting = world
        .objects
        .has_component::<crate::model::components::combat::Casting>(&object_id);
    if is_casting
        || crate::game_loop::helpers::is_dead(world, object_id)
        || crate::game_loop::skills::abnormal::is_blocked_from_actions(world, object_id)
        || crate::game_loop::skills::abnormal::is_control_blocked(world, object_id)
    {
        send_action_failed(world, client_id);
        return;
    }
    let Some(inventory) = world.objects.get_component_mut::<Inventory>(&object_id) else {
        return;
    };
    let changed = inventory.unequip_slot(body_part);
    finish_equip_change(world, client_id, object_id, &changed);
}

/// Whether the player has summoned, or rides, the pet of this collar.
fn is_collar_in_use(world: &World, player_oid: i32, collar_object_id: i32) -> bool {
    let is_summoned = crate::game_loop::servitor::pet_of(world, player_oid)
        .and_then(|pet| {
            world
                .objects
                .get_component::<crate::model::components::summons::PetOf>(&pet)
        })
        .is_some_and(|pet| pet.collar_object_id == collar_object_id);
    is_summoned
        || crate::game_loop::helpers::player(world, player_oid)
            .is_some_and(|p| p.mount_collar_object_id == collar_object_id)
}

/// `RequestDestroyItem`: destroys an item. A worn item is taken off first.
pub(crate) fn handle_request_destroy_item(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(pkt) = cp::items::RequestDestroyItem::read(body) else {
        return;
    };
    let Some(object_id) = world.player_oid(client_id) else {
        return;
    };
    if crate::game_loop::commerce::trade::is_trading(world, object_id) {
        crate::game_loop::helpers::send_sm_and_action_failed(
            world,
            client_id,
            sm_ids::YOU_CANNOT_DISCARD_OR_DESTROY_AN_ITEM_WHILE_TRADING_AT_A_PRIVATE_STORE,
            &[],
        );
        return;
    }
    if is_too_busy_to_discard(world, object_id) {
        if let Some(message_id) = discard_refusal_message(world, object_id) {
            crate::game_loop::helpers::send_sm_bare_to_client(world, client_id, message_id);
        }
        return;
    }
    // A negative count is a forged request.
    if pkt.count < 0 {
        crate::game_loop::moderation::punishment::illegal_action(
            world,
            object_id,
            &format!(
                "[RequestDestroyItem] Player {object_id} tried to destroy item with oid {} but has count < 0!",
                pkt.object_id
            ),
        );
        return;
    }
    if pkt.count == 0 {
        return;
    }
    // Locate the item + its template facts.
    let Some((item_id, held, is_stackable, undestroyable)) = world
        .objects
        .get_component::<Inventory>(&object_id)
        .and_then(|inv| {
            inv.by_object_id(pkt.object_id)
                .map(|it| (it.item_id, it.count))
        })
        .map(|(id, cnt)| {
            let t = world.data.item_data.get(id);
            (
                id,
                cnt,
                t.map(|t| t.is_stackable).unwrap_or(false),
                t.map(|t| t.is_quest_item || !t.is_destroyable())
                    .unwrap_or(false),
            )
        })
    else {
        return;
    };
    // `DestroyAllItems` allows destroying everything. Without it, game masters may destroy
    // protected items too, but nobody can destroy a cursed weapon.
    if !world.cfg.general.destroy_all_items {
        let overrides = world
            .objects
            .get_component::<crate::model::Player>(&object_id)
            .is_some_and(|p| {
                p.can_override_cond(crate::game_loop::admin::DESTROY_ALL_ITEMS_ORDINAL)
            });
        if (undestroyable && !overrides) || super::cursed_weapon::is_cursed_item(world, item_id) {
            let message_id = if crate::game_loop::items::is_hero_item(item_id) {
                sm_ids::HERO_WEAPONS_CANNOT_BE_DESTROYED
            } else {
                sm_ids::THIS_ITEM_CANNOT_BE_DISCARDED
            };
            crate::game_loop::helpers::send_sm_bare_to_client(world, client_id, message_id);
            return;
        }
    }
    // The client never asks for more than one of these, so the request is forged.
    if !is_stackable && pkt.count > 1 {
        crate::game_loop::moderation::punishment::illegal_action(
            world,
            object_id,
            &format!(
                "[RequestDestroyItem] Player {object_id} tried to destroy a non-stackable item with oid {} but has count > 1!",
                pkt.object_id
            ),
        );
        return;
    }
    let count = pkt.count;
    if count > held {
        crate::game_loop::helpers::send_sm_bare_to_client(
            world,
            client_id,
            sm_ids::YOU_CANNOT_DESTROY_IT_BECAUSE_THE_NUMBER_IS_INCORRECT,
        );
        return;
    }
    if is_collar_in_use(world, object_id, pkt.object_id) {
        crate::game_loop::helpers::send_sm_bare_to_client(
            world,
            client_id,
            sm_ids::YOUR_PET_HAS_BEEN_SUMMONED_AND_MAY_NOT_BE_DESTROYED,
        );
        return;
    }

    unequip_if_worn(world, client_id, object_id, pkt.object_id);

    // Destroying the collar also deletes the pet. Object ids are used again later, so an
    // old row could give the pet to another item.
    if world.data.pet_data.is_pet_collar(item_id) {
        world
            .objects
            .get_component_mut::<crate::model::components::summons::PlayerPets>(&object_id)
            .map(|p| p.0.remove(&pkt.object_id));
        let _ = world.db.send(crate::db::DbCommand::DeletePetRow {
            collar_object_id: pkt.object_id,
        });
    }

    let Some(change) =
        inventory::remove_inventory_item_change(world, object_id, pkt.object_id, count)
    else {
        return;
    };
    // No explicit audit call here: `remove_by_object_id` noted the loss, and
    // `drain_item_audit` turns it into a record on the next tick. Recording it
    // here as well would double-count exactly the destroys people look at most.
    inventory::send_inventory_update(world, object_id, vec![change]);
    inventory::tell_items_are_gone(world, object_id, item_id, count);
}

/// The `Crystallize` common skill (`CommonSkill.CRYSTALLIZE`).
const CRYSTALLIZE_SKILL_ID: i32 = 248;

/// `RequestCrystallizeItem`: breaks an item into crystals. The level of the skill
/// Crystallize decides which grades are possible, from 1 for D to 5 for S. An enchanted
/// item gives more.
pub(crate) fn handle_request_crystallize_item(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(pkt) = cp::items::RequestDestroyItem::read(body) else {
        return;
    }; // same layout (objectId, count)
    let Some(player_oid) = world.player_oid(client_id) else {
        return;
    };
    if crate::game_loop::commerce::trade::is_trading(world, player_oid) {
        crate::game_loop::helpers::send_sm_and_action_failed(
            world,
            client_id,
            sm_ids::YOU_CANNOT_DISCARD_OR_DESTROY_AN_ITEM_WHILE_TRADING_AT_A_PRIVATE_STORE,
            &[],
        );
        return;
    }
    if world
        .objects
        .get_component::<crate::model::Player>(&player_oid)
        .is_some_and(|p| p.store_type != 0)
    {
        crate::game_loop::helpers::send_sm_and_action_failed(
            world,
            client_id,
            sm_ids::WHILE_OPERATING_A_PRIVATE_STORE_OR_WORKSHOP_YOU_CANNOT_DISCARD_DESTROY_OR_TRADE_AN_ITEM,
            &[],
        );
        return;
    }
    if crate::game_loop::helpers::is_dead(world, player_oid)
        || crate::game_loop::skills::abnormal::is_blocked_from_actions(world, player_oid)
        || crate::game_loop::skills::abnormal::is_control_blocked(world, player_oid)
    {
        crate::game_loop::helpers::send_action_failed(world, client_id);
        return;
    }
    // Locate the item + its crystallization facts.
    let Some((item_id, held, enchant_level)) = world
        .objects
        .get_component::<Inventory>(&player_oid)
        .and_then(|inv| {
            inv.by_object_id(pkt.object_id)
                // A shadow item cannot be crystallized. Otherwise a cheap one could be
                // turned into crystals.
                .filter(|it| !crate::game_loop::items::item_mana::is_shadow_item(it.mana_left))
                .map(|it| (it.item_id, it.count, it.enchant_level))
        })
    else {
        return;
    };
    let Some(t) = world.data.item_data.get(item_id) else {
        return;
    };
    let Some(crystal_item) = t
        .crystal_type
        .crystal_item_id()
        .filter(|_| t.is_crystallizable())
    else {
        crate::game_loop::helpers::send_action_failed(world, client_id);
        return;
    };
    let crystals_per_item = i64::from(t.crystal_count_at(enchant_level));
    let required = t.crystal_type.required_crystallize_level();
    let skill_level = world
        .objects
        .get_component::<crate::model::components::skills::SkillBook>(&player_oid)
        .and_then(|b| b.0.get(&CRYSTALLIZE_SKILL_ID).copied())
        .unwrap_or(0);
    if skill_level < required {
        crate::game_loop::helpers::send_sm_and_action_failed(
            world,
            client_id,
            sm_ids::YOU_MAY_NOT_CRYSTALLIZE_THIS_ITEM_YOUR_CRYSTALLIZATION_SKILL_LEVEL_IS_TOO_LOW,
            &[],
        );
        return;
    }
    let count = pkt.count;
    if !(1..=held).contains(&count) {
        crate::game_loop::helpers::send_sm_and_action_failed(
            world,
            client_id,
            sm_ids::YOU_CANNOT_DESTROY_IT_BECAUSE_THE_NUMBER_IS_INCORRECT,
            &[],
        );
        return;
    }

    // Unequip first if worn, then destroy, then award the crystals.
    unequip_if_worn(world, client_id, player_oid, pkt.object_id);
    let Some(removed) =
        inventory::remove_inventory_item_change(world, player_oid, pkt.object_id, count)
    else {
        return;
    };
    let total = crystals_per_item * count;
    for (message, params) in [
        (
            sm_ids::S1_HAS_BEEN_CRYSTALLIZED,
            vec![SmParam::ItemName(item_id)],
        ),
        (
            sm_ids::YOU_HAVE_EARNED_S2_S1_S,
            vec![SmParam::ItemName(crystal_item), SmParam::Long(total)],
        ),
    ] {
        send_to_client(
            world,
            client_id,
            server_packets::system_message_with(message, &params),
        );
    }
    add_inventory_item(world, player_oid, crystal_item, total);
    // InventoryUpdate: the destroyed item + the crystal stack (as a modify).
    let mut changes = vec![removed];
    if let Some(inv) = world.objects.get_component::<Inventory>(&player_oid)
        && let Some(stack) = inv.first_of_item(crystal_item)
    {
        changes.push(crate::model::inventory::ItemChange::Modified(*stack));
    }
    inventory::send_inventory_update(world, player_oid, changes);
}

/// Send a bare `$s1` system-message line to one client.
pub(crate) fn send_item_message(world: &World, client_id: u32, text: &str) {
    send_to_client(
        world,
        client_id,
        server_packets::system_message_with(sm_ids::S1_2, &[SmParam::Text(text.to_string())]),
    );
}

fn item_is_equipped(world: &World, object_id: i32, item_object_id: i32) -> bool {
    world
        .objects
        .get_component::<Inventory>(&object_id)
        .is_some_and(|inv| inv.paperdoll_slot_of(item_object_id).is_some())
}

/// Whether the conditions of an item allow its use. An item without data is allowed.
fn condition_allows(
    world: &World,
    object_id: i32,
    item_object_id: i32,
    send_message: bool,
) -> bool {
    let Some(item_id) = world
        .objects
        .get_component::<Inventory>(&object_id)
        .and_then(|inv| inv.by_object_id(item_object_id).map(|it| it.item_id))
    else {
        return true;
    };
    let Some(template) = world.data.item_data.get(item_id) else {
        return true;
    };
    super::check_condition(world, object_id, template, send_message)
}
