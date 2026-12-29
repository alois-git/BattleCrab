//! The items a character owns: the bag, the equipped gear, and the other containers built
//! on the same list (warehouse, freight, pet inventory, refund).

use crate::data::item_data::kinds::ItemKind;
use crate::data::item_data::{self, ItemData};
use crate::db::ItemRow;

/// The equipment slots. The numbers are what `items.loc_data` stores. Packets list the
/// slots in another order, see `PAPERDOLL_ORDER`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum PaperdollSlot {
    Under = 0,
    Head = 1,
    Hair = 2,
    Hair2 = 3,
    Neck = 4,
    RHand = 5,
    Chest = 6,
    LHand = 7,
    REar = 8,
    LEar = 9,
    Gloves = 10,
    Legs = 11,
    Feet = 12,
    RFinger = 13,
    LFinger = 14,
    LBracelet = 15,
    RBracelet = 16,
    Deco1 = 17,
    Deco2 = 18,
    Deco3 = 19,
    Deco4 = 20,
    Deco5 = 21,
    Deco6 = 22,
    Cloak = 23,
    Belt = 24,
    Brooch = 25,
    BroochJewel1 = 26,
    BroochJewel2 = 27,
    BroochJewel3 = 28,
    BroochJewel4 = 29,
    BroochJewel5 = 30,
    BroochJewel6 = 31,
}

pub const PAPERDOLL_TOTAL_SLOTS: usize = 32;

#[derive(Debug, Clone, Copy)]
pub struct ItemInstance {
    pub object_id: i32,
    pub item_id: i32,
    pub count: i64,
    pub enchant_level: i32,
    pub custom_type1: i32,
    pub custom_type2: i32,
    pub mana_left: i32,
    pub time: i32,
    /// The two option ids packed into one number: `(stat34 << 16) + stat12`. 0 when the
    /// item has no augmentation.
    pub augmentation_id: i32,
}

impl ItemInstance {
    fn new(object_id: i32, item_id: i32, count: i64) -> Self {
        Self {
            object_id,
            item_id,
            count,
            enchant_level: 0,
            custom_type1: 0,
            custom_type2: 0,
            mana_left: -1,
            time: 0,
            augmentation_id: 0,
        }
    }

    /// An item that exists only to be written into a packet, such as a line of a store or a
    /// trade offer.
    pub(crate) fn detached(object_id: i32, item_id: i32, count: i64, enchant: i32) -> Self {
        Self {
            enchant_level: enchant,
            ..Self::new(object_id, item_id, count)
        }
    }

    pub fn is_augmented(&self) -> bool {
        self.augmentation_id != 0
    }

    /// The two option ids of the augmentation, or `[0, 0]` without one.
    pub fn augment_options(&self) -> [i32; 2] {
        augment_options(self.augmentation_id)
    }
}

/// Splits an augmentation id into its two option ids.
pub fn augment_options(augmentation_id: i32) -> [i32; 2] {
    [augmentation_id & 0xFFFF, augmentation_id >> 16]
}

/// A change to one item, as `InventoryUpdate` reports it. Each variant holds a copy of the
/// item after the change. The client creates a new slot only for `Added`, so a stack that
/// grew must be `Modified`.
#[derive(Debug, Clone, Copy)]
pub enum ItemChange {
    Added(ItemInstance),
    Modified(ItemInstance),
    Removed(ItemInstance),
}

impl ItemChange {
    /// The snapshot inside, whichever way the instance changed.
    pub fn instance(&self) -> &ItemInstance {
        match self {
            ItemChange::Added(i) | ItemChange::Modified(i) | ItemChange::Removed(i) => i,
        }
    }
}

/// The items a player sold to a merchant and can still buy back at the price they were sold
/// for. They are lost when the player logs out.
#[derive(Debug, Clone, Default, bevy_ecs::component::Component)]
pub struct Refund {
    items: Vec<ItemInstance>,
}

impl Refund {
    /// When a 13th item is sold, the oldest one is lost.
    const CAPACITY: usize = 12;

    pub fn items(&self) -> &[ItemInstance] {
        &self.items
    }

    pub fn push(&mut self, item: ItemInstance) {
        self.items.push(item);
        if self.items.len() > Self::CAPACITY {
            self.items.remove(0);
        }
    }

    /// Remove and return the entry at `index` (a `RequestRefundItem` slot).
    pub fn take(&mut self, index: usize) -> Option<ItemInstance> {
        (index < self.items.len()).then(|| self.items.remove(index))
    }
}

/// A list of items, plus the object id of the item in each equipment slot.
#[derive(Debug, Clone, Default, bevy_ecs::component::Component)]
pub struct Inventory {
    items: Vec<ItemInstance>,
    paperdoll: [Option<i32>; PAPERDOLL_TOTAL_SLOTS],
    /// Items that were removed but not yet written to the item log, as `(item_id, count)`.
    /// The inventory has no access to the config or the owner, so
    /// [`crate::game_loop::character::inventory::drain_item_audit`] writes the log on the
    /// next tick.
    pending_audit: Vec<(i32, i64)>,
    /// Whether `cached_load` is up to date. Every method that changes a count clears it, so
    /// the regular weight check only recounts inventories that changed.
    load_settled: bool,
    cached_load: i64,
    /// `OlympiadEnchantLimit` while the owner fights an Olympiad match, otherwise `None`.
    olympiad_enchant_cap: Option<i32>,
}

impl Inventory {
    pub fn new() -> Self {
        Self::default()
    }

    /// The weight of all items, or `None` if it has to be computed again. The caller then
    /// computes it and calls [`Self::settle_load`].
    pub fn cached_load(&self) -> Option<i64> {
        self.load_settled.then_some(self.cached_load)
    }

    pub fn settle_load(&mut self, load: i64) {
        self.cached_load = load;
        self.load_settled = true;
    }

