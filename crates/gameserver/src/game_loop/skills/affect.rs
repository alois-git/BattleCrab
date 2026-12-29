//! Finds the creatures that a skill affects, starting from its main target.
//!
//! The affect scope says where to look (a circle, a fan, the party, the clan), and the
//! affect object says who counts (friends, enemies, the undead).
//!
//! As in aCis a wall protects from an area skill. The victim must be in sight of the middle
//! of the area: the main target for a circle, the caster for a fan, a square or an area on
//! the ground.

use crate::game_loop::clans;
use crate::game_loop::clans::clan_of_or_zero;
use crate::game_loop::helpers::is_dead;
use crate::game_loop::npc::npc_template;
use crate::game_loop::space::position::maybe_position;
use crate::game_loop::space::position::region_cell_of;
use crate::game_loop::space::sight::can_see;
use crate::model::Player;
use crate::model::components::space::{Collision, MeteorPlaces, Position, RegionCell};
use crate::model::skill::Skill;
use crate::model::skill::target::{AffectObject, AffectScope, TargetType};
use crate::world::{World, regions_adjacent};

/// All creatures that a cast affects.
///
/// With `Range` and the group scopes the main target comes first and is always included.
/// With the others the main target may be missing and the list may be empty:
///
/// - a fan or square misses a target outside its shape, and a ring never affects the target
///   in its middle;
/// - `PointBlank` affects the creatures around the target but not the target itself;
/// - `Ground` has no target creature.
pub(crate) fn targets_affected(
    world: &mut World,
    caster_oid: i32,
    target_oid: i32,
    skill: &Skill,
) -> Vec<i32> {
    // The limit is partly random, so it is rolled once for the whole cast.
    let limit = skill.affect_limit(|bound| world.roll(bound));

    match skill.affect_scope {
        // A scope that is not implemented affects only the target.
        AffectScope::Single | AffectScope::Other => vec![target_oid],
        AffectScope::Range => {
            sweep_radius(world, caster_oid, target_oid, skill, limit, Centre::Target)
        }
        // With a ground target the circle is around the chosen point, and the caster is not
        // affected.
        AffectScope::PointBlank if skill.target_type == TargetType::Ground => {
            sweep_ground(world, caster_oid, skill, limit)
        }
        AffectScope::PointBlank => sweep_radius(
            world,
            caster_oid,
            target_oid,
            skill,
            limit,
            Centre::PointBlank,
        ),
        AffectScope::Party => {
            sweep_group(world, caster_oid, target_oid, skill, limit, Group::Party)
        }
        AffectScope::Pledge => {
            sweep_group(world, caster_oid, target_oid, skill, limit, Group::Clan)
        }
        AffectScope::Fan | AffectScope::FanPointBlank => {
            sweep_fan(world, caster_oid, target_oid, skill, limit)
        }
        AffectScope::Square | AffectScope::SquarePointBlank => {
            sweep_square(world, caster_oid, target_oid, skill, limit)
        }
        AffectScope::RingRange => sweep_ring(world, caster_oid, target_oid, skill, limit),
        AffectScope::DeadPledge => {
            sweep_dead_group(world, caster_oid, target_oid, skill, limit, Group::Clan)
        }
        AffectScope::DeadParty => {
            sweep_dead_group(world, caster_oid, target_oid, skill, limit, Group::Party)
        }
        AffectScope::DeadUnion => {
            sweep_dead_group(world, caster_oid, target_oid, skill, limit, Group::Alliance)
        }
        AffectScope::PartyPledge => sweep_group(
            world,
            caster_oid,
            target_oid,
            skill,
            limit,
            Group::PartyOrClan,
        ),
        AffectScope::PartyPledgeAlly => sweep_group(
            world,
            caster_oid,
            target_oid,
            skill,
            limit,
            Group::PartyClanOrAlly,
        ),
        AffectScope::DeadPartyPledge => sweep_dead_group(
            world,
            caster_oid,
            target_oid,
            skill,
            limit,
            Group::PartyOrClan,
        ),
        AffectScope::RangeSortByHp => {
            sweep_sorted_by_hp(world, caster_oid, target_oid, skill, limit)
        }
        AffectScope::SummonExceptMaster => {
            sweep_summons(world, caster_oid, target_oid, skill, limit)
        }
        AffectScope::StaticObject => {
            sweep_static_objects(world, caster_oid, target_oid, skill, limit)
        }
        AffectScope::Balakas => sweep_meteors(world, caster_oid, skill),
        AffectScope::Wyvern => Vec::new(),
    }
}

