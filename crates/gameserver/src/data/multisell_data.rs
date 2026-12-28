//! Port of `data/xml/MultisellData` — every `data/multisell/*.xml` exchange
//! list (plus `data/multisell/custom/*` when `CustomMultisellLoad=True`, which
//! it is on this dist: those are the `6000xx` community-board shop lists). The
//! file name is the list id.
//!
//! Scoped to what the live community-board shop exercises (adena/regular
//! ingredients → regular products, per-list ingredient/product multipliers).
//! Deliberately **not** ported (documented deviations, none reached by the
//! `-1`/CB lists on this dist):
//!
//! - the `totalChance > 100` warning (a load-time diagnostic only).
//! - `Config.MAX_EQUIPABLE_ITEM_GRADE` product filtering and the
//!   `EnchantItemGroup` weapon/armor grade clamp on enchanted products.
//! - `SpecialItemType` ingredients/products (negative client ids) — parsed as
//!   valid but refused at exchange time (`MultiSellChoose`), like Java's
//!   "non-implemented special item" branch.

use std::collections::{HashMap, HashSet};

use quick_xml::events::Event;
use tracing::{info, warn};

use super::item_data::ItemData;
use crate::data::xml;
use crate::data::xml::attr_str;

pub const MULTISELL_DIR: &str = "data/multisell";
/// `MultisellData.PAGE_SIZE` — the client shows this many entries per page and
/// `MultiSellList` is sent once per page.
pub const PAGE_SIZE: usize = 40;

/// One `<ingredient>` of a `<item>` entry.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Ingredient {
    pub id: i32,
    pub count: i64,
    /// `enchantmentLevel` — the ingredient must be at least this enchanted.
    pub enchant_level: i16,
    /// `maintainIngredient`: a recipe. It is always required, and kept only
    /// when `AltBlacksmithUseRecipes` is off.
    pub maintain: bool,
    /// `isTaxIngredient`: adena charged only as the castle's share, its count
    /// times the castle's rate.
    pub is_tax: bool,
}

/// One `<production>` of a `<item>` entry.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Product {
    pub id: i32,
    pub count: i64,
    /// `chance` — `None` when unset (display-only; a chance multisell rolls
    /// among the products that declare one).
    pub chance: Option<f64>,
    pub enchant_level: i16,
}

/// A `<item>` entry: what you give (`ingredients`) for what you get
/// (`products`).
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct MultisellEntry {
    pub ingredients: Vec<Ingredient>,
    pub products: Vec<Product>,
    /// `MultisellEntryHolder._stackable`: true only when every product is a
    /// stackable template (drives whether `amount > 1` is allowed).
    pub stackable: bool,
}

/// A static multisell list (`MultisellListHolder`).
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct MultisellList {
    pub list_id: i32,
    pub is_chance_multisell: bool,
    pub apply_taxes: bool,
    pub maintain_enchantment: bool,
    /// `noAugmented`: augmented items are neither offered nor taken.
    pub no_augmented: bool,
    pub ingredient_multiplier: f64,
    pub product_multiplier: f64,
    pub entries: Vec<MultisellEntry>,
    /// `_npcsAllowed`: `None` = no `<npcs>` tag = every NPC allowed and the
    /// list is not npc-only; `Some(set)` = only those ids, and the list is
    /// npc-only. The CB lists carry the sentinel `-1`.
    pub npcs_allowed: Option<HashSet<i32>>,
}

impl MultisellEntry {
    /// `PreparedEntry.getTaxAmount()`: the castle's share of one exchange.
    pub fn tax_amount(&self, tax_rate: f64) -> i64 {
        self.ingredients
            .iter()
            .filter(|ing| ing.is_tax && ing.id == super::item_data::ADENA_ID)
            .map(|ing| (ing.count as f64 * tax_rate).round() as i64)
            .sum()
    }

    /// `PreparedEntry`: the entry as the client sees it, with all its adena and
    /// the tax in one last ingredient.
    pub fn priced(&self, tax_rate: f64) -> Self {
        let (adena, mut ingredients): (Vec<Ingredient>, Vec<Ingredient>) = self
            .ingredients
            .iter()
            .cloned()
            .partition(|ing| ing.id == super::item_data::ADENA_ID);
        let price: i64 = adena
            .iter()
            .filter(|ing| !ing.is_tax)
            .map(|i| i.count)
            .sum();
        let total = price + self.tax_amount(tax_rate);
        if total > 0 {
            ingredients.push(Ingredient {
                id: super::item_data::ADENA_ID,
                count: total,
                enchant_level: 0,
                maintain: false,
                is_tax: false,
            });
        }
        Self {
            ingredients,
            ..self.clone()
        }
    }
}