    pub fn set_olympiad_enchant_cap(&mut self, cap: Option<i32>) {
        self.olympiad_enchant_cap = cap;
    }

    /// The enchant level that counts for the stats. It is limited during an Olympiad match.
    pub fn stat_enchant_level(&self, item: &ItemInstance) -> i32 {
        match self.olympiad_enchant_cap {
            Some(cap) => item.enchant_level.min(cap),
            None => item.enchant_level,
        }
    }

    /// Builds the inventory from `items` rows. Rows with the location `PAPERDOLL` are
    /// equipped in the slot given by `loc_data`.
    pub fn from_rows(rows: &[ItemRow]) -> Self {
        let mut inv = Self::new();
        for r in rows {
            let inst = ItemInstance {
                object_id: r.object_id,
                item_id: r.item_id,
                count: r.count,
                enchant_level: r.enchant_level,
                custom_type1: r.custom_type1,
                custom_type2: r.custom_type2,
                mana_left: r.mana_left,
                time: r.time,
                augmentation_id: r.augmentation_id,
            };
            inv.items.push(inst);
            if r.loc == "PAPERDOLL" && (r.loc_data as usize) < PAPERDOLL_TOTAL_SLOTS {
                inv.paperdoll[r.loc_data as usize] = Some(r.object_id);
            }
        }
        inv
    }

    pub fn items(&self) -> &[ItemInstance] {
        &self.items
    }

