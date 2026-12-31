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

    let Some(exchange) = chosen_exchange(world, player, &pkt) else {
        world.objects.remove_component::<ActiveMultisell>(&player);
        return;
    };

    // Check everything before taking anything.
    if !can_receive_products(world, client_id, &exchange) {
        return;
    }
    let Some(cost) = affordable_cost(world, client_id, &exchange) else {
        return;
    };

    for total in cost.clan_reputation {
        take_clan_reputation(world, client_id, player, total);
    }
    let Some(inherited_augmentations) = take_needed_items(world, &exchange, &cost.items) else {
        return;
    };
    give_products(world, client_id, &exchange, &inherited_augmentations);

    // After an exchange the client gets the whole item list, not only the changes.
    inventory::send_inventory_item_list(world, player);
    if let Some(load) = inventory::load_status_update(world, player) {
        send_to_client(world, client_id, load);
    }

    if exchange.tax_per_exchange > 0 {
        let tax_paid = exchange.tax_per_exchange.saturating_mul(exchange.amount);
        crate::game_loop::siege::treasury::pay_castle_of_npc(world, exchange.npc_oid, tax_paid);
    }
}

/// The entry a player chose from the open list, and how often they want it.
struct Exchange {
    player: i32,
    list_id: i32,
    npc_oid: i32,
    amount: i64,
    /// The entry with the castle tax already in its price.
    entry: MultisellEntry,
    tax_per_exchange: i64,
    /// The enchant level of the row the player clicked.
    enchant_level: i32,
    ingredient_multiplier: f64,
    product_multiplier: f64,
    maintain_enchantment: bool,
    no_augmented: bool,
}

/// `None` if the request does not fit the list that the player has open.
fn chosen_exchange(
    world: &World,
    player: i32,
    pkt: &cp::items::MultiSellChoose,
) -> Option<Exchange> {
    if pkt.amount < 1 || pkt.amount > MULTISELL_AMOUNT_LIMIT {
        return None;
    }
    let active = world
        .objects
        .get_component::<ActiveMultisell>(&player)
        .filter(|active| active.list_id == pkt.list_id)?;
    if !npc_still_serves(world, player, active) {
        return None;
    }
    let list = world.data.multisells.get(active.list_id)?;
    let Some(row) = active
        .rows
        .iter()
        .find(|row| row.entry_id(list.maintain_enchantment) == pkt.entry_id)
    else {
        warn!(
            "Multisell: player {player} chose out-of-range entry {} in list {}.",
            pkt.entry_id, pkt.list_id
        );
        return None;
    };
    let untaxed_entry = list.entries.get(row.entry_index)?;
    let entry = untaxed_entry.priced(active.tax_rate);
    if !entry.stackable && pkt.amount > 1 {
        warn!(
            "Multisell: player {player} set amount > 1 on non-stackable entry (list {}).",
            pkt.list_id
        );
        return None;
    }
    Some(Exchange {
        player,
        list_id: active.list_id,
        npc_oid: active.npc_oid,
        amount: pkt.amount,
        entry,
        tax_per_exchange: untaxed_entry.tax_amount(active.tax_rate),
        enchant_level: row.enchant_level,
        ingredient_multiplier: list.ingredient_multiplier,
        product_multiplier: list.product_multiplier,
        maintain_enchantment: list.maintain_enchantment,
        no_augmented: list.no_augmented,
    })
}