impl MultisellList {
    /// `MultisellListHolder.isNpcAllowed`.
    pub fn is_npc_allowed(&self, npc_id: i32) -> bool {
        self.npcs_allowed
            .as_ref()
            .is_none_or(|s| s.contains(&npc_id))
    }

    /// `MultisellListHolder.isNpcOnly` — true when a `<npcs>` allow-list exists.
    pub fn is_npc_only(&self) -> bool {
        self.npcs_allowed.is_some()
    }

    pub fn ingredient_count(&self, ing: &Ingredient) -> i64 {
        (ing.count as f64 * self.ingredient_multiplier).round() as i64
    }

    /// `PreparedMultisellListHolder.getProductCount`.
    pub fn product_count(&self, prod: &Product) -> i64 {
        (prod.count as f64 * self.product_multiplier).round() as i64
    }
}

#[derive(Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct MultisellData {
    by_id: HashMap<i32, MultisellList>,
}

impl MultisellData {
    pub fn load_from(
        file_path: &str,
        items: &ItemData,
        custom: bool,
        correct_prices: bool,
    ) -> Self {
        let mut by_id = HashMap::new();
        // Retail lists first, then the custom overlay (`CustomMultisellLoad`,
        // **True** on this dist — these are the `6000xx` community-board shop
        // lists, so turning it off empties the CB shop).
        let subs: &[&str] = if custom { &["", "/custom"] } else { &[""] };
        for sub in subs {
            let dir = format!("{file_path}{MULTISELL_DIR}{sub}");
            for path in crate::data::xml::xml_files_in(&dir) {
                let Some(list_id) = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .and_then(|s| s.parse::<i32>().ok())
                else {
                    continue;
                };
                if let Some(list) = parse_file(&path, list_id, items, correct_prices) {
                    by_id.insert(list_id, list);
                }
            }
        }
        info!("MultisellData: Loaded {} multisell lists.", by_id.len());
        Self { by_id }
    }

    #[doc(hidden)]
    pub fn empty() -> Self {
        Self::default()
    }

    /// Test hook.
    pub fn insert_for_test(&mut self, list: MultisellList) {
        self.by_id.insert(list.list_id, list);
    }

    pub fn get(&self, list_id: i32) -> Option<&MultisellList> {
        self.by_id.get(&list_id)
    }

    pub fn len(&self) -> usize {
        self.by_id.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_id.is_empty()
    }
}

/// `MultisellData.itemExists`: negative client ids are special items (accepted
/// here, refused at exchange); otherwise the template must exist and the count
/// must fit stackability.
fn item_exists(id: i32, count: i64, items: &ItemData) -> bool {
    if id < 0 {
        return true;
    }
    match items.get(id) {
        Some(t) if t.is_stackable => count >= 1,
        Some(_) => count == 1,
        None => false,
    }
}

