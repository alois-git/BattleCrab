//! Enchant scroll flow (Java `EnchantScrolls` item handler +
//! `RequestEnchantItem`). Built on the
//! [`EnchantData`](crate::data::enchant_data::EnchantData) chance engine.
//!
//! Sequence: double-click a scroll → [`open`] adds an [`EnchantRequest`] and
//! sends `ChooseInventoryItem` → the client picks the target and sends
//! `RequestEnchantItem` ([`handle_enchant`]), which destroys the scroll, rolls, and applies
//! the outcome (`+1` on success, or safe-retain / blessed-reset /
//! destroy + crystallize on failure).
//!
//! CT_0 has no support items, no random success step (success is always
//! `+1`) and no anti-autoenchant timestamp guard: `RequestEnchantItem` reads
//! only the target and goes straight from validation to the scroll destroy.
//!
//! Genuinely absent:
//! - The milestone announce/firework: no `announce` attribute exists anywhere in
//!   `EnchantItemData.xml` on this dist, so there is nothing to drive it.
//!
//! On-enchant armor skills were never an enchant gap: they belong to
//! `ArmorSetData` (`game_loop::armor_sets`).

use commons::network::PacketReader;

use crate::data::item_data::kinds::EtcItemType;
use crate::game_loop::character::inventory;
use crate::model::components::commerce::EnchantRequest;
use crate::model::inventory::Inventory;
use crate::network::server_packets::{self as sp, enchant_result};
use crate::world::World;

use crate::game_loop::helpers::{player_of, send_to_client as send};
use crate::game_loop::items::{finish_equip_change, unequip_if_worn};
use crate::game_loop::moderation::punishment;
/// Facts about an inventory item the enchant flow needs (item id + current
/// enchant), or `None` if the object id isn't in the player's inventory.
fn item_facts(world: &World, player: i32, object_id: i32) -> Option<(i32, i32)> {
    world
        .objects
        .get_component::<Inventory>(&player)
        .and_then(|inv| inv.by_object_id(object_id))
        .map(|it| (it.item_id, it.enchant_level))
}

/// `EnchantScrolls.useItem`: open the enchant window for a scroll — add the
/// request and send `ChooseInventoryItem`. Blocked if another enchant is
/// already in progress. (Called from `items::use_etc_item`.)
pub(crate) fn open(world: &mut World, client_id: u32, player: i32, scroll_object_id: i32) {
    if world.objects.has_component::<EnchantRequest>(&player) {
        return;
    }
    let Some((scroll_item_id, _)) = item_facts(world, player, scroll_object_id) else {
        return;
    };
    world.objects.add_components(
        &player,
        EnchantRequest {
            scroll_oid: scroll_object_id,
            item_oid: 0,
            processing: false,
        },
    );
    send(world, client_id, sp::choose_inventory_item(scroll_item_id));
}

/// The two `Character.ini` gates the data layer cannot reach, resolved for one
/// item: `EnchantBlackList` membership and `DisableOverEnchanting`.
fn target_gates(world: &World, item_id: i32) -> crate::data::enchant_data::TargetGates {
    crate::data::enchant_data::TargetGates {
        blacklisted: world
            .cfg
            .character
            .enchant_black_list
            .binary_search(&item_id)
            .is_ok(),
        disable_over_enchanting: world.cfg.character.disable_over_enchanting,
    }
}

