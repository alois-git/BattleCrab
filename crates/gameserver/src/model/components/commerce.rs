//! Trading state: ground items, the player-run stores, trade and warehouse
//! sessions, enchant and multisell, the recipe book.

use bevy_ecs::component::Component;

/// An item lying on the ground (Java `Item` in `ItemLocation.VOID`, tracked by
/// `ItemsOnGroundManager`). A world entity with [`super::space::Position`]/[`super::space::RegionCell`];
/// indexed in `World::ground_item_regions`. Dropped by players (`//` drop) or
/// monster death (auto-loot off), picked up via a click (`Action`).
#[derive(Component, Debug, Clone)]
pub struct GroundItem {
    pub object_id: i32,
    pub item_id: i32,
    pub count: i64,
    pub enchant: i32,
    /// Loot protection (Java `Item._ownerId` + the `ResetOwner` schedule,
    /// set by `ItemData.createItem("loot")`): while `world.tick <
    /// owner_until_tick`, only `owner_id`, their party, or — for raid drops —
    /// their command channel may pick the item up. `0`/`0` = unprotected.
    /// Expiry is lazy (checked at pickup) instead of Java's scheduled task.
    pub owner_id: i32,
    pub owner_until_tick: u64,
    /// The loot of a command channel is only for the party of its leader.
    pub only_for_owners_party: bool,
    /// Java `Item._dropTime`, wall-clock ms — **`-1` means protected**, i.e.
    /// never auto-destroyed (`item.setProtected(dropTime == -1)`).
    ///
    /// Only [`game_loop::ground_items`](crate::game_loop::items::ground_items)'
    /// persistence reads it: the decay itself is a scheduler entry, but a row
    /// reloaded from `itemsonground` has to know how much of its lifetime was
    /// already spent, and ticks do not survive a restart.
    pub drop_time_ms: i64,
}

/// Java `Attackable._firstCommandChannelAttacked` + `_commandChannelLastAttack`:
/// the command channel that earned raid looting rights on this boss, refreshed
/// on every hit from that channel. Expires `RaidLootRightsInterval` after the
/// last hit — lazily (checked on read) instead of Java's 10 s polling timer.
#[derive(Component, Debug, Clone, Copy)]
pub struct RaidLootRights {
    pub cc_id: u32,
    pub last_attack_tick: u64,
}

/// One line in a player's private sell store (Java `TradeItem`): the inventory
/// instance offered, how many, and the asking price per unit.
#[derive(Debug, Clone, Copy)]
pub struct StoreItem {
    pub object_id: i32,
    pub item_id: i32,
    pub count: i64,
    pub price: i64,
    pub enchant: i32,
}

/// A player's active private sell store (Java `Player._sellList` + store title).
/// Present only while the store is open; the store *type* (the CharInfo byte)
/// lives on [`Player::store_type`](crate::model::Player::store_type).
#[derive(Component, Debug, Clone, Default)]
pub struct PrivateStore {
    pub items: Vec<StoreItem>,
    pub title: String,
    /// Java `TradeList.isPackaged()` — a **package** store (`/packagesale`,
    /// `PrivateStoreType.PACKAGE_SELL`): the whole list is sold as one lot, so
    /// a buyer must take every line at once.
    pub packaged: bool,
}

/// One line of a private **buy** store: what the owner wants, how many are
/// still wanted, and what they pay each. Keyed by item id — the owner doesn't
/// hold the item yet, which is what separates this from [`StoreItem`]. Any
/// enchant is accepted, as in CT_0 (`TradeList.addItemByItemId`): the owner
/// receives whatever instance the seller hands over.
#[derive(Debug, Clone, Copy)]
pub struct WantedItem {
    pub item_id: i32,
    pub count: i64,
    pub price: i64,
}

/// A player's active private *buy* store (Java `Player._buyList` + store
/// title). Present only while the store is open; the store *type* byte
/// (BUY / BUY_MANAGE) lives on
/// [`Player::store_type`](crate::model::Player::store_type).
#[derive(Component, Debug, Clone, Default)]
pub struct PrivateBuyStore {
    pub items: Vec<WantedItem>,
    pub title: String,
}

/// An in-progress player-to-player trade (Java `Player._activeTradeList`).
/// Present on both partners while the trade window is open; `items` are this
/// player's offered lines (`price` unused), `confirmed` is their "OK" press.
#[derive(Component, Debug, Clone, Default)]
pub struct Trade {
    pub partner: i32,
    pub items: Vec<StoreItem>,
    pub confirmed: bool,
}

/// A pending trade *request* on the target (Java `Player._activeRequester`):
/// `from` asked to trade. Cleared by the answer; from `expires_at_tick` on it
/// counts for nothing (Java `_requestExpireTime`), so check it with
/// `commerce::trade::has_pending_trade`, not by its presence.
#[derive(Component, Debug, Clone, Copy)]
pub struct PendingTrade {
    pub from: i32,
    pub expires_at_tick: u64,
}