fn parse_file(
    path: &std::path::Path,
    list_id: i32,
    items: &ItemData,
    correct_prices: bool,
) -> Option<MultisellList> {
    let content = std::fs::read_to_string(path).ok()?;

    let mut list = MultisellList {
        list_id,
        is_chance_multisell: false,
        apply_taxes: false,
        maintain_enchantment: false,
        no_augmented: false,
        ingredient_multiplier: 1.0,
        product_multiplier: 1.0,
        entries: Vec::new(),
        npcs_allowed: None,
    };
    let mut cur: Option<MultisellEntry> = None;
    let mut npcs: Option<HashSet<i32>> = None;
    let mut in_npc = false;

    for event in xml::events(&content) {
        match event {
            Event::Start(e) | Event::Empty(e) => {
                let attr = |key: &str| attr_str(&e, key);
                match e.name().as_ref() {
                    "list" => {
                        let b = |k: &str| {
                            attr(k)
                                .map(|v| v.eq_ignore_ascii_case("true"))
                                .unwrap_or(false)
                        };
                        list.is_chance_multisell = b("isChanceMultisell");
                        list.apply_taxes = b("applyTaxes");
                        list.maintain_enchantment = b("maintainEnchantment");
                        list.no_augmented = b("noAugmented");
                        list.ingredient_multiplier = attr("ingredientMultiplier")
                            .and_then(|v| v.parse().ok())
                            .unwrap_or(1.0);
                        list.product_multiplier = attr("productMultiplier")
                            .and_then(|v| v.parse().ok())
                            .unwrap_or(1.0);
                    }
                    "npcs" => npcs = Some(HashSet::new()),
                    "npc" => in_npc = true,
                    "item" => {
                        cur = Some(MultisellEntry {
                            ingredients: Vec::new(),
                            products: Vec::new(),
                            stackable: true,
                        })
                    }
                    "ingredient" => {
                        if let Some(entry) = cur.as_mut() {
                            let Some(id) = attr("id").and_then(|v| v.parse::<i32>().ok()) else {
                                continue;
                            };
                            let count = attr("count")
                                .and_then(|v| v.parse::<i64>().ok())
                                .unwrap_or(0);
                            let enchant_level = attr("enchantmentLevel")
                                .and_then(|v| v.parse().ok())
                                .unwrap_or(0);
                            let maintain = attr("maintainIngredient")
                                .map(|v| v.eq_ignore_ascii_case("true"))
                                .unwrap_or(false);
                            if item_exists(id, count, items) {
                                entry.ingredients.push(Ingredient {
                                    id,
                                    count,
                                    enchant_level,
                                    maintain,
                                    is_tax: attr("isTaxIngredient")
                                        .is_some_and(|v| v.eq_ignore_ascii_case("true")),
                                });
                            } else {
                                warn!(
                                    "MultisellData: invalid ingredient id {id} count {count} in list {list_id}"
                                );
                            }
                        }
                    }
                    "production" => {
                        if let Some(entry) = cur.as_mut() {
                            let Some(id) = attr("id").and_then(|v| v.parse::<i32>().ok()) else {
                                continue;
                            };
                            let count = attr("count")
                                .and_then(|v| v.parse::<i64>().ok())
                                .unwrap_or(0);
                            let chance = attr("chance").and_then(|v| v.parse::<f64>().ok());
                            let enchant_level = attr("enchantmentLevel")
                                .and_then(|v| v.parse().ok())
                                .unwrap_or(0);
                            if let Some(c) = chance
                                && !(0.0..=100.0).contains(&c)
                            {
                                warn!(
                                    "MultisellData: invalid chance {c} for item {id} in list {list_id}"
                                );
                                continue;
                            }
                            if item_exists(id, count, items) {
                                // A product is non-stackable if its template is
                                // missing or non-stackable (Java `MultisellEntryHolder`).
                                if id < 0 || !items.get(id).is_some_and(|t| t.is_stackable) {
                                    entry.stackable = false;
                                }
                                entry.products.push(Product {
                                    id,
                                    count,
                                    chance,
                                    enchant_level,
                                });
                            } else {
                                warn!(
                                    "MultisellData: invalid product id {id} count {count} in list {list_id}"
                                );
                            }
                        }
                    }
                    _ => {}
                }
            }
            Event::Text(t) if in_npc => {
                if let (Some(set), Ok(id)) = (npcs.as_mut(), t.into_inner().trim().parse::<i32>()) {
                    set.insert(id);
                }
            }
            Event::End(e) => match e.name().as_ref() {
                "npc" => in_npc = false,
                "item" => {
                    if let Some(mut entry) = cur.take() {
                        if correct_prices {
                            correct_entry_price(&mut entry, items, list_id);
                        }
                        list.entries.push(entry);
                    }
                }
                _ => {}
            },
            _ => {}
        }
    }
    list.npcs_allowed = npcs;
    Some(list)
}