    /// Every item that is not equipped, with its template. Items without a template are
    /// left out.
    pub fn unequipped_with_templates<'a>(
        &'a self,
        data: &'a ItemData,
    ) -> impl Iterator<Item = (&'a ItemInstance, &'a item_data::template::ItemTemplate)> {
        self.items
            .iter()
            .filter(|it| self.paperdoll_slot_of(it.object_id).is_none())
            .filter_map(|it| data.get(it.item_id).map(|t| (it, t)))
    }

    /// The first item with this item id. For a stackable item this is the stack.
    pub fn first_of_item(&self, item_id: i32) -> Option<&ItemInstance> {
        self.items.iter().find(|i| i.item_id == item_id)
    }

    pub fn by_object_id(&self, object_id: i32) -> Option<&ItemInstance> {
        self.items.iter().find(|i| i.object_id == object_id)
    }

    /// Turns the inventory into `items` rows. An equipped item stores its lowest slot in
    /// `loc_data`. The other items store their position there, so the order the player
    /// arranged is kept after a new login.
    pub fn to_rows(&self) -> Vec<ItemRow> {
        let mut inv_order = 0i32;
        self.items
            .iter()
            .map(|i| {
                let (loc, loc_data) =
                    match self.paperdoll.iter().position(|p| *p == Some(i.object_id)) {
                        Some(slot) => ("PAPERDOLL".to_string(), slot as i32),
                        None => {
                            let order = inv_order;
                            inv_order += 1;
                            ("INVENTORY".to_string(), order)
                        }
                    };
                ItemRow {
                    object_id: i.object_id,
                    item_id: i.item_id,
                    count: i.count,
                    enchant_level: i.enchant_level,
                    loc,
                    loc_data,
                    custom_type1: i.custom_type1,
                    custom_type2: i.custom_type2,
                    mana_left: i.mana_left,
                    time: i.time,
                    augmentation_id: i.augmentation_id,
                }
            })
            .collect()
    }

    /// The equipped items. An item that covers two slots, like a full armor, is returned
    /// once.
    pub fn equipped_items(&self) -> Vec<&ItemInstance> {
        let mut seen: Vec<i32> = Vec::new();
        let mut out = Vec::new();
        for oid in self.paperdoll.iter().flatten() {
            if seen.contains(oid) {
                continue;
            }
            seen.push(*oid);
            if let Some(item) = self.find(*oid) {
                out.push(item);
            }
        }
        out
    }

    fn find(&self, object_id: i32) -> Option<&ItemInstance> {
        self.items.iter().find(|i| i.object_id == object_id)
    }

    /// The item id and count of this item, if it is here.
    pub fn item_by_object_id(&self, object_id: i32) -> Option<(i32, i64)> {
        self.find(object_id).map(|i| (i.item_id, i.count))
    }

    /// Sets the enchant level of the first item with this item id. Returns `false` if there
    /// is none.
    pub fn set_item_enchant_level(&mut self, item_id: i32, level: i32) -> bool {
        match self.items.iter_mut().find(|i| i.item_id == item_id) {
            Some(item) => {
                item.enchant_level = level;
                true
            }
            None => false,
        }
    }

    /// Sorts the items as the client asked (`RequestSaveInventoryOrder`). Items that are
    /// not named, such as equipped ones, come last in their old order.
    pub fn apply_inventory_order(&mut self, order: &[(i32, i32)]) {
        let want: std::collections::HashMap<i32, i32> = order.iter().copied().collect();
        self.items
            .sort_by_key(|i| want.get(&i.object_id).copied().unwrap_or(i32::MAX));
    }

    /// Adds items and returns the object id of the stack or the new item.
    pub fn add_item(
        &mut self,
        catalog: &ItemData,
        object_id: i32,
        item_id: i32,
        count: i64,
    ) -> i32 {
        self.load_settled = false;
        let stackable = catalog
            .get(item_id)
            .map(|t| t.is_stackable)
            .unwrap_or(false);
        if stackable && let Some(existing) = self.items.iter_mut().find(|i| i.item_id == item_id) {
            existing.count += count;
            return existing.object_id;
        }
        let mut inst = ItemInstance::new(object_id, item_id, count);
        // Shadow items have a duration, which is their starting mana. All other items have
        // -1.
        inst.mana_left = catalog.get(item_id).map_or(-1, |t| t.duration);
        self.items.push(inst);
        object_id
    }

    /// Sets the remaining mana of a shadow item, see
    /// [`crate::game_loop::items::item_mana`].
    pub fn set_mana_left(&mut self, object_id: i32, mana_left: i32) {
        if let Some(it) = self.items.iter_mut().find(|i| i.object_id == object_id) {
            it.mana_left = mana_left;
        }
    }

    /// Sets the enchant level of an item. Picking up a dropped item needs this, because
    /// [`Self::add_item`] always creates items at +0.
    pub fn set_enchant_level(&mut self, object_id: i32, level: i32) {
        if let Some(it) = self.items.iter_mut().find(|i| i.object_id == object_id) {
            it.enchant_level = level;
        }
    }

    /// Writes the round and the picked numbers onto a new lottery ticket. The numbers are
    /// stored as bits in the enchant level and the second custom type.
    pub fn set_lotto_fields(
        &mut self,
        object_id: i32,
        custom_type1: i32,
        enchant: i32,
        custom_type2: i32,
    ) {
        if let Some(it) = self.items.iter_mut().find(|i| i.object_id == object_id) {
            it.custom_type1 = custom_type1;
            it.enchant_level = enchant;
            it.custom_type2 = custom_type2;
        }
    }

    /// Marks the collar of a pet that has a name. Returns `None` when there is nothing to
    /// change.
    pub fn mark_collar_of_named_pet(&mut self, collar_object_id: i32) -> Option<ItemInstance> {
        const HAS_NAMED_PET: i32 = 1;
        let collar = self
            .items
            .iter_mut()
            .find(|i| i.object_id == collar_object_id && i.custom_type2 != HAS_NAMED_PET)?;
        collar.custom_type2 = HAS_NAMED_PET;
        Some(*collar)
    }

    /// Adds an item that moved here from another container and keeps its enchant level.
    ///
    /// `mana` is the remaining mana of a shadow item, or -1 for any other item. It must
    /// come from the moved item: the template's duration would refill a used shadow weapon
    /// each time it goes through the warehouse.
    pub fn insert_instance(
        &mut self,
        catalog: &ItemData,
        object_id: i32,
        item_id: i32,
        count: i64,
        enchant: i32,
        mana: i32,
    ) {
        self.load_settled = false;
        let stackable = catalog
            .get(item_id)
            .map(|t| t.is_stackable)
            .unwrap_or(false);
        if stackable && let Some(existing) = self.items.iter_mut().find(|i| i.item_id == item_id) {
            existing.count += count;
            return;
        }
        let mut inst = ItemInstance::new(object_id, item_id, count);
        inst.enchant_level = enchant;
        inst.mana_left = mana;
        self.items.push(inst);
    }

    /// Puts back an item that was bought back. It keeps its object id, enchant level,
    /// augmentation and remaining time, unless it joins an existing stack.
    pub fn restore_instance(&mut self, catalog: &ItemData, inst: ItemInstance) -> ItemInstance {
        *self.receive(catalog, inst).instance()
    }

    /// How many items with this item id there are.
    pub fn count_of(&self, item_id: i32) -> i64 {
        self.items
            .iter()
            .filter(|i| i.item_id == item_id)
            .map(|i| i.count)
            .sum()
    }

    /// Removes up to `count` items with this item id, or all of them if `count` is
    /// negative. Returns what changed, for `InventoryUpdate`.
    ///
    /// An equipped item is taken off, but its bonuses stay: the caller must read
    /// [`Self::equipped_object_ids`] before the call and pass what was taken off to
    /// `game_loop::items::finish_equipped_item_destroyed`.
    pub fn remove_item(&mut self, item_id: i32, count: i64) -> Vec<ItemChange> {
        self.load_settled = false;
        let mut remaining = if count < 0 { i64::MAX } else { count };
        // The *actual* amount that left, which is not `count`: a request for
        // more than the player holds removes only what is there, and `count < 0`
        // means "all of it". An audit record has to state what really moved.
        let mut removed_total: i64 = 0;
        let mut changes = Vec::new();
        while remaining > 0 {
            let Some(idx) = self.items.iter().position(|i| i.item_id == item_id) else {
                break;
            };
            if self.items[idx].count > remaining {
                self.items[idx].count -= remaining;
                removed_total += remaining;
                changes.push(ItemChange::Modified(self.items[idx]));
                break;
            }
            let removed = self.items.remove(idx);
            remaining -= removed.count;
            removed_total += removed.count;
            self.paperdoll.iter_mut().for_each(|s| {
                if *s == Some(removed.object_id) {
                    *s = None;
                }
            });
            changes.push(ItemChange::Removed(removed));
        }
        if removed_total > 0 {
            self.pending_audit.push((item_id, removed_total));
        }
        changes
    }

    /// Takes the removed items out of [`Self::pending_audit`].
    pub fn take_pending_audit(&mut self) -> Vec<(i32, i64)> {
        std::mem::take(&mut self.pending_audit)
    }

    /// Whether anything is waiting, so the per-tick drain can skip the common
    /// case without allocating.
    pub fn has_pending_audit(&self) -> bool {
        !self.pending_audit.is_empty()
    }

    /// Removes `count` of exactly this item.
    ///
    /// Returns `None` and changes nothing if the item is missing or holds less than
    /// `count`. Callers rely on this: a client can name the same item twice in one packet,
    /// and both lines pass the first check.
    pub fn remove_by_object_id(&mut self, object_id: i32, count: i64) -> Option<ItemChange> {
        let idx = self.items.iter().position(|i| i.object_id == object_id)?;
        if count <= 0 || count > self.items[idx].count {
            return None;
        }
        self.load_settled = false;
        let item_id = self.items[idx].item_id;
        self.pending_audit.push((item_id, count));
        if self.items[idx].count > count {
            self.items[idx].count -= count;
            return Some(ItemChange::Modified(self.items[idx]));
        }
        let removed = self.items.remove(idx);
        self.paperdoll.iter_mut().for_each(|s| {
            if *s == Some(removed.object_id) {
                *s = None; // defensive; see remove_item's doc comment
            }
        });
        Some(ItemChange::Removed(removed))
    }

    /// Takes `count` of an item out, to move it to another container. Returns the change
    /// here and the part that moves, which keeps its enchant level, augmentation and mana.
    ///
    /// The moved part gets a new object id. Containers are saved one owner at a time, so
    /// two owners with the same id would collide in the database.
    pub fn split_off(
        &mut self,
        object_id: i32,
        count: i64,
        new_object_id: i32,
    ) -> Option<(ItemChange, ItemInstance)> {
        let change = self.remove_by_object_id(object_id, count)?;
        let moved = ItemInstance {
            object_id: new_object_id,
            count,
            ..*change.instance()
        };
        Some((change, moved))
    }

    /// The receiving half of a transfer: a stackable merges into the stack
    /// already held (`Modified`), anything else is added as it is (`Added`),
    /// keeping its object id, enchant, augmentation and mana.
    pub fn receive(&mut self, catalog: &ItemData, item: ItemInstance) -> ItemChange {
        self.load_settled = false;
        let stackable = catalog
            .get(item.item_id)
            .map(|t| t.is_stackable)
            .unwrap_or(false);
        if stackable
            && let Some(existing) = self.items.iter_mut().find(|i| i.item_id == item.item_id)
        {
            existing.count += item.count;
            return ItemChange::Modified(*existing);
        }
        self.items.push(item);
        ItemChange::Added(item)
    }

    /// The slot for an item that fits in only one place. Rings, earrings and two-handed
    /// weapons are handled in `equip_item`.
    pub(crate) fn primary_slot(body_part: i32) -> Option<PaperdollSlot> {
        use item_data::*;
        Some(match body_part {
            SLOT_L_BRACELET => PaperdollSlot::LBracelet,
            SLOT_R_BRACELET => PaperdollSlot::RBracelet,
            SLOT_DECO => PaperdollSlot::Deco1,
            SLOT_CHEST | SLOT_FULL_ARMOR | SLOT_ALLDRESS => PaperdollSlot::Chest,
            SLOT_LEGS => PaperdollSlot::Legs,
            SLOT_FEET => PaperdollSlot::Feet,
            SLOT_GLOVES => PaperdollSlot::Gloves,
            SLOT_HEAD => PaperdollSlot::Head,
            SLOT_R_HAND | SLOT_LR_HAND => PaperdollSlot::RHand,
            SLOT_L_HAND => PaperdollSlot::LHand,
            SLOT_UNDERWEAR => PaperdollSlot::Under,
            SLOT_BACK => PaperdollSlot::Cloak,
            SLOT_NECK => PaperdollSlot::Neck,
            SLOT_HAIR => PaperdollSlot::Hair,
            SLOT_HAIR2 => PaperdollSlot::Hair2,
            SLOT_HAIRALL => PaperdollSlot::Hair,
            SLOT_BELT => PaperdollSlot::Belt,
            SLOT_BROOCH => PaperdollSlot::Brooch,
            _ => return None,
        })
    }

    /// Puts arrows or bolts in the left hand. `equip_item` cannot do this: it refuses such
    /// items, and it would take off the bow to free the left hand.
    pub fn equip_ammunition(&mut self, object_id: i32) -> Vec<i32> {
        if self.find(object_id).is_none() {
            return Vec::new();
        }
        let mut changed: Vec<i32> = self.clear(PaperdollSlot::LHand).into_iter().collect();
        changed.push(self.set(PaperdollSlot::LHand, object_id));
        changed
    }

    pub fn equip_item(&mut self, catalog: &ItemData, object_id: i32) -> Vec<i32> {
        let Some(item) = self.find(object_id) else {
            return Vec::new();
        };
        let item_id = item.item_id;
        let Some(template) = catalog.get(item_id) else {
            return Vec::new();
        };
        if template.kind == ItemKind::Etc || !template.is_equipable() {
            return Vec::new();
        }
        let body_part = template.body_part;
        let mut changed = Vec::new();

        match body_part {
            item_data::SLOT_LR_EAR => {
                changed.extend(
                    self.set_first_free(&[PaperdollSlot::LEar, PaperdollSlot::REar], object_id),
                );
            }
            item_data::SLOT_LR_FINGER => {
                changed.extend(
                    self.set_first_free(
                        &[PaperdollSlot::LFinger, PaperdollSlot::RFinger],
                        object_id,
                    ),
                );
            }
            item_data::SLOT_LR_HAND => {
                changed.extend(self.clear(PaperdollSlot::LHand));
                changed.extend(self.clear(PaperdollSlot::RHand));
                changed.push(self.set(PaperdollSlot::RHand, object_id));
            }
            item_data::SLOT_L_HAND => {
                // A two-handed weapon in RHand is displaced by an off-hand item.
                if let Some(rh) = self.paperdoll_item(PaperdollSlot::RHand)
                    && catalog.get(rh.item_id).map(|t| t.body_part) == Some(item_data::SLOT_LR_HAND)
                {
                    changed.extend(self.clear(PaperdollSlot::RHand));
                }
                changed.extend(self.clear(PaperdollSlot::LHand));
                changed.push(self.set(PaperdollSlot::LHand, object_id));
            }
            item_data::SLOT_R_HAND => {
                changed.extend(self.clear(PaperdollSlot::RHand));
                changed.push(self.set(PaperdollSlot::RHand, object_id));
            }
            item_data::SLOT_CHEST => {
                changed.extend(self.clear(PaperdollSlot::Chest));
                changed.push(self.set(PaperdollSlot::Chest, object_id));
            }
            item_data::SLOT_FULL_ARMOR => {
                changed.extend(self.clear(PaperdollSlot::Legs));
                changed.extend(self.clear(PaperdollSlot::Chest));
                changed.push(self.set(PaperdollSlot::Chest, object_id));
            }
            item_data::SLOT_ALLDRESS => {
                // Formal dress covers the whole body.
                for slot in [
                    PaperdollSlot::Legs,
                    PaperdollSlot::LHand,
                    PaperdollSlot::RHand,
                    PaperdollSlot::Head,
                    PaperdollSlot::Feet,
                    PaperdollSlot::Gloves,
                    PaperdollSlot::Chest,
                ] {
                    changed.extend(self.clear(slot));
                }
                changed.push(self.set(PaperdollSlot::Chest, object_id));
            }
            item_data::SLOT_LEGS => {
                // A full-armor piece in Chest covers Legs too; equipping Legs
                // separately displaces it.
                if let Some(ch) = self.paperdoll_item(PaperdollSlot::Chest)
                    && matches!(
                        catalog.get(ch.item_id).map(|t| t.body_part),
                        Some(item_data::SLOT_FULL_ARMOR) | Some(item_data::SLOT_ALLDRESS)
                    )
                {
                    changed.extend(self.clear(PaperdollSlot::Chest));
                }
                changed.extend(self.clear(PaperdollSlot::Legs));
                changed.push(self.set(PaperdollSlot::Legs, object_id));
            }
            item_data::SLOT_HAIR => {
                changed.extend(self.clear(PaperdollSlot::Hair2));
                changed.extend(self.clear(PaperdollSlot::Hair));
                changed.push(self.set(PaperdollSlot::Hair, object_id));
            }
            item_data::SLOT_HAIR2 => {
                changed.extend(self.clear(PaperdollSlot::Hair));
                changed.extend(self.clear(PaperdollSlot::Hair2));
                changed.push(self.set(PaperdollSlot::Hair2, object_id));
            }
            item_data::SLOT_HAIRALL => {
                changed.extend(self.clear(PaperdollSlot::Hair));
                changed.extend(self.clear(PaperdollSlot::Hair2));
                changed.push(self.set(PaperdollSlot::Hair, object_id));
            }
            other => {
                if let Some(slot) = Self::primary_slot(other) {
                    changed.extend(self.clear(slot));
                    changed.push(self.set(slot, object_id));
                }
            }
        }

        changed.sort_unstable();
        changed.dedup();
        changed
    }

    /// Empties a slot, given as a body part (`SLOT_*`). Returns the object ids that were
    /// taken off.
    pub fn unequip_body_part(&mut self, body_part: i32) -> Vec<i32> {
        let slot = match body_part {
            item_data::SLOT_LR_HAND | item_data::SLOT_R_HAND => PaperdollSlot::RHand,
            item_data::SLOT_L_HAND => PaperdollSlot::LHand,
            item_data::SLOT_L_EAR => PaperdollSlot::LEar,
            item_data::SLOT_R_EAR => PaperdollSlot::REar,
            item_data::SLOT_L_FINGER => PaperdollSlot::LFinger,
            item_data::SLOT_R_FINGER => PaperdollSlot::RFinger,
            item_data::SLOT_HAIR => PaperdollSlot::Hair,
            item_data::SLOT_HAIR2 => PaperdollSlot::Hair2,
            other => match Self::primary_slot(other) {
                Some(s) => s,
                None => return Vec::new(),
            },
        };
        self.clear(slot).into_iter().collect()
    }

    /// Takes off this item. It looks up the slot the item is in, because the body part of a
    /// ring or earring names both sides and does not say which one it is.
    pub fn unequip_item(&mut self, object_id: i32) -> Vec<i32> {
        match self.paperdoll_slot_of(object_id) {
            Some(idx) => self.paperdoll[idx].take().into_iter().collect(),
            None => Vec::new(),
        }
    }

    /// Empties the slot named by `RequestUnEquipItem`, which sends a body part.
    pub fn unequip_slot(&mut self, paperdoll_body_part: i32) -> Vec<i32> {
        self.unequip_body_part(paperdoll_body_part)
    }

    fn set(&mut self, slot: PaperdollSlot, object_id: i32) -> i32 {
        self.paperdoll[slot as usize] = Some(object_id);
        object_id
    }

    fn clear(&mut self, slot: PaperdollSlot) -> Option<i32> {
        self.paperdoll[slot as usize].take()
    }

    fn set_first_free(&mut self, prefer: &[PaperdollSlot; 2], object_id: i32) -> Vec<i32> {
        let target = if self.paperdoll[prefer[0] as usize].is_none() {
            prefer[0]
        } else {
            prefer[1]
        };
        let mut changed: Vec<i32> = self.clear(target).into_iter().collect();
        changed.push(self.set(target, object_id));
        changed
    }

    pub fn paperdoll_item(&self, slot: PaperdollSlot) -> Option<&ItemInstance> {
        self.paperdoll[slot as usize].and_then(|oid| self.find(oid))
    }

    /// The slot this item is equipped in, if any.
    pub fn paperdoll_slot_of(&self, object_id: i32) -> Option<usize> {
        self.paperdoll.iter().position(|s| *s == Some(object_id))
    }

    /// The object ids of everything equipped. Read it before [`Self::remove_item`] to know
    /// what the removal took off.
    pub fn equipped_object_ids(&self) -> Vec<i32> {
        self.paperdoll.iter().flatten().copied().collect()
    }

    /// 0 when the slot is empty.
    pub fn paperdoll_object_id(&self, slot: PaperdollSlot) -> i32 {
        self.paperdoll_item(slot).map_or(0, |i| i.object_id)
    }

    /// 0 when the slot is empty.
    pub fn paperdoll_item_id(&self, slot: PaperdollSlot) -> i32 {
        self.paperdoll_item(slot).map_or(0, |i| i.item_id)
    }

    /// Always 0, because items cannot change their appearance here.
    pub fn paperdoll_visual_id(&self, _slot: PaperdollSlot) -> i32 {
        0
    }

    /// 0 when the slot is empty or the item has no augmentation.
    pub fn paperdoll_augmentation_id(&self, slot: PaperdollSlot) -> i32 {
        self.paperdoll_item(slot).map_or(0, |i| i.augmentation_id)
    }

    /// The augmentation id of an item by object id, if augmented.
    pub fn augmentation_of(&self, object_id: i32) -> Option<i32> {
        let item = self.items.iter().find(|i| i.object_id == object_id)?;
        item.is_augmented().then_some(item.augmentation_id)
    }

    pub fn is_augmented(&self, object_id: i32) -> bool {
        self.items
            .iter()
            .any(|i| i.object_id == object_id && i.is_augmented())
    }

    pub fn set_augmentation(&mut self, object_id: i32, augmentation_id: i32) {
        if let Some(item) = self.items.iter_mut().find(|i| i.object_id == object_id) {
            item.augmentation_id = augmentation_id;
        }
    }

    pub fn remove_augmentation(&mut self, object_id: i32) {
        if let Some(item) = self.items.iter_mut().find(|i| i.object_id == object_id) {
            item.augmentation_id = 0;
        }
    }

    pub fn paperdoll_enchant_level(&self, slot: PaperdollSlot) -> i32 {
        self.paperdoll_item(slot).map_or(0, |i| i.enchant_level)
    }

    /// Set the enchant level of the item equipped in `slot`, returning its
    /// object id (or `None` when the slot is empty). Admin `//set*` enchant.
    pub fn set_paperdoll_enchant(&mut self, slot: PaperdollSlot, level: i32) -> Option<i32> {
        let oid = self.paperdoll[slot as usize]?;
        let item = self.items.iter_mut().find(|i| i.object_id == oid)?;
        item.enchant_level = level;
        Some(oid)
    }

    pub fn set_item_enchant(&mut self, object_id: i32, level: i32) {
        if let Some(item) = self.items.iter_mut().find(|i| i.object_id == object_id) {
            item.enchant_level = level;
        }
    }

    pub fn adena(&self) -> i64 {
        self.items
            .iter()
            .filter(|i| i.item_id == item_data::ADENA_ID)
            .map(|i| i.count)
            .sum()
    }

    /// How many items count towards the normal slot limit. Quest items do not.
    pub fn non_quest_size(&self, catalog: &ItemData) -> usize {
        self.items
            .iter()
            .filter(|i| catalog.get(i.item_id).is_none_or(|t| !t.is_quest_item))
            .count()
    }

    /// How many quest items there are. They have their own limit.
    pub fn quest_size(&self, catalog: &ItemData) -> usize {
        self.items
            .iter()
            .filter(|i| catalog.get(i.item_id).is_some_and(|t| t.is_quest_item))
            .count()
    }

    /// Whether fewer than 80 % of the slots are used, not counting quest items. A box can
    /// only be opened then.
    pub fn is_under_80_percent(&self, catalog: &ItemData, normal_limit: i32) -> bool {
        (self.non_quest_size(catalog) as f64) <= (normal_limit as f64 * 0.8)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::item_data::template::ItemTemplate;

    fn armor(id: i32, body_part: i32) -> ItemTemplate {
        ItemTemplate {
            item_id: id,
            name: format!("armor{id}"),
            kind: ItemKind::Armor,
            body_part,
            is_stackable: false,
            is_quest_item: false,
            ..ItemTemplate::for_test()
        }
    }

    fn weapon(id: i32, body_part: i32) -> ItemTemplate {
        ItemTemplate {
            item_id: id,
            name: format!("weapon{id}"),
            kind: ItemKind::Weapon,
            body_part,
            is_stackable: false,
            is_quest_item: false,
            ..ItemTemplate::for_test()
        }
    }

    /// The log must say how many items were really removed, not how many were asked for.
    #[test]
    fn the_pending_audit_note_is_what_actually_left() {
        let catalog = ItemData::from_templates(vec![armor(1, item_data::SLOT_CHEST)]);
        let mut inv = Inventory::new();
        inv.add_item(&catalog, 1, 1, 1);
        assert!(!inv.has_pending_audit(), "adding must not note a loss");

        // Ask for more than is held.
        inv.remove_item(1, 50);
        assert_eq!(inv.take_pending_audit(), vec![(1, 1)]);
        // Draining empties it, so the next tick cannot re-record the same loss.
        assert!(!inv.has_pending_audit());
    }

    /// `count < 0` is the "remove all of it" convention; the note has to
    /// resolve that to the real amount rather than passing the sentinel on.
    #[test]
    fn removing_all_notes_the_real_amount_not_the_sentinel() {
        let catalog = ItemData::from_templates(vec![armor(1, item_data::SLOT_CHEST)]);
        let mut inv = Inventory::new();
        inv.add_item(&catalog, 1, 1, 1);
        inv.add_item(&catalog, 2, 1, 1);
        inv.remove_item(1, -1);
        let noted = inv.take_pending_audit();
        assert_eq!(
            noted,
            vec![(1, 2)],
            "expected both instances, got {noted:?}"
        );
    }

    /// Removing nothing must not write anything to the log.
    #[test]
    fn a_removal_that_finds_nothing_notes_nothing() {
        let mut inv = Inventory::new();
        inv.remove_item(1, 5);
        assert!(!inv.has_pending_audit());
    }

    #[test]
    fn plain_chest_keeps_legs_equipped() {
        let catalog = ItemData::from_templates(vec![
            armor(1, item_data::SLOT_CHEST),
            armor(2, item_data::SLOT_LEGS),
        ]);
        let mut inv = Inventory::new();
        inv.add_item(&catalog, 1, 1, 1);
        inv.add_item(&catalog, 2, 2, 1);
        inv.equip_item(&catalog, 2);
        inv.equip_item(&catalog, 1);
        assert_eq!(inv.paperdoll_object_id(PaperdollSlot::Chest), 1);
        assert_eq!(
            inv.paperdoll_object_id(PaperdollSlot::Legs),
            2,
            "plain chest must not unequip Legs"
        );
    }

    #[test]
    fn full_armor_clears_chest_and_legs_and_vice_versa() {
        let catalog = ItemData::from_templates(vec![
            armor(1, item_data::SLOT_CHEST),
            armor(2, item_data::SLOT_LEGS),
            armor(3, item_data::SLOT_FULL_ARMOR),
        ]);
        let mut inv = Inventory::new();
        inv.add_item(&catalog, 1, 1, 1);
        inv.add_item(&catalog, 2, 2, 1);
        inv.equip_item(&catalog, 1);
        inv.equip_item(&catalog, 2);
        assert_eq!(inv.paperdoll_object_id(PaperdollSlot::Chest), 1);
        assert_eq!(inv.paperdoll_object_id(PaperdollSlot::Legs), 2);

        inv.add_item(&catalog, 3, 3, 1);
        inv.equip_item(&catalog, 3);
        assert_eq!(inv.paperdoll_object_id(PaperdollSlot::Chest), 3);
        assert_eq!(
            inv.paperdoll_object_id(PaperdollSlot::Legs),
            0,
            "full armor clears Legs"
        );

        // Equipping Legs again displaces the full-armor piece from Chest.
        inv.equip_item(&catalog, 2);
        assert_eq!(inv.paperdoll_object_id(PaperdollSlot::Legs), 2);
        assert_eq!(
            inv.paperdoll_object_id(PaperdollSlot::Chest),
            0,
            "equipping Legs displaces full armor"
        );
    }

    #[test]
    fn two_handed_weapon_clears_both_hands_and_is_displaced_by_offhand() {
        let catalog = ItemData::from_templates(vec![
            weapon(1, item_data::SLOT_R_HAND),
            armor(2, item_data::SLOT_L_HAND), // shield
            weapon(3, item_data::SLOT_LR_HAND),
        ]);
        let mut inv = Inventory::new();
        inv.add_item(&catalog, 1, 1, 1);
        inv.add_item(&catalog, 2, 2, 1);
        inv.equip_item(&catalog, 1);
        inv.equip_item(&catalog, 2);
        assert_eq!(inv.paperdoll_object_id(PaperdollSlot::RHand), 1);
        assert_eq!(inv.paperdoll_object_id(PaperdollSlot::LHand), 2);

        // Equipping a two-handed weapon clears both hands, occupies RHand only.
        inv.add_item(&catalog, 3, 3, 1);
        inv.equip_item(&catalog, 3);
        assert_eq!(inv.paperdoll_object_id(PaperdollSlot::RHand), 3);
        assert_eq!(inv.paperdoll_object_id(PaperdollSlot::LHand), 0);

        // Equipping the shield again displaces the two-handed weapon from RHand.
        inv.equip_item(&catalog, 2);
        assert_eq!(inv.paperdoll_object_id(PaperdollSlot::LHand), 2);
        assert_eq!(
            inv.paperdoll_object_id(PaperdollSlot::RHand),
            0,
            "off-hand item displaces the two-handed weapon"
        );
    }

    #[test]
    fn dual_slot_items_fill_left_then_right() {
        let catalog = ItemData::from_templates(vec![
            armor(1, item_data::SLOT_R_EAR | item_data::SLOT_L_EAR),
            armor(2, item_data::SLOT_R_EAR | item_data::SLOT_L_EAR),
        ]);
        let mut inv = Inventory::new();
        inv.add_item(&catalog, 1, 1, 1);
        inv.add_item(&catalog, 2, 2, 1);
        inv.equip_item(&catalog, 1);
        assert_eq!(inv.paperdoll_object_id(PaperdollSlot::LEar), 1);
        assert_eq!(inv.paperdoll_object_id(PaperdollSlot::REar), 0);

        inv.equip_item(&catalog, 2);
        assert_eq!(inv.paperdoll_object_id(PaperdollSlot::LEar), 1);
        assert_eq!(
            inv.paperdoll_object_id(PaperdollSlot::REar),
            2,
            "second earring fills the free REar slot"
        );
    }

    #[test]
    fn quest_items_are_excluded_from_the_ordinary_capacity_count() {
        let catalog = ItemData::from_templates(vec![
            ItemTemplate {
                item_id: 1,
                name: "quest_item".into(),
                kind: ItemKind::Etc,
                body_part: item_data::SLOT_NONE,
                is_stackable: false,
                is_quest_item: true,
                ..ItemTemplate::for_test()
            },
            ItemTemplate {
                item_id: 2,
                name: "ordinary_item".into(),
                kind: ItemKind::Etc,
                body_part: item_data::SLOT_NONE,
                is_stackable: false,
                is_quest_item: false,
                ..ItemTemplate::for_test()
            },
        ]);
        let mut inv = Inventory::new();
        inv.add_item(&catalog, 100, 1, 1);
        inv.add_item(&catalog, 101, 2, 1);

        assert_eq!(inv.quest_size(&catalog), 1);
        assert_eq!(inv.non_quest_size(&catalog), 1);
        // A full quest-item bag mustn't count against the ordinary cap.
        assert!(inv.is_under_80_percent(&catalog, 2));
    }

    #[test]
    fn etc_items_are_never_equipped() {
        let catalog = ItemData::from_templates(vec![ItemTemplate {
            item_id: 57,
            name: "Adena".into(),
            kind: ItemKind::Etc,
            body_part: item_data::SLOT_NONE,
            is_stackable: true,
            is_quest_item: false,
            ..ItemTemplate::for_test()
        }]);
        let mut inv = Inventory::new();
        let oid = inv.add_item(&catalog, 1, 57, 100);
        let changed = inv.equip_item(&catalog, oid);
        assert!(changed.is_empty());
        assert_eq!(inv.paperdoll_slot_of(oid), None);
    }

    #[test]
    fn removing_an_item_frees_its_paperdoll_slot() {
        let catalog = ItemData::from_templates(vec![weapon(1, item_data::SLOT_R_HAND)]);
        let mut inv = Inventory::new();
        let oid = inv.add_item(&catalog, 100, 1, 1);
        inv.equip_item(&catalog, oid);
        assert!(inv.paperdoll_slot_of(oid).is_some(), "equipped first");

        inv.remove_item(1, 1);

        assert_eq!(
            inv.paperdoll_slot_of(oid),
            None,
            "the destroyed instance is off the paperdoll"
        );
        assert!(inv.first_of_item(1).is_none(), "and gone from the bag");
    }
}

