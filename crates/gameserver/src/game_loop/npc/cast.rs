//! How monsters cast skills.
//!
//! The skills of each NPC are sorted by purpose when the server starts
//! ([`crate::data::npc_ai_skills`]). On each think the monster goes through them in a fixed
//! order: heal, buff, stop a fleeing target, silence a casting one, then attack skills for
//! short and long range. It casts the first skill that it can use.

use crate::game_loop::space::position::maybe_position;
use crate::game_loop::space::zones::in_zone;
use crate::game_loop::{helpers, npc, skills};

use commons::util::rnd;

use crate::data::npc_ai_skills::AiSkillScope;
use crate::data::npc_data::AiType;
use crate::data::zone_data::ZoneKind;
use crate::game_loop::net::broadcast;
use crate::game_loop::{abnormal, combat};
use crate::geo::distance::{distance_2d, distance_2d_xy, distance_3d, position_of};
use crate::model::components::combat::Casting;
use crate::model::components::space::{MeteorPlaces, Position};
use crate::model::components::stats::Vitals;
use crate::model::npc::AggroList;
use crate::model::skill::Skill;
use crate::model::skill::target::AffectScope;
use crate::network::server_packets;
use crate::world::World;

use crate::game_loop::skills::affect::choose_meteor_places;
use crate::game_loop::skills::cast::set_skill_reuse;
use crate::game_loop::space::position;

/// Up to this distance a skill counts as short range.
const SHORT_RANGE: f64 = 150.0;

/// Tries to cast a skill in a fight. Returns true if a cast has started; then the NPC
/// neither walks nor attacks this time.
pub(crate) fn try_cast(world: &mut World, npc_oid: i32, target_oid: i32) -> bool {
    if world.objects.has_component::<Casting>(&npc_oid) {
        return false;
    }

    let Some(npc_id) = npc::npc_id_of(world, npc_oid) else {
        return false;
    };
    let Some(template) = world.data.npc_data.get(npc_id) else {
        return false;
    };
    let (ai_type, min_chance, max_chance) = (
        template.ai_type,
        template.min_skill_chance,
        template.max_skill_chance,
    );

    let Some(mut ai_skills) = world.data.npc_ai_skills.get(npc_id).cloned() else {
        return false;
    };
    ai_skills.remove(&super::ai::spells::scripted_skills(world, npc_oid));

    // Below 30 % HP a monster with a suicide skill blows itself up. This comes first,
    // because it also works while the monster is moving.
    if !ai_skills.get(AiSkillScope::Suicide).is_empty()
        && (hp_percent(world, npc_oid) as i32) < 30
        && has_skill_chance(min_chance, max_chance)
        && let Some(skill) = pick(world, &ai_skills, AiSkillScope::Suicide, npc_oid)
        && check_skill_target(world, npc_oid, target_oid, &skill)
        && cast_at(world, npc_oid, target_oid, &skill)
    {
        return true;
    }

    // Mages try to cast on every think. All others need a random chance and must stand
    // still.
    let moving = world
        .objects
        .has_component::<crate::model::components::space::Movement>(&npc_oid);
    let mage = ai_type == AiType::Mage;
    if !mage && (moving || !has_skill_chance(min_chance, max_chance)) {
        return false;
    }

    // 1. Heal the friend with the fewest HP, or itself. The chance is `(100 - HP percent) *
    //    1.5`, so it is certain below 33 %.
    if let Some(skill) = pick(world, &ai_skills, AiSkillScope::Heal, npc_oid)
        && let Some(heal_target) = skill_target_reconsider(world, npc_oid, &skill, false)
    {
        let hp_pct = hp_percent(world, heal_target);
        let heal_chance = (100.0 - hp_pct) * 1.5;
        if rnd::chance(heal_chance) && cast_at(world, npc_oid, heal_target, &skill) {
            return true;
        }
    }

    // 2. Buff a friend or itself.
    if let Some(skill) = pick(world, &ai_skills, AiSkillScope::Buff, npc_oid)
        && let Some(buff_target) = skill_target_reconsider(world, npc_oid, &skill, true)
        && cast_at(world, npc_oid, buff_target, &skill)
    {
        return true;
    }

    // A target that is running gets held in place first.
    let target_moving = world
        .objects
        .has_component::<crate::model::components::space::Movement>(&target_oid);
    if target_moving
        && let Some(skill) = pick(world, &ai_skills, AiSkillScope::Immobilize, npc_oid)
        && cast_at(world, npc_oid, target_oid, &skill)
    {
        return true;
    }

    // 4. Silence a target that is casting.
    if world.objects.has_component::<Casting>(&target_oid)
        && let Some(skill) = pick(world, &ai_skills, AiSkillScope::Cot, npc_oid)
        && cast_at(world, npc_oid, target_oid, &skill)
    {
        return true;
    }

    // Then an attack skill for this distance.
    let dist = distance_2d(world, npc_oid, target_oid).unwrap_or(f64::MAX);
    if dist <= SHORT_RANGE
        && let Some(skill) = pick(world, &ai_skills, AiSkillScope::ShortRange, npc_oid)
        && cast_at(world, npc_oid, target_oid, &skill)
    {
        return true;
    }
    if let Some(skill) = pick(world, &ai_skills, AiSkillScope::LongRange, npc_oid)
        && cast_at(world, npc_oid, target_oid, &skill)
    {
        return true;
    }

    // Then any skill.
    if let Some(skill) = pick(world, &ai_skills, AiSkillScope::General, npc_oid)
        && cast_at(world, npc_oid, target_oid, &skill)
    {
        return true;
    }

    false
}

