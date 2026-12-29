//! Exchange lists (multisell): opening the window and doing the exchange. NPCs and the
//! community board use them.
//!
//! A normal list has one row per entry. A list that only shows what the player can pay for
//! (`exc_multisell`) has a row for each entry whose first ingredient the player carries and
//! does not wear. If the list keeps the enchant level, the product gets that of the
//! ingredient.
//!
//! Lists that give a random product and ingredients with a required enchant level are not
//! supported. No list that players can open needs them.

use crate::game_loop::helpers::send_to_client;
use tracing::warn;

use crate::data::multisell_data::{MultisellEntry, MultisellList, PAGE_SIZE};
use crate::game_loop::character::inventory;
use crate::game_loop::helpers::send_sm_to_client as send_sm;
use crate::model::components::commerce::{ActiveMultisell, PreparedRow};
use crate::model::inventory::{Inventory, ItemInstance};
use crate::network::client_packets as cp;
use crate::network::server_packets::{self as sp, SmParam, sm_ids};
use crate::world::World;

/// The most exchanges in one request.
const MULTISELL_AMOUNT_LIMIT: i64 = 10_000;

/// Opens an exchange list, one packet per page, and remembers it for the player. `npc_oid`
/// is the NPC that offers it, or `None` for the community board. It decides whether the
/// list is allowed and which castle gets the tax.
pub(crate) fn separate_and_send(
    world: &mut World,
    client_id: u32,
    player: i32,
    npc_oid: Option<i32>,
    list_id: i32,
    inventory_only: bool,
) {
    let npc_id = npc_oid.map(|oid| {
        world
            .objects
            .get_component::<crate::model::npc::Npc>(&oid)
            .map_or(0, |n| n.npc_id)
    });
    let Some(list) = world.data.multisells.get(list_id) else {
        warn!("Multisell: list {list_id} not found (player {player}).");
        return;
    };
    // The rate is fixed when the window opens, so the player pays the price
    // shown even if the castle changes hands meanwhile.
    let tax_rate = npc_oid
        .filter(|_| list.apply_taxes)
        .and_then(|oid| crate::game_loop::siege::treasury::town_tax_rate(world, oid))
        .unwrap_or(0.0);

    // A list can name the NPCs that may offer it.
    let restricted = match npc_id {
        Some(id) => !list.is_npc_allowed(id),
        None => list.is_npc_only(),
    };
    if !list.is_npc_allowed(-1) && restricted {
        warn!("Multisell: list {list_id} is not allowed from npc {npc_id:?} (player {player}).",);
        return;
    }

    let rows = if inventory_only {
        inventory_rows(world, player, list)
    } else {
        (0..list.entries.len())
            .map(|entry_index| PreparedRow {
                entry_index,
                item_object_id: 0,
                enchant_level: 0,
            })
            .collect()
    };

    let inventory = world.objects.get_component::<Inventory>(&player);
    let pages = build_pages(list, &rows, &world.data.item_data, tax_rate, inventory);
    for page in pages {
        send_to_client(world, client_id, page);
    }
    world.objects.add_components(
        &player,
        ActiveMultisell {
            list_id,
            npc_oid: npc_oid.unwrap_or(0),
            tax_rate,
            rows,
        },
    );
}

/// The player must still be near the NPC that opened the window. Otherwise it could be used
/// from anywhere.
fn npc_still_serves(world: &World, player: i32, active: &ActiveMultisell) -> bool {
    let Some(list) = world.data.multisells.get(active.list_id) else {
        return false;
    };
    if list.is_npc_allowed(-1) {
        return true;
    }
    let Some(npc_oid) = world
        .objects
        .get_component::<crate::model::components::player::LastFolkNpc>(&player)
        .map(|npc| npc.0)
    else {
        return false;
    };
    let npc_id = world
        .objects
        .get_component::<crate::model::npc::Npc>(&npc_oid)
        .map(|n| n.npc_id);
    npc_id.is_some_and(|id| list.is_npc_allowed(id))
        && npc_oid == active.npc_oid
        && crate::geo::distance::within_3d(
            world,
            player,
            npc_oid,
            crate::game_loop::combat::target::INTERACTION_DISTANCE,
        )
}

