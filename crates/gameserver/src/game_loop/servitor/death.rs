//! Pet death: the death penalty, exp restore, and corpse decay.

use super::PetInfoKind;
use super::exp::settle_pet_level;
use super::notify_owner;
use super::npc_template_id;
use super::send_pet_info;
use super::send_pet_item_list;
use super::set_summon_link;
use super::sync_pet_row;
use crate::game_loop::character::inventory;
use crate::game_loop::combat::pvp;
use crate::world::World;
/// What happens when a pet dies. Returns the owner.
pub(crate) fn pet_do_die(world: &mut World, pet_oid: i32) -> Option<i32> {
    use crate::network::server_packets::sm_ids;
    let owner = super::owner_of(world, pet_oid)?;
    world
        .objects
        .get_component::<crate::model::components::summons::PetOf>(&pet_oid)?;

    // A pet loses no experience in a duel or an arena.
    let is_arena_death =
        pvp::in_pvp_zone(world, pet_oid) && pvp::active_siege_field(world, pet_oid).is_none();
    if !is_arena_death && !crate::game_loop::combat::duel::is_in_duel(world, owner) {
        pet_death_penalty(world, owner, pet_oid);
    }

    notify_owner(world, owner, sm_ids::YOUR_PET_HAS_BEEN_KILLED_MAKE_SURE_YOU_RESURRECT_YOUR_PET_WITHIN_20_MINUTES_OR_YOUR_PET_AND_ALL_OF_IT_S_ITEMS_WILL_DISAPPEAR_FOREVER, &[]);
    // The pet's state is captured now: the corpse can decay or be resurrected,
    // but either way the exp penalty is already what should persist.
    sync_pet_row(world, owner);
    send_pet_info(world, owner, pet_oid, PetInfoKind::Default);
    Some(owner)
}

/// A dead pet loses experience: `6.5 - 0.07 × level` percent of what its current level
/// takes. It can lose a level, as in aCis.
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
        // A resurrection gives back a part of what is lost here.
        p.exp_before_death = p.exp;
        p.exp = (p.exp - lost).max(lowest_exp);
    }
    settle_pet_level(world, owner_oid, pet_oid);
}

/// Gives back a part of the experience that the pet lost at its death. Called when it is
/// resurrected.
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
        // This only works once per death.
        p.exp_before_death = 0;
    }
    if let Some(owner_oid) = super::owner_of(world, pet_oid) {
        settle_pet_level(world, owner_oid, pet_oid);
    }
}

/// The corpse of a pet is gone after 20 minutes. The pet is then lost forever, together
/// with its collar. The owner gets the items it carried.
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

    // The owner gets back what the pet carried.
    let carried: Vec<(i32, i64)> = world
        .objects
        .get_component::<crate::model::inventory::PetInventory>(&owner)
        .map(|pi| {
            pi.0.items()
                .iter()
                .map(|i| (i.object_id, i.count))
                .collect()
        })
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

    // The pet is lost with its collar.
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
    crate::game_loop::helpers::send_to_player(
        world,
        owner,
        crate::network::server_packets::pet_delete(2, pet_oid),
    );
}
