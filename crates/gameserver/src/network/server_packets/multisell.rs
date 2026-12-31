//! The window of an exchange list (0xD0), with 40 entries per page. There is no packet for
//! a finished exchange. The server sends a new `ItemList` instead.
//!
//! The caller prepares the rows. Normally there is one for each entry of the list. A list
//! that only shows what the player has (`exc_multisell`) has one row for each fitting item.
//! [`PreparedRow::entry_id`] is the number that the client sends back.

use commons::network::PacketWriter;

use super::opcodes;
use crate::data::item_data::ItemData;
use crate::data::item_data::kinds::ItemKind;
use crate::data::multisell_data::{MultisellList, PAGE_SIZE};
use crate::model::components::commerce::PreparedRow;
use crate::model::inventory::Inventory;
use crate::network::enter_world::item_augmentation_id;

/// One page of an exchange list. `index` is its first row: 0, 40, 80 and so on.
///
/// `tax_rate` is the castle's tax, or 0 for the community board. It raises the adena price
/// if the list has `applyTaxes`, so the player sees the real price.
///
/// If the list has `maintainEnchantment`, the rows show the enchant level and augmentation
/// of the player's item from `inventory`.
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
        let entry = &entry.priced(tax_rate);
        // Only such a list shows the enchant level and augmentation of the player's item.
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
        let is_stackable = entry
            .products
            .iter()
            .all(|p| items.get(p.id).is_some_and(|t| t.is_stackable));
        w.write_u8(u8::from(is_stackable));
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
            w.write_i32(list.ingredient_count(ingredient).clamp(0, i32::MAX as i64) as i32);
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