/// The products must exist, and the player must be able to carry them. Tells the player if
/// not. Every product that needs a new slot counts as one slot, whatever its count. Game
/// masters have no exception here.
fn can_receive_products(world: &mut World, client_id: u32, exchange: &Exchange) -> bool {
    use crate::game_loop::stats::weight::{validate_capacity, validate_weight};

    let player = exchange.player;
    let (mut weight, mut slots): (i64, i64) = (0, 0);
    for product in &exchange.entry.products {
        if product.id < 0 {
            // A special product, with a negative id. No list has one.
            warn!(
                "Multisell: list {} has an unported special product {}.",
                exchange.list_id, product.id
            );
            return false;
        }
        let Some(template) = world.data.item_data.get(product.id) else {
            world.objects.remove_component::<ActiveMultisell>(&player);
            return false;
        };
        let count = mul(
            multiplied_count(product.count, exchange.product_multiplier),
            exchange.amount,
        );
        let Some(count) = count.filter(|&c| (1..=i32::MAX as i64).contains(&c)) else {
            send_quantity_exceeded(world, client_id);
            return false;
        };
        let holds_none = world
            .objects
            .get_component::<Inventory>(&player)
            .is_none_or(|i| i.count_of(product.id) == 0);
        if !template.is_stackable || holds_none {
            slots += 1;
        }
        weight = weight.saturating_add(count.saturating_mul(i64::from(template.weight)));
        if !validate_weight(world, player, weight) {
            send_sm(
                world,
                client_id,
                sm_ids::YOU_HAVE_EXCEEDED_THE_WEIGHT_LIMIT,
                &[],
            );
            return false;
        }
        if slots > 0 && !validate_capacity(world, player, slots) {
            send_sm(world, client_id, sm_ids::YOUR_INVENTORY_IS_FULL, &[]);
            return false;
        }
    }
    true
}

/// What an exchange takes from the player.
struct ExchangeCost {
    clan_reputation: Vec<i64>,
    items: Vec<NeededItem>,
}

/// The cost of the exchange, or `None` if the player cannot pay it. Tells the player what is
/// missing. Nothing is taken here.
fn affordable_cost(world: &World, client_id: u32, exchange: &Exchange) -> Option<ExchangeCost> {
    let mut cost = ExchangeCost {
        clan_reputation: Vec::new(),
        items: Vec::new(),
    };
    for ingredient in &exchange.entry.ingredients {
        let count = multiplied_count(ingredient.count, exchange.ingredient_multiplier);
        // A negative id is a special ingredient. Only clan reputation is supported.
        if ingredient.id < 0 {
            let total = mul(count, exchange.amount)?;
            if !has_special_ingredient(world, client_id, exchange.player, ingredient.id, total) {
                return None;
            }
            cost.clan_reputation.push(total);
            continue;
        }
        if ingredient.enchant_level > 0 {
            // No list needs this.
            warn!(
                "Multisell: list {} has an unported enchanted ingredient {}.",
                exchange.list_id, ingredient.id
            );
            return None;
        }
        let is_consumed = world.cfg.character.alt_blacksmith_use_recipes || !ingredient.maintain;
        let amount = if is_consumed { exchange.amount } else { 1 };
        let Some(total) = mul(count, amount) else {
            send_quantity_exceeded(world, client_id);
            return None;
        };
        add_needed_item(
            &mut cost.items,
            NeededItem {
                item_id: ingredient.id,
                total,
                is_consumed,
                exact_enchant: exchange
                    .maintain_enchantment
                    .then(|| enchant_kept_by(world, ingredient.id, exchange.enchant_level)),
            },
        );
    }
    has_needed_items(world, client_id, exchange, &cost.items).then_some(cost)
}

/// Adds the total to the line of the same item, if there is one already.
fn add_needed_item(needed: &mut Vec<NeededItem>, new: NeededItem) {
    let same_item = needed
        .iter_mut()
        .find(|line| line.item_id == new.item_id && line.is_consumed == new.is_consumed);
    match same_item {
        Some(line) => line.total = line.total.saturating_add(new.total),
        None => needed.push(new),
    }
}

/// Only weapons and armor can be enchanted. Any other item has level 0.
fn enchant_kept_by(world: &World, item_id: i32, enchant_level: i32) -> i32 {
    if is_weapon_or_armor(world, item_id) {
        enchant_level
    } else {
        0
    }
}

