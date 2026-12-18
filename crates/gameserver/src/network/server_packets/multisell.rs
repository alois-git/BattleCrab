//! Multisell server packet: CT_0 `MultiSellList` (the exchange window, one
//! packet per 40-entry page). CT_0 has no post-exchange ack packet — a
//! successful `MultiSellChoose` answers with a full `ItemList` instead.
//!
//! The window is written from the **prepared rows** the caller built (CT_0's
//! `PreparedListContainer` entries): a normal window is one row per list
//! entry, an inventory-only (`exc_multisell`) window one row per entry whose
//! first ingredient the player holds, paired with that item. Each row's wire
//! entry id is CT_0's `PreparedEntry` id ([`PreparedRow::entry_id`]).

use commons::network::PacketWriter;

use super::opcodes;
use crate::data::item_data::ItemData;
use crate::data::item_data::kinds::ItemKind;
use crate::data::multisell_data::{MultisellList, PAGE_SIZE};
use crate::model::components::commerce::PreparedRow;
use crate::model::inventory::Inventory;
use crate::network::enter_world::item_augmentation_id;

/// Port of CT_0 `serverpackets/MultiSellList`. `index` is the first **row** of
/// this page (0, 40, 80, …): `size = min(PAGE_SIZE, rows - index)`,
/// `finished` when this page reaches the end.
///
/// `tax_rate` is the castle buy tax of the NPC the window was opened from (0 on
/// the community-board path); it inflates the adena ingredient of a list that
/// declares `applyTaxes`, so the price displayed is the price charged.
///
/// `inventory` is the viewer's inventory: on a `maintainEnchantment` list the
/// paired item's enchant level and augmentation id are shown on the
/// weapon/armor ingredients and products (CT_0 `Ingredient.getItemInfo`).
pub fn multi_sell_list(
    list: &MultisellList,
    rows: &[PreparedRow],
    index: usize,
    items: &ItemData,
    tax_rate: f64,
    inventory: Option<&Inventory>,
) -> Vec<u8> {
    let total = rows.len();
    let remaining = total.saturating_sub(index);
    let size = remaining.min(PAGE_SIZE);
    let finished = remaining <= PAGE_SIZE;

    let mut w = PacketWriter::new();
    w.write_u8(opcodes::MULTI_SELL_LIST);
    w.write_i32(list.list_id);
    w.write_i32(1 + (index / PAGE_SIZE) as i32); // page, from 1
    w.write_i32(finished as i32);
    w.write_i32(PAGE_SIZE as i32);
    w.write_i32(size as i32);

    let is_armor_or_weapon = |id: i32| {
        items
            .get(id)
            .is_some_and(|t| matches!(t.kind, ItemKind::Weapon | ItemKind::Armor))
    };

    for row in &rows[index..index + size] {
        let Some(entry) = list.entries.get(row.entry_index) else {
            continue;
        };
        // CT_0 `PreparedEntry`: the paired item's `ItemInfo` (enchant,
        // augmentation) only exists on a maintain-enchantment list.
        let info = (list.maintain_enchantment && row.item_object_id != 0)
            .then(|| inventory.and_then(|inv| inv.by_object_id(row.item_object_id)))
            .flatten()
            .map(|item| (item.enchant_level, item_augmentation_id(item)));
        // The product side only carries an `ItemInfo` when one of the
        // ingredients did (the paired item was a weapon/armor ingredient).
        let ingredient_info = info.filter(|_| {
            entry
                .ingredients
                .iter()
                .any(|ing| ing.id != crate::data::item_data::ADENA_ID && is_armor_or_weapon(ing.id))
        });

        w.write_i32(row.entry_id(list.maintain_enchantment));
        w.write_i32(0); // C6
        w.write_i32(0); // C6
        w.write_u8(1);
        w.write_i16(entry.products.len() as i16);
        w.write_i16(entry.ingredients.len() as i16);

        for product in &entry.products {
            match items.get(product.id) {
                Some(t) => {
                    w.write_i16(product.id as i16); // displayId == id on this dist
                    w.write_i32(t.body_part);
                    w.write_i16(t.type2 as i16);
                }
                None => {
                    w.write_i16(product.id as i16);
                    w.write_i32(0);
                    w.write_i16(65535u16 as i16);
                }
            }
            w.write_i32(list.product_count(product).clamp(0, i32::MAX as i64) as i32);
            let (enchant, augment) = ingredient_info
                .filter(|_| is_armor_or_weapon(product.id))
                .unwrap_or((i32::from(product.enchant_level), 0));
            w.write_i16(enchant as i16);
            w.write_i32(augment);
            w.write_i32(0); // mana
        }

        for ingredient in &entry.ingredients {
            match items.get(ingredient.id) {
                Some(t) => {
                    w.write_i16(ingredient.id as i16);
                    w.write_i16(t.type2 as i16);
                }
                None => {
                    w.write_i16(ingredient.id as i16);
                    w.write_i16(65535u16 as i16);
                }
            }
            w.write_i32(
                list.ingredient_count_taxed(ingredient, tax_rate)
                    .clamp(0, i32::MAX as i64) as i32,
            );
            let (enchant, augment) = info
                .filter(|_| is_armor_or_weapon(ingredient.id))
                .unwrap_or((i32::from(ingredient.enchant_level), 0));
            w.write_i16(enchant as i16);
            w.write_i32(augment);
            w.write_i32(0); // mana
        }
    }
    w.into_bytes()
}