/// An idle monster now and then renews a buff on itself or on a friend. Returns whether it
/// casts.
pub(super) fn renew_idle_buff(world: &mut World, npc_oid: i32) -> bool {
    let is_casting = world.objects.has_component::<Casting>(&npc_oid);
    let Some(ai_skills) = npc::npc_id_of(world, npc_oid)
        .filter(|_| !is_casting)
        .and_then(|npc_id| world.data.npc_ai_skills.get(npc_id))
        .cloned()
    else {
        return false;
    };
    if let Some(skill) = pick(world, &ai_skills, AiSkillScope::Buff, npc_oid)
        && let Some(target) = skill_target_reconsider(world, npc_oid, &skill, true)
    {
        return cast_at(world, npc_oid, target, &skill);
    }
    false
}

/// Checks a skill against the selected creature and casts it.
///
/// The real target depends on the skill. For example, a stun around the monster has the
/// monster itself as its target and only hits players within its radius, wherever the
/// selected player is.
pub(super) fn cast_at(world: &mut World, npc_oid: i32, selected_oid: i32, skill: &Skill) -> bool {
    if !check_skill_target(world, npc_oid, selected_oid, skill) {
        return false;
    }
    let Some(cast_target) = resolve_npc_cast_target(world, npc_oid, selected_oid, skill) else {
        return false;
    };
    start_cast(world, npc_oid, cast_target, skill);
    true
}

/// A pet or servitor casts a skill because its owner ordered it. Only then are the
/// conditions of the skill checked. A Siege Golem, for example, can use its hammer only
/// during a siege.
///
/// Returns whether the cast started.
pub(crate) fn cast_ordered_by_owner(
    world: &mut World,
    summon_oid: i32,
    target_oid: i32,
    skill: &Skill,
    is_ctrl_pressed: bool,
) -> bool {
    if crate::game_loop::skills::conditions::check_cast(world, summon_oid, skill, target_oid)
        .is_err()
        || !check_use_conditions(world, summon_oid, skill)
    {
        return false;
    }
    start_ordered_cast(world, summon_oid, target_oid, skill, is_ctrl_pressed);
    true
}

/// Rolls whether the monster uses a skill now. The chance itself is random between `min`
/// and `max`.
fn has_skill_chance(min: i32, max: i32) -> bool {
    let ceiling = rnd::get_range(min, max);
    rnd::chance(ceiling as f64)
}