/// The two kinds of circle. Both have the main target in the middle. For most `PointBlank`
/// skills that is the caster, because they target the caster.
#[derive(Clone, Copy, PartialEq)]
enum Centre {
    /// The main target is always affected, whatever the affect object says.
    Target,
    /// The main target is not affected.
    PointBlank,
}

#[derive(Clone, Copy, PartialEq)]
enum Group {
    Party,
    Clan,
    /// `DEAD_UNION`'s membership: the target's party, or any party sharing
    /// their command channel.
    Alliance,
    /// The target's clan or party.
    PartyOrClan,
    /// The target's party, clan or alliance.
    PartyClanOrAlly,
}

/// Every creature within `affect_range` of the target that passes the filters, up to the
/// limit.
fn sweep_radius(
    world: &World,
    caster_oid: i32,
    target_oid: i32,
    skill: &Skill,
    limit: i32,
    centre: Centre,
) -> Vec<i32> {
    // A `PointBlank` skill leaves out its main target. For most monster skills that is the
    // monster itself, which must not stun itself with its own shockwave.
    //
    // A boss that casts a harmful area skill on itself, like Orfen's paralysis, is not one
    // of the victims either.
    let is_harmful_skill_on_itself = target_oid == caster_oid
        && skill.is_bad()
        && !world.objects.has_component::<Player>(&caster_oid);
    let seeds_target = centre == Centre::Target && !is_harmful_skill_on_itself;
    let mut out = if seeds_target {
        vec![target_oid]
    } else {
        Vec::new()
    };
    let range = skill.affect_range;
    if range <= 0 {
        return out;
    }
    let centre_oid = target_oid;
    let Some(origin) = maybe_position(world, centre_oid) else {
        return out;
    };
    let mut npcs_hit = 0;
    for candidate in candidates(world, centre_oid) {
        // The target has already been added for `Range`, and is left out for `PointBlank`.
        if candidate == target_oid {
            continue;
        }
        let uses_a_place = uses_a_place_of_the_limit(world, candidate);
        if uses_a_place && limit_is_full(limit, npcs_hit) {
            continue;
        }
        // The caster is only affected by a `Range` skill when they are its main target.
        if seeds_target && candidate == caster_oid && target_oid != caster_oid {
            continue;
        }
        // Dead creatures are only affected by skills made for corpses.
        let keeps_dead = corpse_skill(skill)
            || (centre == Centre::PointBlank && skill.affect_object == AffectObject::DeadNpcBody);
        if is_dead(world, candidate) && !keeps_dead {
            continue;
        }
        // The good skill of a monster never helps players who stand nearby.
        if candidate != target_oid
            && !skill.is_bad()
            && is_monster(world, caster_oid)
            && world.objects.has_component::<Player>(&candidate)
        {
            continue;
        }
        let Some(pos) = maybe_position(world, candidate) else {
            continue;
        };
        if !within(&origin, &pos, range) {
            continue;
        }
        if !passes_affect_object(world, caster_oid, candidate, skill.affect_object) {
            continue;
        }
        if !can_see(world, target_oid, candidate) {
            continue;
        }
        out.push(candidate);
        npcs_hit += i32::from(uses_a_place);
    }
    out
}

/// The members of the target's group within `affect_range` of the target, up to the limit.
fn sweep_group(
    world: &World,
    caster_oid: i32,
    target_oid: i32,
    skill: &Skill,
    limit: i32,
    group: Group,
) -> Vec<i32> {
    // A party skill aimed at a summon belongs to its owner's party.
    let target_oid = match group {
        Group::Party => crate::game_loop::servitor::owner_of(world, target_oid),
        _ => None,
    }
    .unwrap_or(target_oid);
    let mut out = vec![target_oid];
    let Some(origin) = maybe_position(world, target_oid) else {
        return out;
    };
    let range = skill.affect_range;

    let members: Vec<i32> = match group {
        // Never asked for: only the skills on corpses use `Alliance`, and they do not call
        // this function.
        Group::Alliance => vec![target_oid],
        // As on official C4, the summons of the party count as members.
        Group::Party => crate::game_loop::party::group_or_self(world, target_oid)
            .into_iter()
            .flat_map(|member| {
                [
                    Some(member),
                    crate::game_loop::servitor::servitor_of(world, member),
                    crate::game_loop::servitor::pet_of(world, member),
                ]
            })
            .flatten()
            .collect(),
        Group::PartyOrClan => world
            .in_game_player_oids()
            .filter(|&oid| same_clan(world, oid, target_oid) || same_party(world, oid, target_oid))
            .collect(),
        Group::PartyClanOrAlly => world
            .in_game_player_oids()
            .filter(|&oid| {
                same_clan(world, oid, target_oid)
                    || same_ally(world, oid, target_oid)
                    || same_party(world, oid, target_oid)
            })
            .collect(),
        Group::Clan => {
            let clan_id = clan_of_or_zero(world, target_oid);
            if clan_id <= 0 {
                vec![target_oid]
            } else {
                world
                    .in_game_player_oids()
                    .filter(|&oid| {
                        world
                            .objects
                            .get_component::<Player>(&oid)
                            .is_some_and(|p| p.clan_id == clan_id)
                    })
                    .collect()
            }
        }
    };

    let mut affected = 1;
    for member in members {
        if member == target_oid {
            continue;
        }
        if limit > 0 && affected >= limit {
            break;
        }
        if is_dead(world, member) {
            continue;
        }
        let Some(pos) = maybe_position(world, member) else {
            continue;
        };
        if range > 0 && !within(&origin, &pos, range) {
            continue;
        }
        if !passes_affect_object(world, caster_oid, member, skill.affect_object) {
            continue;
        }
        out.push(member);
        affected += 1;
    }
    out
}

