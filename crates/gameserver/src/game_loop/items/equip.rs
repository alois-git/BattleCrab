//! The equip/paperdoll lifecycle: equip clicks, unequip, slot displacement
//! refresh and equipped-item destruction.

use super::use_etc_item;
use crate::game_loop::character::inventory;
use crate::model::inventory::Inventory;
use crate::world::World;
/// The holder of a cursed weapon can neither change what is in the hands nor put on formal
/// wear.
///
/// This is only checked for the player's own request. The curse itself puts the weapon on
/// through [`use_equipable_item`], which must not be blocked.
pub(super) fn cursed_weapon_blocks_equip(
    world: &World,
    object_id: i32,
    item_object_id: i32,
) -> bool {
    use crate::data::item_data::{SLOT_L_HAND, SLOT_LR_HAND, SLOT_R_HAND};

    if world
        .objects
        .get_component::<crate::model::Player>(&object_id)
        .is_none_or(|p| p.cursed_weapon_equipped_id == 0)
    {
        return false;
    }
    let Some((item_id, body_part)) = inventory::item_id_of(world, object_id, item_object_id)
        .map(|id| (id, world.data.item_data.get(id).map_or(0, |t| t.body_part)))
    else {
        return false;
    };
    // "Don't allow to put formal wear while a cursed weapon is equipped."
    item_id == FORMAL_WEAR_ITEM_ID || matches!(body_part, SLOT_LR_HAND | SLOT_L_HAND | SLOT_R_HAND)
}

const FORMAL_WEAR_ITEM_ID: i32 = 6408;

/// Puts an item on or takes it off. During a cast or an attack this waits until the action
/// is over.
pub(crate) fn use_equipable_item(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    item_object_id: i32,
) {
    use crate::model::components::combat::{AttackState, Casting, QueuedAction};

    let is_equipable = {
        let catalog = &world.data.item_data;
        let Some(inventory) = world.objects.get_component::<Inventory>(&object_id) else {
            return;
        };
        let Some(item) = inventory.by_object_id(item_object_id) else {
            return;
        };
        let Some(template) = catalog.get(item.item_id) else {
            return;
        };
        template.is_equipable()
    };
    if !is_equipable {
        use_etc_item(world, client_id, object_id, item_object_id);
        return;
    }

    let mid_swing = world
        .objects
        .get_component::<AttackState>(&object_id)
        .is_some_and(|st| st.attack_end_tick > world.tick);
    if mid_swing || world.objects.has_component::<Casting>(&object_id) {
        world
            .objects
            .add_components(&object_id, QueuedAction::UseItem { item_object_id });
        return;
    }

    let catalog = &world.data.item_data;
    let Some(inventory) = world.objects.get_component_mut::<Inventory>(&object_id) else {
        return;
    };

    // Take off by object id. The slot in the item data can stand for two slots, as with
    // rings and earrings.
    let was_equipped = inventory.paperdoll_slot_of(item_object_id).is_some();
    let changed = if was_equipped {
        inventory.unequip_item(item_object_id)
    } else {
        inventory.equip_item(catalog, item_object_id)
    };
    finish_equip_change(world, client_id, object_id, &changed);
    // A shadow item loses one point of mana when it is put on, and its timer starts. This
    // comes last, because the item is destroyed if that was its last point.
    if !was_equipped
        && world
            .objects
            .get_component::<Inventory>(&object_id)
            .is_some_and(|inv| inv.paperdoll_slot_of(item_object_id).is_some())
    {
        crate::game_loop::items::item_mana::on_item_equipped(world, object_id, item_object_id);
    }
}