/// `RequestEnchantItem`: consume the scroll, roll, and apply the result.
pub(crate) fn handle_enchant(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(player) = player_of(world, client_id) else {
        return;
    };
    let mut r = PacketReader::new(body);
    // CT_0 reads only the target (`_supportId` is commented out upstream).
    let Some(item_oid) = r.read_i32() else { return };

    // Must have a non-processing request; mark it processing.
    match world
        .objects
        .get_component::<EnchantRequest>(&player)
        .map(|q| q.processing)
    {
        Some(false) => {}
        _ => return,
    }
    let scroll_oid = world
        .objects
        .get_component::<EnchantRequest>(&player)
        .map_or(0, |q| q.scroll_oid);
    if let Some(q) = world.objects.get_component_mut::<EnchantRequest>(&player) {
        q.item_oid = item_oid;
        q.processing = true;
    }

    let err = |world: &mut World| {
        world.objects.remove_component::<EnchantRequest>(&player);
        send(world, client_id, enchant_result(0));
    };

    // Resolve scroll + target templates.
    let (Some((scroll_item_id, _)), Some((item_id, current))) = (
        item_facts(world, player, scroll_oid),
        item_facts(world, player, item_oid),
    ) else {
        world.objects.remove_component::<EnchantRequest>(&player);
        return;
    };
    let Some(scroll) = world.data.enchant.scroll(scroll_item_id).cloned() else {
        world.objects.remove_component::<EnchantRequest>(&player);
        return;
    };
    let Some(scroll_tpl) = world.data.item_data.get(scroll_item_id).cloned() else {
        return;
    };
    let Some(target_tpl) = world.data.item_data.get(item_id).cloned() else {
        return;
    };
    let etc = scroll_tpl.etc_item_type;

    if !world.data.enchant.is_target_valid(
        &scroll,
        etc.is_enchant_weapon(),
        &target_tpl,
        current,
        target_gates(world, target_tpl.item_id),
    ) {
        err(world);
        return;
    }

    // Consume one scroll (Java destroyItem). If it's gone, error out — and
    // punish: the client can't press Enchant without the scroll in the bag.
    let removed = inventory::remove_inventory_item_change(world, player, scroll_oid, 1).is_some();
    if !removed {
        punishment::illegal_action(
            world,
            player,
            &format!("Player {player} tried to enchant with a scroll he doesn't have"),
        );
        err(world);
        return;
    }
    // Roll. `chance_no_bonus` is the group chance with the safe-enchant
    // short-circuit but without the flat bonus (Java `getChance`, used both as
    // the success-increment guard and the base of `finalChance`).
    let chance_no_bonus = world.data.enchant.base_chance(
        &target_tpl,
        target_tpl.is_magic_weapon,
        scroll.scroll_group_id,
        current,
        scroll.safe_enchant,
        0.0,
    );
    if chance_no_bonus < 0.0 {
        err(world);
        return;
    }
    let final_chance = (chance_no_bonus + scroll.bonus_rate).min(100.0);
    let success = world.roll_f64() * 100.0 < final_chance;

    // Java `RequestEnchantItem` `Config.LOG_ITEM_ENCHANTS` — but recorded once
    // here, at the decision, rather than duplicated across Java's six
    // success/fail/safe/blessed branches. The outcome is a field, so the record
    // carries the same information without six sites that can drift apart.
    if world.cfg.general.log_item_enchants {
        let char_name = world
            .objects
            .get_component::<crate::model::Player>(&player)
            .map(|p| p.name.clone());
        commons::audit::record(
            commons::audit::Category::Enchant,
            serde_json::json!({
                "kind": "item",
                "result": if success { "success" } else { "fail" },
                "char_name": char_name,
                "oid": player,
                "item_oid": item_oid,
                "enchant_from": current,
                "chance": final_chance,
                "scroll_id": scroll.id,
            }),
        );
    }

    if success {
        // CT_0 SUCCESS arm: always `+1` (`item.setEnchantLevel(level + 1)`).
        apply_success(world, client_id, player, item_oid, current, chance_no_bonus);
    } else {
        apply_failure(
            world,
            client_id,
            player,
            item_oid,
            current,
            etc,
            &target_tpl,
        );
    }

    // CT_0 ends every enchant with `setActiveEnchantItemId(ID_NONE)`: the next
    // scroll must be used again, which matters because CT_0 scrolls don't stack
    // and this one is gone.
    world.objects.remove_component::<EnchantRequest>(&player);
    inventory::send_inventory_item_list(world, player);
}

/// Success: raise the enchant by one, then refresh. The guard on
/// `chance_no_bonus > 0` matches Java (a 0%-group enchant can't step up).
fn apply_success(
    world: &mut World,
    client_id: u32,
    player: i32,
    item_oid: i32,
    current: i32,
    chance_no_bonus: f64,
) {
    let new_level = if chance_no_bonus > 0.0 {
        current + 1
    } else {
        current
    };
    if let Some(inv) = world.objects.get_component_mut::<Inventory>(&player) {
        inv.set_item_enchant(item_oid, new_level);
    }
    send(world, client_id, enchant_result(new_level));
    // If the item is equipped, its enchant glow + stat bonus must refresh.
    if world
        .objects
        .get_component::<Inventory>(&player)
        .is_some_and(|inv| inv.paperdoll_slot_of(item_oid).is_some())
    {
        finish_equip_change(world, client_id, player, &[item_oid]);
    }
}