/// Chooses a random skill of this kind. Returns nothing if it cannot be used now, for
/// example because of its reuse time or too little MP.
fn pick(
    world: &World,
    ai_skills: &crate::data::npc_ai_skills::NpcAiSkills,
    scope: AiSkillScope,
    npc_oid: i32,
) -> Option<Skill> {
    let bucket = ai_skills.get(scope);
    if bucket.is_empty() {
        return None;
    }
    let (id, level) = bucket[rnd::get(bucket.len() as i32) as usize];
    let skill = world.data.skill_data.get(id, level)?;
    check_use_conditions(world, npc_oid, skill).then(|| skill.clone())
}

/// Casts a skill if the NPC can use it now (MP, silence, reuse time). Returns whether the
/// cast started. Orders to a servitor also come through here, see [`ServitorSkillUse`].
///
/// [`ServitorSkillUse`]: servitor::use_servitor_skill
pub(crate) fn cast_checked(
    world: &mut World,
    npc_oid: i32,
    target_oid: i32,
    skill: &Skill,
) -> bool {
    if !check_use_conditions(world, npc_oid, skill) {
        return false;
    }
    start_cast(world, npc_oid, target_oid, skill);
    true
}

/// Like [`cast_checked`], for a skill id. Also returns false if the skill does not exist.
pub(crate) fn cast_skill(
    world: &mut World,
    npc_oid: i32,
    target_oid: i32,
    skill_id: i32,
    level: i32,
) -> bool {
    let Some(skill) = skills::skill_by_id(world, skill_id, level) else {
        return false;
    };
    cast_checked(world, npc_oid, target_oid, &skill)
}

/// Like [`cast_skill`], but also refuses while the NPC is casting, without a target or when
/// the target is out of range.
pub(crate) fn do_cast(
    world: &mut World,
    npc_oid: i32,
    selected: Option<i32>,
    skill_id: i32,
    level: i32,
) {
    let Some(skill) = skills::skill_by_id(world, skill_id, level) else {
        return;
    };
    if world
        .objects
        .has_component::<crate::model::components::combat::Casting>(&npc_oid)
    {
        return;
    }
    let target = resolve_npc_cast_target(world, npc_oid, selected.unwrap_or(0), &skill)
        .filter(|&oid| position_of(world, oid).is_some());
    let Some(target) = target else {
        return;
    };
    let reach = skill.cast_range as f64
        + collision_radius(world, npc_oid)
        + collision_radius(world, target);
    let in_range = distance_2d(world, npc_oid, target).is_some_and(|d| d <= reach);
    if skill.cast_range > 0 && !in_range {
        return;
    }
    cast_checked(world, npc_oid, target, &skill);
}

/// [`do_cast`] for a boss that may be chasing its target: it stops first, since
/// an NPC cannot cast while it moves.
pub(crate) fn stop_and_cast(
    world: &mut World,
    npc_oid: i32,
    target_oid: i32,
    skill_id: i32,
    level: i32,
) {
    let Some(skill) = skills::skill_by_id(world, skill_id, level) else {
        return;
    };
    let is_in_range = skill.cast_range <= 0
        || distance_2d(world, npc_oid, target_oid).is_some_and(|d| d <= skill.cast_range as f64);
    if !is_in_range || !check_use_conditions(world, npc_oid, &skill) {
        return;
    }
    super::ai::stop_npc(world, npc_oid);
    do_cast(world, npc_oid, Some(target_oid), skill_id, level);
}

#[cfg(test)]
pub(crate) fn check_use_conditions_for_test(world: &World, npc_oid: i32, skill: &Skill) -> bool {
    check_use_conditions(world, npc_oid, skill)
}

