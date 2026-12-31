//! Dyes (henna): drawing and removing a symbol, and the Symbol Maker NPC.
//!
//! A dye changes the six base stats, so drawing or removing one recomputes all stats. Dyes
//! are permanent in Interlude.

use crate::data::item_data::ADENA_ID;
use crate::game_loop::character::inventory;
use crate::game_loop::character::inventory::{adena, send_inventory_item_list};
use crate::game_loop::combat::target::can_interact;
use crate::game_loop::helpers::{player_of, send_to_client as send};
use crate::game_loop::npc::npc_id_of;
use crate::model::Player;
use crate::model::components;

use crate::model::inventory::Inventory;
use crate::model::stats::BaseStat;
use crate::network::server_packets::{self as sp, HennaStatWire, SmParam, StatPreview, sm_ids};
use crate::scripts::misc_npcs::SYMBOL_MAKERS;
use crate::world::World;

/// A character has no dye slots before the first class change, 2 after it and 3 after the
/// second.
pub(crate) fn max_slots(data: &crate::data::GameData, class_id: i32) -> i32 {
    let c = &data.categories;
    if c.contains("SECOND_CLASS_GROUP", class_id) {
        2
    } else if c.contains("THIRD_CLASS_GROUP", class_id)
        || c.contains("FOURTH_CLASS_GROUP", class_id)
    {
        3
    } else {
        0
    }
}

fn empty_slots(world: &World, oid: i32) -> i32 {
    let Some(class_id) = world
        .objects
        .get_component::<Player>(&oid)
        .map(|p| p.class_id)
    else {
        return 0;
    };
    let total = max_slots(&world.data, class_id);
    let worn = world
        .objects
        .get_component::<components::skills::HennaSlots>(&oid)
        .map(|h| h.worn() as i32)
        .unwrap_or(0);
    (total - worn).max(0)
}

fn class_id_of(world: &World, oid: i32) -> i32 {
    world
        .objects
        .get_component::<Player>(&oid)
        .map(|p| p.class_id)
        .unwrap_or(0)
}

/// `RequestHennaItemList`: shows the dyes that the player has and the class can use.
pub(crate) fn handle_item_list(world: &mut World, client_id: u32) {
    let Some(oid) = player_of(world, client_id) else {
        return;
    };
    send(
        world,
        client_id,
        sp::henna_equip_list(adena(world, oid), &equip_henna_lines(world, oid)),
    );
}

/// `RequestHennaRemoveList`: shows the dyes that are drawn.
pub(crate) fn handle_remove_list(world: &mut World, client_id: u32) {
    let Some(oid) = player_of(world, client_id) else {
        return;
    };
    let worn = world
        .objects
        .get_component::<components::skills::HennaSlots>(&oid)
        .map(|h| h.0)
        .unwrap_or_default();
    // This column is always 1.
    let lines: Vec<sp::HennaLine> = worn
        .iter()
        .filter_map(|d| *d)
        .filter_map(|dye_id| world.data.hennas.get(dye_id))
        .map(|h| (h.dye_id, h.dye_item_id, h.cancel_count, h.cancel_fee, true))
        .collect();
    send(
        world,
        client_id,
        sp::henna_remove_list(adena(world, oid), empty_slots(world, oid), &lines),
    );
}

/// `RequestHennaItemInfo`: shows how the base stats would change with this dye.
pub(crate) fn handle_item_info(world: &mut World, client_id: u32, symbol_id: i32) {
    let Some(oid) = player_of(world, client_id) else {
        return;
    };
    let Some(henna) = world.data.hennas.get(symbol_id).cloned() else {
        return;
    };
    let class_id = class_id_of(world, oid);
    let Some(base) = world
        .objects
        .get_component::<components::stats::BaseStats>(&oid)
        .copied()
    else {
        return;
    };
    let stats = stat_preview(&base, |s| current(&base, s) + henna.base_stat(s));
    send(
        world,
        client_id,
        sp::henna_item_draw_info(
            henna.dye_id,
            henna.dye_item_id,
            henna.wear_count,
            henna.wear_fee,
            henna.is_allowed_class(class_id),
            adena(world, oid),
            &stats,
        ),
    );
}

/// `RequestHennaItemRemoveInfo`: shows how the base stats would change without this dye.
pub(crate) fn handle_item_remove_info(world: &mut World, client_id: u32, symbol_id: i32) {
    let Some(oid) = player_of(world, client_id) else {
        return;
    };
    if symbol_id == 0 {
        return;
    }
    let Some(henna) = world.data.hennas.get(symbol_id).cloned() else {
        return;
    };
    let class_id = class_id_of(world, oid);
    let Some(base) = world
        .objects
        .get_component::<components::stats::BaseStats>(&oid)
        .copied()
    else {
        return;
    };
    let stats = stat_preview(&base, |s| current(&base, s) - henna.base_stat(s));
    send(
        world,
        client_id,
        sp::henna_item_remove_info(
            henna.dye_id,
            henna.dye_item_id,
            henna.cancel_count,
            henna.cancel_fee,
            henna.is_allowed_class(class_id),
            adena(world, oid),
            &stats,
        ),
    );
}