/// The rows for a list that only shows what the player can pay for: the first item for each
/// entry that fits its first ingredient and is not worn. Some lists do not accept augmented
/// items.
fn inventory_rows(world: &World, player: i32, list: &MultisellList) -> Vec<PreparedRow> {
    let Some(inv) = world.objects.get_component::<Inventory>(&player) else {
        return Vec::new();
    };
    list.entries
        .iter()
        .enumerate()
        .filter_map(|(entry_index, entry)| {
            let ingredient_id = entry.ingredients.first()?.id;
            if ingredient_id == crate::data::item_data::ADENA_ID {
                return None;
            }
            let item = inv.items().iter().find(|item| {
                item.item_id == ingredient_id
                    && inv.paperdoll_slot_of(item.object_id).is_none()
                    && !(list.no_augmented && item.is_augmented())
            })?;
            Some(PreparedRow {
                entry_index,
                item_object_id: item.object_id,
                enchant_level: item.enchant_level,
            })
        })
        .collect()
}

/// Builds the packets, one per page. An empty list still has one page.
fn build_pages(
    list: &MultisellList,
    rows: &[PreparedRow],
    items: &crate::data::item_data::ItemData,
    tax_rate: f64,
    inventory: Option<&Inventory>,
) -> Vec<Vec<u8>> {
    let mut pages = Vec::new();
    let mut index = 0;
    loop {
        pages.push(sp::multi_sell_list(
            list, rows, index, items, tax_rate, inventory,
        ));
        index += PAGE_SIZE;
        if index >= rows.len() {
            break;
        }
    }
    pages
}

