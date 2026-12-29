//! Pet experience: exp split with the owner, levelling, and collar enchant
//! sync.

use super::PetInfoKind;
use super::is_uncontrollable;
use super::notify_owner;
use super::npc_template_id;
use super::pet_of;
use super::recalculate_pet_stats;
use super::send_pet_info;
use crate::game_loop::helpers::is_dead;
use crate::game_loop::net::broadcast;
use crate::network::server_packets;
use crate::world::World;
/// A pet only gets experience if it is this close to its owner.
const PET_EXP_RANGE: f64 = 1500.0;

/// The share of a kill's exp a player keeps: less than all of it while a
/// servitor is out, as its summoning skill says. In a party it applies to the SP
/// too.
pub(crate) fn exp_share_beside_servitor(world: &World, player_oid: i32) -> f64 {
    super::servitor_of(world, player_oid)
        .and_then(|servitor| {
            world
                .objects
                .get_component::<crate::model::components::summons::OwnerExpShare>(&servitor)
        })
        .map_or(1.0, |share| share.0)
}

/// How the experience and SP of a kill are shared between the owner and the pet, as
/// `(owner_ratio, pet_exp, pet_sp)`.
///
/// What the pet gets is taken from the owner. Each species has its share, and for most the
/// owner keeps 73 %. Without a pet, or if it is dead or too far away, the ratio is 1.
pub(crate) fn split_exp_with_pet(
    world: &World,
    owner_oid: i32,
    exp: f64,
    sp: f64,
) -> (f64, f64, f64) {
    let Some(pet_oid) = pet_of(world, owner_oid) else {
        return (1.0, 0.0, 0.0);
    };
    if is_dead(world, pet_oid) {
        return (1.0, 0.0, 0.0);
    }
    if !crate::geo::distance::within_3d(world, owner_oid, pet_oid, PET_EXP_RANGE) {
        return (1.0, 0.0, 0.0);
    }
    let level = world
        .objects
        .get_component::<crate::model::components::summons::PetOf>(&pet_oid)
        .map(|p| p.level)
        .unwrap_or(1);
    let owner_taken = npc_template_id(world, pet_oid)
        .and_then(|id| world.data.pet_data.get(id))
        .and_then(|t| t.levels.get(&level))
        .map(|l| l.owner_exp_taken)
        .unwrap_or(100);
    // The owner never loses more than everything.
    let ratio = (owner_taken as f64 / 100.0).min(1.0);
    (ratio, exp * (1.0 - ratio), sp * (1.0 - ratio))
}

/// Gives the pet its share and raises its level. A starving pet gets nothing.
pub(crate) fn add_pet_exp(world: &mut World, owner_oid: i32, exp: f64, sp: f64) {
    use crate::network::server_packets::{SmParam, sm_ids};
    let Some(pet_oid) = pet_of(world, owner_oid) else {
        return;
    };
    if is_uncontrollable(world, pet_oid) {
        return;
    }
    // The Sin Eater has its own rate.
    let rate = if crate::scripts::sin_eater::is_sin_eater(world, pet_oid) {
        world.cfg.rates.sin_eater_xp_rate
    } else {
        world.cfg.rates.pet_xp_rate
    };
    let exp = exp * rate;
    let sp = sp * rate;
    let gained = exp.round() as i64;
    if gained <= 0 && sp.round() as i64 <= 0 {
        return;
    }
    if let Some(p) = world
        .objects
        .get_component_mut::<crate::model::components::summons::PetOf>(&pet_oid)
    {
        p.exp += gained.max(0);
        p.sp += (sp.round() as i64).max(0);
    }
    notify_owner(
        world,
        owner_oid,
        sm_ids::YOUR_PET_GAINED_S1_EXPERIENCE_POINTS,
        &[SmParam::Int(gained as i32)],
    );
    settle_pet_level(world, owner_oid, pet_oid);
    send_pet_info(world, owner_oid, pet_oid, PetInfoKind::Default);
}

/// The highest level of the species that `exp` is enough for.
fn level_for_pet_exp(template: &crate::data::pet_data::PetTemplate, exp: i64) -> i32 {
    template
        .levels
        .iter()
        .filter(|(_, row)| row.exp <= exp)
        .map(|(&level, _)| level)
        .max()
        .unwrap_or_else(|| template.min_level())
}

/// Give the pet the level its exp is worth, up or down, with the food bar, the
/// stats and the collar that go with it.
pub(super) fn settle_pet_level(world: &mut World, owner_oid: i32, pet_oid: i32) {
    let Some(npc_id) = npc_template_id(world, pet_oid) else {
        return;
    };
    let World { objects, data, .. } = world;
    let (Some(pet), Some(template)) = (
        objects.get_component_mut::<crate::model::components::summons::PetOf>(&pet_oid),
        data.pet_data.get(npc_id),
    ) else {
        return;
    };
    let old_level = pet.level;
    let new_level = level_for_pet_exp(template, pet.exp);
    if new_level == old_level {
        return;
    }
    pet.level = new_level;
    pet.max_fed = template.max_meal(new_level);
    pet.fed = pet.fed.min(pet.max_fed);

    recalculate_pet_stats(world, pet_oid);
    if new_level > old_level {
        let pkt = server_packets::social_action(pet_oid, SOCIAL_LEVEL_UP);
        broadcast::broadcast_including_self(world, owner_oid, &pkt);
    }
    sync_collar_enchant(world, owner_oid, pet_oid);
}

/// The enchant level of the collar shows the level of the pet, for example "Wolf Collar
/// +12".
pub(crate) fn sync_collar_enchant(world: &mut World, owner_oid: i32, pet_oid: i32) {
    let Some(pet) = world
        .objects
        .get_component::<crate::model::components::summons::PetOf>(&pet_oid)
        .copied()
    else {
        return;
    };
    if let Some(inv) = world
        .objects
        .get_component_mut::<crate::model::inventory::Inventory>(&owner_oid)
    {
        inv.set_item_enchant(pet.collar_object_id, pet.level);
    }
}

/// `SocialAction.LEVEL_UP`.
const SOCIAL_LEVEL_UP: i32 = 15;