/// Which warehouse the player currently has open (Java
/// `Player._activeWarehouse`), set by the warehouse-keeper bypass. The
/// deposit/withdraw client packets carry no warehouse type, so the handlers
/// read this to route items to the right container.
#[derive(Component, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ActiveWarehouse {
    #[default]
    Private,
    Clan,
    Freight,
}

/// The enchant scroll a player has picked (CT_0 `Player._activeEnchantItemId`):
/// present from the `EnchantScrolls` handler's `ChooseInventoryItem` until the
/// next `RequestEnchantItem`, a cancel, or the scroll leaving the inventory.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct EnchantRequest {
    /// The scroll's inventory object id.
    pub scroll_oid: i32,
}

/// A player's active private *manufacture* store (Java `Player._manufactureItems`
/// + store title): the recipes they craft-for-hire and the adena fee each.
///   Present only while the store is open; not persisted (`StoreRecipeShopList =
/// False`). The store *type* byte (MANUFACTURE) lives on
///   [`Player::store_type`](crate::model::Player::store_type). `items` are
///   `(recipe_list_id, cost)`.
#[derive(Component, Debug, Clone, Default)]
pub struct ManufactureStore {
    pub items: Vec<(i32, i64)>,
    pub title: String,
}

/// The workshop whose price list a customer was last shown, and the prices on
/// it as `(recipe_list_id, adena)`. A craft is refused when its price has
/// changed since.
#[derive(Component, Debug, Clone)]
pub struct WorkshopPricesSeen {
    pub manufacturer: i32,
    pub prices: Vec<(i32, i64)>,
}

/// The player's registered crafting recipes as recipe-*list* ids, split by
/// book (Java `Player._dwarvenRecipeBook` / `_commonRecipeBook`, keyed by
/// `RecipeList.getId()`). Loaded from `character_recipebook`, persisted in the
/// store transaction (the `type` column = dwarven/common, derived from
/// `RecipeData`). Player-only. Order is kept stable (Java uses a sorted map;
/// here insertion order — the wire packet carries a running 1-based slot index
/// the client keys buttons by, so consistency across resends is what matters).
#[derive(Component, Debug, Clone, Default)]
pub struct RecipeBook {
    pub dwarven: Vec<i32>,
    pub common: Vec<i32>,
}

impl RecipeBook {
    /// Whether either book holds this recipe-list id (Java `hasRecipeList`).
    pub fn contains(&self, list_id: i32) -> bool {
        self.dwarven.contains(&list_id) || self.common.contains(&list_id)
    }
}

/// The multisell list the player currently has open (Java
/// `Player._currentMultiSell` / `setMultiSell`), player-only. Presence-based:
/// added when a `MultiSellList` is sent, read/validated by `MultiSellChoose`,
/// removed on a stale/forged choose. The multipliers still come off the list
/// itself (the community-board path uses the default 1.0), but the two fields
/// `PreparedMultisellListHolder` derives *from the NPC* are latched here, so the
/// exchange charges exactly the rate the window displayed.
#[derive(Component, Debug, Clone, PartialEq)]
pub struct ActiveMultisell {
    pub list_id: i32,
    /// Object id of the NPC the window was opened from (Java `_npcObjectId`),
    /// 0 for the npc-less community-board path. Tax is paid to its castle.
    pub npc_oid: i32,
    /// Java `PreparedMultisellListHolder.getTaxRate()` — already 0 for a list
    /// that doesn't `applyTaxes`, and for an NPC outside every tax zone.
    pub tax_rate: f64,
    /// The rows the window actually displayed, in order — Java's prepared
    /// `_entries`. `MultiSellChoose`'s entry id is matched against
    /// [`PreparedRow::entry_id`] of these rows, which is what makes an
    /// inventory-only (`exc_multisell`) window addressable.
    pub rows: Vec<PreparedRow>,
}

/// One displayed multisell row: which entry of the static list it shows and,
/// for an inventory-only window, which of the player's item instances it was
/// paired with (CT_0 `PreparedListContainer` / `PreparedEntry`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PreparedRow {
    /// Index into `MultisellList.entries`.
    pub entry_index: usize,
    /// The paired inventory instance, `0` on a normal (non-inventory) window.
    pub item_object_id: i32,
    /// That instance's enchant level (0 when unpaired). On a
    /// `maintainEnchantment` list it is part of the wire entry id.
    pub enchant_level: i32,
}

impl PreparedRow {
    /// CT_0 `PreparedEntry` entry id, the one `MultiSellList` shows and
    /// `MultiSellChoose` sends back: the 1-based list entry id × 100000, plus
    /// the paired item's enchant level on a `maintainEnchantment` list.
    pub fn entry_id(&self, maintain_enchantment: bool) -> i32 {
        let base = (self.entry_index as i32 + 1) * 100_000;
        if maintain_enchantment && self.item_object_id != 0 {
            base + self.enchant_level
        } else {
            base
        }
    }
}
