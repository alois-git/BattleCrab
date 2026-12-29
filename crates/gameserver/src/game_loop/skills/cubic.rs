//! Cubics: satellites that cast skills for their owner, following official C4.
//!
//! A cubic is **not a world object**: it has no template, no position and no
//! AI, and lives entirely on the player as a [`Cubics`] component. Other
//! players see it only as an id in the owner's `CharInfo`.
//!
//! An attack cubic acts when its owner attacks or hits with a harmful skill,
//! and always on that same target. A Life Cubic looks every 10 s for someone
//! to heal.

use crate::data::cubic_data::{CubicSkill, CubicTargetType, CubicTemplate};
use crate::game_loop::helpers::is_dead;
use crate::game_loop::net::broadcast;
use crate::game_loop::skills::skill_by_id;
use crate::game_loop::space::position::maybe_position;
use crate::game_loop::time::TICKS_PER_SECOND;
use crate::geo::distance::within_3d;
use crate::model::components::space::Position;
use crate::model::components::stats::Vitals;
use crate::model::skill::Skill;
use crate::model::skill::effects::CubicChances;
use crate::model::skill::target::AffectScope;
use crate::model::stats::Stat;
use crate::world::World;

/// Time between two checks of a Life Cubic.
const HEAL_CHECK_TICKS: u64 = 10 * TICKS_PER_SECOND;

/// The delay of a cubic past its `max_count` uses, compared to before.
const WORN_OUT_DELAY_FACTOR: u64 = 5;

const VIPER_CUBIC: i32 = 4;
const POLTERGEIST_CUBIC: i32 = 5;
const AQUA_CUBIC: i32 = 7;
/// Interlude only. C4 has no rule for it; it follows the debuff cubics.
const ATTRACTIVE_CUBIC: i32 = 9;

/// CT_0 `SummonCubic.instant`'s `Math.max(1, getMaxCubicCount())`: one cubic
/// unless Cubic Mastery (143, CT_0 `CubicMastery` → `setMaxCubicCount`) is
/// learned, which raises it to its `cubicCount` (2, then 3). The engine
/// carries that count as the additive `MaxCubic` stat; 143 is its only source.
fn max_cubic(world: &World, owner_oid: i32) -> usize {
    let count = crate::game_loop::helpers::stat_add(world, owner_oid, Stat::MaxCubic) as usize;
    count.max(1)
}

/// One live cubic on a player.
#[derive(Debug, Clone, Copy)]
pub struct ActiveCubic {
    pub id: i32,
    pub level: i32,
    /// Written at summon time; no reader until the cubic display packet
    /// (`ExUserInfoCubic`-shaped) stops hard-coding its count.
    #[allow(dead_code)]
    pub slot: i32,
    /// The cubic's own object id.
    ///
    /// Java's `Cubic extends Creature`, and **the cubic — not its owner — is
    /// the caster**: its debuffs land by its own magic attack, not by that of
    /// the player.
    ///
    /// So the cubic gets a real entity carrying `CombatStats` and `Vitals`,
    /// but **no `Npc`, `Player`, `RegionCell` or `Movement`** — every store
    /// sweep in the server is anchored on one of those, so it stays invisible
    /// to visibility, targeting, movement and AI while still being a valid
    /// caster for the damage formulas.
    pub caster_oid: i32,
    /// Absolute tick the cubic expires (`duration` seconds after summon).
    pub expires_at_tick: u64,
    /// The cubic cannot act before this tick.
    pub ready_at_tick: u64,
    pub uses: i32,
    /// Given by a party member (Mass Summon Cubic). It does not enter an Olympiad
    /// match.
    pub is_from_other_player: bool,
    pub chances: CubicChances,
}

/// Java `Player.getCubics()` — keyed by cubic id so re-summoning the same cubic
/// replaces rather than stacks.
#[derive(Debug, Clone, Default, bevy_ecs::component::Component)]
pub struct Cubics(pub Vec<ActiveCubic>);

