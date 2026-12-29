//! Finds and checks the target of a skill, and measures its range.

use crate::game_loop::npc::is_chest;
use crate::game_loop::npc::npc_template;
use crate::game_loop::space::position::maybe_position;
use crate::model::Player;
use crate::model::components::space::Collision;
use crate::model::components::space::Position;
use crate::model::components::stats::Vitals;
use crate::model::skill::Skill;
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

    let resolved = match skill.target_type {
        // The caster. Unlike `Self_` this has no peace zone check.
        TargetType::None_ => return Ok(caster.object_id),
        // The caster stands in for the target. The point itself is read again when the
        // affected creatures are searched.
        TargetType::Ground => {
            let Some(gp) = world
                .objects
                .get_component::<crate::model::components::space::GroundSkillTarget>(
                    &caster.object_id,
                )
                .copied()
            else {
                // `use_magic_on` has already refused a cast without a position. This is for
                // the repeated check while the player walks into range.
                return Err(sm_ids::INVALID_TARGET);
            };
            // With shift the player does not walk to a point that is out of range.
            if shift {
                let reach = skill.cast_range as f64
                    + world
                        .objects
                        .get_component::<Collision>(&caster.object_id)
                        .map(|c| c.radius)
                        .unwrap_or(0.0);
                let (dx, dy) = ((gp.x - caster_pos.x) as f64, (gp.y - caster_pos.y) as f64);
                if dx * dx + dy * dy > reach * reach {
                    return Err(
                        sm_ids::THE_DISTANCE_IS_TOO_FAR_AND_SO_THE_CASTING_HAS_BEEN_STOPPED,
                    );
                }
            }
            if !world
                .geo
                .can_see_target(caster_pos.x, caster_pos.y, caster_pos.z, gp.x, gp.y, gp.z)
            {
                return Err(sm_ids::CANNOT_SEE_TARGET);
            }
            // A harmful skill is refused if its area touches a peace zone. Five points are
            // tested: the middle, and `effect_range` to each of the four sides.
            if skill.is_bad() {
                let r = skill.effect_range;
                let clips_peace =
                    [(0, 0), (0, r), (0, -r), (r, 0), (-r, 0)]
                        .iter()
                        .any(|&(ox, oy)| {
                            world
                                .data
                                .zone_data
                                .zones_at(gp.x + ox, gp.y + oy, gp.z)
                                .any(|z| z.kind == crate::data::zone_data::ZoneKind::Peace)
                        });
                if clips_peace {
                    return Err(sm_ids::YOU_MAY_NOT_ATTACK_THIS_TARGET_IN_A_PEACEFUL_ZONE);
                }
            }
            return Ok(caster.object_id);
        }
        // A harmful skill around the caster cannot be used in a peace zone.
        TargetType::Self_ => {
            let in_peace = crate::game_loop::space::zones::has_zone_flag(
                world,
                caster.object_id,
                crate::data::zone_data::ZoneKind::Peace,
            );
            if in_peace && skill.is_bad() {
                return Err(sm_ids::YOU_MAY_NOT_ATTACK_THIS_TARGET_IN_A_PEACEFUL_ZONE);
            }
            return Ok(caster.object_id);
        }
        // A selected member of the caster's party, otherwise the caster.
        TargetType::MyParty => {
            return Ok(caster_target
                .filter(|&t| {
                    t != caster.object_id
                        && world.objects.has_component::<Player>(&t)
                        && crate::game_loop::party::same_party(world, caster.object_id, t)
                })
                .unwrap_or(caster.object_id));
        }
        // The selected target, friend or enemy. The caster is always a valid target.
        TargetType::Target => {
            let t = caster_target.ok_or(sm_ids::INVALID_TARGET)?;
            if t == caster.object_id {
                return Ok(t);
            }
            // A good skill on a monster or on an enemy player needs Ctrl, as on official
            // C4. Harmful skills need no Ctrl here, because many attack skills have this
            // target type too.
            let is_monster = npc_template(world, t).is_some_and(|tm| tm.is_auto_attackable());
            // On C4 the same holds for a player who may be attacked freely (flagged or
            // red), and for that player's pet or servitor.
            let is_hostile_playable = crate::game_loop::helpers::is_playable(world, t)
                && crate::game_loop::combat::target::is_auto_attackable(world, caster.object_id, t);
            if (is_monster || is_hostile_playable) && !ctrl && !skill.is_bad() {
                return Err(sm_ids::INVALID_TARGET);
            }
            t
        }
        // Not the caster. A target that may not be attacked freely, such as a player who is
        // not flagged, needs Ctrl.
        TargetType::Enemy | TargetType::EnemyOnly => {
            let t = caster_target.ok_or(sm_ids::INVALID_TARGET)?;
            if t == caster.object_id {
                return Err(sm_ids::INVALID_TARGET);
            }
            // During a siege this includes castle doors, towers, headquarters flags and
            // guards.
            let auto_attackable =
                crate::game_loop::combat::target::is_auto_attackable(world, caster.object_id, t);
            if !auto_attackable && !ctrl {
                return Err(sm_ids::INVALID_TARGET);
            }
            t
        }
        // Only targets that the caster may not attack. Ctrl does not change that.
        TargetType::EnemyNot => {
            let t = caster_target.ok_or(sm_ids::INVALID_TARGET)?;
            if t == caster.object_id {
                return Ok(t);
            }
            if crate::game_loop::combat::target::is_auto_attackable(world, caster.object_id, t) {
                return Err(sm_ids::INVALID_TARGET);
            }
            t
        }
        // The corpse of an NPC. Only Sweeper also needs it to be spoiled by the caster.
        // That is checked here, so a failed sweep costs no MP and leaves the corpse. Skills
        // like Corpse Life Drain work on any corpse.
        TargetType::NpcBody => {
            let t = caster_target.ok_or(sm_ids::INVALID_TARGET)?;
            let is_dead_npc = world
                .objects
                .get_component::<crate::model::npc::Npc>(&t)
                .is_some()
                && world
                    .objects
                    .get_component::<Vitals>(&t)
                    .is_some_and(|v| v.dead);
            if !is_dead_npc {
                return Err(sm_ids::INVALID_TARGET);
            }
            let is_sweep = skill
                .conditions
                .iter()
                .any(|c| matches!(c, crate::model::skill::condition::SkillCondition::Sweeper));
            if is_sweep {
                let spoiler = world
                    .objects
                    .get_component::<crate::model::npc::Npc>(&t)
                    .map(|n| n.spoiler_object_id)
                    .unwrap_or(0);
                if spoiler == 0 {
                    return Err(sm_ids::SWEEPER_FAILED_TARGET_NOT_SPOILED);
                }
                if spoiler != caster.object_id
                    && !crate::game_loop::party::same_party(world, caster.object_id, spoiler)
                {
                    return Err(sm_ids::THERE_ARE_NO_PRIORITY_RIGHTS_ON_A_SWEEPER);
                }
                // A corpse that is about to disappear can no longer be swept.
                let decay_at = world
                    .objects
                    .get_component::<crate::model::npc::Npc>(&t)
                    .map(|n| n.decay_at_tick)
                    .unwrap_or(0);
                // 0 means that the corpse is not going to disappear.
                let ticks_left = if decay_at == 0 {
                    u64::MAX
                } else {
                    decay_at.saturating_sub(world.tick)
                };
                let min_ticks =
                    ms_to_ticks(world.cfg.npc.corpse_consume_skill_allowed_time_before_decay);
                if ticks_left < min_ticks {
                    return Err(sm_ids::THE_CORPSE_IS_TOO_OLD_THE_SKILL_CANNOT_BE_USED);
                }
            }
            t
        }
        // A dead player or a dead pet, for resurrection.
        TargetType::PcBody => {
            let t = caster_target.ok_or(sm_ids::INVALID_TARGET)?;
            let is_revivable = world.objects.has_component::<Player>(&t)
                || world
                    .objects
                    .has_component::<crate::model::components::summons::PetOf>(&t);
            let is_dead = world
                .objects
                .get_component::<Vitals>(&t)
                .is_some_and(|v| v.dead);
            if !is_revivable || !is_dead {
                return Err(sm_ids::INVALID_TARGET);
            }
            t
        }
        // The caster's own servitor, whatever is selected.
        TargetType::Summon => crate::game_loop::servitor::servitor_of(world, caster.object_id)
            .ok_or(sm_ids::INVALID_TARGET)?,
        // Anyone but the caster, with its own message.
        TargetType::Others => {
            let t = caster_target.ok_or(sm_ids::THAT_IS_THE_INCORRECT_TARGET)?;
            if t == caster.object_id {
                return Err(sm_ids::YOU_CANNOT_USE_THIS_ON_YOURSELF);
            }
            t
        }
        // A door or a chest, for Unlock.
        TargetType::DoorTreasure => {
            let t = caster_target.ok_or(sm_ids::THAT_IS_THE_INCORRECT_TARGET)?;
            let is_door = world.objects.has_component::<crate::model::door::Door>(&t);
            if !is_door && !is_chest(world, t) {
                return Err(sm_ids::THAT_IS_THE_INCORRECT_TARGET);
            }
            t
        }
        // For a player this is the caster. Pets use this type to target their owner, and
        // are handled in `npc::cast`.
        TargetType::OwnerPet => caster.object_id,
        // Siege targets. They need no line of sight.
        TargetType::HolyThing
        | TargetType::Artillery
        | TargetType::AdvanceBase
        | TargetType::FortressFlagpole => {
            return caster_target
                .filter(|&t| selection_fits(world, caster.object_id, t, skill.target_type))
                .ok_or(sm_ids::THAT_IS_THE_INCORRECT_TARGET);
        }
        // `use_magic_on` has already refused these. This is for the repeated check while
        // the player walks into range.
        TargetType::Item | TargetType::MyMentor | TargetType::WyvernTarget | TargetType::Other => {
            return Err(sm_ids::INVALID_TARGET);
        }
    };
    let (.., target_dead) = target_state(world, resolved).ok_or(sm_ids::INVALID_TARGET)?;
    // Most skills need a living target. Skills for corpses do not, and neither does
    // `EnemyNot`.
    if target_dead
        && !matches!(
            skill.target_type,
            TargetType::NpcBody | TargetType::PcBody | TargetType::EnemyNot
        )
    {
        return Err(sm_ids::INVALID_TARGET);
    }
    finalize_target(world, caster.object_id, resolved, skill)
}