/// The dead members of the target's group within `affect_range`, for mass resurrection.
///
/// The target itself must also be dead to be included. Mass Resurrection targets its living
/// caster, who is therefore left out.
fn sweep_dead_group(
    world: &World,
    caster_oid: i32,
    target_oid: i32,
    skill: &Skill,
    limit: i32,
    group: Group,
) -> Vec<i32> {
    let Some(origin) = maybe_position(world, target_oid) else {
        return Vec::new();
    };
    let range = skill.affect_range;

    let same_group = |oid: i32| -> bool {
        if oid == target_oid {
            return true;
        }
        match group {
            Group::Clan => same_clan(world, oid, target_oid),
            // `Alliance` includes the whole command channel, `Party` only the party.
            Group::Party => same_party(world, oid, target_oid),
            Group::Alliance => {
                same_party(world, oid, target_oid) || same_command_channel(world, oid, target_oid)
            }
            Group::PartyOrClan => {
                same_clan(world, oid, target_oid) || same_party(world, oid, target_oid)
            }
            Group::PartyClanOrAlly => {
                same_clan(world, oid, target_oid)
                    || same_ally(world, oid, target_oid)
                    || same_party(world, oid, target_oid)
            }
        }
    };

    let mut out = Vec::new();
    let mut affected = 0;
    for oid in world.in_game_player_oids() {
        if limit > 0 && affected >= limit {
            break;
        }
        if !is_dead(world, oid) || !same_group(oid) {
            continue;
        }
        let Some(pos) = maybe_position(world, oid) else {
            continue;
        };
        // The distance is measured from the main target, which needs no range check itself.
        if oid != target_oid && range > 0 && !within(&origin, &pos, range) {
            continue;
        }
        if !passes_affect_object(world, caster_oid, oid, skill.affect_object) {
            continue;
        }
        out.push(oid);
        affected += 1;
    }
    out
}

/// The creatures around the target, from the lowest HP percentage to the highest.
///
/// There is no line-of-sight check, and the target must pass the affect object like
/// everyone else. The limit applies before sorting, so with too many candidates the most
/// wounded may be missing. The target is tested last.
fn sweep_sorted_by_hp(
    world: &World,
    caster_oid: i32,
    target_oid: i32,
    skill: &Skill,
    limit: i32,
) -> Vec<i32> {
    let Some(origin) = maybe_position(world, target_oid) else {
        return Vec::new();
    };
    let mut affected = 0;
    let mut filter = |c: i32| -> bool {
        if limit > 0 && affected >= limit {
            return false;
        }
        if is_dead(world, c) {
            return false;
        }
        if c == caster_oid && target_oid != caster_oid {
            return false;
        }
        if !passes_affect_object(world, caster_oid, c, skill.affect_object) {
            return false;
        }
        affected += 1;
        true
    };

    let mut out = Vec::new();
    for candidate in candidates(world, target_oid) {
        if candidate == target_oid {
            continue;
        }
        let in_range = maybe_position(world, candidate)
            .is_some_and(|pos| within(&origin, &pos, skill.affect_range));
        if in_range && filter(candidate) {
            out.push(candidate);
        }
    }
    if filter(target_oid) {
        out.push(target_oid);
    }
    // Sorted by the percentage without its decimals. Creatures with the same percentage
    // keep their order.
    out.sort_by_key(|&oid| {
        crate::game_loop::helpers::hp_fraction(world, oid).map_or(0, |f| (f * 100.0) as i32)
    });
    out
}

