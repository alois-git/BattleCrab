//! Whom an ordinary monster or a town guard fights: C4 keeps a target until
//! somebody is clearly ahead in hate, forgets slowly, and gives up a chase at
//! fixed limits.

use super::hate::{forget_hate_of_everyone, stop_hating};
use super::perception::{check_target, notices_target};
use super::set_active;
use crate::game_loop::helpers::instance_of;
use crate::game_loop::npc::minions::MinionOf;
use crate::game_loop::npc::ordinary::is_ordinary_monster;
use crate::game_loop::npc::walkers::WalkState;
use crate::game_loop::npc::{self, npc_template};
use crate::game_loop::space::position::{maybe_position, pos_of};
use crate::game_loop::time::TICKS_PER_SECOND;
use crate::geo::distance::{within_2d, within_3d};
use crate::model::npc::{AggroList, MonsterMemory, Npc, NpcAi};
use crate::world::World;

/// C4 `Attack_BoostValue` and `Attack_DecayRatio` of the script `warrior`.
const FIRST_ATTACK_BOOST: f64 = 300.0;
const GUARD_FIRST_ATTACK_BOOST: f64 = 500.0;
const HATE_DECAY: f64 = 6.6;
const HATE_DECAY_PERIOD_TICKS: u64 = 5 * TICKS_PER_SECOND;

const MAX_CHASE_DISTANCE: f64 = 2000.0;
const WIZARD_MEMORY_RANGE: f64 = 1000.0;
const WIZARD_FAR_ENEMY_CHECK_TICKS: u64 = 10 * TICKS_PER_SECOND;
const MAX_CHASE_HEIGHT: i32 = 500;
/// Many spawn lines are single points. This radius stands in for the territory
/// that C4 has around them.
const TERRITORY_STAND_IN_RADIUS: i32 = 1000;
/// C4 gives up after 30 attack decisions in a row outside the territory.
const MAX_TICKS_AWAY_FROM_TERRITORY: u64 = 90 * TICKS_PER_SECOND;

pub(super) fn follows_c4_target_rules(world: &World, npc_oid: i32) -> bool {
    is_guard(world, npc_oid) || is_ordinary_monster(world, npc_oid)
}

pub(super) fn is_guard(world: &World, npc_oid: i32) -> bool {
    world
        .objects
        .get_component::<Npc>(&npc_oid)
        .is_some_and(|npc| npc.is_guard(world))
}

/// The most hated creature that is still within the chase limits.
pub(super) fn choose_target(world: &mut World, npc_oid: i32) -> Option<i32> {
    loop {
        let target = most_hated(world, npc_oid)?;
        if is_too_far_to_chase(world, npc_oid, target) {
            stop_hating(world, npc_oid, target);
            continue;
        }
        boost_first_attack(world, npc_oid, target);
        return Some(target);
    }
}

pub(super) fn most_hated(world: &World, npc_oid: i32) -> Option<i32> {
    world
        .objects
        .get_component::<AggroList>(&npc_oid)
        .and_then(AggroList::most_hated)
}

/// The NPC turns from the creature it hates most to a random other one it already hates:
/// the two swap their hate. Nothing happens when it hates nobody else within reach.
pub(crate) fn swap_top_hate_with_random_enemy(world: &mut World, npc_oid: i32) {
    const MAX_DISTANCE_OF_NEW_TARGET: f64 = 1500.0;
    let Some(current) = most_hated(world, npc_oid) else {
        return;
    };
    let Some(aggro) = world.objects.get_component::<AggroList>(&npc_oid) else {
        return;
    };
    let mut others: Vec<i32> = aggro
        .0
        .iter()
        .filter(|&(&oid, info)| oid != current && info.hate > 0.0)
        .map(|(&oid, _)| oid)
        .collect();
    others.retain(|&oid| {
        within_3d(world, npc_oid, oid, MAX_DISTANCE_OF_NEW_TARGET)
            && notices_target(world, npc_oid, oid)
            && check_target(world, npc_oid, oid)
    });
    if others.is_empty() {
        return;
    }
    let new_target = others[world.roll(others.len() as i32) as usize];
    if let Some(aggro) = world.objects.get_component_mut::<AggroList>(&npc_oid) {
        let hate_of = |oid: i32| aggro.0.get(&oid).map_or(0.0, |info| info.hate);
        let (top_hate, lower_hate) = (hate_of(current), hate_of(new_target));
        aggro.0.entry(current).or_default().hate = lower_hate;
        aggro.0.entry(new_target).or_default().hate = top_hate;
    }
}

fn is_too_far_to_chase(world: &World, npc_oid: i32, target: i32) -> bool {
    let (Some((_, _, z)), Some((_, _, target_z))) = (pos_of(world, npc_oid), pos_of(world, target))
    else {
        return true;
    };
    !within_2d(world, npc_oid, target, MAX_CHASE_DISTANCE)
        || (z - target_z).abs() > MAX_CHASE_HEIGHT
}

fn boost_first_attack(world: &mut World, npc_oid: i32, target: i32) {
    let default_boost = if is_guard(world, npc_oid) {
        GUARD_FIRST_ATTACK_BOOST
    } else {
        FIRST_ATTACK_BOOST
    };
    let boost = npc_template(world, npc_oid).map_or(default_boost, |t| {
        t.ai_param_f64("Attack_BoostValue", default_boost)
    });
    if let Some(aggro) = world.objects.get_component_mut::<AggroList>(&npc_oid)
        && let Some(info) = aggro.0.get_mut(&target)
        && !info.has_been_target
    {
        info.has_been_target = true;
        info.hate += boost;
    }
}

