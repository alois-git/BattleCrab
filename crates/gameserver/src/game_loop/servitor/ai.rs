//! Servitor AI and owner commands: the follow tick, attack/stop orders, the
//! action-bar packet, and ordered skill use.

use super::npc_template_id;
use super::pet_of;
use super::servitor_of;
use super::sync_pet_row;
use super::unsummon_servitor;
use crate::game_loop::combat::target;
use crate::game_loop::npc::ai::force_attack_target;
use crate::game_loop::combat::{combatant, pawn_destination};
use crate::game_loop::space::position::stop_movement;
use crate::game_loop::{helpers, skills};
use crate::model::components::space::Position;
use crate::model::components::summons::ServitorOf;
use crate::world::World;
/// A servitor starts to walk when its owner is farther than this.
const FOLLOW_START_DISTANCE: f64 = 150.0;
/// The walk ends this far from the owner, plus both collision radii.
const FOLLOW_STOP_DISTANCE: f64 = 100.0;
/// A large servitor stops farther away. It then starts later as well, or it
/// would walk back and forth.
const FOLLOW_START_MARGIN: f64 = 20.0;

/// Java `SummonAI.onIntentionActive` → `setIntention(AI_INTENTION_FOLLOW,
/// owner)`: an idle servitor trails its owner.
///
/// Run from the NPC AI tick. A servitor with an attack target is left alone —
/// the ordinary NPC attack think drives it from that point, exactly as it does
/// for a mob, because "attack whoever is on the aggro list" is the same
/// behaviour once the owner's order has seeded that list.
pub(crate) fn servitor_follow_tick(world: &mut World, servitor_oid: i32) {
    let Some(link) = world
        .objects
        .get_component::<ServitorOf>(&servitor_oid)
        .copied()
    else {
        return;
    };
    if !link.following {
        return;
    }
    // Busy attacking or running from a fear? The follow waits.
    if world
        .objects
        .get_component::<crate::model::npc::NpcAi>(&servitor_oid)
        .is_some_and(|ai| ai.intention != crate::model::npc::NpcIntention::Active)
    {
        return;
    }
    let (Some(owner), Some(me)) = (
        combatant(world, link.owner_object_id),
        combatant(world, servitor_oid),
    ) else {
        return;
    };
    let distance = crate::game_loop::combat::distance_2d(&me, &owner);
    let stop_distance = FOLLOW_STOP_DISTANCE + owner.collision_radius + me.collision_radius;
    if distance <= FOLLOW_START_DISTANCE.max(stop_distance + FOLLOW_START_MARGIN) {
        return;
    }
    let Some((x, y, z, _)) = pawn_destination(&me, &owner, stop_distance) else {
        return;
    };
    crate::game_loop::ai::move_npc_to(world, servitor_oid, x, y, z);
}

/// The owner orders are **summon-scoped, not servitor-scoped.** A pet carries
/// the same [`ServitorOf`] link as a skill-summoned servitor (see its doc:
/// "owned summon is the same relationship whether it came from a skill or a
/// collar"), so `PetAttack`/`PetStop`/`PetHold` and their `Servitor*` twins are
/// the same three primitives pointed at a different id. The pair of thin
/// wrappers under each one is what picks the id; the guards that *do* differ —
/// a pet can starve, a servitor cannot — stay up in `player_actions`.
///
/// `Summon.doAttack` via the owner's target.
///
/// Java bails to `AI_INTENTION_FOLLOW` when the target is more than 3000 units
/// off, so a stray click doesn't send the summon across the map. Otherwise it
/// seeds hate and switches the AI to attack, the same primitive `GetAgro` and
/// `Confuse` use — the ported NPC AI derives its target from the aggro list
/// each think rather than caching one.
///
/// The range is measured from the **owner**, not the summon
/// (`player.calculateDistance3D(target)` in both handlers).
pub(crate) fn summon_attack(world: &mut World, summon_oid: i32, target_oid: i32) -> bool {
    let Some(owner_oid) = super::owner_of(world, summon_oid) else {
        return false;
    };
    let Some(distance) = crate::geo::distance::distance_3d(world, owner_oid, target_oid) else {
        return false;
    };
    if distance > 3000.0 {
        // Too far — Java falls back to following rather than obeying.
        if let Some(l) = world.objects.get_component_mut::<ServitorOf>(&summon_oid) {
            l.following = true;
        }
        return false;
    }
    order_attack_on(world, summon_oid, target_oid);
    true
}