/// `MultiSellChoose`: the player exchanges items.
pub(crate) fn handle_multi_sell_choose(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(pkt) = cp::items::MultiSellChoose::read(body) else {
        return;
    };
    let Some(player) = world.player_oid(client_id) else {
        return;
    };
    // C4 `RequestMultiSellChoose` gives up the open trade and goes on.
    crate::game_loop::commerce::trade::cancel_open_trade(world, player);

    // `(_amount < 1) || (_amount > MULTISELL_AMOUNT_LIMIT)`: the open list is
    // dropped, nothing is sent.
    if pkt.amount < 1 || pkt.amount > MULTISELL_AMOUNT_LIMIT {
        world.objects.remove_component::<ActiveMultisell>(&player);
        return;
    }

    // The open list must match the one the client claims.
    let active = world
        .objects
        .get_component::<ActiveMultisell>(&player)
        .cloned();
    let Some(active) = active.filter(|a| a.list_id == pkt.list_id) else {
        world.objects.remove_component::<ActiveMultisell>(&player);
        return;
    };
    if !npc_still_serves(world, player, &active) {
        world.objects.remove_component::<ActiveMultisell>(&player);
        return;
    }

    let maintain = world
        .data
        .multisells
        .get(active.list_id)
        .is_some_and(|l| l.maintain_enchantment);
    let Some(&row) = active
        .rows
        .iter()
        .find(|row| row.entry_id(maintain) == pkt.entry_id)
    else {
        warn!(
            "Multisell: player {player} chose out-of-range entry {} in list {}.",
            pkt.entry_id, pkt.list_id
        );
        world.objects.remove_component::<ActiveMultisell>(&player);
        return;
    };
    // Snapshot the entry (clone so we can drop the `world.data` borrow before
    // mutating the inventory).
    let Some(entry) = world
        .data
        .multisells
        .get(active.list_id)
        .and_then(|l| l.entries.get(row.entry_index))
    else {
        world.objects.remove_component::<ActiveMultisell>(&player);
        return;
    };
    let tax_per_exchange = entry.tax_amount(active.tax_rate);
    let entry: MultisellEntry = entry.priced(active.tax_rate);
    let (ing_mult, prod_mult, maintain_enchantment, no_augmented) = world
        .data
        .multisells
        .get(active.list_id)
        .map(|l| {
            (
                l.ingredient_multiplier,
                l.product_multiplier,
                l.maintain_enchantment,
                l.no_augmented,
            )
        })
        .unwrap_or((1.0, 1.0, false, false));

    if !entry.stackable && pkt.amount > 1 {
        warn!(
            "Multisell: player {player} set amount > 1 on non-stackable entry (list {}).",
            pkt.list_id
        );
        world.objects.remove_component::<ActiveMultisell>(&player);
        return;
    }

    // Check the products: they must exist, and the player must be able to carry them. Every
    // product that needs a new slot counts as one slot, whatever its count. Game masters
    // have no exception here.
    let (mut weight, mut slots): (i64, i64) = (0, 0);
    for product in &entry.products {
        if product.id < 0 {
            // A special product, with a negative id. No list has one.
            warn!(
                "Multisell: list {} has an unported special product {}.",
                pkt.list_id, product.id
            );
            return;
        }
        if world.data.item_data.get(product.id).is_none() {
            world.objects.remove_component::<ActiveMultisell>(&player);
            return;
        }
        let count = mul(product_count(product.count, prod_mult), pkt.amount);
        let Some(count) = count.filter(|&c| (1..=i32::MAX as i64).contains(&c)) else {
            send_sm(
                world,
                client_id,
                sm_ids::YOU_HAVE_EXCEEDED_THE_QUANTITY_THAT_CAN_BE_INPUTTED,
                &[],
            );
            return;
        };
        let template_weight = world
            .data
            .item_data
            .get(product.id)
            .map_or(0, |t| i64::from(t.weight));
        let stackable = world
            .data
            .item_data
            .get(product.id)
            .is_some_and(|t| t.is_stackable);
        let holds_none = world
            .objects
            .get_component::<Inventory>(&player)
            .is_none_or(|i| i.count_of(product.id) == 0);
        if !stackable || holds_none {
            slots += 1;
        }
        weight = weight.saturating_add(count.saturating_mul(template_weight));
        if !crate::game_loop::stats::weight::validate_weight(world, player, weight) {
            send_sm(
                world,
                client_id,
                sm_ids::YOU_HAVE_EXCEEDED_THE_WEIGHT_LIMIT,
                &[],
            );
            return;
        }
        if slots > 0 && !crate::game_loop::stats::weight::validate_capacity(world, player, slots) {
            send_sm(world, client_id, sm_ids::YOUR_INVENTORY_IS_FULL, &[]);
            return;
        }
    }

    // Check all ingredients before taking any.
    let uses_recipes = world.cfg.character.alt_blacksmith_use_recipes;
    let mut special_costs: Vec<(i32, i64)> = Vec::new();
    let mut needed: Vec<NeededItem> = Vec::new();
    for ing in &entry.ingredients {
        // A negative id is a special ingredient. Only clan reputation is supported.
        if ing.id < 0 {
            let Some(total) = mul(ingredient_count(ing.count, ing_mult), pkt.amount) else {
                return;
            };
            if !has_special_ingredient(world, client_id, player, ing.id, total) {
                return;
            }
            special_costs.push((ing.id, total));
            continue;
        }
        if ing.enchant_level > 0 {
            // No list needs this.
            warn!(
                "Multisell: list {} has an unported enchanted ingredient {}.",
                pkt.list_id, ing.id
            );
            return;
        }
        let is_consumed = uses_recipes || !ing.maintain;
        let amount = if is_consumed { pkt.amount } else { 1 };
        let Some(total) = mul(ingredient_count(ing.count, ing_mult), amount) else {
            send_sm(
                world,
                client_id,
                sm_ids::YOU_HAVE_EXCEEDED_THE_QUANTITY_THAT_CAN_BE_INPUTTED,
                &[],
            );
            return;
        };
        if let Some(line) = needed
            .iter_mut()
            .find(|line| line.item_id == ing.id && line.is_consumed == is_consumed)
        {
            line.total = line.total.saturating_add(total);
        } else {
            needed.push(NeededItem {
                item_id: ing.id,
                total,
                is_consumed,
                exact_enchant: maintain_enchantment.then(|| {
                    if is_weapon_or_armor(world, ing.id) {
                        row.enchant_level
                    } else {
                        0
                    }
                }),
            });
        }
    }
    for line in &needed {
        let available: i64 = world
            .objects
            .get_component::<Inventory>(&player)
            .map(|inv| {
                line.usable_copies(inv, no_augmented)
                    .map(|item| item.count)
                    .sum()
            })
            .unwrap_or(0);
        if available < line.total {
            let name = world
                .data
                .item_data
                .get(line.item_id)
                .map(|t| t.name.clone())
                .unwrap_or_default();
            let text = format!("{} unit(s) of the item {name} is/are required.", line.total);
            crate::game_loop::helpers::send_message(world, client_id, &text);
            return;
        }
    }

    // --- Commit: take ingredients, then give products (all validated). ---
    for (_, total) in special_costs {
        take_clan_reputation(world, client_id, player, total);
    }
    // Under `maintainEnchantment` the product inherits the augmentations of the
    // consumed items, in order.
    let mut inherited_augmentations: Vec<i32> = Vec::new();
    for line in needed.iter().filter(|line| line.is_consumed) {
        let Some(inv) = world.objects.get_component_mut::<Inventory>(&player) else {
            return;
        };
        let mut remaining = line.total;
        while remaining > 0 {
            let Some(copy) = line
                .usable_copies(inv, no_augmented)
                .min_by_key(|item| item.enchant_level)
                .copied()
            else {
                break;
            };
            if maintain_enchantment && copy.is_augmented() {
                inherited_augmentations.push(copy.augmentation_id);
            }
            let taken = copy.count.min(remaining);
            inv.remove_by_object_id(copy.object_id, taken);
            remaining -= taken;
        }
    }

    for product in &entry.products {
        let total = product_count(product.count, prod_mult) * pkt.amount;
        let added =
            inventory::add_inventory_item(world, player, product.id, total).unwrap_or_default();
        // The enchant level shown in the message.
        let mut shown_enchant = i32::from(product.enchant_level);
        if maintain_enchantment && is_weapon_or_armor(world, product.id) {
            shown_enchant = row.enchant_level;
            if let Some(inv) = world.objects.get_component_mut::<Inventory>(&player) {
                for (index, oid) in added.iter().enumerate() {
                    inv.set_item_enchant(*oid, row.enchant_level);
                    if let Some(&augmentation_id) = inherited_augmentations.get(index) {
                        inv.set_augmentation(*oid, augmentation_id);
                    }
                }
            }
        }
        if total > 1 {
            send_sm(
                world,
                client_id,
                sm_ids::YOU_HAVE_EARNED_S2_S1_S,
                &[SmParam::ItemName(product.id), SmParam::Long(total)],
            );
        } else if maintain_enchantment && shown_enchant > 0 {
            send_sm(
                world,
                client_id,
                sm_ids::ACQUIRED_S1_S2,
                &[
                    SmParam::Long(shown_enchant as i64),
                    SmParam::ItemName(product.id),
                ],
            );
        } else {
            send_sm(
                world,
                client_id,
                sm_ids::YOU_HAVE_EARNED_S1,
                &[SmParam::ItemName(product.id)],
            );
        }
    }

    // After an exchange the client gets the whole item list, not only the changes.
    inventory::send_inventory_item_list(world, player);
    if let Some(load) = inventory::load_status_update(world, player) {
        send_to_client(world, client_id, load);
    }

    if tax_per_exchange > 0 {
        let tax_paid = tax_per_exchange.saturating_mul(pkt.amount);
        crate::game_loop::siege::treasury::pay_castle_of_npc(world, active.npc_oid, tax_paid);
    }
}

