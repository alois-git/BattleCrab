//! Finds and checks the target of a skill, and measures its range.

use crate::data::zone_data::ZoneKind;
use crate::game_loop::combat::target::is_auto_attackable;
use crate::game_loop::helpers;
use crate::game_loop::npc::is_chest;
use crate::game_loop::npc::npc_template;
use crate::game_loop::space::position::maybe_position;
use crate::game_loop::space::sight::can_see;
use crate::game_loop::space::zones::has_zone_flag;
use crate::model::Player;
use crate::model::components::space::Collision;
use crate::model::components::space::GroundSkillTarget;
use crate::model::components::space::Position;
use crate::model::components::stats::Vitals;
use crate::model::components::summons::PetOf;
use crate::model::door::Door;
use crate::model::npc::Npc;
use crate::model::skill::Skill;
use crate::model::skill::condition::SkillCondition;
use crate::model::skill::target::TargetType;
use crate::network::server_packets;
use crate::scheduler::ms_to_ticks;
use crate::world::World;

/// Finds the main target of a player's skill, or returns the id of the system message that
/// says why there is none.
pub(crate) fn resolve_cast_target(
    world: &World,
    caster: &Player,
    caster_pos: &Position,
    caster_target: Option<i32>,
    skill: &Skill,
    ctrl: bool,
    shift: bool,
) -> Result<i32, i16> {
    use server_packets::sm_ids;

    let caster_oid = caster.object_id;
    // A target that may not be attacked freely, such as a player who is not flagged, needs
    // Ctrl. During a siege the free ones include castle doors, towers, headquarters flags
    // and guards.
    let may_attack = |t: i32| ctrl || is_auto_attackable(world, caster_oid, t);

    let resolved = match skill.target_type {
        // The caster. Unlike `Self_` this has no peace zone check.
        TargetType::None_ => return Ok(caster_oid),
        // The caster stands in for the target. The point itself is read again when the
        // affected creatures are searched.
        TargetType::Ground => {
            check_ground_point(world, caster_oid, caster_pos, skill, shift)?;
            return Ok(caster_oid);
        }
        // A harmful skill around the caster cannot be used in a peace zone.
        TargetType::Self_ => {
            if skill.is_bad() && has_zone_flag(world, caster_oid, ZoneKind::Peace) {
                return Err(sm_ids::YOU_MAY_NOT_ATTACK_THIS_TARGET_IN_A_PEACEFUL_ZONE);
            }
            return Ok(caster_oid);
        }
        // The selected target, friend or enemy. The caster is always a valid target.
        TargetType::Target => {
            let t = caster_target.ok_or(sm_ids::INVALID_TARGET)?;
            if t == caster_oid {
                return Ok(t);
            }
            if !ctrl && !skill.is_bad() && is_hostile(world, caster_oid, t) {
                return Err(sm_ids::INVALID_TARGET);
            }
            t
        }
        TargetType::Enemy | TargetType::EnemyOnly => caster_target
            .filter(|&t| t != caster_oid && may_attack(t))
            .ok_or(sm_ids::INVALID_TARGET)?,
        // Another player.
        TargetType::WyvernTarget => caster_target
            .filter(|&t| {
                t != caster_oid && world.objects.has_component::<Player>(&t) && may_attack(t)
            })
            .ok_or(sm_ids::INVALID_TARGET)?,
        // The corpse of an NPC. Only Sweeper also needs it to be spoiled by the caster.
        // Skills like Corpse Life Drain work on any corpse.
        TargetType::NpcBody => {
            let t = caster_target.ok_or(sm_ids::INVALID_TARGET)?;
            let npc = world
                .objects
                .get_component::<Npc>(&t)
                .filter(|_| has_died(world, t))
                .ok_or(sm_ids::INVALID_TARGET)?;
            let is_sweep = skill
                .conditions
                .iter()
                .any(|c| matches!(c, SkillCondition::Sweeper));
            if is_sweep {
                check_sweepable(world, caster_oid, npc)?;
            }
            t
        }
        // A dead player or a dead pet, for resurrection.
        TargetType::PcBody => caster_target
            .filter(|&t| {
                let is_revivable = world.objects.has_component::<Player>(&t)
                    || world.objects.has_component::<PetOf>(&t);
                is_revivable && has_died(world, t)
            })
            .ok_or(sm_ids::INVALID_TARGET)?,
        // The caster's own servitor, whatever is selected.
        TargetType::Summon => crate::game_loop::servitor::servitor_of(world, caster_oid)
            .ok_or(sm_ids::INVALID_TARGET)?,
        // Anyone but the caster, with its own message.
        TargetType::Others => {
            let t = caster_target.ok_or(sm_ids::THAT_IS_THE_INCORRECT_TARGET)?;
            if t == caster_oid {
                return Err(sm_ids::YOU_CANNOT_USE_THIS_ON_YOURSELF);
            }
            t
        }
        // A door or a chest, for Unlock.
        TargetType::DoorTreasure => caster_target
            .filter(|&t| world.objects.has_component::<Door>(&t) || is_chest(world, t))
            .ok_or(sm_ids::THAT_IS_THE_INCORRECT_TARGET)?,
        // For a player this is the caster. Pets use this type to target their owner, and
        // are handled in `npc::cast`.
        TargetType::OwnerPet => caster_oid,
        // Siege targets. They need no line of sight.
        TargetType::HolyThing | TargetType::Artillery => {
            return caster_target
                .filter(|&t| selection_fits(world, caster_oid, t, skill.target_type))
                .ok_or(sm_ids::THAT_IS_THE_INCORRECT_TARGET);
        }
        // `use_magic_on` has already refused these. This is for the repeated check while
        // the player walks into range.
        TargetType::Item | TargetType::Other => {
            return Err(sm_ids::INVALID_TARGET);
        }
    };
    let (.., target_dead) = target_state(world, resolved).ok_or(sm_ids::INVALID_TARGET)?;
    // Most skills need a living target. Skills for corpses do not.
    if target_dead && !skill.target_type.is_corpse() {
        return Err(sm_ids::INVALID_TARGET);
    }
    finalize_target(world, caster_oid, resolved, skill)
}