/// The new order replaces the old one, or the summon would go back to its
/// former target after this fight.
fn order_attack_on(world: &mut World, summon_oid: i32, target_oid: i32) {
    if let Some(aggro) = world
        .objects
        .get_component_mut::<crate::model::npc::AggroList>(&summon_oid)
    {
        aggro.0.values_mut().for_each(|info| info.hate = 0.0);
    }
    force_attack_target(world, summon_oid, target_oid);
}

/// `Summon.cancelAction()`: drop the target, stop moving, and go back to
/// trailing the owner.
pub(crate) fn summon_stop(world: &mut World, summon_oid: i32) -> bool {
    crate::game_loop::ai::clear_aggro(world, summon_oid);
    stop_movement(world, summon_oid);
    crate::game_loop::npc::ai::set_active_intention(world, summon_oid);
    if let Some(l) = world.objects.get_component_mut::<ServitorOf>(&summon_oid) {
        l.following = true;
    }
    true
}

/// `SummonAI.notifyFollowStatusChange()` — toggle "follow me" / "hold your
/// ground". Returns the new follow state.
pub(crate) fn summon_toggle_follow(world: &mut World, summon_oid: i32) -> Option<bool> {
    let l = world.objects.get_component_mut::<ServitorOf>(&summon_oid)?;
    l.following = !l.following;
    let now = l.following;
    if !now {
        // Holding ground: stop where you are.
        stop_movement(world, summon_oid);
    }
    Some(now)
}

/// `PetMove` / `ServitorMove` — walk to where the owner's target is standing.
///
/// Java drops follow first and sets `AI_INTENTION_MOVE_TO` on the *target's
/// location*, not on the target itself: the summon walks to a spot and stops,
/// rather than chasing. Refused when the summon is the target, when it cannot
/// move, and (for a servitor) when it is betrayed — all checked by the caller.
pub(crate) fn summon_move_to_target(world: &mut World, summon_oid: i32, target_oid: i32) -> bool {
    let Some(dest) = world
        .objects
        .get_component::<Position>(&target_oid)
        .copied()
    else {
        return false;
    };
    if let Some(l) = world.objects.get_component_mut::<ServitorOf>(&summon_oid) {
        l.following = false;
    }
    crate::game_loop::ai::move_npc_to(world, summon_oid, dest.x, dest.y, dest.z);
    true
}

/// `ServitorAttack` (action 22) — the servitor half of [`summon_attack`].
pub(crate) fn servitor_attack(world: &mut World, owner_oid: i32, target_oid: i32) -> bool {
    let Some(servitor_oid) = servitor_of(world, owner_oid) else {
        return false;
    };
    summon_attack(world, servitor_oid, target_oid)
}

/// The servitor half of [`summon_stop`].
#[cfg(test)]
pub(crate) fn servitor_stop(world: &mut World, owner_oid: i32) -> bool {
    let Some(servitor_oid) = servitor_of(world, owner_oid) else {
        return false;
    };
    summon_stop(world, servitor_oid)
}

/// The servitor half of [`summon_toggle_follow`].
#[cfg(test)]
pub(crate) fn servitor_toggle_follow(world: &mut World, owner_oid: i32) -> Option<bool> {
    let servitor_oid = servitor_of(world, owner_oid)?;
    summon_toggle_follow(world, servitor_oid)
}
/// Java `Player.getSummon()` — the pet if one is out, else the servitor
/// (Interlude allows one summon at a time).
pub(crate) fn summon_of(world: &World, owner_oid: i32) -> Option<i32> {
    pet_of(world, owner_oid).or_else(|| servitor_of(world, owner_oid))
}

/// `summon.isAttackingNow() || summon.isInCombat()` — the "busy fighting"
/// refusal of both unsummon actions (CT_0 `RequestActionUse` 19 and 52).
pub(crate) fn is_attacking_or_in_combat(world: &World, summon_oid: i32) -> bool {
    let mid_swing = world
        .objects
        .get_component::<crate::model::components::combat::AttackState>(&summon_oid)
        .is_some_and(|st| st.attack_end_tick > world.tick);
    mid_swing || crate::game_loop::client::user_commands::in_combat(world, summon_oid)
}

/// CT_0 `Summon.PASSIVE_SUMMONS` — Sin Eater, Big Boom, the wyverns and the
/// siege-weapon family: the Attack button does nothing for them.
const PASSIVE_SUMMONS: [i32; 37] = [
    12564, 12621, 14702, 14703, 14704, 14705, 14706, 14707, 14708, 14709, 14710, 14711, 14712,
    14713, 14714, 14715, 14716, 14717, 14718, 14719, 14720, 14721, 14722, 14723, 14724, 14725,
    14726, 14727, 14728, 14729, 14730, 14731, 14732, 14733, 14734, 14735, 14736,
];

