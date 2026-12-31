//! Gear equip/unequip handlers (`UseItem`, `RequestUnEquipItem`) and the
//! `EtcItem` "use" dispatch (`ExtractableItems` for pack/box items).

pub(crate) mod armor_sets;
pub(crate) mod augment;
mod conditions;
pub(crate) mod cursed_weapon;
pub mod enchant;
mod equip;
pub(crate) mod etc_item;
pub(crate) mod ground_items;
mod handlers;
pub(crate) mod item_mana;
pub(crate) mod item_skills;
mod shots;

pub(crate) use conditions::{
    check_condition, check_item_restriction, is_condition_attached, is_hero_item,
};

use equip::cursed_weapon_blocks_equip;

pub(crate) use equip::{
    destroy_item_by_id, destroy_item_by_object_id, finish_equip_change,
    finish_equipped_item_destroyed, refresh_after_paperdoll_change, refresh_equip_state,
    unequip_if_worn, unequipped_by_removal, use_equipable_item,
};
use etc_item::use_etc_item;

pub(crate) use etc_item::{destroy_used_item, use_herb, use_item_by_object_id};

pub(crate) use handlers::{
    handle_request_crystallize_item, handle_request_destroy_item, handle_request_item_list,
    handle_request_un_equip_item, handle_use_item, send_item_message,
};
pub(crate) use shots::{
    auto_shots, charge_fish_shot, charge_shot, handle_request_auto_soul_shot, recharge_shots,
    remove_auto_shot,
};

/// An augmented item can only be traded, sold or dropped if `AltAllowAugmentTrade` is on.
pub(crate) fn augment_trade_allowed(
    world: &crate::world::World,
    item: &crate::model::inventory::ItemInstance,
) -> bool {
    !item.is_augmented() || world.cfg.character.alt_allow_augment_trade
}

/// Whether the player has summoned, or rides, the pet of this collar.
fn is_collar_in_use(world: &crate::world::World, player: i32, collar_object_id: i32) -> bool {
    crate::game_loop::servitor::active_pet_collar(world, player) == Some(collar_object_id)
        || crate::game_loop::helpers::player(world, player)
            .is_some_and(|p| p.mount_collar_object_id == collar_object_id)
}

/// Whether an item must stay in the bag for now: the collar of a pet that is summoned or
/// ridden, or the enchant scroll that the player has chosen.
pub(crate) fn is_in_use(world: &crate::world::World, player: i32, object_id: i32) -> bool {
    let is_chosen_scroll = world
        .objects
        .get_component::<crate::model::components::commerce::EnchantRequest>(&player)
        .is_some_and(|request| request.scroll_oid == object_id);
    is_chosen_scroll || is_collar_in_use(world, player, object_id)
}