/// A player's private warehouse. Its rows have the location `WAREHOUSE`.
#[derive(Debug, Clone, Default, bevy_ecs::component::Component)]
pub struct Warehouse(pub Inventory);

impl Warehouse {
    /// Builds the warehouse from the rows with the location `WAREHOUSE`.
    pub fn from_rows(rows: &[ItemRow]) -> Self {
        Self(Inventory::from_rows(rows))
    }

    /// Serialize to `items` rows with `loc="WAREHOUSE"` (nothing is equipped in a
    /// warehouse, so [`Inventory::to_rows`] yields `INVENTORY`; remap the loc).
    pub fn to_rows(&self) -> Vec<ItemRow> {
        let mut rows = self.0.to_rows();
        for r in &mut rows {
            r.loc = "WAREHOUSE".to_string();
            r.loc_data = 0;
        }
        rows
    }

    /// The rows of a clan warehouse, with the location `CLANWH`. Their owner is the clan.
    pub fn to_rows_clan(&self) -> Vec<ItemRow> {
        let mut rows = self.0.to_rows();
        for r in &mut rows {
            r.loc = "CLANWH".to_string();
            r.loc_data = 0;
        }
        rows
    }

    pub fn size(&self) -> usize {
        self.0.items().len()
    }
}

/// The items a pet carries. Its rows have the location `PET` or `PET_EQUIP`.
///
/// The rows belong to the player, not to the pet. A player with two collars therefore sees
/// the same items on both pets.
#[derive(Debug, Clone, Default, bevy_ecs::component::Component)]
pub struct PetInventory(pub Inventory);

