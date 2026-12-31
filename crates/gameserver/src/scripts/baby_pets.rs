//! Baby Buffalos, Kookaburras and Cougars heal their owner without being asked.
//!
//! Every second (aCis) the pet has a 25 % chance to cast Heal Trick if the owner is below 80 %
//! HP, and a 75 % chance to cast Greater Heal Trick if the owner is below 15 %. The skill
//! levels follow the pet's level. The timer belongs to the pet and ends when the pet is
//! gone.

use crate::model::components::stats::Vitals;
use crate::model::components::summons::PetOf;
use crate::scheduler::ScheduledTask;
use crate::world::World;

pub(crate) const BABY_PETS: &[i32] = &[12780, 12781, 12782];

/// `HEAL_1` / `HEAL_2`.
const HEAL_TRICK: i32 = 4717;
const GREATER_HEAL_TRICK: i32 = 4718;

const HEAL_PERIOD_SECS: u64 = 1;

/// The skill level for a pet of this level, from 1 to 12.
fn heal_level(pet_level: i32) -> i32 {
    let lvl = if pet_level < 70 {
        pet_level / 10
    } else {
        7 + ((pet_level - 70) / 5)
    };
    lvl.clamp(1, 12)
}

#[cfg(test)]
pub(crate) fn heal_level_for_test(pet_level: i32) -> i32 {
    heal_level(pet_level)
}

/// Whether this NPC is one of the three baby pets.
pub(crate) fn is_baby_pet(npc_id: i32) -> bool {
    BABY_PETS.contains(&npc_id)
}

/// Starts the repeating heal if the new summon is a baby pet.
pub(crate) fn on_summon_spawn(world: &mut World, pet_oid: i32) {
    let is_baby = crate::game_loop::npc::npc_id_of(world, pet_oid).is_some_and(is_baby_pet);
    if !is_baby {
        return;
    }
    schedule(world, pet_oid);
}

fn schedule(world: &mut World, pet_oid: i32) {
    world.scheduler.schedule(
        world.tick + HEAL_PERIOD_SECS * crate::game_loop::time::TICKS_PER_SECOND,
        ScheduledTask::BabyPetHealTick { pet_oid },
    );
}

pub(crate) fn handle_heal_tick(world: &mut World, pet_oid: i32) {
    let Some(link) = world.objects.get_component::<PetOf>(&pet_oid).copied() else {
        return; // pet gone — the chain ends here
    };
    let Some(owner_oid) = crate::game_loop::servitor::owner_of(world, pet_oid) else {
        return;
    };
    if crate::game_loop::servitor::pet_of(world, owner_oid) != Some(pet_oid) {
        return; // no longer this owner's pet
    }

    let level = heal_level(link.level);
    // Two separate rolls every time, so both heals can be cast.
    if world.roll(100) <= 25 {
        cast_heal(world, pet_oid, owner_oid, HEAL_TRICK, level, 80.0);
    }
    if world.roll(100) <= 75 {
        cast_heal(world, pet_oid, owner_oid, GREATER_HEAL_TRICK, level, 15.0);
    }

    schedule(world, pet_oid);
}

/// Casts the skill if the owner's HP is below `max_hp_per` percent.
fn cast_heal(
    world: &mut World,
    pet_oid: i32,
    owner_oid: i32,
    skill_id: i32,
    level: i32,
    max_hp_percent: f64,
) {
    // A new cast would replace the running one, so neither would ever end.
    let is_casting = world
        .objects
        .has_component::<crate::model::components::combat::Casting>(&pet_oid);
    if is_casting || crate::game_loop::helpers::is_dead(world, owner_oid) {
        return;
    }
    let Some(vitals) = world.objects.get_component::<Vitals>(&owner_oid) else {
        return;
    };
    if vitals.max_hp <= 0 {
        return;
    }
    let percent = (vitals.cur_hp / f64::from(vitals.max_hp)) * 100.0;
    if percent >= max_hp_percent {
        return;
    }
    // A starving pet does not heal.
    if crate::game_loop::servitor::is_hungry(world, pet_oid) {
        return;
    }
    let Some(skill) = crate::game_loop::skills::skill_by_id(world, skill_id, level) else {
        return;
    };
    // Cast like a skill that the owner ordered, so MP, reuse delay and mute apply.
    if !crate::game_loop::npc::cast::cast_checked(world, pet_oid, owner_oid, &skill) {
        return;
    }
    crate::game_loop::helpers::send_sm_to_player(
        world,
        owner_oid,
        crate::network::server_packets::sm_ids::YOUR_PET_USES_S1,
        &[crate::network::server_packets::SmParam::SkillName {
            id: skill_id,
            level,
        }],
    );
}