/// Whether the NPC can use the skill now: enough MP, reuse time over and not silenced.
pub(super) fn check_use_conditions(world: &World, npc_oid: i32, skill: &Skill) -> bool {
    let Some(vitals) = world.objects.get_component::<Vitals>(&npc_oid) else {
        return false;
    };
    if vitals.dead || vitals.cur_mp < skill.mp_consume as f64 {
        return false;
    }
    if skill.magic_type == 1 {
        if abnormal::is_muted(world, npc_oid) {
            return false;
        }
    } else if abnormal::is_physical_muted(world, npc_oid) {
        return false;
    }
    if abnormal::is_blocked_from_actions(world, npc_oid) {
        return false;
    }
    // An NPC that cannot move does not rush at a target.
    if skill.fly.is_some() && super::ai::tactics::movement_disabled(world, npc_oid) {
        return false;
    }
    if let Some(reuses) = world
        .objects
        .get_component::<crate::model::components::skills::Reuses>(&npc_oid)
        && let Some(r) = reuses.0.get(&skill.reuse_key())
        && r.until_tick > world.tick
    {
        return false;
    }
    true
}

/// Whether the target is suitable for the skill.
fn check_skill_target(world: &World, npc_oid: i32, target_oid: i32, skill: &Skill) -> bool {
    let Some(vitals) = world.objects.get_component::<Vitals>(&target_oid) else {
        return false;
    };
    if vitals.dead {
        return false;
    }

    // The rules for targets are the same as for players, so a monster cannot cast through a
    // wall either.
    if resolve_npc_cast_target(world, npc_oid, target_oid, skill).is_none() {
        return false;
    }

    // The cast range counts from body to body and in 3D. For players it is 2D. A monster
    // therefore does not cast at something far above or below it.
    if skill.cast_range > 0 {
        let reach = skill.cast_range as f64
            + collision_radius(world, npc_oid)
            + collision_radius(world, target_oid);
        if distance_3d(world, npc_oid, target_oid).is_none_or(|d| d > reach) {
            return false;
        }
    }

    if skill.is_continuous {
        // The target must not have the same effect at this level or a higher one already.
        if has_abnormal_at_least(
            world,
            target_oid,
            &skill.abnormal_type,
            skill.abnormal_level,
        ) {
            return false;
        }
        // Some skills count as harmful but are buffs, and a monster must not give a buff to
        // its enemy.
        if !(skill.is_debuff || skill.is_bad()) && is_auto_attackable_by_npc(world, target_oid) {
            return false;
        }
    }

    // A heal on an undamaged target is wasted.
    let heals = skill
        .effects
        .iter()
        .any(|e| matches!(e, crate::model::skill::effects::SkillEffect::Heal { .. }));
    !(heals && vitals.cur_hp >= vitals.max_hp as f64)
}