/// CT_0 `Summon.canAttack(target, ctrlPressed)` — the gate `RequestActionUse`
/// 16/22 runs before `doAttack`. Messages go to the owner (a summon's
/// `sendPacket` forwards to its owner).
///
/// SKIP: the Olympiad "match not started" leg, the siege-ally leg
/// (`isSiegeFriend`) and `isLockedTarget` have no state on the summon side
/// here.
pub(crate) fn summon_can_attack(
    world: &mut World,
    client_id: u32,
    owner_oid: i32,
    summon_oid: i32,
    target_oid: Option<i32>,
    ctrl_pressed: bool,
) -> bool {
    use crate::network::server_packets::sm_ids;
    let Some(target_oid) = target_oid else {
        return false;
    };
    if target_oid == summon_oid || target_oid == owner_oid {
        return false;
    }
    if npc_template_id(world, summon_oid).is_some_and(|id| PASSIVE_SUMMONS.contains(&id)) {
        helpers::send_action_failed(world, client_id);
        return false;
    }
    if crate::game_loop::abnormal::flags_of(world, summon_oid)
        & crate::model::skill::effect_flag::BETRAYED
        != 0
    {
        helpers::send_sm_and_action_failed(
            world,
            client_id,
            sm_ids::YOUR_PET_SERVITOR_IS_UNRESPONSIVE_AND_WILL_NOT_OBEY_ANY_ORDERS,
            &[],
        );
        return false;
    }
    if pet_too_high_level(world, owner_oid, summon_oid) {
        helpers::send_sm_and_action_failed(
            world,
            client_id,
            sm_ids::YOUR_PET_IS_TOO_HIGH_LEVEL_TO_CONTROL,
            &[],
        );
        return false;
    }
    if crate::game_loop::space::zones::peace_zone_forbids_attack(world, summon_oid, target_oid) {
        helpers::send_sm_bare_to_client(
            world,
            client_id,
            sm_ids::YOU_MAY_NOT_ATTACK_THIS_TARGET_IN_A_PEACEFUL_ZONE,
        );
        return false;
    }
    if !ctrl_pressed && !target::is_auto_attackable(world, owner_oid, target_oid) {
        // `setFollowStatus(false)` + `setIntentionFollow(target)`.
        summon_move_to_target(world, summon_oid, target_oid);
        helpers::send_sm_bare_to_client(world, client_id, sm_ids::INVALID_TARGET);
        return false;
    }
    let too_far = crate::geo::distance::distance_3d(world, owner_oid, target_oid)
        .is_none_or(|d| d > 3000.0);
    if too_far {
        set_following(world, summon_oid, true);
        helpers::send_sm_bare_to_client(world, client_id, sm_ids::YOUR_TARGET_IS_OUT_OF_RANGE);
        return false;
    }
    if !crate::game_loop::space::sight::can_see(world, summon_oid, target_oid) {
        set_following(world, summon_oid, true);
        helpers::send_sm_bare_to_client(world, client_id, sm_ids::CANNOT_SEE_TARGET);
        return false;
    }
    true
}

/// CT_0 `canControl`: a pet more than 20 levels above its owner stops taking
/// orders. Servitors are exempt.
pub(crate) fn pet_too_high_level(world: &World, owner_oid: i32, summon_oid: i32) -> bool {
    let Some(pet) = world
        .objects
        .get_component::<crate::model::components::summons::PetOf>(&summon_oid)
    else {
        return false;
    };
    let owner_level = world
        .objects
        .get_component::<crate::model::Player>(&owner_oid)
        .map_or(0, |p| p.level);
    pet.level - owner_level > 20
}

fn set_following(world: &mut World, summon_oid: i32, following: bool) {
    if let Some(l) = world.objects.get_component_mut::<ServitorOf>(&summon_oid) {
        l.following = following;
    }
}

/// CT_0 `Summon.doAttack(target)`: a siege weapon only attacks doors and HQ
/// flags (`canSiegeWeaponTarget`), anything else attacks the target.
pub(crate) fn summon_do_attack(world: &mut World, client_id: u32, summon_oid: i32, target_oid: i32) {
    use crate::network::server_packets::sm_ids;
    if super::is_siege_weapon(world, summon_oid) && !is_door_or_siege_flag(world, target_oid) {
        helpers::send_sm_bare_to_client(world, client_id, sm_ids::INVALID_TARGET);
        return;
    }
    order_attack_on(world, summon_oid, target_oid);
}