impl PetInventory {
    /// Build from the character's `PET`/`PET_EQUIP` rows. `PET_EQUIP` is
    /// renamed back to `PAPERDOLL` so the shared loader restores the pet's
    /// worn slots the same way it restores a player's.
    pub fn from_rows(rows: &[ItemRow]) -> Self {
        let rows: Vec<_> = rows
            .iter()
            .cloned()
            .map(|mut r| {
                if r.loc == "PET_EQUIP" {
                    r.loc = "PAPERDOLL".to_string();
                }
                r
            })
            .collect();
        Self(Inventory::from_rows(&rows))
    }

    /// Turns the inventory into `items` rows. Equipped items get the location `PET_EQUIP`
    /// and keep their slot, so they are still equipped after a new login.
    pub fn to_rows(&self) -> Vec<ItemRow> {
        let mut rows = self.0.to_rows();
        for r in &mut rows {
            if r.loc == "PAPERDOLL" {
                r.loc = "PET_EQUIP".to_string();
            } else {
                r.loc = "PET".to_string();
                r.loc_data = 0;
            }
        }
        rows
    }
}

/// Packages that other characters of the account sent to this one. Its rows have the
/// location `FREIGHT`.
///
/// The map says for each package where it can be collected: a town id, or the NPC id of the
/// keeper outside towns. 0 means anywhere.
#[derive(Debug, Clone, Default, bevy_ecs::component::Component)]
pub struct Freight(pub Inventory, pub std::collections::HashMap<i32, i32>);