/// Whether the player talked to a symbol maker last and still stands beside them.
fn is_at_symbol_maker(world: &World, player_oid: i32) -> bool {
    world
        .objects
        .get_component::<components::player::LastFolkNpc>(&player_oid)
        .is_some_and(|&components::player::LastFolkNpc(npc_oid)| {
            npc_id_of(world, npc_oid).is_some_and(|id| SYMBOL_MAKERS.contains(&id))
                && can_interact(world, player_oid, npc_oid)
        })
}

/// `RequestHennaEquip`: draws a dye into the first free slot and takes the dyes and the
/// fee.
pub(crate) fn handle_equip(world: &mut World, client_id: u32, symbol_id: i32) {
    let Some(oid) = player_of(world, client_id) else {
        return;
    };
    if !is_at_symbol_maker(world, oid) {
        return;
    }
    let refuse = |world: &World, message_id: i16| {
        let message = sp::system_message_with(message_id, &[]);
        send(world, client_id, message);
    };
    let Some(henna) = world.data.hennas.get(symbol_id).cloned() else {
        refuse(world, sm_ids::THE_SYMBOL_INFORMATION_CANNOT_BE_FOUND);
        return;
    };
    if !henna.is_allowed_class(class_id_of(world, oid)) {
        refuse(world, sm_ids::THE_SYMBOL_CANNOT_BE_DRAWN);
        // The client never offers a dye that the class cannot wear, so this request is
        // forged.
        crate::game_loop::moderation::punishment::illegal_action(
            world,
            oid,
            &format!("Exploit attempt: player {oid} tryed to add a forbidden henna."),
        );
        return;
    }
    if empty_slots(world, oid) == 0 {
        refuse(world, sm_ids::NO_SLOT_EXISTS_TO_DRAW_THE_SYMBOL);
        return;
    }
    let dye_count = world
        .objects
        .get_component::<Inventory>(&oid)
        .map_or(0, |i| i.count_of(henna.dye_item_id));
    if dye_count < henna.wear_count {
        refuse(world, sm_ids::THE_SYMBOL_CANNOT_BE_DRAWN);
        return;
    }
    if adena(world, oid) < henna.wear_fee {
        refuse(world, sm_ids::YOU_DO_NOT_HAVE_ENOUGH_ADENA);
        return;
    }

    // Assign the first empty slot.
    let Some(slot) = world
        .objects
        .get_component_mut::<components::skills::HennaSlots>(&oid)
        .and_then(|h| {
            let idx = h.0.iter().position(|s| s.is_none())?;
            h.0[idx] = Some(henna.dye_id);
            Some(idx)
        })
    else {
        return;
    };
    let _ = slot;

    // Consume dyes + adena.
    if let Some(inv) = world.objects.get_component_mut::<Inventory>(&oid) {
        inv.remove_item(henna.dye_item_id, henna.wear_count);
        inv.remove_item(ADENA_ID, henna.wear_fee);
    }
    inventory::tell_items_are_gone(world, oid, ADENA_ID, henna.wear_fee);
    inventory::tell_items_are_gone(world, oid, henna.dye_item_id, henna.wear_count);

    apply_henna_change(world, client_id, oid);
    send_inventory_item_list(world, oid);
    send(
        world,
        client_id,
        sp::system_message_with(sm_ids::THE_SYMBOL_HAS_BEEN_ADDED, &[]),
    );
}

/// `RequestHennaRemove`: removes a dye for a fee and gives some of the dyes back.
pub(crate) fn handle_remove(world: &mut World, client_id: u32, symbol_id: i32) {
    let Some(oid) = player_of(world, client_id) else {
        return;
    };
    if !is_at_symbol_maker(world, oid) {
        return;
    }
    // Find the slot holding this dye.
    let slot = world
        .objects
        .get_component::<components::skills::HennaSlots>(&oid)
        .and_then(|h| h.0.iter().position(|s| *s == Some(symbol_id)));
    let Some(slot) = slot else { return };
    let Some(henna) = world.data.hennas.get(symbol_id).cloned() else {
        return;
    };

    if adena(world, oid) < henna.cancel_fee {
        send(
            world,
            client_id,
            sp::system_message_with(sm_ids::YOU_DO_NOT_HAVE_ENOUGH_ADENA, &[]),
        );
        return;
    }

    // Clear the slot.
    if let Some(h) = world
        .objects
        .get_component_mut::<components::skills::HennaSlots>(&oid)
    {
        h.0[slot] = None;
    }
    // Charge the cancel fee, refund the cancel count of dyes.
    if henna.cancel_fee > 0
        && let Some(inv) = world.objects.get_component_mut::<Inventory>(&oid)
    {
        inv.remove_item(ADENA_ID, henna.cancel_fee);
    }
    inventory::tell_items_are_gone(world, oid, ADENA_ID, henna.cancel_fee);
    if henna.cancel_count > 0 {
        inventory::add_inventory_item(world, oid, henna.dye_item_id, henna.cancel_count);
        send(
            world,
            client_id,
            sp::system_message_with(
                sm_ids::YOU_HAVE_EARNED_S2_S1_S,
                &[
                    SmParam::ItemName(henna.dye_item_id),
                    SmParam::Long(henna.cancel_count),
                ],
            ),
        );
    }

    apply_henna_change(world, client_id, oid);
    send_inventory_item_list(world, oid);
    send(
        world,
        client_id,
        sp::system_message_with(sm_ids::THE_SYMBOL_HAS_BEEN_DELETED, &[]),
    );
}