impl Cubics {
    pub fn ids(&self) -> Vec<i32> {
        self.0.iter().map(|c| c.id).collect()
    }
}

/// `effecthandlers/SummonCubic.instant`.
///
/// Java refuses when the owner is dead, mounted or observing. Re-summoning a
/// cubic the player already has **refuses outright if the existing one is a
/// higher level** ("What do we do in such case?" in the Java, which returns);
/// otherwise it replaces it.
pub(crate) fn give_cubic(
    world: &mut World,
    giver_oid: i32,
    owner_oid: i32,
    cubic_id: i32,
    cubic_level: i32,
    chances: CubicChances,
) {
    if cubic_id < 0 {
        return;
    }
    if world
        .objects
        .get_component::<crate::model::Player>(&owner_oid)
        .is_none()
    {
        return;
    }
    if is_dead(world, owner_oid) {
        return;
    }
    let Some(template) = world.data.cubic_data.get(cubic_id, cubic_level).cloned() else {
        return;
    };

    let existing = world
        .objects
        .get_component::<Cubics>(&owner_oid)
        .and_then(|c| c.0.iter().find(|c| c.id == cubic_id).copied());
    if let Some(old) = existing {
        // A higher-level cubic is not downgraded by re-casting a weaker one.
        if old.level > cubic_level {
            return;
        }
        remove_cubic(world, owner_oid, cubic_id);
    } else {
        // At the cap, CT_0 drops the **oldest** cubics until one fits
        // (`while (size >= allowed) removeFirst()`).
        let allowed = max_cubic(world, owner_oid);
        loop {
            let (count, victim) = world
                .objects
                .get_component::<Cubics>(&owner_oid)
                .map_or((0, None), |c| (c.0.len(), c.0.first().map(|c| c.id)));
            let Some(v) = victim.filter(|_| count >= allowed) else {
                break;
            };
            remove_cubic(world, owner_oid, v);
        }
    }

    let Some(caster_oid) = spawn_cubic_caster(world, owner_oid, &template) else {
        return;
    };
    let active = ActiveCubic {
        id: cubic_id,
        level: cubic_level,
        slot: template.slot,
        caster_oid,
        expires_at_tick: world.tick + (template.duration.max(0) as u64) * TICKS_PER_SECOND,
        ready_at_tick: world.tick,
        uses: 0,
        is_from_other_player: giver_oid != owner_oid,
        chances,
    };
    if world.objects.get_component::<Cubics>(&owner_oid).is_none() {
        world.objects.add_components(&owner_oid, Cubics::default());
    }
    if let Some(c) = world.objects.get_component_mut::<Cubics>(&owner_oid) {
        c.0.push(active);
    }

    schedule_timer(world, owner_oid, &active, &template);
    broadcast_cubic_change(world, owner_oid);
}

/// [`give_cubic`] to oneself.
#[cfg(test)]
pub(crate) fn summon_cubic(
    world: &mut World,
    owner_oid: i32,
    cubic_id: i32,
    cubic_level: i32,
    chances: CubicChances,
) {
    give_cubic(world, owner_oid, owner_oid, cubic_id, cubic_level, chances);
}

/// The next heal check of a Life Cubic; for the others, the end of their time.
fn schedule_timer(
    world: &mut World,
    owner_oid: i32,
    active: &ActiveCubic,
    template: &CubicTemplate,
) {
    let at_tick = match template.target_type {
        CubicTargetType::Heal => (world.tick + HEAL_CHECK_TICKS).min(active.expires_at_tick),
        CubicTargetType::Target => active.expires_at_tick,
    };
    world.scheduler.schedule(
        at_tick,
        crate::scheduler::ScheduledTask::CubicTimer {
            owner_oid,
            cubic_oid: active.caster_oid,
        },
    );
}