/// Finishes a change of worn items: updates the bonuses and stats, then sends the worn
/// items, `UserInfo` and `InventoryUpdate`. Without `ExUserInfoEquipSlot` the client does
/// not show new rings and earrings on the character.
pub(crate) fn finish_equip_change(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    changed: &[i32],
) {
    if changed.is_empty() {
        return;
    }
    let mut changed = changed.to_vec();
    if let Some(lure) =
        crate::game_loop::activities::fishing::unhook_lure_without_rod(world, object_id)
    {
        changed.push(lure);
    }
    let changed = changed.as_slice();
    apply_paperdoll_change(world, client_id, object_id, changed);

    let changes = inventory::modified_changes(world, object_id, changed);
    inventory::send_inventory_update(world, object_id, changes);
    refresh_after_paperdoll_change(world, object_id);
    // No mana of a shadow item is taken here, because this also runs after an enchant or
    // when mounting. See [`super::item_mana`].
}

/// Takes an item off if it is worn, and updates the client. Used by everything that takes
/// an item away: destroying, dropping, a failed enchant, mounting and so on.
pub(crate) fn unequip_if_worn(world: &mut World, client_id: u32, object_id: i32, item_oid: i32) {
    let changed = world
        .objects
        .get_component_mut::<Inventory>(&object_id)
        .map(|inv| inv.unequip_item(item_oid))
        .unwrap_or_default();
    finish_equip_change(world, client_id, object_id, &changed);
}

/// Adds or removes the augmentation bonuses of the changed items, then computes the stats.
/// An item that has already left the bag counts as taken off.
fn apply_paperdoll_change(world: &mut World, client_id: u32, object_id: i32, changed: &[i32]) {
    for &item_oid in changed {
        let equipped = world
            .objects
            .get_component::<Inventory>(&object_id)
            .is_some_and(|inv| inv.paperdoll_slot_of(item_oid).is_some());
        if equipped {
            crate::game_loop::stats::options::apply_item_options(world, object_id, item_oid);
        } else {
            crate::game_loop::stats::options::remove_item_options(world, object_id, item_oid);
        }
    }
    // The change is saved with the next save of the character.
    refresh_equip_state(world, client_id, object_id);
}

/// Destroys `count` of an item, and takes it off correctly if it was worn. Use this instead
/// of `Inventory::remove_item` for anything that can be worn. Returns the changes for the
/// caller's `InventoryUpdate`.
pub(crate) fn destroy_item_by_id(
    world: &mut World,
    owner_oid: i32,
    item_id: i32,
    count: i64,
) -> Vec<crate::model::inventory::ItemChange> {
    use crate::model::inventory::Inventory;
    let before = world
        .objects
        .get_component::<Inventory>(&owner_oid)
        .map(|inv| inv.equipped_object_ids())
        .unwrap_or_default();
    let changes = world
        .objects
        .get_component_mut::<Inventory>(&owner_oid)
        .map(|inv| inv.remove_item(item_id, count))
        .unwrap_or_default();
    let unequipped = unequipped_by_removal(&before, &changes);
    if !unequipped.is_empty() {
        // An offline owner has no client. The stats are still updated.
        let client_id = crate::game_loop::helpers::client_for_player(world, owner_oid).unwrap_or(0);
        finish_equipped_item_destroyed(world, client_id, owner_oid, &unequipped);
    }
    changes
}

/// Like [`destroy_item_by_id`], but for one certain item. Others of the same kind stay.
pub(crate) fn destroy_item_by_object_id(
    world: &mut World,
    owner_oid: i32,
    object_id: i32,
    count: i64,
) -> Option<crate::model::inventory::ItemChange> {
    use crate::model::inventory::Inventory;
    let before = world
        .objects
        .get_component::<Inventory>(&owner_oid)
        .map(|inv| inv.equipped_object_ids())
        .unwrap_or_default();
    let change = world
        .objects
        .get_component_mut::<Inventory>(&owner_oid)
        .and_then(|inv| inv.remove_by_object_id(object_id, count))?;
    let unequipped = unequipped_by_removal(&before, std::slice::from_ref(&change));
    if !unequipped.is_empty() {
        let client_id = crate::game_loop::helpers::client_for_player(world, owner_oid).unwrap_or(0);
        finish_equipped_item_destroyed(world, client_id, owner_oid, &unequipped);
    }
    Some(change)
}

