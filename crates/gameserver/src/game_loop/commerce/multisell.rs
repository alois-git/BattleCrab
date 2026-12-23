//! Multisell exchange: `MultisellData.separateAndSend` (open the window) and
//! `clientpackets/MultiSellChoose` (the purchase/exchange transaction).
//!
//! Reached two ways: the community board (`separateAndSend(id, player, null,
//! …)`) and, since G22's `ai/others` sweep, the `multisell` / `exc_multisell`
//! NPC bypass (`handlers/bypasshandlers/Multisell`), which passes the NPC so
//! its `<npcs>` allow-list matches — every merchant exchange window in the
//! game comes through there.
//!
//! A window is built as **prepared rows** (CT_0 `PreparedListContainer`): a
//! normal list is one row per entry, an **inventory-only** (`exc_multisell`)
//! list one row per entry whose first ingredient the player holds unequipped —
//! the Mammon and town-blacksmith exchange windows. The row carries the paired
//! item instance, so the exchange consumes *that* item and
//! `maintainEnchantment` can carry its enchant onto the product. The client
//! addresses a row by CT_0's `PreparedEntry` id ([`PreparedRow::entry_id`]).
//!
//! Deliberately not ported, each with a `SKIP(census)` at its site carrying the
//! evidence: chance multisells (one random product), enchanted
//! (`enchantmentLevel`) ingredients, and `SpecialItemType` products. All three
//! were censused across the dist's 104 lists and cannot be reached here; the
//! one *reachable* special case — the ten `-200` clan-reputation ingredients on
//! the spawned Clan Traders' list — is implemented.
//!
//! The weight/slot capacity gates **are** ported now (they were the "same G5
//! deferral as `shop.rs`", and `shop.rs` has them too).

use crate::game_loop::helpers::send_to_client;
use tracing::warn;

use crate::data::multisell_data::{MultisellEntry, MultisellList, PAGE_SIZE};
use crate::game_loop::character::inventory;
use crate::game_loop::helpers::send_sm_to_client as send_sm;
use crate::model::components::commerce::{ActiveMultisell, PreparedRow};
use crate::model::inventory::{Inventory, ItemChange};
use crate::network::client_packets as cp;
use crate::network::server_packets::{self as sp, SmParam, sm_ids};
use crate::world::World;

/// CT_0 `GeneralConfig.MULTISELL_AMOUNT_LIMIT` (`MultisellAmountLimit`, dist
/// 10000), enforced before any per-product count math.
const MULTISELL_AMOUNT_LIMIT: i64 = 10_000;

/// Port of `MultisellData.separateAndSend(listId, player, npc, inventoryOnly)`:
/// send one `MultiSellList` per page and record the open list on the player.
///
/// `npc_oid` is the **object** id of the NPC the list was opened from (Java's
/// `Npc npc`), `None` for the npc-less community-board path. Its template id
/// checks the `<npcs>` allow-list and its position resolves the castle tax.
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

    // `!isNpcAllowed(-1) && (((npc != null) && !isNpcAllowed(npc.getId())) ||
    // ((npc == null) && isNpcOnly()))` — a list without the `-1` sentinel is
    // restricted to its `<npcs>` allow-list, and with no npc at all an npc-only
    // list is out of reach. (The GM bypass Java grants here is omitted.)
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

/// CT_0 `MultiSellChoose`'s NPC re-check: unless the list carries the `-1`
/// sentinel, the player's last folk NPC must be the one the window was opened
/// from, still allowed by the list and within interaction distance. Without it
/// a window opened once could be used from anywhere. (The GM bypass Java grants
/// here is omitted, as it is when the list opens.)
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

/// CT_0 `PreparedListContainer`'s inventory-only match-up: for every entry,
/// the first unequipped inventory item (adena excluded, CT_0's
/// `getUniqueItems(false, …)`) whose id is the entry's **first** ingredient —
/// one row per entry, paired with that instance.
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
                item.item_id == ingredient_id && inv.paperdoll_slot_of(item.object_id).is_none()
            })?;
            Some(PreparedRow {
                entry_index,
                item_object_id: item.object_id,
                enchant_level: item.enchant_level,
            })
        })
        .collect()
}

