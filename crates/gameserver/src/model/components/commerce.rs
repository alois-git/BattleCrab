//! Trading state: ground items, the player-run stores, trade and warehouse
//! sessions, enchant and multisell, the recipe book.

use bevy_ecs::component::Component;

/// An item on the ground, dropped by a player or a monster. It is found through
/// `World::ground_item_regions`.
#[derive(Component, Debug, Clone)]
pub struct GroundItem {
    pub object_id: i32,
    pub item_id: i32,
    pub count: i64,
    pub enchant: i32,
    /// Until this tick, only the owner and the owner's party can pick the item up. The
    /// drops of a raid boss belong to the whole command channel. 0 means that anyone can
    /// take it.
    pub owner_id: i32,
    pub owner_until_tick: u64,
    /// The loot of a command channel is only for the party of its leader.
    pub only_for_owners_party: bool,
    /// When the item was dropped, in Unix milliseconds. -1 means that it never disappears.
    /// It is only needed to save the item, because game ticks do not survive a restart.
    pub drop_time_ms: i64,
}

/// The command channel that may take the drops of a raid boss. The right ends
/// `RaidLootRightsInterval` after its last hit.
#[derive(Component, Debug, Clone, Copy)]
pub struct RaidLootRights {
    pub cc_id: u32,
    pub last_attack_tick: u64,
}

/// An item for sale in a private store. The price is for one piece.
#[derive(Debug, Clone, Copy)]
pub struct StoreItem {
    pub object_id: i32,
    pub item_id: i32,
    pub count: i64,
    pub price: i64,
    pub enchant: i32,
}

/// A private store that sells. The kind of the store is in
/// [`Player::store_type`](crate::model::Player::store_type).
#[derive(Component, Debug, Clone, Default)]
pub struct PrivateStore {
    pub items: Vec<StoreItem>,
    pub title: String,
    /// The whole store is sold as one package.
    pub packaged: bool,
}

/// An item that a private store wants to buy. Any enchantment is accepted, and the buyer
/// gets exactly the item that the seller hands over.
#[derive(Debug, Clone, Copy)]
pub struct WantedItem {
    pub item_id: i32,
    pub count: i64,
    pub price: i64,
}

/// A private store that buys. The kind of the store is in
/// [`Player::store_type`](crate::model::Player::store_type).
#[derive(Component, Debug, Clone, Default)]
pub struct PrivateBuyStore {
    pub items: Vec<WantedItem>,
    pub title: String,
}

/// An open trade with another player. Both have one, with the items they offer.
#[derive(Component, Debug, Clone, Default)]
pub struct Trade {
    pub partner: i32,
    pub items: Vec<StoreItem>,
    pub confirmed: bool,
}

/// Another player has asked for a trade. The request can be too old, so check it with
/// `commerce::trade::has_pending_trade`.
#[derive(Component, Debug, Clone, Copy)]
pub struct PendingTrade {
    pub from: i32,
    pub expires_at_tick: u64,
}

/// The warehouse the player has opened. The packets for storing and taking items do not say
/// which one they mean.
#[derive(Component, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ActiveWarehouse {
    #[default]
    Private,
    Clan,
    Freight,
}

/// The enchant scroll that the player is about to use.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct EnchantRequest {
    /// The scroll's inventory object id.
    pub scroll_oid: i32,
}

/// What the player crafts for others, as `(recipe_list_id, adena)`. The list stays when the
/// workshop closes, so that the setup window shows it again. The workshop is open while
/// [`Player::store_type`](crate::model::Player::store_type) is MANUFACTURE.
#[derive(Component, Debug, Clone, Default)]
pub struct ManufactureStore {
    pub items: Vec<(i32, i64)>,
    pub title: String,
    /// Which setup window the player opened last.
    pub is_dwarven: bool,
}

/// The recipes a player knows, by recipe list id. Their order must not change, because the
/// client refers to a recipe by its position.
#[derive(Component, Debug, Clone, Default)]
pub struct RecipeBook {
    pub dwarven: Vec<i32>,
    pub common: Vec<i32>,
}

impl RecipeBook {
    pub fn contains(&self, list_id: i32) -> bool {
        self.dwarven.contains(&list_id) || self.common.contains(&list_id)
    }
}

/// The multisell window the player has opened. The tax is stored here, so that the player
/// pays exactly what the window showed.
#[derive(Component, Debug, Clone, PartialEq)]
pub struct ActiveMultisell {
    pub list_id: i32,
    /// The NPC who opened the window, or 0 for the community board. The tax goes to the
    /// NPC's castle.
    pub npc_oid: i32,
    /// 0 for a list without taxes and outside the tax zones.
    pub tax_rate: f64,
    /// The rows in the order in which the window shows them. The client answers with the
    /// [`PreparedRow::entry_id`] of one of them.
    pub rows: Vec<PreparedRow>,
}

/// One row of the window. If the window only shows what the player can exchange, the row
/// also belongs to one item in the inventory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PreparedRow {
    pub entry_index: usize,
    /// The paired inventory instance, `0` on a normal (non-inventory) window.
    pub item_object_id: i32,
    /// That instance's enchant level (0 when unpaired). On a
    /// `maintainEnchantment` list it is part of the wire entry id.
    pub enchant_level: i32,
}

impl PreparedRow {
    /// The id of the row in the packets: the position in the list, starting at 1, times
    /// 100000. If the list keeps enchantments, the enchantment of the item is added.
    pub fn entry_id(&self, maintain_enchantment: bool) -> i32 {
        let base = (self.entry_index as i32 + 1) * 100_000;
        if maintain_enchantment && self.item_object_id != 0 {
            base + self.enchant_level
        } else {
            base
        }
    }
}