/// Whether the player may cast the skill at the point they chose on the ground.
fn check_ground_point(
    world: &World,
    caster_oid: i32,
    caster_pos: &Position,
    skill: &Skill,
    shift: bool,
) -> Result<(), i16> {
    use server_packets::sm_ids;

    let Some(point) = world
        .objects
        .get_component::<GroundSkillTarget>(&caster_oid)
        .copied()
    else {
        // `use_magic_on` has already refused a cast without a position. This is for
        // the repeated check while the player walks into range.
        return Err(sm_ids::INVALID_TARGET);
    };
    // With shift the player does not walk to a point that is out of range.
    if shift {
        let caster_radius = world
            .objects
            .get_component::<Collision>(&caster_oid)
            .map_or(0.0, |c| c.radius);
        let reach = skill.cast_range as f64 + caster_radius;
        let (dx, dy) = (
            (point.x - caster_pos.x) as f64,
            (point.y - caster_pos.y) as f64,
        );
        if dx * dx + dy * dy > reach * reach {
            return Err(sm_ids::THE_DISTANCE_IS_TOO_FAR_AND_SO_THE_CASTING_HAS_BEEN_STOPPED);
        }
    }
    if !world.geo.can_see_target(
        caster_pos.x,
        caster_pos.y,
        caster_pos.z,
        point.x,
        point.y,
        point.z,
    ) {
        return Err(sm_ids::CANNOT_SEE_TARGET);
    }
    if skill.is_bad() && area_touches_peace_zone(world, &point, skill.effect_range) {
        return Err(sm_ids::YOU_MAY_NOT_ATTACK_THIS_TARGET_IN_A_PEACEFUL_ZONE);
    }
    Ok(())
}

/// Tests five points: the middle, and `range` to each of the four sides.
fn area_touches_peace_zone(world: &World, middle: &GroundSkillTarget, range: i32) -> bool {
    [(0, 0), (0, range), (0, -range), (range, 0), (-range, 0)]
        .iter()
        .any(|&(dx, dy)| {
            world
                .data
                .zone_data
                .zones_at(middle.x + dx, middle.y + dy, middle.z)
                .any(|z| z.kind == ZoneKind::Peace)
        })
}