/// The living servitor and pet of the target's owner, within `affect_range` of the target.
/// The owner is not included.
fn sweep_summons(
    world: &World,
    caster_oid: i32,
    target_oid: i32,
    skill: &Skill,
    limit: i32,
) -> Vec<i32> {
    // A player or one of their summons.
    let owner = crate::game_loop::servitor::owner_of(world, target_oid).unwrap_or(target_oid);
    if !world.objects.has_component::<Player>(&owner) {
        return Vec::new();
    }
    let Some(origin) = maybe_position(world, target_oid) else {
        return Vec::new();
    };
    let range = skill.affect_range;
    let summons = crate::game_loop::servitor::servitor_of(world, owner)
        .into_iter()
        .chain(crate::game_loop::servitor::pet_of(world, owner));

    let mut out = Vec::new();
    for summon in summons {
        if is_dead(world, summon) {
            continue;
        }
        let in_range =
            maybe_position(world, summon).is_some_and(|pos| within(&origin, &pos, range));
        if range > 0 && !in_range {
            continue;
        }
        if !passes_affect_object(world, caster_oid, summon, skill.affect_object) {
            continue;
        }
        out.push(summon);
        if limit > 0 && out.len() as i32 >= limit {
            break;
        }
    }
    out
}

/// The doors within `affect_range` of the target.
fn sweep_static_objects(
    world: &World,
    caster_oid: i32,
    target_oid: i32,
    skill: &Skill,
    limit: i32,
) -> Vec<i32> {
    let (Some(origin), Some(region)) = (
        maybe_position(world, target_oid),
        region_cell_of(world, target_oid),
    ) else {
        return Vec::new();
    };
    // A door has no `Vitals`; it is dead when breached (`current_hp` 0).
    let standing_door = |oid: i32| {
        world
            .objects
            .get_component::<crate::model::door::Door>(&oid)
            .is_some_and(|d| d.current_hp > 0)
    };

    let mut out = Vec::new();
    let mut doors = world.doors_visible_from(region);
    doors.retain(|&d| d != target_oid);
    for candidate in std::iter::once(target_oid).chain(doors) {
        if limit > 0 && out.len() as i32 >= limit {
            break;
        }
        if !standing_door(candidate) {
            continue;
        }
        let in_range = maybe_position(world, candidate)
            .is_some_and(|pos| within(&origin, &pos, skill.affect_range));
        if candidate != target_oid && !in_range {
            continue;
        }
        if !passes_affect_object(world, caster_oid, candidate, skill.affect_object) {
            continue;
        }
        out.push(candidate);
    }
    out
}

/// The creatures within `affect_range` of the point on the ground that the caster chose.
/// The caster is never included, so a Volcano cannot burn its own caster. Without a chosen
/// point nobody is affected.
fn sweep_ground(world: &World, caster_oid: i32, skill: &Skill, limit: i32) -> Vec<i32> {
    let Some(gp) = world
        .objects
        .get_component::<crate::model::components::space::GroundSkillTarget>(&caster_oid)
        .copied()
    else {
        return Vec::new();
    };
    let centre = Position {
        x: gp.x,
        y: gp.y,
        z: gp.z,
        heading: 0,
    };
    let mut out = Vec::new();
    let mut npcs_hit = 0;
    for candidate in candidates(world, caster_oid) {
        if candidate == caster_oid {
            continue;
        }
        let uses_a_place = uses_a_place_of_the_limit(world, candidate);
        if uses_a_place && limit_is_full(limit, npcs_hit) {
            continue;
        }
        if is_dead(world, candidate) && !corpse_skill(skill) {
            continue;
        }
        let Some(pos) = maybe_position(world, candidate) else {
            continue;
        };
        if !within(&centre, &pos, skill.affect_range) {
            continue;
        }
        if !passes_affect_object(world, caster_oid, candidate, skill.affect_object) {
            continue;
        }
        if !can_see(world, caster_oid, candidate) {
            continue;
        }
        out.push(candidate);
        npcs_hit += i32::from(uses_a_place);
    }
    out
}

/// Fan skills: everything within `fan_range[2]` of the caster and inside an arc of
/// `fan_range[3]` degrees. As on official C4 the arc points at where the main target stands
/// now, turned by `fan_range[1]`, and the main target is always hit. `FAN_PB` checks the
/// main target like everyone else.
///
/// The angles wrap around at 360°: a caster facing 350° hits a target at 10°. Half of the
/// arc is rounded down, so an arc of 35° reaches 17° to each side.
fn sweep_fan(
    world: &World,
    caster_oid: i32,
    target_oid: i32,
    skill: &Skill,
    limit: i32,
) -> Vec<i32> {
    let radius = skill.fan_range[2];
    let half_angle = (skill.fan_range[3] / 2) as f64;
    sweep_in_front(world, caster_oid, target_oid, skill, limit, |front, pos| {
        within(&front.origin, pos, radius)
            && crate::model::movement::angle_between_degrees(
                angle_from(&front.origin, pos),
                front.direction_deg,
            ) <= half_angle
    })
}

