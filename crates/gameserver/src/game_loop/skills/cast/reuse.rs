//! The reuse (cooldown) gate: check and set, keyed by shared reuse groups.

use crate::game_loop::helpers::send_sm_and_action_failed;
use crate::game_loop::helpers::send_sm_bare_to_player;
use crate::game_loop::skills::effects::{calc_skill_mastery, reuse_time_for};
use crate::model::skill::Skill;
use crate::network::server_packets;
use crate::scheduler::ms_to_ticks;
use crate::world::World;

/// Whether the skill, or another one of its reuse group, is still reloading.
pub(crate) fn is_reloading(world: &World, object_id: i32, skill: &Skill) -> bool {
    world
        .objects
        .get_component::<crate::model::components::skills::Reuses>(&object_id)
        .and_then(|reuses| reuses.0.get(&skill.reuse_key()))
        .is_some_and(|reuse| reuse.until_tick > world.tick)
}

/// Reuse gate shared by `use_magic_on` and the `ItemSkills` item handler
/// (Java `Player.isSkillDisabled`/`getSkillRemainingReuseTime`), keyed by the
/// shared reuse group when the skill has one. `true` means the skill is off
/// cooldown; a still-cooling skill sends the h/m/s breakdown (or SM 48 for
/// short reuses) plus `ActionFailed` and returns `false`.
pub(crate) fn check_skill_reuse(
    world: &World,
    client_id: u32,
    object_id: i32,
    skill: &Skill,
) -> bool {
    use server_packets::{SmParam, sm_ids};

    if !is_reloading(world, object_id, skill) {
        return true;
    }
    let name_param = SmParam::SkillName {
        id: skill.id,
        level: skill.level,
    };
    // CT_0 `Player.useMagic` has a single reuse refusal (no remaining-time
    // breakdown): `S1_IS_NOT_AVAILABLE_AT_THIS_TIME_BEING_PREPARED_FOR_REUSE`.
    send_sm_and_action_failed(
        world,
        client_id,
        sm_ids::S1_IS_NOT_AVAILABLE_AT_THIS_TIME_BEING_PREPARED_FOR_REUSE,
        &[name_param],
    );
    false
}

/// Registers a skill's cooldown, skipped when trivially short (`> 10` ms, like
/// Java), and returns it in ms. `MagicSkillUse` carries it so the client's
/// skill bar greys out for as long as the server does.
///
/// Skill Mastery (330 for physical skills by STR, 331 for magic by INT, both
/// raised by Focus Skill Mastery 334) may clear the cooldown altogether, as on
/// official C4: for ordinary active skills only, not for buffs, toggles or the
/// skill of an item ([`set_item_skill_reuse`]).
pub(crate) fn set_skill_reuse(world: &mut World, object_id: i32, skill: &Skill) -> i32 {
    let reuse_ms = reuse_time_for(world, object_id, skill);
    if reuse_ms > SHORTEST_REUSE_MS
        && skill.is_plain_active()
        && !skill.is_static()
        && calc_skill_mastery(world, object_id, skill)
    {
        send_sm_bare_to_player(
            world,
            object_id,
            server_packets::sm_ids::A_SKILL_IS_READY_TO_BE_USED_AGAIN,
        );
        return 0;
    }
    register_reuse(world, object_id, skill, reuse_ms);
    reuse_ms
}

/// [`set_skill_reuse`] for a skill cast from an item: Skill Mastery does not
/// apply to it.
pub(crate) fn set_item_skill_reuse(world: &mut World, object_id: i32, skill: &Skill) -> i32 {
    let reuse_ms = reuse_time_for(world, object_id, skill);
    register_reuse(world, object_id, skill, reuse_ms);
    reuse_ms
}

/// A cooldown this short is not registered at all.
const SHORTEST_REUSE_MS: i32 = 10;

fn register_reuse(world: &mut World, object_id: i32, skill: &Skill, reuse_ms: i32) {
    if reuse_ms <= SHORTEST_REUSE_MS {
        return;
    }
    let until_tick = world.tick + ms_to_ticks(reuse_ms);
    // Attaches the map when it is missing, as on an NPC.
    if let Some(reuses) = crate::game_loop::helpers::reuses_mut(world, object_id) {
        reuses.0.insert(
            skill.reuse_key(),
            crate::model::SkillReuse {
                skill_level: skill.level,
                until_tick,
                total_ms: reuse_ms,
            },
        );
    }
}