/// Whether a good skill on this target needs Ctrl, as on official C4: a monster, or a
/// player who may be attacked freely (flagged or red), or that player's pet or servitor.
///
/// Harmful skills need no Ctrl here, because many attack skills have the target type
/// `Target` too.
fn is_hostile(world: &World, caster_oid: i32, target_oid: i32) -> bool {
    npc_template(world, target_oid).is_some_and(|t| t.is_auto_attackable())
        || (helpers::is_playable(world, target_oid)
            && is_auto_attackable(world, caster_oid, target_oid))
}

fn has_died(world: &World, object_id: i32) -> bool {
    world
        .objects
        .get_component::<Vitals>(&object_id)
        .is_some_and(|v| v.dead)
}

/// Whether the caster may sweep this corpse. It is checked before the cast, so a failed
/// sweep costs no MP and leaves the corpse.
fn check_sweepable(world: &World, caster_oid: i32, corpse: &Npc) -> Result<(), i16> {
    use server_packets::sm_ids;

    let spoiler = corpse.spoiler_object_id;
    if spoiler == 0 {
        return Err(sm_ids::SWEEPER_FAILED_TARGET_NOT_SPOILED);
    }
    if spoiler != caster_oid && !crate::game_loop::party::same_party(world, caster_oid, spoiler) {
        return Err(sm_ids::THERE_ARE_NO_PRIORITY_RIGHTS_ON_A_SWEEPER);
    }
    // A corpse that is about to disappear can no longer be swept. A `decay_at_tick` of 0
    // means that the corpse is not going to disappear.
    let min_ticks = ms_to_ticks(world.cfg.npc.corpse_consume_skill_allowed_time_before_decay);
    let is_too_old =
        corpse.decay_at_tick != 0 && corpse.decay_at_tick.saturating_sub(world.tick) < min_ticks;
    if is_too_old {
        return Err(sm_ids::THE_CORPSE_IS_TOO_OLD_THE_SKILL_CANNOT_BE_USED);
    }
    Ok(())
}

/// Whether the NPC is the Holy Artifact of a castle.
pub(crate) fn is_artefact(world: &World, oid: i32) -> bool {
    npc_template(world, oid).is_some_and(|t| t.type_name == "Artefact")
}

/// Whether the selected object is the one kind that this target type accepts, such as an
/// artifact.
pub(crate) fn selection_fits(
    world: &World,
    caster_oid: i32,
    selected: i32,
    target_type: TargetType,
) -> bool {
    match target_type {
        TargetType::HolyThing => is_artefact(world, selected),
        // A door that the caster can attack because its siege is running and the caster
        // does not defend it.
        TargetType::Artillery => {
            let Some(door) = world.objects.get_component::<Door>(&selected) else {
                return false;
            };
            let shows_hp = world
                .data
                .door_data
                .get(door.door_id)
                .is_some_and(|t| t.show_hp);
            let Some(castle_id) =
                crate::game_loop::combat::pvp::active_siege_castle(world, selected)
            else {
                return false;
            };
            let owner = crate::game_loop::combat::pvp::acting_player(world, caster_oid);
            world.objects.has_component::<Player>(&owner)
                && door.current_hp > 0
                && shows_hp
                && !crate::game_loop::siege::is_siege_defender(world, castle_id, owner)
        }
        _ => false,
    }
}

/// Whether [`finalize_target`] checks the sight for this kind of target.
pub(super) fn needs_sight(target_type: TargetType) -> bool {
    !matches!(
        target_type,
        TargetType::Self_
            | TargetType::None_
            | TargetType::Ground
            | TargetType::HolyThing
            | TargetType::Artillery
    )
}