/// CT_0 `MultisellData.parseEntry`'s `GeneralConfig.CORRECT_PRICES` block —
/// the other half of the key `BuyListData` reads.
///
/// Java raises the **cost** rather than lowering the reward, and only for an
/// entry with exactly **one** ingredient, which is adena, and exactly **one**
/// product: the adena count may not be less than the product's sell value
/// (`count * referencePrice / 2`), so it is raised to that. CT_0 has no
/// chance products, so there is no chance weighting.
///
/// It corrects nothing on CT_0's shipped lists: the ten Apella entries of
/// `1235.xml` sell below value but carry a second (clan reputation)
/// ingredient, and the two five-product community-board bundles of
/// `custom/600010.xml` fail the one-product guard.
fn correct_entry_price(entry: &mut MultisellEntry, items: &ItemData, list_id: i32) {
    let ([ingredient], [product]) = (entry.ingredients.as_mut_slice(), entry.products.as_slice())
    else {
        return;
    };
    if ingredient.id != crate::data::item_data::ADENA_ID {
        return;
    }
    let Some(template) = items.get(product.id) else {
        return;
    };
    let total_price = product.count * template.sell_price();
    if total_price <= ingredient.count {
        return;
    }
    warn!(
        "MultisellData: buy price {} is less than sell price {total_price} in multisell {list_id}.",
        ingredient.count
    );
    // Java `ingredient.setItemCount(totalPrice)` — only the count moves.
    ingredient.count = total_price;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::dist;

    fn dist() -> String {
        crate::data::DIST_GAME.to_string()
    }

    #[test]
    fn loads_real_dist_lists() {
        let root = dist();
        let items = dist::items();
        let data = MultisellData::load_from(&root, items, true, true);
        // CT_0 `data/multisell`: 90 lists, plus 118 under `custom/`
        // (`CustomMultisellLoad`), each file one list (CT_0 `MultisellData`).
        assert_eq!(data.len(), 208, "CT_0 multisell lists");
        // Every `<item>`, `<ingredient>` and `<production>` survives: CT_0
        // ships 12950 / 18252 / 12996 of them (counted off the XML), and the
        // fame entry of list 103 was removed.
        let entries: Vec<_> = data.by_id.values().flat_map(|l| &l.entries).collect();
        assert_eq!(entries.len(), 12949);
        assert_eq!(
            entries.iter().map(|e| e.ingredients.len()).sum::<usize>(),
            18251
        );
        assert_eq!(
            entries.iter().map(|e| e.products.len()).sum::<usize>(),
            12995
        );
        // 21 `maintainIngredient="true"` ingredients.
        assert_eq!(
            entries
                .iter()
                .flat_map(|e| &e.ingredients)
                .filter(|i| i.maintain)
                .count(),
            21
        );

        // custom/600024.xml (CB shop): 19 adena→item entries, npc -1.
        let cb = data.get(600024).expect("cb list 600024");
        assert_eq!(cb.entries.len(), 19);
        assert!(cb.is_npc_only(), "the <npcs> tag makes it npc-only");
        assert!(cb.is_npc_allowed(-1), "the CB sentinel -1 is allowed");
        assert!(!cb.is_npc_allowed(30001), "an arbitrary merchant is not");
        let first = &cb.entries[0];
        assert_eq!(first.ingredients.len(), 1);
        assert_eq!(first.ingredients[0].id, 57, "adena");
        assert_eq!(first.ingredients[0].count, 10_000_000);
        assert_eq!(first.products.len(), 1);
        assert_eq!(first.products[0].id, 1419, "Proof of Blood");
        assert_eq!(first.products[0].count, 1);

        // 1235.xml (Apella, clan traders): a negative special-item
        // ingredient (-200 clan reputation) is kept, and the list is limited
        // to its two NPCs.
        let apella = data.get(1235).expect("list 1235");
        assert_eq!(apella.entries[0].ingredients[0].id, -200);
        assert_eq!(apella.entries[0].ingredients[0].count, 3480);
        assert!(apella.is_npc_allowed(32024) && apella.is_npc_allowed(32025));
        assert!(!apella.is_npc_allowed(-1));
    }

    #[test]
    fn multipliers_default_to_one() {
        let root = dist();
        let items = dist::items();
        let data = MultisellData::load_from(&root, items, true, true);
        let list = data.get(600024).expect("list");
        assert_eq!(list.ingredient_multiplier, 1.0);
        assert_eq!(list.product_multiplier, 1.0);
        let ing = &list.entries[0].ingredients[0];
        assert_eq!(list.ingredient_count(ing), 10_000_000);
    }
}

#[cfg(test)]
mod correct_prices_tests {
    use super::*;
    use crate::data::dist;

