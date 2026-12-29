//! The goods that merchants sell (`data/buylists/*.xml`, and `custom/` for GM shops opened
//! with `//buy`). The file name is the list id.
//!
//! - A product without a `price` costs the item's reference price. More than a third of the
//!   goods are like that.
//! - `restock_delay` is in minutes.
//! - `count` limits the stock, so `count="0"` means sold out and not unlimited.
//!
//! If `CorrectPrices` is on, a merchant never sells below the price at which players sell
//! the item back. Lists without an `<npcs>` block, which are the GM shops, may have a price
//! of 0.
//!
//! The current stock is in the `World` (`buy_list_stock`), and the rules are in
//! `game_loop/commerce/shop.rs`.

use crate::data::item_data::kinds::CrystalType;

use std::collections::HashMap;

use quick_xml::events::Event;
use tracing::{info, warn};

use super::item_data::ItemData;
use crate::data::xml;
use crate::data::xml::attr_str;

pub const BUYLISTS_DIR: &str = "data/buylists";

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Product {
    pub item_id: i32,
    /// Adena per unit, never negative. A product without a price got the item's reference
    /// price.
    pub price: i64,
    /// The full stock. -1 means unlimited, and 0 means sold out.
    pub max_count: i64,
    /// The time in ms until the stock is refilled. Every product with a limited stock has
    /// one.
    pub restock_delay_ms: i64,
}

impl Product {
    pub fn has_limited_stock(&self) -> bool {
        self.max_count > -1
    }

    /// The price, multiplied by the rate for castle guards if the item is a mercenary
    /// ticket.
    pub fn price_at(
        &self,
        template: &crate::data::item_data::template::ItemTemplate,
        rate: f64,
    ) -> i64 {
        if template.etc_item_type == crate::data::item_data::kinds::EtcItemType::CastleGuard {
            return (self.price as f64 * rate) as i64;
        }
        self.price
    }

    /// For tests: a product with unlimited stock.
    pub fn unlimited(item_id: i32, price: i64) -> Self {
        Self {
            item_id,
            price,
            max_count: -1,
            restock_delay_ms: -60_000,
        }
    }

    /// For tests: an item with `count` in stock, which is filled up again `minutes` after
    /// the first sale.
    pub fn limited(item_id: i32, price: i64, count: i64, minutes: i64) -> Self {
        Self {
            max_count: count,
            restock_delay_ms: minutes * 60_000,
            ..Self::unlimited(item_id, price)
        }
    }
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct BuyList {
    pub list_id: i32,
    /// The NPCs that sell this list. If it is empty, no NPC does.
    pub npcs: Vec<i32>,
    pub products: Vec<Product>,
}

impl BuyList {
    pub fn is_npc_allowed(&self, npc_id: i32) -> bool {
        self.npcs.contains(&npc_id)
    }
    pub fn product(&self, item_id: i32) -> Option<&Product> {
        self.products.iter().find(|p| p.item_id == item_id)
    }
}

#[derive(Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct BuyListData {
    by_id: HashMap<i32, BuyList>,
}

impl BuyListData {
    pub fn load(items: &ItemData) -> Self {
        Self::load_from("", items, CrystalType::S, true, true)
    }

    pub fn load_from(
        file_path: &str,
        items: &ItemData,
        max_grade: CrystalType,
        custom: bool,
        correct_prices: bool,
    ) -> Self {
        let mut by_id = HashMap::new();
        // The custom lists come second, so they win when an id is used twice.
        let dir = format!("{file_path}{BUYLISTS_DIR}");
        load_dir(&dir, items, max_grade, correct_prices, &mut by_id);
        // The custom lists are loaded if `CustomBuyListLoad` is on.
        if custom {
            load_dir(
                &format!("{dir}/custom"),
                items,
                max_grade,
                correct_prices,
                &mut by_id,
            );
        }
        info!("BuyListData: Loaded {} buy lists.", by_id.len());
        Self { by_id }
    }

    #[doc(hidden)]
    pub fn empty() -> Self {
        Self::default()
    }

    /// Test hook.
    pub fn insert_for_test(&mut self, list: BuyList) {
        self.by_id.insert(list.list_id, list);
    }

    /// All lists, in no fixed order.
    pub fn lists(&self) -> impl Iterator<Item = &BuyList> {
        self.by_id.values()
    }

    pub fn get(&self, list_id: i32) -> Option<&BuyList> {
        self.by_id.get(&list_id)
    }

    pub fn len(&self) -> usize {
        self.by_id.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_id.is_empty()
    }
}