/// Square skills: a rectangle of `fan_range[2]` length and `fan_range[3]` width
/// starting at the caster, aimed and filled like [`sweep_fan`].
fn sweep_square(
    world: &World,
    caster_oid: i32,
    target_oid: i32,
    skill: &Skill,
    limit: i32,
) -> Vec<i32> {
    let length = f64::from(skill.fan_range[2]);
    let half_width = f64::from(skill.fan_range[3] / 2);
    sweep_in_front(world, caster_oid, target_oid, skill, limit, |front, pos| {
        let (sin, cos) = front.direction_deg.to_radians().sin_cos();
        let dx = f64::from(pos.x - front.origin.x);
        let dy = f64::from(pos.y - front.origin.y);
        let ahead = (dx * cos) + (dy * sin);
        let aside = (dy * cos) - (dx * sin);
        ahead > 0.0 && ahead < length && aside.abs() < half_width
    })
}

/// Where a fan or square skill starts and which way it points.
struct Front {
    origin: Position,
    direction_deg: f64,
}

/// The part fan and square skills share; `is_inside` is the shape on the map.
/// A victim must also be level with the caster's body: feet not above the
/// caster's head, head not below the caster's feet.
fn sweep_in_front(
    world: &World,
    caster_oid: i32,
    target_oid: i32,
    skill: &Skill,
    limit: i32,
    is_inside: impl Fn(&Front, &Position) -> bool,
) -> Vec<i32> {
    let is_point_blank = matches!(
        skill.affect_scope,
        AffectScope::FanPointBlank | AffectScope::SquarePointBlank
    );
    let Some(origin) = maybe_position(world, caster_oid) else {
        return Vec::new();
    };
    let aim_deg = match maybe_position(world, target_oid) {
        Some(aim) if (aim.x, aim.y) != (origin.x, origin.y) => angle_from(&origin, &aim),
        _ => heading_to_degree(origin.heading),
    };
    let front = Front {
        origin,
        direction_deg: aim_deg + f64::from(skill.fan_range[1]),
    };
    let body_height = |oid: i32| {
        world
            .objects
            .get_component::<Collision>(&oid)
            .map_or(0.0, |c| c.height)
    };
    let caster_feet_z = f64::from(origin.z);
    let caster_head_z = caster_feet_z + body_height(caster_oid);

    let mut out = Vec::new();
    if !is_point_blank && target_oid != caster_oid {
        out.push(target_oid);
    }
    let mut npcs_hit = 0;
    for candidate in candidates(world, caster_oid) {
        if candidate == caster_oid || out.first() == Some(&candidate) {
            continue;
        }
        let uses_a_place = uses_a_place_of_the_limit(world, candidate);
        if uses_a_place && limit_is_full(limit, npcs_hit) {
            continue;
        }
        if is_dead(world, candidate) && (is_point_blank || !corpse_skill(skill)) {
            continue;
        }
        let Some(pos) = maybe_position(world, candidate) else {
            continue;
        };
        let feet_z = f64::from(pos.z);
        let is_level_with_caster =
            feet_z <= caster_head_z && feet_z + body_height(candidate) >= caster_feet_z;
        if !is_level_with_caster || !is_inside(&front, &pos) {
            continue;
        }
        if !passes_affect_object(world, caster_oid, candidate, skill.affect_object) {
            continue;
        }
        if !can_see(world, caster_oid, candidate) {
            continue;
        }
        out.push(candidate);
        npcs_hit += i32::from(uses_a_place);
    }
    out
}

/// How far from Valakas the middle of a meteor can fall.
const METEOR_DISTANCE: std::ops::Range<i32> = 350..850;