/// The cubic's stats-only caster entity.
///
/// Its magic attack is the power of its template, as on C4 and in aCis (CT_0
/// divides it by 10). Only the chance of its debuffs reads it: the power of the
/// damage skills already contains it.
fn spawn_cubic_caster(world: &mut World, owner_oid: i32, template: &CubicTemplate) -> Option<i32> {
    let oid = world.alloc_object_id()?;
    let mut stats = crate::model::components::stats::CombatStats::default();
    stats.m_atk = template.power;
    // `spawn` first — `add_components` silently no-ops on an id the store has
    // never seen, which is how the first draft of this ended up with a caster
    // that had no stats at all.
    world.objects.spawn(oid, stats);
    // The level link — see `CubicOf`. Without it every cast is resisted.
    world.objects.add_components(
        &oid,
        crate::model::components::summons::CubicOf {
            owner_object_id: owner_oid,
        },
    );
    // A cubic is never attacked, but the damage path reads the caster's
    // vitals; give it something alive rather than a zeroed corpse.
    world.objects.add_components(&oid, Vitals::hp_full(1, 1));
    // Position is read for range/aggro bookkeeping; the cubic floats at its
    // owner, and follows them because it is re-read at cast time.
    if let Some(pos) = maybe_position(world, owner_oid) {
        world.objects.add_components(&oid, pos);
    }
    Some(oid)
}

/// Java `Cubic.deactivate()` — drop it and tell everyone.
pub(crate) fn remove_cubic(world: &mut World, owner_oid: i32, cubic_id: i32) {
    let caster = world
        .objects
        .get_component::<Cubics>(&owner_oid)
        .and_then(|c| c.0.iter().find(|c| c.id == cubic_id).map(|c| c.caster_oid));
    if let Some(c) = world.objects.get_component_mut::<Cubics>(&owner_oid) {
        c.0.retain(|c| c.id != cubic_id);
    }
    // The caster entity dies with the cubic, or it leaks one entity per summon.
    if let Some(caster) = caster {
        world.objects.despawn(&caster);
    }
    broadcast_cubic_change(world, owner_oid);
}

/// Entering an Olympiad match.
pub(crate) fn remove_cubics_given_by_others(world: &mut World, owner_oid: i32) {
    for cubic in cubics_of(world, owner_oid) {
        if cubic.is_from_other_player {
            remove_cubic(world, owner_oid, cubic.id);
        }
    }
}

/// The owner died or changed class.
pub(crate) fn remove_all_cubics(world: &mut World, owner_oid: i32) {
    for cubic in cubics_of(world, owner_oid) {
        remove_cubic(world, owner_oid, cubic.id);
    }
}

/// Cubics do not survive their owner leaving the world, and nothing saves them.
pub(crate) fn on_owner_leave_world(world: &mut World, owner_oid: i32) {
    for cubic in cubics_of(world, owner_oid) {
        world.objects.despawn(&cubic.caster_oid);
    }
    if let Some(cubics) = world.objects.get_component_mut::<Cubics>(&owner_oid) {
        cubics.0.clear();
    }
}

fn cubics_of(world: &World, owner_oid: i32) -> Vec<ActiveCubic> {
    world
        .objects
        .get_component::<Cubics>(&owner_oid)
        .map_or_else(Vec::new, |cubics| cubics.0.clone())
}

pub(crate) fn handle_cubic_timer(world: &mut World, owner_oid: i32, cubic_oid: i32) {
    let Some(active) = cubics_of(world, owner_oid)
        .into_iter()
        .find(|cubic| cubic.caster_oid == cubic_oid)
    else {
        return;
    };
    if world.tick >= active.expires_at_tick {
        remove_cubic(world, owner_oid, active.id);
        return;
    }
    let Some(template) = template_of(world, &active) else {
        return;
    };
    if template.target_type == CubicTargetType::Heal && world.tick >= active.ready_at_tick {
        heal_someone(world, owner_oid, &active, &template);
    }
    schedule_timer(world, owner_oid, &active, &template);
}