/// Builds the `HennaInfo` packet. Entering the world needs it before the player is in the
/// world, so it takes the data and not a player id.
pub(crate) fn henna_info_packet(
    data: &crate::data::GameData,
    class_id: i32,
    slots: &components::skills::HennaSlots,
) -> Vec<u8> {
    let sums = data.hennas.stat_sums(&slots.0);
    let wire = HennaStatWire {
        int_: sums.int_ as i16,
        str_: sums.str_ as i16,
        con: sums.con as i16,
        men: sums.men as i16,
        dex: sums.dex as i16,
        wit: sums.wit as i16,
    };
    let dyes: Vec<i32> = slots.dye_ids().collect();
    sp::henna_info(wire, max_slots(data, class_id), &dyes)
}

/// Sends the drawn dyes to the player.
pub(crate) fn send_henna_info(world: &World, client_id: u32, oid: i32) {
    let class_id = class_id_of(world, oid);
    let slots = world
        .objects
        .get_component::<components::skills::HennaSlots>(&oid)
        .cloned()
        .unwrap_or_default();
    let pkt = henna_info_packet(&world.data, class_id, &slots);
    send(world, client_id, pkt);
}

/// Recomputes all stats after a change of dyes and sends them to the player.
pub(crate) fn apply_henna_change(world: &mut World, client_id: u32, oid: i32) {
    crate::game_loop::items::armor_sets::refresh_base_stats(world, oid);
    crate::game_loop::helpers::recalculate_player_stats_and_vitals(world, oid);
    super::player_info::send_user_info(world, oid);
    send_henna_info(world, client_id, oid);
}

fn equip_henna_lines(world: &World, oid: i32) -> Vec<sp::HennaLine> {
    let class_id = class_id_of(world, oid);
    world
        .data
        .hennas
        .list_for_class(class_id)
        .iter()
        .filter(|h| {
            world
                .objects
                .get_component::<Inventory>(&oid)
                .is_some_and(|inv| inv.count_of(h.dye_item_id) > 0)
        })
        .map(|h| (h.dye_id, h.dye_item_id, h.wear_count, h.wear_fee, true))
        .collect()
}

/// The current effective value of a base stat (already includes worn henna).
fn current(base: &components::stats::BaseStats, stat: BaseStat) -> i32 {
    match stat {
        BaseStat::Str => base.str_,
        BaseStat::Con => base.con,
        BaseStat::Dex => base.dex,
        BaseStat::Int => base.int_,
        BaseStat::Men => base.men,
        BaseStat::Wit => base.wit,
    }
}

/// Build the six `(current, preview)` stat pairs in INT/STR/CON/MEN/DEX/WIT
/// wire order, where `preview` is produced by `f`.
fn stat_preview(base: &components::stats::BaseStats, f: impl Fn(BaseStat) -> i32) -> StatPreview {
    [
        (current(base, BaseStat::Int), f(BaseStat::Int) as i16),
        (current(base, BaseStat::Str), f(BaseStat::Str) as i16),
        (current(base, BaseStat::Con), f(BaseStat::Con) as i16),
        (current(base, BaseStat::Men), f(BaseStat::Men) as i16),
        (current(base, BaseStat::Dex), f(BaseStat::Dex) as i16),
        (current(base, BaseStat::Wit), f(BaseStat::Wit) as i16),
    ]
}

/// Removes the dyes that the new class may not wear. The player did not ask for it and gets
/// nothing back. Returns whether a dye was removed.
pub(crate) fn drop_hennas_the_class_cannot_wear(world: &mut World, oid: i32) -> bool {
    let Some(class_id) = world
        .objects
        .get_component::<Player>(&oid)
        .map(|p| p.class_id)
    else {
        return false;
    };
    let slots = world
        .objects
        .get_component::<components::skills::HennaSlots>(&oid)
        .map(|h| h.0)
        .unwrap_or_default();
    let mut removed = false;
    for (i, dye) in slots.iter().enumerate() {
        let Some(dye_id) = *dye else { continue };
        let allowed = world
            .data
            .hennas
            .get(dye_id)
            .is_some_and(|h| h.is_allowed_class(class_id));
        if !allowed
            && let Some(h) = world
                .objects
                .get_component_mut::<components::skills::HennaSlots>(&oid)
        {
            h.0[i] = None;
            removed = true;
        }
    }
    removed
}