/// Chooses where the ten meteors of Meteor Storm fall, at least 400 apart. Every
/// client gets the places at the start of the cast.
pub(crate) fn choose_meteor_places(world: &mut World, caster_oid: i32) -> Vec<(i32, i32, i32)> {
    const METEORS: usize = 10;
    const GAP: f64 = 400.0;
    const MAX_TRIES: usize = 1000;
    let Some(caster) = maybe_position(world, caster_oid) else {
        return Vec::new();
    };
    let mut places: Vec<(i32, i32, i32)> = Vec::new();
    for _ in 0..MAX_TRIES {
        if places.len() == METEORS {
            break;
        }
        let angle = f64::from(world.roll(360)).to_radians();
        let distance =
            METEOR_DISTANCE.start + world.roll(METEOR_DISTANCE.end - METEOR_DISTANCE.start);
        let x = caster.x + (f64::from(distance) * angle.cos()) as i32;
        let y = caster.y + (f64::from(distance) * angle.sin()) as i32;
        let is_far_enough = places
            .iter()
            .all(|&(px, py, _)| f64::from(px - x).hypot(f64::from(py - y)) > GAP);
        if is_far_enough {
            places.push((x, y, caster.z));
        }
    }
    places
}

/// Meteor Storm of Valakas (4690): everybody within `affect_range` of a meteor.
/// Who stands where two meteors overlap is hit twice, as in aCis.
fn sweep_meteors(world: &World, caster_oid: i32, skill: &Skill) -> Vec<i32> {
    let Some(MeteorPlaces(places)) = world.objects.get_component::<MeteorPlaces>(&caster_oid)
    else {
        return Vec::new();
    };
    let Some(caster) = maybe_position(world, caster_oid) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for candidate in candidates(world, caster_oid) {
        let Some(pos) = maybe_position(world, candidate) else {
            continue;
        };
        if candidate == caster_oid
            || is_dead(world, candidate)
            || !within(&caster, &pos, METEOR_DISTANCE.end + skill.affect_range)
            || !passes_affect_object(world, caster_oid, candidate, skill.affect_object)
        {
            continue;
        }
        for &(x, y, _) in places {
            let middle = Position { x, y, ..caster };
            if within_2d(&middle, &pos, skill.affect_range) {
                out.push(candidate);
            }
        }
    }
    out
}

/// A ring around the target: inside `affect_range` but outside `fan_range[2]`. The target
/// in the middle is never affected. There is no line-of-sight check.
fn sweep_ring(
    world: &World,
    caster_oid: i32,
    target_oid: i32,
    skill: &Skill,
    limit: i32,
) -> Vec<i32> {
    let Some(centre) = maybe_position(world, target_oid) else {
        return Vec::new();
    };
    let range = skill.affect_range;
    let start_range = skill.fan_range[2];

    let mut out = Vec::new();
    let mut npcs_hit = 0;
    for candidate in candidates(world, target_oid) {
        if candidate == target_oid {
            continue;
        }
        let uses_a_place = uses_a_place_of_the_limit(world, candidate);
        if uses_a_place && limit_is_full(limit, npcs_hit) {
            continue;
        }
        if is_dead(world, candidate) {
            continue;
        }
        let Some(pos) = maybe_position(world, candidate) else {
            continue;
        };
        if !within(&centre, &pos, range) {
            continue;
        }
        if within_2d(&centre, &pos, start_range) {
            continue;
        }
        if !passes_affect_object(world, caster_oid, candidate, skill.affect_object) {
            continue;
        }
        out.push(candidate);
        npcs_hit += i32::from(uses_a_place);
    }
    out
}

/// Converts a client heading to degrees. A heading goes from 0 to 65536, starts in the east
/// and turns counter-clockwise.
pub(crate) fn heading_to_degree(heading: i32) -> f64 {
    heading as f64 / 182.044444444
}

/// The direction from `a` to `b` in degrees, from 0 up to 360.
fn angle_from(a: &Position, b: &Position) -> f64 {
    let mut deg = ((b.y - a.y) as f64).atan2((b.x - a.x) as f64).to_degrees();
    if deg < 0.0 {
        deg += 360.0;
    }
    deg
}

fn within_2d(a: &Position, b: &Position, range: i32) -> bool {
    let (dx, dy) = ((a.x - b.x) as f64, (a.y - b.y) as f64);
    dx * dx + dy * dy <= (range as f64) * (range as f64)
}

/// Every creature close enough to `centre_oid` to be affected.
fn candidates(world: &World, centre_oid: i32) -> Vec<i32> {
    let Some(region) = region_cell_of(world, centre_oid) else {
        return Vec::new();
    };
    let mut out = world.npcs_visible_from(region);
    out.extend(world.in_game_player_oids().filter(|oid| {
        world
            .objects
            .get_component::<RegionCell>(oid)
            .is_some_and(|r| regions_adjacent(region, r.0))
    }));
    out
}

/// Whether hitting this creature fills one of the places of an area skill's
/// limit. On official C4 only NPCs do: players and their summons are always
/// hit, so a limit of 10 still lets an area skill hit 25 enemy players.
fn uses_a_place_of_the_limit(world: &World, oid: i32) -> bool {
    !crate::game_loop::helpers::is_playable(world, oid)
}

