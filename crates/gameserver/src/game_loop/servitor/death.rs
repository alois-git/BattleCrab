//! Pet death: the death penalty, exp restore, and corpse decay.

use super::PetInfoKind;
use super::notify_owner;
use super::npc_template_id;
use super::send_pet_info;
use super::send_pet_item_list;
use super::set_summon_link;
use super::exp::settle_pet_level;
use super::sync_pet_row;
use crate::game_loop::character::inventory;
use crate::game_loop::combat::pvp;
use crate::world::World;
/// Java `Pet.doDie` — the pet-specific half, called from the NPC death path
/// once a dying NPC turns out to be a pet.
///
/// Returns the owner so the caller can finish its own bookkeeping.
pub(crate) fn pet_do_die(world: &mut World, pet_oid: i32) -> Option<i32> {
    use crate::network::server_packets::sm_ids;
    let owner = super::owner_of(world, pet_oid)?;
    world
        .objects
        .get_component::<crate::model::components::summons::PetOf>(&pet_oid)?;

    // `if (owner != null && !owner.isInDuel() && (!isInsideZone(PVP) || isInsideZone(SIEGE)))`
    // — no exp is lost to a duel or an arena death.
    let is_arena_death = pvp::in_pvp_zone(world, pet_oid)
        && pvp::active_siege_field(world, pet_oid).is_none();
    if !is_arena_death && !crate::game_loop::combat::duel::is_in_duel(world, owner) {
        pet_death_penalty(world, owner, pet_oid);
    }

    // `stopFeed()` — the food clock stops with the pet. The scheduled tick
    // checks `dead` and ends its own chain, so there is nothing to cancel.
    notify_owner(world, owner, sm_ids::YOUR_PET_HAS_BEEN_KILLED_MAKE_SURE_YOU_RESURRECT_YOUR_PET_WITHIN_20_MINUTES_OR_YOUR_PET_AND_ALL_OF_IT_S_ITEMS_WILL_DISAPPEAR_FOREVER, &[]);
    // The pet's state is captured now: the corpse can decay or be resurrected,
    // but either way the exp penalty is already what should persist.
    sync_pet_row(world, owner);
    send_pet_info(world, owner, pet_oid, PetInfoKind::Default);
    Some(owner)
}

/// Java `Pet.deathPenalty`, whose own comment admits the penalty is a guess
/// ("Need Correct Penalty") — ported as written.
///
/// `percentLost = -0.07 × level + 6.5`, applied to the size of the pet's
/// *current* level band — so the loss is a share of one level's worth of exp,
/// and it shrinks as the pet levels. It can cost the pet a level (aCis).
fn pet_death_penalty(world: &mut World, owner_oid: i32, pet_oid: i32) {
    let Some(pet) = world
        .objects
        .get_component::<crate::model::components::summons::PetOf>(&pet_oid)
        .copied()
    else {
        return;
    };
    let Some(npc_id) = npc_template_id(world, pet_oid) else {
        return;
    };
    let (this_level, next_level, lowest_exp) = {
        let Some(t) = world.data.pet_data.get(npc_id) else {
            return;
        };
        (
            t.exp_for_level(pet.level),
            t.exp_for_level(pet.level + 1),
            t.exp_for_level(t.min_level()),
        )
    };
    let band = (next_level - this_level).max(0) as f64;
    let percent_lost = (-0.07 * pet.level as f64) + 6.5;
    let lost = ((band * percent_lost) / 100.0).round() as i64;

    if let Some(p) = world
        .objects
        .get_component_mut::<crate::model::components::summons::PetOf>(&pet_oid)
    {
        // Captured *before* the penalty — `restoreExp` gives back a share of
        // the gap between this and the post-penalty total.
        p.exp_before_death = p.exp;
        p.exp = (p.exp - lost).max(lowest_exp);
    }
    settle_pet_level(world, owner_oid, pet_oid);
}