/// Tells the player which item is missing, if one is.
fn has_needed_items(
    world: &World,
    client_id: u32,
    exchange: &Exchange,
    needed: &[NeededItem],
) -> bool {
    let inventory = world.objects.get_component::<Inventory>(&exchange.player);
    for line in needed {
        let available: i64 = inventory.map_or(0, |inv| {
            line.usable_copies(inv, exchange.no_augmented)
                .map(|item| item.count)
                .sum()
        });
        if available < line.total {
            let name = world
                .data
                .item_data
                .get(line.item_id)
                .map_or("", |t| t.name.as_str());
            let text = format!("{} unit(s) of the item {name} is/are required.", line.total);
            crate::game_loop::helpers::send_message(world, client_id, &text);
            return false;
        }
    }
    true
}

/// Takes the consumed items, the least enchanted copies first. Returns their augmentations in
/// order, because on a `maintainEnchantment` list the products inherit them.
fn take_needed_items(
    world: &mut World,
    exchange: &Exchange,
    needed: &[NeededItem],
) -> Option<Vec<i32>> {
    let mut inherited_augmentations = Vec::new();
    for line in needed.iter().filter(|line| line.is_consumed) {
        let mut remaining = line.total;
        while remaining > 0 {
            let inv = world
                .objects
                .get_component_mut::<Inventory>(&exchange.player)?;
            let Some(copy) = line
                .usable_copies(inv, exchange.no_augmented)
                .min_by_key(|item| item.enchant_level)
                .copied()
            else {
                break;
            };
            if exchange.maintain_enchantment && copy.is_augmented() {
                inherited_augmentations.push(copy.augmentation_id);
            }
            let taken = copy.count.min(remaining);
            inv.remove_by_object_id(copy.object_id, taken);
            remaining -= taken;
            inventory::tell_items_are_gone(world, exchange.player, line.item_id, taken);
        }
    }
    Some(inherited_augmentations)
}

fn give_products(
    world: &mut World,
    client_id: u32,
    exchange: &Exchange,
    inherited_augmentations: &[i32],
) {
    for product in &exchange.entry.products {
        let total = multiplied_count(product.count, exchange.product_multiplier) * exchange.amount;
        let added = inventory::add_inventory_item(world, exchange.player, product.id, total)
            .unwrap_or_default();
        let mut shown_enchant = i32::from(product.enchant_level);
        if exchange.maintain_enchantment && is_weapon_or_armor(world, product.id) {
            shown_enchant = exchange.enchant_level;
            if let Some(inv) = world
                .objects
                .get_component_mut::<Inventory>(&exchange.player)
            {
                for (index, oid) in added.iter().enumerate() {
                    inv.set_item_enchant(*oid, exchange.enchant_level);
                    if let Some(&augmentation_id) = inherited_augmentations.get(index) {
                        inv.set_augmentation(*oid, augmentation_id);
                    }
                }
            }
        }
        let name = SmParam::ItemName(product.id);
        let (message, params) = if total > 1 {
            (
                sm_ids::YOU_HAVE_EARNED_S2_S1_S,
                vec![name, SmParam::Long(total)],
            )
        } else if exchange.maintain_enchantment && shown_enchant > 0 {
            (
                sm_ids::ACQUIRED_S1_S2,
                vec![SmParam::Long(i64::from(shown_enchant)), name],
            )
        } else {
            (sm_ids::YOU_HAVE_EARNED_S1, vec![name])
        };
        send_sm(world, client_id, message, &params);
    }
}

fn send_quantity_exceeded(world: &World, client_id: u32) {
    send_sm(
        world,
        client_id,
        sm_ids::YOU_HAVE_EXCEEDED_THE_QUANTITY_THAT_CAN_BE_INPUTTED,
        &[],
    );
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

fn multiplied_count(count: i64, multiplier: f64) -> i64 {
    (count as f64 * multiplier).round() as i64
}

/// `None` if the result is too large.
fn mul(a: i64, b: i64) -> Option<i64> {
    a.checked_mul(b)
}