/// Whether an area skill may take no more NPCs. As on official C4 the sweep
/// takes one fewer than its limit, and the main target is not counted: with a
/// limit of 5 it hits the main target and 4 others.
fn limit_is_full(limit: i32, npcs_hit: i32) -> bool {
    limit > 0 && npcs_hit + 1 >= limit
}

/// Whether a skill is meant for corpses, so that a target dying before the hit
/// does not take it out of the affected set.
pub(crate) fn affects_the_dead(skill: &Skill) -> bool {
    corpse_skill(skill)
        || skill.affect_object == AffectObject::DeadNpcBody
        || matches!(
            skill.affect_scope,
            AffectScope::DeadPledge
                | AffectScope::DeadParty
                | AffectScope::DeadUnion
                | AffectScope::DeadPartyPledge
        )
}

/// Whether the skill is made for corpses.
fn corpse_skill(skill: &Skill) -> bool {
    matches!(skill.target_type, TargetType::NpcBody | TargetType::PcBody)
}

/// Whether the creature is an NPC that players may attack freely.
fn is_monster(world: &World, oid: i32) -> bool {
    npc_template(world, oid).is_some_and(|t| t.is_auto_attackable())
}

fn within(a: &Position, b: &Position, range: i32) -> bool {
    crate::geo::distance::dist3d_xyz(a.x, a.y, a.z, b.x, b.y, b.z) <= range as f64
}

/// Whether the candidate is the kind of creature that the skill affects: friend, enemy,
/// undead and so on.
///
/// An area skill never hurts a player who stands in a peace zone.
pub(crate) fn passes_affect_object(
    world: &World,
    caster_oid: i32,
    candidate: i32,
    object: AffectObject,
) -> bool {
    match object {
        AffectObject::All | AffectObject::Other => true,
        AffectObject::NotFriend => not_friend(world, caster_oid, candidate),
        AffectObject::Friend => is_friend(world, caster_oid, candidate),
        AffectObject::Clan => same_clan(world, caster_oid, candidate),
        // Players are never undead.
        AffectObject::UndeadRealEnemy => {
            caster_oid != candidate
                && world
                    .objects
                    .get_component::<crate::model::npc::Npc>(&candidate)
                    .and_then(|n| world.data.npc_data.get(n.npc_id))
                    .is_some_and(|t| t.race == Some(crate::enums::Race::Undead.ordinal()))
                && crate::game_loop::combat::target::is_auto_attackable(
                    world, caster_oid, candidate,
                )
        }
        // Game masters who used `//hide` and Olympiad spectators are invisible.
        AffectObject::Invisible => world
            .objects
            .get_component::<crate::model::components::player::AdminFlags>(&candidate)
            .is_some_and(|f| f.hidden),
        AffectObject::DeadNpcBody => {
            caster_oid != candidate
                && world
                    .objects
                    .has_component::<crate::model::npc::Npc>(&candidate)
                && is_dead(world, candidate)
        }
        AffectObject::HiddenPlace => false,
        AffectObject::WyvernObject => world
            .objects
            .get_component::<crate::model::npc::Npc>(&candidate)
            .is_some_and(|n| world.data.categories.contains("WYVERN_GROUP", n.npc_id)),
    }
}