/// The real target of an NPC's skill, or `None` if it cannot be cast at the selected
/// creature. The one for players is [`skills::cast::resolve_cast_target`].
///
/// [`skills::cast::resolve_cast_target`]: cast::resolve_cast_target
pub(crate) fn resolve_npc_cast_target(
    world: &World,
    npc_oid: i32,
    selected_oid: i32,
    skill: &Skill,
) -> Option<i32> {
    use crate::game_loop::combat::target;
    use crate::game_loop::{abnormal, servitor};
    use crate::model::skill::target::TargetType;

    // An NPC that cannot move does not cast at a target out of range, because it cannot
    // walk closer.
    let dont_move = abnormal::is_movement_disabled(world, npc_oid);

    let resolved = match skill.target_type {
        TargetType::None_ => return Some(npc_oid),
        // An NPC has no party, so it is its own target.
        TargetType::MyParty => return Some(npc_oid),
        // The NPC itself is the target, and the skill spreads from there. A harmful skill
        // of this kind is not allowed in a peace zone.
        TargetType::Self_ => {
            if skill.is_bad() && in_zone(world, npc_oid, ZoneKind::Peace) {
                return None;
            }
            return Some(npc_oid);
        }
        // NPCs do not cast skills at a point on the ground.
        TargetType::Ground => return None,
        TargetType::Others => {
            if selected_oid == npc_oid {
                return None;
            }
            selected_oid
        }
        // NPCs do not open doors or chests.
        TargetType::DoorTreasure => return None,
        // The NPC's own servitor.
        TargetType::Summon => servitor::servitor_of(world, npc_oid)?,
        // Any creature. The NPC itself is always allowed.
        TargetType::Target => {
            if selected_oid == npc_oid {
                return Some(npc_oid);
            }
            if dont_move && !within_cast_range(world, npc_oid, selected_oid, skill) {
                return None;
            }
            selected_oid
        }
        // A living enemy, not the NPC itself.
        TargetType::Enemy | TargetType::EnemyOnly => {
            if selected_oid == npc_oid {
                return None;
            }
            if helpers::is_dead(world, selected_oid) && !skill.stay_after_death {
                return None;
            }
            if !target::is_auto_attackable(world, npc_oid, selected_oid) {
                return None;
            }
            if dont_move && !within_cast_range(world, npc_oid, selected_oid, skill) {
                return None;
            }
            selected_oid
        }
        // Anybody who is not an enemy, including the NPC itself. A dead target is allowed.
        TargetType::EnemyNot => {
            if selected_oid == npc_oid {
                return Some(npc_oid);
            }
            if target::is_auto_attackable(world, npc_oid, selected_oid) {
                return None;
            }
            selected_oid
        }
        // A corpse of the right kind.
        TargetType::NpcBody => {
            if !helpers::is_dead(world, selected_oid)
                || !world
                    .objects
                    .has_component::<crate::model::npc::Npc>(&selected_oid)
            {
                return None;
            }
            selected_oid
        }
        TargetType::PcBody => {
            if !helpers::is_dead(world, selected_oid)
                || !world
                    .objects
                    .has_component::<crate::model::Player>(&selected_oid)
            {
                return None;
            }
            selected_oid
        }
        // The owner of the servitor or of the tamed beast that casts, whatever it has
        // selected. Other NPCs find no target.
        TargetType::OwnerPet => crate::game_loop::servitor::owner_of(world, npc_oid)
            .or_else(|| servitor::tamed_beast::owner_of(world, npc_oid))?,
        // An unknown target type.
        TargetType::Other => selected_oid,
        // Artillery is for the shots of a Swoop Cannon, which only hit the gate of a castle
        // under siege.
        TargetType::HolyThing
        | TargetType::Artillery
        | TargetType::AdvanceBase
        | TargetType::FortressFlagpole => {
            return crate::game_loop::skills::cast::selection_fits(
                world,
                npc_oid,
                selected_oid,
                skill.target_type,
            )
            .then_some(selected_oid);
        }
        // These need an item or a player as the caster.
        TargetType::Item | TargetType::MyMentor | TargetType::WyvernTarget => return None,
    };

    // The checks for sight and peace zones are the same as for players.
    crate::game_loop::skills::cast::finalize_target(world, npc_oid, resolved, skill).ok()
}

/// Whether the target is in range, measured in 2D from centre to centre.
fn within_cast_range(world: &World, npc_oid: i32, target_oid: i32, skill: &Skill) -> bool {
    distance_2d(world, npc_oid, target_oid).is_some_and(|d| d <= skill.cast_range as f64)
}

/// Starts the cast of an NPC. There are no shots and no messages as for a player.
pub(crate) fn start_cast(world: &mut World, npc_oid: i32, target_oid: i32, skill: &Skill) {
    start_ordered_cast(world, npc_oid, target_oid, skill, false);
}