fn load_dir(
    dir: &str,
    items: &ItemData,
    max_grade: CrystalType,
    correct_prices: bool,
    by_id: &mut HashMap<i32, BuyList>,
) {
    for path in crate::data::xml::xml_files_in(dir) {
        let Some(list_id) = path
            .file_stem()
            .and_then(|s| s.to_str())
            .and_then(|s| s.parse::<i32>().ok())
        else {
            warn!("BuyListData: non-numeric buylist file {}", path.display());
            continue;
        };
        if let Some(list) = parse_file(&path, list_id, items, max_grade, correct_prices) {
            by_id.insert(list_id, list);
        }
    }
}

fn parse_file(
    path: &std::path::Path,
    list_id: i32,
    items: &ItemData,
    max_grade: CrystalType,
    correct_prices: bool,
) -> Option<BuyList> {
    let content = std::fs::read_to_string(path).ok()?;
    let mut list = BuyList {
        list_id,
        ..Default::default()
    };
    let mut in_npcs = false;
    let mut in_npc = false;

    for event in xml::events(&content) {
        match event {
            Event::Start(e) | Event::Empty(e) => {
                let attr = |key: &str| attr_str(&e, key);
                match e.name().as_ref() {
                    "npcs" => in_npcs = true,
                    "npc" if in_npcs => in_npc = true,
                    "item" => {
                        let Some(item_id) = attr("id").and_then(|v| v.parse::<i32>().ok()) else {
                            continue;
                        };
                        let Some(template) = items.get(item_id) else {
                            warn!("BuyListData: item {item_id} not found (buylist {list_id})");
                            continue;
                        };
                        // Products above `MaxEquipableItemGrade` are left out.
                        let grade = template.crystal_type.level();
                        if grade > max_grade.level() && grade < CrystalType::Event.level() {
                            continue;
                        }
                        let declared: i64 =
                            attr("price").and_then(|v| v.parse().ok()).unwrap_or(-1);
                        // With `CorrectPrices`, an NPC never sells below the price at which
                        // players sell the item back. The `<npcs>` block must come before
                        // the products in the file, because only what was read so far
                        // counts.
                        let sell_price = template.sell_price();
                        let mut price = corrected_price(
                            declared,
                            sell_price,
                            !list.npcs.is_empty(),
                            correct_prices,
                            item_id,
                            list_id,
                        );
                        // `Product`'s constructor, not the parser: an
                        // undeclared price is the item's reference price.
                        if price < 0 {
                            price = template.price;
                        }
                        list.products.push(Product {
                            item_id,
                            price,
                            max_count: attr("count").and_then(|v| v.parse().ok()).unwrap_or(-1),
                            // The file has minutes.
                            restock_delay_ms: attr("restock_delay")
                                .and_then(|v| v.parse::<i64>().ok())
                                .unwrap_or(-1)
                                * 60_000,
                        });
                    }
                    _ => {}
                }
            }
            Event::Text(t) if in_npc => {
                if let Ok(id) = t.into_inner().trim().parse::<i32>() {
                    list.npcs.push(id);
                }
            }
            Event::End(e) => match e.name().as_ref() {
                "npcs" => in_npcs = false,
                "npc" => in_npc = false,
                _ => {}
            },
            _ => {}
        }
    }
    Some(list)
}