    fn entry(adena: i64, products: &[(i32, i64, Option<f64>)]) -> MultisellEntry {
        MultisellEntry {
            ingredients: vec![Ingredient {
                id: crate::data::item_data::ADENA_ID,
                count: adena,
                enchant_level: 0,
                maintain: false,
                is_tax: false,
            }],
            products: products
                .iter()
                .map(|&(id, count, chance)| Product {
                    id,
                    count,
                    chance,
                    enchant_level: 0,
                })
                .collect(),
            stackable: true,
        }
    }

    fn cost(e: &MultisellEntry) -> i64 {
        e.ingredients[0].count
    }

    /// The correction raises the **cost**, not the reward, and only for an
    /// entry bought with a single adena ingredient.
    #[test]
    fn an_underpriced_adena_entry_is_raised_to_what_it_hands_out() {
        let items = dist::items();
        // Item 1 (Short Sword) has a reference price, so a sell value.
        let sell = items.get(1).expect("item 1").sell_price();
        assert!(sell > 1, "the fixture item needs a sell value");

        let mut cheap = entry(1, &[(1, 1, None)]);
        correct_entry_price(&mut cheap, items, 0);
        assert_eq!(cost(&cheap), sell, "raised to the product's sell value");

        // Count multiplies, and a fair price is left alone.
        let mut two = entry(sell * 2, &[(1, 2, None)]);
        correct_entry_price(&mut two, items, 0);
        assert_eq!(cost(&two), sell * 2, "already fair");

        let mut cheap_two = entry(1, &[(1, 2, None)]);
        correct_entry_price(&mut cheap_two, items, 0);
        assert_eq!(cost(&cheap_two), sell * 2);
    }

    /// CT_0 prices one product only: an entry handing out several is left
    /// alone however cheap (the guard `getProducts().size() == 1`), and a
    /// declared chance does not weight the price.
    #[test]
    fn only_a_single_product_entry_is_priced() {
        let items = dist::items();
        let sell = items.get(1).expect("item 1").sell_price();

        let mut bundle = entry(1, &[(1, 1, None), (1, 1, None)]);
        correct_entry_price(&mut bundle, items, 0);
        assert_eq!(cost(&bundle), 1, "two products: not priced");

        let mut half = entry(1, &[(1, 1, Some(50.0))]);
        correct_entry_price(&mut half, items, 0);
        assert_eq!(cost(&half), sell, "no chance weighting on CT_0");
    }

    /// Java's two guards: exactly one ingredient, and it must be adena.
    #[test]
    fn anything_but_a_lone_adena_ingredient_is_left_alone() {
        let items = dist::items();
        let sell = items.get(1).expect("item 1").sell_price();

        let mut two_ingredients = entry(1, &[(1, 1, None)]);
        two_ingredients.ingredients.push(Ingredient {
            id: 1,
            count: 1,
            enchant_level: 0,
            maintain: false,
            is_tax: false,
        });
        correct_entry_price(&mut two_ingredients, items, 0);
        assert_eq!(cost(&two_ingredients), 1, "two ingredients: not priced");

        let mut barter = entry(1, &[(1, 1, None)]);
        barter.ingredients[0].id = 1; // paid in swords, not adena
        correct_entry_price(&mut barter, items, 0);
        assert_eq!(cost(&barter), 1, "not adena: not priced");
        assert!(sell > 1, "…and the price would otherwise have moved");
    }

    /// On CT_0's shipped lists the key changes nothing — the only lone-adena
    /// entries priced below their products' sell value are the two
    /// five-product bundles of `custom/600010.xml`, which the one-product
    /// guard skips — so this is the counterpart of the buy-list assertion:
    /// the mechanism is pinned above, the data here.
    #[test]
    fn the_shipped_lists_are_the_same_either_way() {
        let items = dist::items();
        let root = crate::data::DIST_GAME;
        let on = MultisellData::load_from(root, items, true, true);
        let off = MultisellData::load_from(root, items, true, false);
        let differing = on
            .by_id
            .iter()
            .flat_map(|(id, list)| {
                let other = off.by_id.get(id).expect("same lists");
                list.entries
                    .iter()
                    .zip(other.entries.iter())
                    .filter(|(a, b)| {
                        a.ingredients
                            .iter()
                            .map(|i| (i.id, i.count))
                            .ne(b.ingredients.iter().map(|i| (i.id, i.count)))
                    })
            })
            .count();
        assert_eq!(differing, 0);
    }
}