/// Every five seconds each hate loses a little.
pub(super) fn fade_hate(world: &mut World, npc_oid: i32) {
    let now = world.tick;
    let hates_somebody = most_hated(world, npc_oid).is_some();
    let Some(ai) = world.objects.get_component_mut::<NpcAi>(&npc_oid) else {
        return;
    };
    let next_decay = ai.memory.next_hate_decay_tick;
    // A monster that nobody was near has not kept up with the clock.
    let is_clock_behind = next_decay == 0 || now > next_decay + HATE_DECAY_PERIOD_TICKS;
    let is_new_fight = !hates_somebody || is_clock_behind;
    if !is_new_fight && now < next_decay {
        return;
    }
    ai.memory.next_hate_decay_tick = now + HATE_DECAY_PERIOD_TICKS;
    if is_new_fight {
        return;
    }
    let decay = npc_template(world, npc_oid).map_or(HATE_DECAY, |t| {
        t.ai_param_f64("Attack_DecayRatio", HATE_DECAY)
    });
    if let Some(aggro) = world.objects.get_component_mut::<AggroList>(&npc_oid) {
        for info in aggro.0.values_mut().filter(|info| info.hate > 0.0) {
            info.hate = (info.hate - decay).max(0.0);
            if info.hate == 0.0 {
                info.has_been_target = false;
            }
        }
    }
}

/// Every ten seconds a wizard forgets everybody who is far away.
pub(super) fn forget_far_enemies(world: &mut World, wizard: i32) {
    let now = world.tick;
    let Some(ai) = world.objects.get_component_mut::<NpcAi>(&wizard) else {
        return;
    };
    if now < ai.memory.next_far_enemy_check_tick {
        return;
    }
    ai.memory.next_far_enemy_check_tick = now + WIZARD_FAR_ENEMY_CHECK_TICKS;
    let Some(aggro) = world.objects.get_component::<AggroList>(&wizard) else {
        return;
    };
    let far_enemies: Vec<i32> = aggro
        .0
        .keys()
        .copied()
        .filter(|&enemy| !within_3d(world, wizard, enemy, WIZARD_MEMORY_RANGE))
        .collect();
    for enemy in far_enemies {
        stop_hating(world, wizard, enemy);
    }
}

/// True for an NPC without a territory, such as one that a script has placed.
pub(super) fn is_in_territory(world: &World, npc_oid: i32) -> bool {
    let (Some(npc), Some(pos)) = (
        world.objects.get_component::<Npc>(&npc_oid),
        maybe_position(world, npc_oid),
    ) else {
        return true;
    };
    let is_minion = world.objects.has_component::<MinionOf>(&npc_oid);
    if (npc.spawn_template.is_none() && !is_minion)
        || !npc.can_return_to_spawn_point
        || instance_of(world, npc_oid) != 0
        || world.objects.has_component::<WalkState>(&npc_oid)
    {
        return true;
    }
    if let Some(template) = npc
        .spawn_template
        .and_then(|index| world.data.spawn_data.spawns.get(index))
    {
        let group = template.groups.get(npc.spawn_ref.1);
        let territories = group
            .map(|group| &group.territories)
            .filter(|territories| !territories.is_empty())
            .unwrap_or(&template.territories);
        if territories.iter().any(|t| t.contains_2d(pos.x, pos.y)) {
            return true;
        }
    }
    let radius = npc.chase_range.max(TERRITORY_STAND_IN_RADIUS);
    crate::geo::distance::within_2d_xy(
        world,
        npc_oid,
        npc.spawn_loc.0,
        npc.spawn_loc.1,
        f64::from(radius),
    )
}

/// A monster that fights outside its territory for too long forgets the fight
/// and is back home at once. It keeps its wounds.
pub(super) fn give_up_long_chase(world: &mut World, npc_oid: i32) -> bool {
    if is_in_territory(world, npc_oid) {
        with_memory(world, npc_oid, |memory| memory.away_since_tick = None);
        return false;
    }
    let now = world.tick;
    let Some(ai) = world.objects.get_component_mut::<NpcAi>(&npc_oid) else {
        return false;
    };
    let away_since = *ai.memory.away_since_tick.get_or_insert(now);
    if now - away_since <= MAX_TICKS_AWAY_FROM_TERRITORY {
        return false;
    }
    ai.memory.away_since_tick = None;
    forget_hate_of_everyone(world, npc_oid);
    set_active(world, npc_oid);
    let home = world
        .objects
        .get_component::<Npc>(&npc_oid)
        .map(|npc| npc.spawn_loc);
    if let (Some((x, y, z)), Some(pos)) = (home, maybe_position(world, npc_oid)) {
        npc::relocate_npc(world, npc_oid, x, y, z, pos.heading);
    }
    true
}

pub(super) fn with_memory(
    world: &mut World,
    npc_oid: i32,
    change: impl FnOnce(&mut MonsterMemory),
) {
    if let Some(ai) = world.objects.get_component_mut::<NpcAi>(&npc_oid) {
        change(&mut ai.memory);
    }
}