/// Whether an area skill may hurt the candidate. This is not the opposite of [`is_friend`].
///
/// Between two players the first rule that applies decides. In the end a player who is
/// neither a friend nor an opponent is only hit when flagged or red, so innocent bystanders
/// are safe.
fn not_friend(world: &World, caster_oid: i32, candidate: i32) -> bool {
    if caster_oid == candidate {
        return false;
    }
    let caster = crate::game_loop::combat::pvp::acting_player(world, caster_oid);
    let target = crate::game_loop::combat::pvp::acting_player(world, candidate);
    let both_players = world.objects.has_component::<Player>(&caster)
        && world.objects.has_component::<Player>(&target);
    if !both_players {
        // Monsters, doors and siege objects follow the general attack rule.
        return crate::game_loop::combat::target::is_auto_attackable(world, caster_oid, candidate);
    }
    if caster == target {
        return false;
    }
    if crate::game_loop::space::zones::peace_zone_forbids_attack(world, caster, candidate) {
        return false;
    }
    if world.cfg.character.alt_command_channel_friends
        && same_command_channel(world, caster, target)
    {
        return false;
    }
    if same_party(world, caster, target) {
        return false;
    }
    if crate::game_loop::events::same_team(world, caster, target) {
        return false;
    }
    if world
        .objects
        .has_component::<crate::model::components::player::OlympiadObserver>(&target)
    {
        return false;
    }
    let in_running_siege =
        |oid: i32| crate::game_loop::combat::pvp::active_siege_field(world, oid).is_some();
    if in_running_siege(candidate) {
        return !crate::game_loop::combat::pvp::is_siege_friend(world, caster, target);
    }
    let pvp_zone =
        |oid: i32| crate::game_loop::combat::pvp::in_pvp_zone(world, oid) && !in_running_siege(oid);
    if pvp_zone(caster) && pvp_zone(candidate) {
        return true;
    }
    let duel_of = |oid: i32| {
        world
            .objects
            .get_component::<crate::model::components::social::DuelRef>(&oid)
            .map(|d| d.0)
    };
    if matches!((duel_of(caster), duel_of(target)), (Some(a), Some(b)) if a == b) {
        return true;
    }
    // Olympiad opponents can only be hit after the fight has started.
    if let Some(allowed) =
        crate::game_loop::olympiad::matches::match_attack_rule(world, caster, target)
    {
        return allowed;
    }
    if same_clan(world, caster, target) {
        return false;
    }
    if mutual_clan_war(world, caster, target) {
        return true;
    }
    let ally_of = |oid: i32| {
        clans::clan_of(world, oid)
            .and_then(|cid| world.clans.get(&cid))
            .map(|c| c.ally_id)
            .unwrap_or(0)
    };
    let (a, b) = (ally_of(caster), ally_of(target));
    if a != 0 && a == b {
        return false;
    }
    // Otherwise only a flagged or a red player may be hit.
    let flagged = world
        .objects
        .get_component::<crate::model::components::combat::PvpState>(&target)
        .is_some_and(|s| s.flag > 0);
    let pk = world
        .objects
        .get_component::<Player>(&target)
        .is_some_and(|p| p.karma > 0);
    flagged || pk
}

/// The party this player belongs to, if any.
fn party_of(world: &World, object_id: i32) -> Option<u32> {
    world
        .objects
        .get_component::<crate::model::components::social::PartyRef>(&object_id)
        .map(|r| r.0)
}

fn command_channel_of(world: &World, party_id: u32) -> Option<u32> {
    world
        .command_channels
        .iter()
        .find(|(_, cc)| cc.parties.contains(&party_id))
        .map(|(&id, _)| id)
}

/// Whether the parties of two players are in the same command channel.
fn same_command_channel(world: &World, a: i32, b: i32) -> bool {
    let channel = |oid: i32| party_of(world, oid).and_then(|p| command_channel_of(world, p));
    matches!((channel(a), channel(b)), (Some(x), Some(y)) if x == y)
}

/// Whether both clans have declared war on each other. A one-sided war is not enough.
fn mutual_clan_war(world: &World, a: i32, b: i32) -> bool {
    let (Some(x), Some(y)) = (clans::clan_of(world, a), clans::clan_of(world, b)) else {
        return false;
    };
    clans::wars::mutual_war_between(world, x, y)
}

/// Whether the candidate is the caster, a member of the caster's party or a member of the
/// caster's clan. Monsters have no friends.
fn is_friend(world: &World, caster_oid: i32, candidate: i32) -> bool {
    // A summon counts as its owner. Day of Doom therefore never curses the player who
    // placed the totem, or their party and clan.
    let caster_oid = crate::game_loop::combat::pvp::acting_player(world, caster_oid);
    let candidate = crate::game_loop::combat::pvp::acting_player(world, candidate);
    if caster_oid == candidate {
        return true;
    }
    let both_players = world.objects.has_component::<Player>(&caster_oid)
        && world.objects.has_component::<Player>(&candidate);
    if !both_players {
        return false;
    }
    if same_party(world, caster_oid, candidate) {
        return true;
    }
    same_clan(world, caster_oid, candidate)
}

fn same_party(world: &World, a: i32, b: i32) -> bool {
    matches!((party_of(world, a), party_of(world, b)), (Some(x), Some(y)) if x == y)
}

fn same_ally(world: &World, a: i32, b: i32) -> bool {
    let ally_of = |oid: i32| {
        clans::clan_of(world, oid)
            .and_then(|cid| world.clans.get(&cid))
            .map_or(0, |c| c.ally_id)
    };
    let ally = ally_of(a);
    ally != 0 && ally == ally_of(b)
}

fn same_clan(world: &World, a: i32, b: i32) -> bool {
    let ca = clan_of_or_zero(world, a);
    let cb = clan_of_or_zero(world, b);
    ca > 0 && ca == cb
}