/// The last checks of a target, for players and NPCs:
///
/// - a target in range must be in sight. The caster walks to one out of range first,
///   perhaps round the corner that hides it;
/// - a harmful skill cannot be used across a peace zone.
///
/// The error is the system message for a player.
pub(crate) fn finalize_target(
    world: &World,
    caster_oid: i32,
    resolved: i32,
    skill: &Skill,
) -> Result<i32, i16> {
    use server_packets::sm_ids;
    let Some(from) = maybe_position(world, caster_oid) else {
        return Err(sm_ids::CANNOT_SEE_TARGET);
    };
    let caster_walks_first = skill.cast_range > 0
        && !in_cast_range(world, caster_oid, &from, resolved, skill.cast_range, false);
    if !caster_walks_first && !sees_target(world, caster_oid, resolved) {
        return Err(sm_ids::CANNOT_SEE_TARGET);
    }
    // A harmful skill is refused across a peace zone, whatever its target type. The
    // `allowPeaceAttack` right lifts this, except for the `Enemy` types.
    let peace_zone_refuses = match skill.target_type {
        TargetType::Enemy | TargetType::EnemyOnly => {
            crate::game_loop::space::zones::is_inside_peace_zone(world, caster_oid, resolved)
        }
        TargetType::Target => {
            skill.is_bad()
                && resolved != caster_oid
                && crate::game_loop::space::zones::peace_zone_forbids_attack(
                    world, caster_oid, resolved,
                )
        }
        _ => false,
    };
    if peace_zone_refuses {
        return Err(sm_ids::YOU_MAY_NOT_ATTACK_THIS_TARGET_IN_A_PEACEFUL_ZONE);
    }
    Ok(resolved)
}

/// Whether nothing stands between the caster and the target. A door is always in sight,
/// because a closed gate hides its own middle.
pub(super) fn sees_target(world: &World, caster_oid: i32, target_oid: i32) -> bool {
    world.objects.has_component::<Door>(&target_oid) || can_see(world, caster_oid, target_oid)
}

/// Where a target stands and whether it is dead: `(x, y, z, is_dead)`.
pub(crate) fn target_state(world: &World, object_id: i32) -> Option<(i32, i32, i32, bool)> {
    if world.objects.get_component::<Player>(&object_id).is_some() {
        let pos = world.objects.get_component::<Position>(&object_id)?;
        let vitals = world.objects.get_component::<Vitals>(&object_id)?;
        return Some((pos.x, pos.y, pos.z, vitals.dead));
    }
    // The HP of a door are stored in its `Door` component. A broken gate counts as dead.
    if let Some(door) = world.objects.get_component::<Door>(&object_id) {
        let pos = world.objects.get_component::<Position>(&object_id)?;
        return Some((pos.x, pos.y, pos.z, door.current_hp <= 0));
    }
    world.objects.get_component::<Npc>(&object_id)?;
    let pos = world.objects.get_component::<Position>(&object_id)?;
    let vitals = world.objects.get_component::<Vitals>(&object_id)?;
    Some((pos.x, pos.y, pos.z, vitals.dead))
}

/// Whether the target is in range, including the collision radii of both.
pub(crate) fn in_cast_range(
    world: &World,
    caster_oid: i32,
    caster_pos: &Position,
    target_oid: i32,
    range: i32,
    include_z: bool,
) -> bool {
    let Some((tx, ty, tz, _)) = target_state(world, target_oid) else {
        return false;
    };
    // A door has no `Collision`, so it gets the same radius as for normal attacks. Without
    // it the caster would have to walk almost into the gate.
    let target_radius = world
        .objects
        .get_component::<Collision>(&target_oid)
        .map(|c| c.radius)
        .unwrap_or_else(|| {
            if world.objects.has_component::<Door>(&target_oid) {
                crate::game_loop::combat::DOOR_COLLISION_RADIUS
            } else {
                0.0
            }
        });
    let caster_radius = world
        .objects
        .get_component::<Collision>(&caster_oid)
        .map(|c| c.radius)
        .unwrap_or(0.0);
    let (dx, dy, dz) = (
        (tx - caster_pos.x) as f64,
        (ty - caster_pos.y) as f64,
        (tz - caster_pos.z) as f64,
    );
    let d2 = dx * dx + dy * dy + if include_z { dz * dz } else { 0.0 };
    let reach = range as f64 + caster_radius + target_radius;
    d2 <= reach * reach
}