fn template_of(world: &World, active: &ActiveCubic) -> Option<CubicTemplate> {
    world.data.cubic_data.get(active.id, active.level).cloned()
}

/// The owner swings or shoots at `target_oid`: each attack cubic may join in.
pub(crate) fn on_owner_attack(world: &mut World, owner_oid: i32, target_oid: i32) {
    for active in cubics_of(world, owner_oid) {
        if is_dead(world, target_oid) {
            return;
        }
        let Some(template) = template_of(world, &active) else {
            continue;
        };
        if template.target_type == CubicTargetType::Target
            && (active.ready_at_tick..active.expires_at_tick).contains(&world.tick)
            && world.roll(100) < active.chances.attack
            && has_enough_hp(world, target_oid, active.id)
        {
            use_cubic(world, owner_oid, &active, &template, target_oid);
        }
    }
}

/// The owner hit `target_oid` with a skill. A harmful one counts as an attack,
/// unless it strikes all around the owner.
pub(crate) fn on_owner_skill(world: &mut World, owner_oid: i32, target_oid: i32, skill: &Skill) {
    let is_around_the_owner = matches!(
        skill.affect_scope,
        AffectScope::PointBlank | AffectScope::FanPointBlank | AffectScope::SquarePointBlank
    );
    if skill.effect_point < 0 && !is_around_the_owner && target_oid != owner_oid {
        on_owner_attack(world, owner_oid, target_oid);
    }
}

/// A cubic leaves a target alone that has at most 33 % and 1000 of its HP.
/// Cubics that wear it down over time never act on a door.
fn has_enough_hp(world: &World, target_oid: i32, cubic_id: i32) -> bool {
    let is_slow = matches!(
        cubic_id,
        VIPER_CUBIC | POLTERGEIST_CUBIC | AQUA_CUBIC | ATTRACTIVE_CUBIC
    );
    let door = world
        .objects
        .get_component::<crate::model::door::Door>(&target_oid);
    let (cur_hp, max_hp) = match door {
        Some(_) if is_slow => return false,
        Some(door) => (f64::from(door.current_hp), f64::from(door.max_hp)),
        None => match world.objects.get_component::<Vitals>(&target_oid) {
            Some(vitals) => (vitals.cur_hp, f64::from(vitals.max_hp)),
            None => return false,
        },
    };
    cur_hp > max_hp * 0.33 || cur_hp > 1000.0
}

/// Casts one of the skills of the cubic, chosen at random, and starts its delay.
fn use_cubic(
    world: &mut World,
    owner_oid: i32,
    active: &ActiveCubic,
    template: &CubicTemplate,
    target_oid: i32,
) {
    let picked = match template.skills.len() {
        0 => return,
        1 => 0,
        count => world.roll(count as i32) as usize,
    };
    let now = world.tick;
    if let Some(cubics) = world.objects.get_component_mut::<Cubics>(&owner_oid)
        && let Some(cubic) = cubics
            .0
            .iter_mut()
            .find(|cubic| cubic.caster_oid == active.caster_oid)
    {
        cubic.uses += 1;
        let delay_factor = if cubic.uses >= template.max_count {
            WORN_OUT_DELAY_FACTOR
        } else {
            1
        };
        cubic.ready_at_tick = now + template.delay.max(0) as u64 * TICKS_PER_SECOND * delay_factor;
    }
    cast(
        world,
        owner_oid,
        active.caster_oid,
        target_oid,
        &template.skills[picked],
    );
}