/// Build every `MultiSellList` page (Java's `do … while index < size` loop —
/// at least one page, even for an empty list).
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

/// Port of `clientpackets/MultiSellChoose.runImpl` for the community-board path.
pub(crate) fn handle_multi_sell_choose(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(pkt) = cp::items::MultiSellChoose::read(body) else {
        return;
    };
    let Some(player) = world.player_oid(client_id) else {
        return;
    };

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

    // CT_0 walks the prepared entries for the first whose `PreparedEntry` id
    // matches the one the client sent.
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
    let (ing_mult, prod_mult, maintain_enchantment) = world
        .data
        .multisells
        .get(active.list_id)
        .map(|l| {
            (
                l.ingredient_multiplier,
                l.product_multiplier,
                l.maintain_enchantment,
            )
        })
        .unwrap_or((1.0, 1.0, false));

    // A row bound to one item instance consumes exactly that instance, so it
    // can only be exchanged once at a time (the port's pairing model; CT_0
    // reaches the same through `!isStackable() && amount > 1` on the
    // weapon/armor entries these rows come from).
    if row.item_object_id != 0 && pkt.amount > 1 {
        warn!(
            "Multisell: player {player} set amount > 1 on an item-paired row (list {} entry {}).",
            pkt.list_id, pkt.entry_id
        );
        world.objects.remove_component::<ActiveMultisell>(&player);
        return;
    }

    // `!entry.isStackable() && (_amount > 1)`.
    if !entry.stackable && pkt.amount > 1 {
        warn!(
            "Multisell: player {player} set amount > 1 on non-stackable entry (list {}).",
            pkt.list_id
        );
        world.objects.remove_component::<ActiveMultisell>(&player);
        return;
    }

    // --- Validate products (templates exist, counts in range, room to carry).
    //
    // Java accumulates weight and slots *inside* this loop and checks after
    // each product, so a list whose first product already overflows refuses
    // before the later ones are even costed. The slot rule is
    // `!isStackable() || getItemByItemId(id) == null` — one slot per product
    // *entry*, never multiplied by count, and unlike `RequestBuyItem` there is
    // **no GM exemption** here. ---
    let (mut weight, mut slots): (i64, i64) = (0, 0);
    for product in &entry.products {
        if product.id < 0 {
            // SKIP(census): `SpecialItemType` **products** — a negative id in a
            // `<production>`. The dist has none: every negative id in the whole
            // multisell tree is an `<ingredient>`, all ten of them `-200`
            // (clan reputation), which *is* handled below. Refusing here keeps
            // a hand-added list from silently granting nothing.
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
        // SKIP(census): chance multisell, where Java grants **one** product
        // drawn by weight instead of all of them. Censused across all 104
        // lists: only two entries are non-degenerate (3426201, 3426202), both
        // `isChanceMultisell="true"`, both owned by NPC 34262 (the HappyHours
        // Sibi Manager) — which has no spawn row anywhere in the dist and no
        // ported script, so neither list can be opened. Every other
        // chance-bearing entry declares a single product at `chance="100"`,
        // where "pick one at random" and "grant them all" are the same thing.
    }

    // --- Validate ingredients present (sum by id; Java `summedIngredients`).
    // Enchanted / special ingredients are unported (never in CB lists). ---
    let mut needed: Vec<(i32, i64)> = Vec::new();
    for ing in &entry.ingredients {
        // `SpecialItemType` ingredients — a negative id. Clan reputation is
        // the only one the dist uses (10 entries, all on the Clan Traders'
        // list 1235, both of whose NPCs spawn), so it is the only one
        // implemented; the rest refuse rather than trade for nothing.
        if ing.id < 0 {
            let Some(total) = mul(ingredient_count(ing.count, ing_mult), pkt.amount) else {
                return;
            };
            if !check_special_ingredient(world, client_id, player, ing.id, total) {
                return;
            }
            continue;
        }
        if ing.enchant_level > 0 {
            // SKIP(census): enchanted **ingredients**. `enchantmentLevel`
            // appears on 4 `<production>` rows in the whole dist and on no
            // `<ingredient>` at all, so this branch has no data behind it.
            // (Re-censused 2026-08-07: the production count had drifted from
            // the 3 originally recorded; the load-bearing half — zero
            // ingredients — is unchanged.)
            // (Enchanted *products* are a separate concern and are carried.)
            warn!(
                "Multisell: list {} has an unported enchanted ingredient {}.",
                pkt.list_id, ing.id
            );
            return;
        }
        if ing.maintain {
            continue; // not consumed, so no presence requirement
        }
        let Some(total) = mul(ingredient_count(ing.count, ing_mult), pkt.amount) else {
            send_sm(
                world,
                client_id,
                sm_ids::YOU_HAVE_EXCEEDED_THE_QUANTITY_THAT_CAN_BE_INPUTTED,
                &[],
            );
            return;
        };
        if let Some(slot) = needed.iter_mut().find(|(id, _)| *id == ing.id) {
            slot.1 = slot.1.saturating_add(total);
        } else {
            needed.push((ing.id, total));
        }
    }
    // The paired instance must still be in the inventory (Java's
    // `destroyItem(objectId, …)` returning null is the same refusal).
    if row.item_object_id != 0
        && world
            .objects
            .get_component::<Inventory>(&player)
            .and_then(|inv| inv.item_by_object_id(row.item_object_id))
            .is_none()
    {
        world.objects.remove_component::<ActiveMultisell>(&player);
        return;
    }
    for &(id, total) in &needed {
        let have = world
            .objects
            .get_component::<Inventory>(&player)
            .map(|i| i.count_of(id))
            .unwrap_or(0);
        if have < total {
            // CT_0 `MultiSellChoose`: a literal line naming the template.
            let name = world
                .data
                .item_data
                .get(id)
                .map(|t| t.name.clone())
                .unwrap_or_default();
            let line = format!("{total} unit(s) of the item {name} is/are required.");
            crate::game_loop::helpers::send_message(world, client_id, &line);
            return;
        }
    }

    // --- Commit: take ingredients, then give products (all validated). ---
    // The enchant/augment the produced item inherits under `maintainEnchantment`
    // comes from the paired equippable ingredient (Java's `itemEnchantment`).
    let mut carried = if row.item_object_id != 0 {
        world
            .objects
            .get_component::<Inventory>(&player)
            .and_then(|inv| inv.by_object_id(row.item_object_id).copied())
    } else {
        None
    };
    let paired_item_id = carried.map(|it| it.item_id).unwrap_or(0);

    // Java consumes ingredients through `destroyItem`, whose `Inventory.removeItem`
    // override unequips whatever it takes out — dropping the item's bonuses,
    // recalculating stats and pushing `ExUserInfoEquipSlot`. A *worn* instance
    // really can be consumed here: the by-item-id branch below is Java's
    // `destroyItemByItemId`, and its `getItemByItemId` returns the first match
    // whether or not it is equipped. The listing only skips equipped instances
    // when choosing which rows to *offer*; an equippable named as a second,
    // non-paired ingredient never goes through that filter (1456 entries on
    // this dist carry two or more non-adena ingredients).
    let equipped_before = world
        .objects
        .get_component::<Inventory>(&player)
        .map(|inv| inv.equipped_object_ids())
        .unwrap_or_default();

    let mut changes: Vec<ItemChange> = Vec::new();
    let mut paired_taken = row.item_object_id == 0;
    for &(id, total) in &needed {
        if let Some(inv) = world.objects.get_component_mut::<Inventory>(&player) {
            // The line naming the paired item destroys *that* instance; every
            // other line is taken by item id as usual.
            // Several units of that id (a summed line) take the rest by item id.
            if !paired_taken && id == paired_item_id {
                paired_taken = true;
                let from_paired = inv
                    .by_object_id(row.item_object_id)
                    .map_or(0, |it| it.count.min(total));
                changes.extend(inv.remove_by_object_id(row.item_object_id, from_paired));
                if total > from_paired {
                    changes.extend(inv.remove_item(id, total - from_paired));
                }
            } else {
                changes.extend(inv.remove_item(id, total));
            }
        }
    }
    // One refresh for the whole exchange rather than one per ingredient line.
    let unequipped = crate::game_loop::items::unequipped_by_removal(&equipped_before, &changes);
    crate::game_loop::items::finish_equipped_item_destroyed(world, client_id, player, &unequipped);

    for product in &entry.products {
        let total = product_count(product.count, prod_mult) * pkt.amount;
        let added =
            inventory::add_inventory_item(world, player, product.id, total).unwrap_or_default();
        // Java: `maintainEnchantment` copies the consumed equippable's enchant
        // (and augmentation) onto the new item, once, when both are equippable.
        let equippable_product = world.data.item_data.get(product.id).is_some_and(|t| {
            matches!(
                t.kind,
                crate::data::item_data::kinds::ItemKind::Weapon
                    | crate::data::item_data::kinds::ItemKind::Armor
            )
        });
        // The enchant level the product's `ItemInfo` carries in CT_0.
        let mut shown_enchant = i32::from(product.enchant_level);
        if maintain_enchantment
            && equippable_product
            && let Some(src) = carried.take()
        {
            shown_enchant = src.enchant_level;
            for oid in &added {
                if let Some(inv) = world.objects.get_component_mut::<Inventory>(&player) {
                    inv.set_item_enchant(*oid, src.enchant_level);
                    if src.is_augmented() {
                        inv.set_augmentation(*oid, src.augmentation_id);
                    }
                }
            }
        }
        // Acquisition message (CT_0's count > 1 / maintained enchant > 0 / else).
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

    // CT_0: `sendItemList(false)` then a `CUR_LOAD` `StatusUpdate` for the
    // whole exchange (no `InventoryUpdate`).
    inventory::send_inventory_item_list(world, player);
    if let Some(load) = inventory::load_status_update(world, player) {
        send_to_client(world, client_id, load);
    }

    if tax_per_exchange > 0 {
        let tax_paid = tax_per_exchange.saturating_mul(pkt.amount);
        crate::game_loop::siege::treasury::pay_castle_of_npc(world, active.npc_oid, tax_paid);
    }
}

/// `MultiSellChoose.checkIngredients`' special-item leg, plus the deduction
/// `SpecialItemType.CLAN_REPUTATION` performs when the trade goes through.
///
/// Only clan reputation is implemented, because it is the only special
/// ingredient in the dist — the other four (`PC_CAFE_POINTS`, `FAME`,
/// `FIELD_CYCLE_POINTS`, `RAIDBOSS_POINTS`) appear in no list. An unknown one
/// refuses, matching Java's `default` branch, rather than trading for free.
///
/// The check and the spend are one function on purpose: Java runs them as two
/// passes over the same ingredient list, and a version that validated here but
/// deducted somewhere else is exactly how a "buy with reputation you don't
/// have" bug gets in.
fn check_special_ingredient(
    world: &mut World,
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
    // Java checks leadership *after* membership and before the balance, and
    // the order shows: a non-leader in a poor clan is told they are not the
    // leader, not that the clan is broke.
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
    crate::game_loop::clans::add_clan_reputation(world, clan_id, -(total as i32));
    send_sm(
        world,
        client_id,
        sm_ids::S1_POINTS_HAVE_BEEN_DEDUCTED_FROM_THE_CLAN_S_REPUTATION_SCORE,
        &[SmParam::Long(total)],
    );
    true
}

fn ingredient_count(count: i64, multiplier: f64) -> i64 {
    (count as f64 * multiplier).round() as i64
}

/// `PreparedMultisellListHolder.getProductCount`.
fn product_count(count: i64, multiplier: f64) -> i64 {
    (count as f64 * multiplier).round() as i64
}

/// `Math.multiplyExact` — `None` on overflow (Java throws → "quantity exceeded").
fn mul(a: i64, b: i64) -> Option<i64> {
    a.checked_mul(b)
}