/// The tail of [`finish_equip_change`]: the owner-wide penalties and passives
/// a paperdoll change can flip. Each sends its own packets, and only when the
/// value it owns actually moved.
pub(crate) fn refresh_after_paperdoll_change(world: &mut World, object_id: i32) {
    // The penalty for items above the character's grade may change.
    crate::game_loop::skills::expertise::refresh_expertise_penalty(world, object_id);
    crate::game_loop::stats::weight::refresh_weight_penalty(world, object_id);
    crate::game_loop::items::item_skills::refresh_item_skills(world, object_id);
    // Some passive skills only work with a certain kind of armor.
    crate::game_loop::stats::passive_skills::refresh_conditioned_passives(world, object_id);
    // The armor sets come last, because they compute the passive skills again.
    crate::game_loop::items::armor_sets::refresh_armor_sets(world, object_id);
}

/// Cleans up after a worn item was destroyed: removes its bonuses and updates the character
/// in the client. Otherwise the client would still show a weapon that is gone.
///
/// Remember [`Inventory::equipped_object_ids`] before the item is removed, and pass it
/// through [`unequipped_by_removal`]. Call this before sending the `InventoryUpdate`.
pub(crate) fn finish_equipped_item_destroyed(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    unequipped: &[crate::model::inventory::ItemInstance],
) {
    if unequipped.is_empty() {
        return;
    }
    // The items are not in the bag any more, so their augmentation is read from these
    // copies.
    for it in unequipped {
        crate::game_loop::stats::options::remove_option_ids(
            world,
            object_id,
            &it.augment_options(),
        );
    }
    refresh_equip_state(world, client_id, object_id);
    refresh_after_paperdoll_change(world, object_id);
}

/// The items that were worn before the removal and are gone now. `before` must be taken
/// before the removal.
pub(crate) fn unequipped_by_removal(
    before: &[i32],
    changes: &[crate::model::inventory::ItemChange],
) -> Vec<crate::model::inventory::ItemInstance> {
    use crate::model::inventory::ItemChange;
    changes
        .iter()
        .filter_map(|c| match c {
            // If only a part of a stack is gone, the rest stays worn.
            ItemChange::Removed(it) if before.contains(&it.object_id) => Some(*it),
            _ => None,
        })
        .collect()
}

/// Computes the stats and sends the worn items and `UserInfo`. Must be called after every
/// change of worn items, also when a worn item is dropped or destroyed. Otherwise the
/// client would still show an item that is gone.
pub(crate) fn refresh_equip_state(world: &mut World, client_id: u32, object_id: i32) {
    // The stats must be computed before `UserInfo` is sent.
    if let Some((player, base, mods, inventory, mut vitals, mut speeds, mut combat)) =
        world.objects.get_many_mut::<(
            &crate::model::Player,
            &crate::model::components::stats::BaseStats,
            &crate::model::components::stats::StatModifiers,
            &Inventory,
            &mut crate::model::components::stats::Vitals,
            &mut crate::model::components::stats::Speeds,
            &mut crate::model::components::stats::CombatStats,
        )>(&object_id)
    {
        player.recalculate_stats(&world.data, base, mods, inventory, &mut speeds, &mut combat);
        // Items can also change the maximum HP and MP. The current values are lowered if
        // they are now too high.
        let t = world
            .data
            .player_templates
            .get_or_base(player.class_id, player.base_class_id)
            .cloned()
            .unwrap_or_default();
        vitals.max_hp = crate::model::max_vitals::calc_max_hp(
            &world.data,
            &t,
            player.level,
            Some(inventory),
            mods,
        ) as i32;
        vitals.max_mp = crate::model::max_vitals::calc_max_mp(
            &world.data,
            &t,
            player.level,
            Some(inventory),
            mods,
        ) as i32;
        vitals.cur_hp = vitals.cur_hp.min(vitals.max_hp as f64);
        vitals.cur_mp = vitals.cur_mp.min(vitals.max_mp as f64);
    }

    let _ = client_id;
    crate::game_loop::character::player_info::send_user_info(world, object_id);
}