/// The price of a product with `CorrectPrices`: at least half of the item's reference
/// price, or players could buy it and sell it back at a profit.
///
/// This only applies to a list that an NPC sells and to a product with a price. The current
/// lists have no price that needs correcting.
fn corrected_price(
    declared: i64,
    sell_price: i64,
    npc_served: bool,
    correct_prices: bool,
    item_id: i32,
    list_id: i32,
) -> i64 {
    if !correct_prices || !npc_served || declared <= -1 || sell_price <= declared {
        return declared;
    }
    warn!(
        "BuyListData: buy price {declared} is less than sell price \
         {sell_price} for ItemID:{item_id} of buylist {list_id}."
    );
    sell_price
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::dist;

    #[test]
    fn loads_real_dist_files() {
        let root = crate::data::DIST_GAME;
        let items = dist::items();
        let data = BuyListData::load_from(root, items, CrystalType::S, true, true);
        // 477 lists have an `<npcs>` block, and 142 are GM shops.
        assert_eq!(data.len(), 619);

        // A list of weapons without `<npcs>`, so only a GM can open it (`//buy 9001`).
        let gm = data.get(9001).expect("GM buylist 9001");
        assert!(gm.npcs.is_empty());
        assert_eq!(gm.products.len(), 27);

        // Lector's list. It has no price for the Apprentice's Rod, so the reference price
        // of 768 is used.
        let list = data.get(3000101).expect("buylist 3000101");
        assert!(list.is_npc_allowed(30001));
        assert!(!list.is_npc_allowed(31319));
        let p = list.product(7).expect("Apprentice's Rod line");
        assert_eq!(p.price, 768);

        // CorrectPrices floors an npc-served list at the sell value…
        for list in data.by_id.values().filter(|l| !l.npcs.is_empty()) {
            for p in &list.products {
                let Some(t) = items.get(p.item_id) else {
                    continue;
                };
                assert!(
                    p.price >= t.sell_price(),
                    "buylist {} item {}",
                    list.list_id,
                    p.item_id
                );
            }
        }
        // …and leaves the GM shop alone, which is the only reason `//buy`
        // hands out free gear: 9001 line 1 (Short Sword) is 0.
        assert_eq!(gm.product(1).expect("line 1").price, 0);
        assert!(
            items.get(1).expect("item 1").sell_price() > 0,
            "the floor would have been non-zero had it applied"
        );

        // Every product has a price, also those that use the reference price.
        for list in data.by_id.values() {
            for p in &list.products {
                assert!(p.price >= 0, "buylist {} item {}", list.list_id, p.item_id);
            }
        }

        // 2031 items in 146 files have a limited stock. Each has a time after which it is
        // filled up again, in minutes in the file and in milliseconds here.
        let mut limited = 0;
        let mut limited_files = std::collections::HashSet::new();
        for list in data.by_id.values() {
            for p in &list.products {
                if p.has_limited_stock() {
                    limited += 1;
                    limited_files.insert(list.list_id);
                    assert!(
                        p.restock_delay_ms > 0,
                        "buylist {} item {} has stock but no restock delay",
                        list.list_id,
                        p.item_id
                    );
                }
            }
        }
        assert_eq!(limited, 1895, "limited-stock product lines");
        assert_eq!(limited_files.len(), 137, "files declaring limited stock");
        // 0135384.xml: clan-hall steward Black (35384).
        let hall = data.get(135384).expect("buylist 135384");
        let soe = hall.product(1829).expect("Scroll of Escape: Clan Hall");
        assert_eq!(soe.max_count, 5);
        assert_eq!(soe.restock_delay_ms, 60 * 60_000, "60 minutes, in ms");
        let shield = hall.product(6902).expect("Pledge Shield");
        assert!(!shield.has_limited_stock(), "no count attribute");
        assert_eq!(shield.max_count, -1);

        // No item is above grade S, so `MaxEquipableItemGrade = S` removes nothing.
        for list in data.by_id.values() {
            for p in &list.products {
                let grade = items.get(p.item_id).expect("template").crystal_type.level();
                assert!(
                    grade <= CrystalType::S.level() || grade >= CrystalType::Event.level(),
                    "buylist {} item {} is above grade S",
                    list.list_id,
                    p.item_id
                );
            }
        }
    }
}

#[cfg(test)]
mod correct_prices_tests {
    use super::*;
    use crate::data::dist;

    /// The current lists have no price below the item's sell value, so the rule is tested
    /// here.
    #[test]
    fn the_floor_applies_only_to_a_declared_price_on_an_npc_served_list() {
        // Corrected: npc-served, declared, and under the sell value.
        assert_eq!(corrected_price(100, 500, true, true, 1, 1), 500);
        // The GM shop has no `<npcs>`, which is what keeps `price="0"` free.
        assert_eq!(corrected_price(0, 500, false, true, 1, 1), 0);
        // `price > -1`: an undeclared price is resolved to the *reference*
        // price later, not floored here.
        assert_eq!(corrected_price(-1, 500, true, true, 1, 1), -1);
        // Already at or above the floor: untouched.
        assert_eq!(corrected_price(500, 500, true, true, 1, 1), 500);
        assert_eq!(corrected_price(900, 500, true, true, 1, 1), 900);
        // And the key switches the whole thing off.
        assert_eq!(corrected_price(100, 500, true, false, 1, 1), 100);
    }

    /// …and on the shipped data the key changes nothing, which is worth
    /// asserting rather than assuming: it is why the catalogue tests do not
    /// have to care which way it is set.
    #[test]
    fn the_shipped_catalogue_is_the_same_either_way() {
        let items = dist::items();
        let root = crate::data::DIST_GAME;
        let on = BuyListData::load_from(root, items, CrystalType::S, true, true);
        let off = BuyListData::load_from(root, items, CrystalType::S, true, false);
        let differing = on
            .by_id
            .iter()
            .flat_map(|(id, list)| {
                let other = off.by_id.get(id).expect("same lists");
                list.products
                    .iter()
                    .zip(other.products.iter())
                    .filter(|(a, b)| a.price != b.price)
            })
            .count();
        assert_eq!(
            differing, 0,
            "no npc-served line on this dist undercuts its item's sell value"
        );
    }
}
