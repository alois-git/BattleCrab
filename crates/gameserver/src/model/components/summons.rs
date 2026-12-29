//! Servitors, pets, cubics and the minions of bosses, and how they belong to their owner.

use bevy_ecs::component::Component;
use std::collections::HashMap;

/// The player who summoned this NPC, such as the totem of a symbol. What the NPC does
/// counts as done by the player, so it never harms the player's own party or clan.
#[derive(Component, Debug, Clone, Copy)]
pub struct SummonerRef(pub i32);

/// A pet was sent to pick up an item. Another order, or the loss of the item, ends it.
#[derive(Component, Debug, Clone, Copy)]
pub struct SummonPickup {
    pub item_object_id: i32,
}

/// The owner of a servitor or a pet, and what they have in common. The way back from the
/// owner is [`SummonRef`].
#[derive(Component, Debug, Clone, Copy)]
pub struct ServitorOf {
    pub owner_object_id: i32,
    /// The skill that summoned the servitor. It is used again at the next login.
    pub reference_skill: i32,
    /// When the servitor disappears. `u64::MAX` means never.
    pub expires_at_tick: u64,
    /// How long the servitor lasts in all. The client shows it as the food bar.
    pub life_time_secs: i32,
    /// Whether the servitor follows its owner when it has nothing else to do.
    pub following: bool,
    /// Whether the servitor fights back when it is attacked. Otherwise it moves out of the
    /// way.
    pub defending: bool,
    /// The item that the owner has to pay from time to time, 0 for none.
    pub consume_item_id: i32,
    pub consume_item_count: i64,
    /// Absolute tick the next upkeep payment falls due; `u64::MAX` when there
    /// is no upkeep item.
    pub next_consume_tick: u64,
}

/// The share of the exp and SP a servitor leaves to its owner (0.7 = 70 %). The
/// rest is lost: a servitor does not grow.
#[derive(Component, Debug, Clone, Copy)]
pub struct OwnerExpShare(pub f64);

/// The name a player gave to a pet. An unnamed pet does not have it.
#[derive(Component, Debug, Clone)]
pub struct PetName(pub String);

/// What a pet has in addition to [`ServitorOf`], which it also carries.
#[derive(Component, Debug, Clone, Copy)]
pub struct PetOf {
    /// The object id of the collar. It identifies the pet: two collars of the same kind
    /// hold two different pets.
    pub collar_object_id: i32,
    pub fed: i32,
    pub max_fed: i32,
    /// A pet has its own level, so it is saved.
    pub level: i32,
    pub exp: i64,
    pub sp: i64,
    /// The total experience before the last death, so that a resurrection can give a part
    /// of it back. It is 0 if there is nothing to restore, and it is lost at logout.
    pub exp_before_death: i64,
}

/// Marks the entity that casts for a cubic. A cubic uses the level of its owner, because
/// its skills would otherwise nearly always be resisted.
#[derive(Component, Debug, Clone, Copy)]
pub struct CubicOf {
    pub owner_object_id: i32,
}

/// The servitor and the pet of a player. Read them through `servitor_of` and `pet_of`,
/// which check that they still exist.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct SummonRef {
    pub servitor: Option<i32>,
    pub pet: Option<i32>,
}

/// All pets of a character, by the object id of the collar. This is the state when the pet
/// was last stored. A pet that is out has its current state in [`PetOf`].
#[derive(Component, Debug, Clone, Default)]
pub struct PlayerPets(pub HashMap<i32, crate::db::PetRow>);

/// The servitor that was out at logout. It is summoned again at login.
#[derive(Component, Debug, Clone, Default)]
pub struct PlayerSummons(pub Vec<crate::db::SummonRow>);

/// The NPCs that this NPC has spawned through a script. Scripts use it to spawn a guard
/// only once. Dead ones are removed when the number is read, but a corpse still counts.
#[derive(Component, Debug, Clone, Default)]
pub struct SummonedNpcs(pub Vec<i32>);

/// A beast tamed at the beast farm, which follows its owner.
#[derive(Component, Debug, Clone, Copy)]
pub struct TamedBeastOf {
    pub owner: i32,
    /// The item it was tamed with, and keeps eating.
    pub spice: i32,
    pub remaining_secs: i32,
}

/// The beast a player has tamed. It may be gone already.
#[derive(Component, Debug, Clone, Copy)]
pub struct TamedBeast(pub i32);