/// [`start_cast`] with the Ctrl key of the owner who gave the order.
fn start_ordered_cast(
    world: &mut World,
    npc_oid: i32,
    target_oid: i32,
    skill: &Skill,
    is_ctrl_pressed: bool,
) {
    // A monster cannot cast while it is moving. Without this check mages would cast while
    // running, because they skip the one in `try_cast`. The think still ends here, and the
    // monster casts after it has arrived.
    if world
        .objects
        .has_component::<crate::model::components::space::Movement>(&npc_oid)
        && npc::npc_template(world, npc_oid).is_some_and(|t| t.is_attackable_class())
    {
        return;
    }

    // The PvP rules of the owner also hold for the skills of a summon. A refusal is shown
    // to the owner.
    if let Some(owner) = crate::game_loop::servitor::owner_of(world, npc_oid)
        && !crate::game_loop::combat::pvp::check_pvp_skill(
            world,
            owner,
            target_oid,
            skill,
            is_ctrl_pressed,
        )
        && !crate::game_loop::combat::pvp::allows_peace_attack(world, owner)
    {
        if let Some(client_id) = crate::game_loop::helpers::client_for_player(world, owner) {
            crate::game_loop::helpers::send_sm_and_action_failed(
                world,
                client_id,
                crate::network::server_packets::sm_ids::THAT_IS_THE_INCORRECT_TARGET,
                &[],
            );
        }
        return;
    }

    // A pet or servitor stops walking when it casts. A monster is already standing here.
    super::ai::stop_npc(world, npc_oid);

    // A summon charges the shot that its skill needs.
    crate::game_loop::skills::shots::recharge_skill_shots(world, npc_oid, skill);
    let Some((tx, ty, tz)) = position_of(world, target_oid) else {
        return;
    };
    let Some((cx, cy, cz)) = position_of(world, npc_oid) else {
        return;
    };

    // The cast time depends on the NPC's speeds, as for players.
    let Some(combat) = world
        .objects
        .get_component::<crate::model::components::stats::CombatStats>(&npc_oid)
    else {
        return;
    };
    let (hit, cancel, cool_ms) =
        crate::model::formulas::timing::calc_cast_times(combat, skill, false);
    let hit_ms = hit + cancel;

    let heading = crate::model::movement::calculate_heading((tx - cx) as f64, (ty - cy) as f64);
    if let Some(pos) = world.objects.get_component_mut::<Position>(&npc_oid) {
        pos.heading = heading;
    }

    // Only the first part of the MP is paid here. The rest is paid when the skill takes
    // effect, as for players.
    if skill.mp_initial_consume > 0 {
        crate::game_loop::helpers::spend_mp(world, npc_oid, skill.mp_initial_consume as f64);
    }

    set_skill_reuse(world, npc_oid, skill);

    let meteor_places = if skill.affect_scope == AffectScope::Balakas {
        choose_meteor_places(world, npc_oid)
    } else {
        Vec::new()
    };
    if !meteor_places.is_empty() {
        world
            .objects
            .add_components(&npc_oid, MeteorPlaces(meteor_places.clone()));
    }

    if let Some(region) = position::region_cell_of(world, npc_oid) {
        broadcast::broadcast_near_region_in(
            world,
            region,
            helpers::instance_of(world, npc_oid),
            &server_packets::magic_skill_use_on_ground(
                (npc_oid, cx, cy, cz),
                (target_oid, tx, ty, tz),
                skill.id,
                skill.level,
                hit_ms,
                &meteor_places,
            ),
        );
    }

    let seq = {
        let ai = world
            .objects
            .get_component_mut::<crate::model::npc::NpcAi>(&npc_oid);
        match ai {
            Some(ai) => {
                ai.cast_seq += 1;
                ai.cast_seq
            }
            None => return,
        }
    };
    // The cast of an NPC cannot be interrupted, so `cancel_ms` is 0.
    crate::game_loop::skills::cast::begin_cast(
        world, npc_oid, target_oid, skill, seq, hit_ms, 0, cool_ms,
    );
    crate::game_loop::raid_curse::on_skill_cast_near_raid(world, npc_oid);
}

pub(super) fn collision_radius(world: &World, oid: i32) -> f64 {
    combat::combatant(world, oid)
        .map(|c| c.collision_radius)
        .unwrap_or(0.0)
}

/// If the HP are not known, the target counts as healthy, so nobody heals it.
fn hp_percent(world: &World, oid: i32) -> f64 {
    crate::game_loop::helpers::hp_fraction(world, oid).map_or(100.0, |f| f * 100.0)
}

/// Whether the creature already has an effect of this type with the same or a higher level.
/// A new one would do nothing then. Skills of the type "NONE" never count.
pub(super) fn has_abnormal_at_least(
    world: &World,
    oid: i32,
    abnormal_type: &str,
    level: i32,
) -> bool {
    if abnormal_type.is_empty() || abnormal_type == "NONE" {
        return false;
    }
    world
        .objects
        .get_component::<crate::model::components::skills::Buffs>(&oid)
        .is_some_and(|b| {
            b.0.iter()
                .any(|e| e.abnormal_type == abnormal_type && e.abnormal_level >= level)
        })
}