impl Freight {
    /// Build from the character's `FREIGHT`-location item rows.
    pub fn from_rows(rows: &[ItemRow]) -> Self {
        let locations = rows
            .iter()
            .filter(|r| r.loc_data != 0)
            .map(|r| (r.object_id, r.loc_data))
            .collect();
        Self(Inventory::from_rows(rows), locations)
    }

    /// Serialize to `items` rows with `loc="FREIGHT"` and each package's
    /// location in `loc_data`.
    pub fn to_rows(&self) -> Vec<ItemRow> {
        let mut rows = self.0.to_rows();
        for r in &mut rows {
            r.loc = "FREIGHT".to_string();
            r.loc_data = self.location_of(r.object_id);
        }
        rows
    }

    /// The warehouse location package `object_id` waits at (0 = anywhere).
    pub fn location_of(&self, object_id: i32) -> i32 {
        self.1.get(&object_id).copied().unwrap_or(0)
    }

    /// Whether a package can be collected here. An unknown location on either side matches
    /// everything.
    pub fn is_collectable_at(&self, object_id: i32, location: i32) -> bool {
        let at = self.location_of(object_id);
        location == 0 || at == 0 || at == location
    }

    pub fn has_packages_at(&self, location: i32) -> bool {
        self.0
            .items()
            .iter()
            .any(|i| self.is_collectable_at(i.object_id, location))
    }

    /// Adds a package sent from `location`. Items only stack with a package from the same
    /// location.
    #[allow(clippy::too_many_arguments)]
    pub fn insert_at(
        &mut self,
        catalog: &ItemData,
        object_id: i32,
        item_id: i32,
        count: i64,
        enchant: i32,
        mana: i32,
        location: i32,
    ) {
        let stackable = catalog.get(item_id).is_some_and(|t| t.is_stackable);
        if stackable
            && let Some(existing) = self.0.items.iter_mut().find(|i| {
                i.item_id == item_id && self.1.get(&i.object_id).copied().unwrap_or(0) == location
            })
        {
            existing.count += count;
            return;
        }
        self.0.load_settled = false;
        let mut inst = ItemInstance::new(object_id, item_id, count);
        inst.enchant_level = enchant;
        inst.mana_left = mana;
        self.0.items.push(inst);
        if location != 0 {
            self.1.insert(object_id, location);
        }
    }

    pub fn size(&self) -> usize {
        self.0.items().len()
    }
}