const ADVANCE_BASE_NPC_ID: i32 = 36590;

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
            let Some(door) = world
                .objects
                .get_component::<crate::model::door::Door>(&selected)
            else {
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
        TargetType::AdvanceBase => {
            world
                .objects
                .get_component::<crate::model::npc::Npc>(&selected)
                .is_some_and(|n| n.npc_id == ADVANCE_BASE_NPC_ID)
                && !crate::game_loop::helpers::is_dead(world, selected)
        }
        TargetType::FortressFlagpole => false,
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
            | TargetType::MyParty
            | TargetType::HolyThing
            | TargetType::Artillery
            | TargetType::AdvanceBase
            | TargetType::FortressFlagpole
    )
}

/// The last checks of a target, for players and NPCs:
///
/// - a rush needs a straight way that can be walked;
/// - the target must be in sight, except a door, because a closed gate hides its own
///   middle;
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
    let (Some(from), Some(to)) = (
        maybe_position(world, caster_oid),
        maybe_position(world, resolved),
    ) else {
        return Err(sm_ids::CANNOT_SEE_TARGET);
    };
    // The `Enemy` types do not need this. Their rush simply ends at the last point that can
    // be reached.
    if skill.fly.is_some()
        && matches!(skill.target_type, TargetType::Target | TargetType::EnemyNot)
        && resolved != caster_oid
        && !world
            .geo
            .can_move_to_target(from.x, from.y, from.z, to.x, to.y, to.z)
    {
        return Err(sm_ids::CANNOT_SEE_TARGET);
    }
    let target_is_door = world
        .objects
        .has_component::<crate::model::door::Door>(&resolved);
    if !target_is_door
        && !world
            .geo
            .can_see_target(from.x, from.y, from.z, to.x, to.y, to.z)
    {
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

/// Where a target stands and whether it is dead: `(x, y, z, is_dead)`.
pub(crate) fn target_state(world: &World, object_id: i32) -> Option<(i32, i32, i32, bool)> {
    if world.objects.get_component::<Player>(&object_id).is_some() {
        let pos = world.objects.get_component::<Position>(&object_id)?;
        let vitals = world.objects.get_component::<Vitals>(&object_id)?;
        return Some((pos.x, pos.y, pos.z, vitals.dead));
    }
    // The HP of a door are stored in its `Door` component. A broken gate counts as dead.
    if let Some(door) = world
        .objects
        .get_component::<crate::model::door::Door>(&object_id)
    {
        let pos = world.objects.get_component::<Position>(&object_id)?;
        return Some((pos.x, pos.y, pos.z, door.current_hp <= 0));
    }
    world
        .objects
        .get_component::<crate::model::npc::Npc>(&object_id)?;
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
            if world
                .objects
                .has_component::<crate::model::door::Door>(&target_oid)
            {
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
