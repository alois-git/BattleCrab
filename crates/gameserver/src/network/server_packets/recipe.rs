//! Recipe / crafting packets: CT_0 `RecipeBookItemList`, `RecipeItemMakeInfo`,
//! `RecipeShopManageList`, `RecipeShopSellList`, `RecipeShopItemInfo`,
//! `RecipeShopMsg`. Adena and manufacture costs are `int` on the Interlude
//! wire. The runtime flow lives in `game_loop/commerce/crafting.rs`.

use commons::network::PacketWriter;

use super::opcodes;

/// What a craft window shows about the last attempt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum CraftStatus {
    NothingTried = -1,
    Failed = 0,
    Succeeded = 1,
}

/// CT_0 `RecipeBookItemList` — the recipe window contents for
/// one craft type. `is_dwarven` selects the book (Java `_isDwarvenCraft`); the
/// wire flag is its negation (`0` = Dwarven, `1` = Common). `recipes` are
/// recipe-*list* ids in book order.
pub fn recipe_book_item_list(is_dwarven: bool, cur_mp: i32, recipes: &[i32]) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::RECIPE_BOOK_ITEM_LIST);
    w.write_i32((!is_dwarven) as i32); // 0 = Dwarven, 1 = Common
    w.write_i32(cur_mp);
    w.write_i32(recipes.len() as i32);
    for (i, &recipe_id) in recipes.iter().enumerate() {
        w.write_i32(recipe_id);
        w.write_i32(i as i32 + 1); // 1-based slot index (Java `count++`)
    }
    w.into_bytes()
}

/// CT_0 `RecipeItemMakeInfo` — the self-craft ("make") window state after
/// opening it or after a craft attempt: recipe-list id, book flag, current/max
/// MP and the status of the last attempt.
pub fn recipe_item_make_info(
    id: i32,
    is_dwarven: bool,
    cur_mp: i32,
    max_mp: i32,
    status: CraftStatus,
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::RECIPE_ITEM_MAKE_INFO);
    w.write_i32(id);
    w.write_i32((!is_dwarven) as i32); // 0 = Dwarven, 1 = Common
    w.write_i32(cur_mp);
    w.write_i32(max_mp);
    w.write_i32(status as i32);
    w.into_bytes()
}

/// `RecipeShopManageList`, the setup window of a workshop: the player's MP as
/// `(current, max)`, the recipes of the book, then the `(recipe_list_id, price)` lines
/// that are already chosen.
pub fn recipe_shop_manage_list(
    is_dwarven: bool,
    (cur_mp, max_mp): (i32, i32),
    recipes: &[i32],
    store: &[(i32, i64)],
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::RECIPE_SHOP_MANAGE_LIST);
    w.write_i32((!is_dwarven) as i32);
    w.write_i32(cur_mp);
    w.write_i32(max_mp);
    w.write_i32(recipes.len() as i32);
    for (i, &recipe_id) in recipes.iter().enumerate() {
        w.write_i32(recipe_id);
        w.write_i32(i as i32 + 1);
    }
    write_store(&mut w, store);
    w.into_bytes()
}

/// The manufacture list block both shop windows end with: count, then
/// `(recipeId, 0, cost)` per line.
fn write_store(w: &mut PacketWriter, store: &[(i32, i64)]) {
    w.write_i32(store.len() as i32);
    for &(recipe_id, cost) in store {
        w.write_i32(recipe_id);
        w.write_i32(0); // unknown
        w.write_i32(clamp_int(cost));
    }
}

/// An adena amount as the Interlude wire's `int`.
fn clamp_int(value: i64) -> i32 {
    value.clamp(0, i32::MAX as i64) as i32
}

/// CT_0 `RecipeShopSellList` — the manufacture list a buyer sees on clicking
/// the manufacturer: their MP, the buyer's adena, and `(recipe_list_id, cost)`
/// per store line.
pub fn recipe_shop_sell_list(
    manufacturer_oid: i32,
    cur_mp: i32,
    max_mp: i32,
    buyer_adena: i64,
    store: &[(i32, i64)],
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::RECIPE_SHOP_SELL_LIST);
    w.write_i32(manufacturer_oid);
    w.write_i32(cur_mp);
    w.write_i32(max_mp);
    w.write_i32(clamp_int(buyer_adena));
    write_store(&mut w, store);
    w.into_bytes()
}

/// `RecipeShopItemInfo`: one recipe of a workshop as its customer sees it, with the
/// crafter's MP as `(current, max)`. The client sends the price back with the order.
pub fn recipe_shop_item_info(
    manufacturer_oid: i32,
    recipe_id: i32,
    (cur_mp, max_mp): (i32, i32),
    status: CraftStatus,
    price: i64,
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::RECIPE_SHOP_ITEM_INFO);
    w.write_i32(manufacturer_oid);
    w.write_i32(recipe_id);
    w.write_i32(cur_mp);
    w.write_i32(max_mp);
    w.write_i32(status as i32);
    w.write_i32(clamp_int(price));
    w.into_bytes()
}

/// CT_0 `RecipeShopMsg` — the manufacture store's title,
/// broadcast to nearby players (empty string clears it).
pub fn recipe_shop_msg(player_oid: i32, title: &str) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::RECIPE_SHOP_MSG);
    w.write_i32(player_oid);
    w.write_string(title);
    w.into_bytes()
}