/// Chooses whom a monster casts a skill at. A harmful skill goes to somebody it hates. A
/// heal goes to the friend with the fewest HP, and any other good skill to a random friend.
/// Friends are the members of its faction and itself, so a monster never heals the players
/// it fights.
fn skill_target_reconsider(
    world: &World,
    npc_oid: i32,
    skill: &Skill,
    inside_cast_range: bool,
) -> Option<i32> {
    // Whether a skill with a duration is harmful is decided by its debuff flag, and for all
    // others by its effect points.
    let is_bad = if skill.is_continuous {
        skill.is_debuff
    } else {
        skill.is_bad()
    };

    if is_bad {
        // Everybody who fights this NPC can be the target.
        let candidates: Vec<i32> = world
            .objects
            .get_component::<AggroList>(&npc_oid)
            .map(|a| a.0.keys().copied().collect())
            .unwrap_or_default();
        let valid: Vec<i32> = candidates
            .into_iter()
            .filter(|&oid| check_skill_target(world, npc_oid, oid, skill))
            .collect();
        return pick_random(world, &valid);
    }

    let range = if inside_cast_range {
        skill.cast_range as f64 + collision_radius(world, npc_oid)
    } else {
        2000.0
    };

    let mut valid: Vec<i32> = faction_mates_in_range(world, npc_oid, range)
        .into_iter()
        .filter(|&oid| check_skill_target(world, npc_oid, oid, skill))
        .collect();
    // The NPC itself is a candidate too.
    if check_skill_target(world, npc_oid, npc_oid, skill) {
        valid.push(npc_oid);
    }
    if valid.is_empty() {
        return None;
    }

    // A heal goes to whoever is worst off, not to a random member.
    if skill
        .effects
        .iter()
        .any(|e| matches!(e, crate::model::skill::effects::SkillEffect::Heal { .. }))
    {
        return valid
            .into_iter()
            .min_by(|&a, &b| hp_percent(world, a).total_cmp(&hp_percent(world, b)));
    }
    pick_random(world, &valid)
}

fn pick_random(_world: &World, candidates: &[i32]) -> Option<i32> {
    match candidates.len() {
        0 => None,
        n => Some(candidates[rnd::get(n as i32) as usize]),
    }
}

/// The living NPCs of the same clan within `range`, without this one.
fn faction_mates_in_range(world: &World, npc_oid: i32, range: f64) -> Vec<i32> {
    let Some(npc_id) = npc::npc_id_of(world, npc_oid) else {
        return Vec::new();
    };
    let (Some(mine), Some(pos), Some(region)) = (
        world.data.npc_data.get(npc_id),
        maybe_position(world, npc_oid),
        position::region_cell_of(world, npc_oid),
    ) else {
        return Vec::new();
    };
    if mine.clans.is_empty() {
        return Vec::new();
    }

    world
        .npcs_visible_from(region)
        .into_iter()
        .filter(|&other| other != npc_oid)
        .filter(|&other| {
            world
                .objects
                .get_component::<Vitals>(&other)
                .is_some_and(|v| !v.dead)
                && world
                    .objects
                    .get_component::<Position>(&other)
                    .is_some_and(|p| {
                        let d = distance_2d_xy(p.x, p.y, pos.x, pos.y);
                        d <= range
                    })
                && world
                    .objects
                    .get_component::<crate::model::npc::Npc>(&other)
                    .and_then(|n| world.data.npc_data.get(n.npc_id))
                    .is_some_and(|theirs| mine.shares_clan_with(theirs))
        })
        .collect()
}

/// For a monster players are enemies and other NPCs are not.
fn is_auto_attackable_by_npc(world: &World, target_oid: i32) -> bool {
    world
        .objects
        .has_component::<crate::model::Player>(&target_oid)
}