/// Failure: safe-retain, blessed-reset, or destroy + crystallize (Java's three
/// failure branches).
fn apply_failure(
    world: &mut World,
    client_id: u32,
    player: i32,
    item_oid: i32,
    current: i32,
    etc: EtcItemType,
    target_tpl: &crate::data::item_data::template::ItemTemplate,
) {
    // Safe scroll: level retained, nothing lost.
    if etc.is_safe() {
        send(world, client_id, enchant_result(0));
        return;
    }

    // An equipped item is unequipped on a non-safe failure.
    unequip_if_worn(world, client_id, player, item_oid);

    // Blessed / blessed-down: the item survives; blessed resets to 0,
    // blessed-down drops by 1.
    if etc.is_blessed() || etc.is_blessed_down() {
        let new_level = if etc.is_blessed_down() {
            (current - 1).max(0)
        } else {
            0
        };
        if let Some(inv) = world.objects.get_component_mut::<Inventory>(&player) {
            inv.set_item_enchant(item_oid, new_level);
        }
        send(world, client_id, enchant_result(0));
        return;
    }

    // Normal scroll: the item is destroyed and partly crystallized.
    if let Some(inv) = world.objects.get_component_mut::<Inventory>(&player) {
        inv.remove_by_object_id(item_oid, 1);
    }
    let crystal_count = target_tpl.crystal_count;
    let count = if crystal_count > 0 {
        (crystal_count - (crystal_count + 1) / 2).max(0) as i64
    } else {
        0
    };
    let crystal_id = target_tpl.crystal_type.crystal_item_id();
    match (crystal_id, count) {
        (Some(cid), n) if n > 0 => {
            if let Some(new_oid) = world.alloc_object_id()
                && let Some(inv) = world.objects.get_component_mut::<Inventory>(&player)
            {
                inv.add_item(&world.data.item_data, new_oid, cid, n);
            }
            send(world, client_id, enchant_result(0));
        }
        _ => send(world, client_id, enchant_result(0)),
    }
}

// ---------------------------------------------------------------------------
// Over-enchant protection (`Character.ini`'s `OverEnchantProtection` /
// `OverEnchantPunishment`)
// ---------------------------------------------------------------------------

/// `EnterWorld`'s over-enchant sweep: destroy every equipable item enchanted
/// past its category's ceiling, then punish the owner once if anything went.
///
/// Java runs the same sweep from `UseItem` as well; the port hooks only the
/// login path, because the only way an item's enchant level changes in between
/// is this module — which cannot exceed the ceiling it just checked. An item
/// that arrives over the line got there out-of-band (a restored row, a GM
/// `//enchant`), and login is where that shows up.
///
/// GMs are exempt (`&& !player.isGM()`), which is what makes `//enchant`
/// testable at all.
pub(crate) fn over_enchant_sweep(world: &mut World, player: i32) {
    if !world.cfg.character.over_enchant_protection {
        return;
    }
    if world
        .objects
        .get_component::<crate::model::Player>(&player)
        .is_some_and(|p| p.is_gm(&world.data))
    {
        return;
    }
    // Collect first: the destroy path takes `&mut world`. Keyed on the
    // **object id**, because the rule is about one over-enchanted instance —
    // destroying by item id would also take a plain duplicate of the same id,
    // which is why Java passes the `Item` rather than its template id.
    let offenders: Vec<(i32, i32, i32, i32, i64)> = {
        let Some(inv) = world.objects.get_component::<Inventory>(&player) else {
            return;
        };
        inv.items()
            .iter()
            .filter_map(|it| {
                let t = world.data.item_data.get(it.item_id)?;
                if !t.is_equipable() {
                    return None;
                }
                let ceiling = world.data.enchant.max_enchant_for_type2(t.type2)?;
                (it.enchant_level > ceiling).then_some((
                    it.object_id,
                    it.item_id,
                    it.enchant_level,
                    ceiling,
                    it.count,
                ))
            })
            .collect()
    };
    if offenders.is_empty() {
        return;
    }
    for (object_id, item_id, enchant, ceiling, count) in &offenders {
        tracing::info!(
            "Over-enchanted (+{enchant}) item {item_id} (ceiling {ceiling}) removed from player {player}"
        );
        crate::game_loop::items::destroy_item_by_object_id(world, player, *object_id, *count);
    }
    let punishment = world.cfg.character.over_enchant_punishment;
    if punishment != crate::model::punishment::IllegalActionPunishment::None {
        crate::game_loop::moderation::punishment::handle_illegal_player_action(
            world,
            player,
            "has over-enchanted items.",
            punishment,
        );
    }
}