/// One item an exchange needs, summed over the entry's ingredients.
struct NeededItem {
    item_id: i32,
    total: i64,
    is_consumed: bool,
    /// Set on a `maintainEnchantment` list, which accepts only this enchant.
    exact_enchant: Option<i32>,
}

impl NeededItem {
    /// The items that can be used as an ingredient. Worn items do not count.
    fn usable_copies<'a>(
        &'a self,
        inv: &'a Inventory,
        no_augmented: bool,
    ) -> impl Iterator<Item = &'a ItemInstance> {
        inv.items().iter().filter(move |item| {
            item.item_id == self.item_id
                && inv.paperdoll_slot_of(item.object_id).is_none()
                && self
                    .exact_enchant
                    .is_none_or(|enchant| item.enchant_level == enchant)
                && !(no_augmented && item.is_augmented())
        })
    }
}

fn is_weapon_or_armor(world: &World, item_id: i32) -> bool {
    use crate::data::item_data::kinds::ItemKind;
    world
        .data
        .item_data
        .get(item_id)
        .is_some_and(|t| matches!(t.kind, ItemKind::Weapon | ItemKind::Armor))
}

/// Whether the player can pay a special ingredient. Tells the player if not. Nothing is
/// taken here. Only clan reputation is supported.
fn has_special_ingredient(
    world: &World,
    client_id: u32,
    player: i32,
    ingredient_id: i32,
    total: i64,
) -> bool {
    /// `SpecialItemType.CLAN_REPUTATION`.
    const CLAN_REPUTATION: i32 = -200;

    if ingredient_id != CLAN_REPUTATION {
        warn!("Multisell: unimplemented special ingredient {ingredient_id}.",);
        return false;
    }
    let (clan_id, is_leader) = world
        .objects
        .get_component::<crate::model::Player>(&player)
        .map(|p| (p.clan_id, p.clan_id != 0 && p.clan_leader))
        .unwrap_or((0, false));
    if clan_id == 0 {
        send_sm(
            world,
            client_id,
            sm_ids::YOU_ARE_NOT_A_CLAN_MEMBER_AND_CANNOT_PERFORM_THIS_ACTION,
            &[],
        );
        return false;
    }
    // The order matters for the message: a member who is not the leader learns that first,
    // even if the clan has too few points.
    if !is_leader {
        send_sm(
            world,
            client_id,
            sm_ids::ONLY_THE_CLAN_LEADER_IS_ENABLED,
            &[],
        );
        return false;
    }
    if world
        .clans
        .get(&clan_id)
        .is_none_or(|c| (c.reputation_score as i64) < total)
    {
        send_sm(
            world,
            client_id,
            sm_ids::THE_CLAN_REPUTATION_SCORE_IS_TOO_LOW,
            &[],
        );
        return false;
    }
    true
}

fn take_clan_reputation(world: &mut World, client_id: u32, player: i32, total: i64) {
    let clan_id = world
        .objects
        .get_component::<crate::model::Player>(&player)
        .map_or(0, |p| p.clan_id);
    crate::game_loop::clans::add_clan_reputation(world, clan_id, -(total as i32));
    send_sm(
        world,
        client_id,
        sm_ids::S1_POINTS_HAVE_BEEN_DEDUCTED_FROM_THE_CLAN_S_REPUTATION_SCORE,
        &[SmParam::Long(total)],
    );
}

fn ingredient_count(count: i64, multiplier: f64) -> i64 {
    (count as f64 * multiplier).round() as i64
}

fn product_count(count: i64, multiplier: f64) -> i64 {
    (count as f64 * multiplier).round() as i64
}

/// `None` if the result is too large.
fn mul(a: i64, b: i64) -> Option<i64> {
    a.checked_mul(b)
}
