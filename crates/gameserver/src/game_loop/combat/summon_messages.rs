//! What a player is told about the hits of their pet or servitor.

use super::attacker_display_name;
use crate::game_loop::{helpers, servitor};
use crate::model::components::summons::PetOf;
use crate::network::server_packets::{SmParam, sm_ids};
use crate::world::World;

fn is_pet(world: &World, summon_oid: i32) -> bool {
    world.objects.has_component::<PetOf>(&summon_oid)
}

/// The summon hit `target`. An owner who is hit by the own summon only gets the message of
/// a victim.
pub(crate) fn tell_owner_of_hit_given(
    world: &World,
    summon_oid: i32,
    target_oid: i32,
    damage: i32,
    is_critical: bool,
) {
    let Some(owner) = servitor::owner_of(world, summon_oid).filter(|&o| o != target_oid) else {
        return;
    };
    let (critical_hit, hit) = if is_pet(world, summon_oid) {
        (
            sm_ids::PET_S_CRITICAL_HIT,
            sm_ids::YOUR_PET_HIT_FOR_S1_DAMAGE,
        )
    } else {
        (
            sm_ids::SUMMONED_MONSTER_S_CRITICAL_HIT,
            sm_ids::THE_SUMMONED_MONSTER_GAVE_DAMAGE_OF_S1,
        )
    };
    if is_critical {
        helpers::send_sm_to_player(world, owner, critical_hit, &[]);
    }
    helpers::send_sm_to_player(world, owner, hit, &[SmParam::Int(damage)]);
}

/// The summon was hit by `attacker`.
pub(crate) fn tell_owner_of_hit_taken(
    world: &World,
    summon_oid: i32,
    attacker_oid: i32,
    damage: i32,
) {
    let Some(owner) = servitor::owner_of(world, summon_oid) else {
        return;
    };
    let message = if is_pet(world, summon_oid) {
        sm_ids::YOUR_PET_RECEIVED_S2_DAMAGE_CAUSED_BY_S1
    } else {
        sm_ids::THE_SUMMONED_MONSTER_RECEIVED_DAMAGE_OF_S2_CAUSED_BY_S1
    };
    let attacker = attacker_display_name(world, attacker_oid);
    helpers::send_sm_to_player(world, owner, message, &[attacker, SmParam::Int(damage)]);
}