/// The check of a Life Cubic. In a party it takes the two members with the
/// lowest HP, and their HP together decide the chance; the lowest is healed.
/// Example: 20 % and 80 % of two equal pools count as 50 %.
fn heal_someone(world: &mut World, owner_oid: i32, active: &ActiveCubic, template: &CubicTemplate) {
    let mut wounded: Vec<(i32, f64, f64)> = owner_and_party(world, owner_oid)
        .into_iter()
        .filter(|&oid| in_heal_range(world, owner_oid, oid))
        .filter_map(|oid| {
            let vitals = world.objects.get_component::<Vitals>(&oid)?;
            (!vitals.dead).then_some((oid, vitals.cur_hp, f64::from(vitals.max_hp)))
        })
        .collect();
    wounded.sort_by(|a, b| (a.1 / a.2).total_cmp(&(b.1 / b.2)));
    wounded.truncate(2);
    let Some(&(lowest_oid, ..)) = wounded.first() else {
        return;
    };
    let cur_hp: f64 = wounded.iter().map(|(_, cur_hp, _)| cur_hp).sum();
    let max_hp: f64 = wounded.iter().map(|(_, _, max_hp)| max_hp).sum();
    let chance_percent = match cur_hp / max_hp {
        share if share <= 0.3 => active.chances.heal[2],
        share if share <= 0.6 => active.chances.heal[1],
        share if share <= 0.9 => active.chances.heal[0],
        _ => return,
    };
    if world.roll(100) < chance_percent {
        use_cubic(world, owner_oid, active, template, lowest_oid);
    }
}

fn owner_and_party(world: &World, owner_oid: i32) -> Vec<i32> {
    world
        .objects
        .get_component::<crate::model::components::social::PartyRef>(&owner_oid)
        .and_then(|party_ref| world.parties.get(&party_ref.0))
        .map_or_else(|| vec![owner_oid], |party| party.members.clone())
}

/// Java heals within `Config.ALT_PARTY_RANGE`.
const PARTY_RANGE: f64 = 1500.0;

fn in_heal_range(world: &World, owner_oid: i32, target: i32) -> bool {
    owner_oid == target || within_3d(world, owner_oid, target, PARTY_RANGE)
}

/// The animation comes from the owner, because the clients do not know the
/// cubic as an object. The caster of the effects is the cubic, with its own
/// power; `effects::credited_creature` gives the owner the credit for them.
fn cast(world: &mut World, owner_oid: i32, caster_oid: i32, target: i32, cubic_skill: &CubicSkill) {
    let Some(skill) = skill_by_id(world, cubic_skill.skill_id, cubic_skill.skill_level) else {
        return;
    };
    let target_pos = maybe_position(world, target);
    if let (Some(caster), Some(pos), Some(tp)) = (
        world
            .objects
            .get_component::<crate::model::Player>(&owner_oid),
        maybe_position(world, owner_oid),
        target_pos,
    ) {
        let pkt = crate::network::server_packets::magic_skill_use(
            caster,
            &pos,
            (target, tp.x, tp.y, tp.z),
            skill.id,
            skill.level,
            0, // no cast time and no reuse
            0,
        );
        broadcast::broadcast_including_self(world, owner_oid, &pkt);
    }
    // The cubic floats with its owner — keep its position current so range and
    // aggro bookkeeping resolve from where the owner actually is.
    if let Some(pos) = maybe_position(world, owner_oid)
        && let Some(p) = world.objects.get_component_mut::<Position>(&caster_oid)
    {
        *p = pos;
    }
    if crate::game_loop::items::cursed_weapon::blocks_support_skill(
        world, owner_oid, target, &skill,
    ) {
        return;
    }
    crate::game_loop::skills::effects::apply_skill_effects(world, caster_oid, target, &skill);
}

fn broadcast_cubic_change(world: &mut World, owner_oid: i32) {
    // Other players learn a cubic's existence from the owner's `CharInfo`,
    // which carries the id list — this chronicle has no incremental cubic
    // packet, so the whole record is re-sent. `UserInfo` carries no cubic
    // field, so the owner's own client learns of it from the cast animation.
    crate::game_loop::space::visibility::refresh_char_info(world, owner_oid);
}