/// `target.isDoor() || (target instanceof SiegeFlag)`, for the flags of castle
/// and clan hall sieges.
pub(crate) fn is_door_or_siege_flag(world: &World, target_oid: i32) -> bool {
    world
        .objects
        .has_component::<crate::model::door::Door>(&target_oid)
        || crate::game_loop::siege::attackable_siege_flag(world, target_oid)
}

/// `summon.unSummon(player)` for either kind. A pet is stored first, so the
/// session's hp/exp/fed deltas survive (`Pet.unSummon`).
pub(crate) fn unsummon_summon(world: &mut World, owner_oid: i32, summon_oid: i32) {
    if world
        .objects
        .has_component::<crate::model::components::summons::PetOf>(&summon_oid)
    {
        sync_pet_row(world, owner_oid);
    }
    unsummon_servitor(world, owner_oid);
}

/// The fed bar as a percentage (`getCurrentFed() / getPetMaxFeed() * 100`).
pub(crate) fn pet_fed_percent(world: &World, pet_oid: i32) -> Option<f32> {
    let pet = world
        .objects
        .get_component::<crate::model::components::summons::PetOf>(&pet_oid)?;
    Some(if pet.max_fed > 0 {
        pet.fed as f32 / pet.max_fed as f32 * 100.0
    } else {
        100.0
    })
}

/// The skill level a summon casts `skill_id` at, for CT_0
/// `useSkill(player, skillId, …)`: a pet resolves through `PetData`
/// (`getAvailableLevel(skillId, petLevel)`), a servitor through
/// `PetSkillData`. 0 = not this summon's skill.
pub(crate) fn summon_skill_level(world: &World, summon_oid: i32, skill_id: i32) -> i32 {
    let Some(npc_id) = npc_template_id(world, summon_oid) else {
        return 0;
    };
    let max_skill_level = world.data.skill_data.max_level(skill_id);
    if let Some(pet) = world
        .objects
        .get_component::<crate::model::components::summons::PetOf>(&summon_oid)
    {
        return world
            .data
            .pet_data
            .get(npc_id)
            .map_or(0, |t| t.available_level(skill_id, pet.level, max_skill_level));
    }
    let level = crate::game_loop::helpers::level_of(world, summon_oid).unwrap_or(0);
    world
        .data
        .pet_skill_data
        .available_level(npc_id, level, skill_id, max_skill_level)
}

/// The skill a summon's template binds to an AI parameter name
/// (`summon.getTemplate().getParameters().getSkillHolder(name)`).
pub(crate) fn summon_param_skill(world: &World, summon_oid: i32, name: &str) -> Option<(i32, i32)> {
    let npc_id = npc_template_id(world, summon_oid)?;
    world
        .data
        .npc_data
        .get(npc_id)?
        .ai_skill_params
        .get(name)
        .copied()
}

/// `summon.setTarget(target); summon.useMagic(skill, …)` — the owner orders
/// the summon to cast. Target resolution follows `Summon.useMagic`: a
/// self-targeted skill lands on the summon, `OWNER_PET` on the owner, anything
/// else on `target` (no target → "invalid target").
///
/// The cast goes through `npc_cast::cast_ordered_by_owner`, the same checks
/// the AI's own casts run (MP, mute, reuse, skill conditions).
pub(crate) fn summon_use_skill(
    world: &mut World,
    owner_oid: i32,
    summon_oid: i32,
    skill_id: i32,
    level: i32,
    target_oid: Option<i32>,
    is_ctrl_pressed: bool,
) {
    use crate::model::skill::target::TargetType;
    use crate::network::server_packets::sm_ids;
    let Some(skill) = skills::skill_by_id(world, skill_id, level) else {
        return;
    };
    let target_oid = match skill.target_type {
        TargetType::Self_ | TargetType::None_ => summon_oid,
        TargetType::OwnerPet => owner_oid,
        _ => match target_oid {
            Some(t) => t,
            None => {
                helpers::send_sm_bare_to_player(world, owner_oid, sm_ids::INVALID_TARGET);
                return;
            }
        },
    };
    if (skill.is_debuff || skill.is_bad())
        && crate::game_loop::space::zones::peace_zone_forbids_attack(world, summon_oid, target_oid)
    {
        helpers::send_sm_bare_to_player(
            world,
            owner_oid,
            sm_ids::YOU_MAY_NOT_ATTACK_THIS_TARGET_IN_A_PEACEFUL_ZONE,
        );
        return;
    }
    crate::game_loop::npc::cast::cast_ordered_by_owner(
        world,
        summon_oid,
        target_oid,
        &skill,
        is_ctrl_pressed,
    );
}