/// Java `Pet.restoreExp(restorePercent)` — hand back a share of what the death
/// penalty took. Called from the resurrection path with the skill's power.
pub(crate) fn pet_restore_exp(world: &mut World, pet_oid: i32, restore_percent: f64) {
    let Some(pet) = world
        .objects
        .get_component::<crate::model::components::summons::PetOf>(&pet_oid)
        .copied()
    else {
        return;
    };
    if pet.exp_before_death <= 0 {
        return;
    }
    let regained =
        (((pet.exp_before_death - pet.exp) as f64 * restore_percent) / 100.0).round() as i64;
    if let Some(p) = world
        .objects
        .get_component_mut::<crate::model::components::summons::PetOf>(&pet_oid)
    {
        p.exp += regained.max(0);
        // One resurrection consumes the record — a second revive restores
        // nothing, as in Java.
        p.exp_before_death = 0;
    }
    if let Some(owner_oid) = super::owner_of(world, pet_oid) {
        settle_pet_level(world, owner_oid, pet_oid);
    }
}

/// `Summon.onDecay` → `unSummon(owner)` + `Pet.deleteMe(owner)` for a pet whose
/// corpse has decayed.
///
/// **This destroys the pet permanently.** Java's `deleteMe` is:
///
/// ```java
/// _inventory.transferItemsToOwner();
/// super.deleteMe(owner);
/// destroyControlItem(owner, false); // "this should also delete the pet from the db"
/// ```
///
/// So letting a dead pet rot costs the player the collar *and* everything the
/// pet was carrying stays only because the inventory is handed back first. The
/// corpse lasts the `corpseTime` of the pet's template, 20 minutes as the death
/// message says.
pub(crate) fn pet_decay(world: &mut World, pet_oid: i32) {
    lose_pet_for_good(world, pet_oid);
}

/// The pet, its collar and its saved row are gone. What it carried goes to its
/// owner.
pub(super) fn lose_pet_for_good(world: &mut World, pet_oid: i32) {
    let Some(owner) = super::owner_of(world, pet_oid) else {
        return;
    };
    let Some(pet) = world
        .objects
        .get_component::<crate::model::components::summons::PetOf>(&pet_oid)
        .copied()
    else {
        return;
    };

    // `_inventory.transferItemsToOwner()` — the pet's bag is handed back
    // before the collar goes, so its contents are not lost with it.
    let carried: Vec<(i32, i64)> = world
        .objects
        .get_component::<crate::model::inventory::PetInventory>(&owner)
        .map(|pi| pi.0.items().iter().map(|i| (i.object_id, i.count)).collect())
        .unwrap_or_default();
    let received: Vec<_> = carried
        .into_iter()
        .filter_map(|(object_id, count)| {
            super::feeding::move_with_pet(world, owner, object_id, count, false)
        })
        .map(|(_, received)| received)
        .collect();
    if !received.is_empty() {
        inventory::send_inventory_update(world, owner, received);
    }

    // `destroyControlItem` — the collar is consumed, and with it the pet's
    // identity: the saved row is keyed by that object id.
    let collar = pet.collar_object_id;
    let removed = inventory::remove_inventory_item_change(world, owner, collar, 1);
    if let Some(change) = removed {
        inventory::send_inventory_update(world, owner, vec![change]);
    }
    world
        .objects
        .get_component_mut::<crate::model::components::summons::PlayerPets>(&owner)
        .map(|p| p.0.remove(&collar));
    let _ = world.db.send(crate::db::DbCommand::DeletePetRow {
        collar_object_id: collar,
    });

    // The owner has no pet any more.
    set_summon_link(world, owner, None, None, true);
    send_pet_item_list(world, owner);
    // `Pet.deleteMe`: "Delete the pet client side last".
    crate::game_loop::helpers::send_to_player(
        world,
        owner,
        crate::network::server_packets::pet_delete(2, pet_oid),
    );
}
