//! What an NPC does each second: look for targets, fight, or walk around near its spawn.
//! Also the groups of monsters that a GM controls.

use super::NPC_BOW_RANGE;
use super::RANDOM_WALK_RATE;
use super::ai_type_of;
use super::archer;
use super::archer_backs_off;
use super::chase;
use super::check_hate;
use super::check_target;
use super::clear_aggro;
use super::faction_call;
use super::guard_aggro_scan;
use super::move_npc_to;
use super::notices_target;
use super::npc_leash_return_home;
use super::pack::stay_with_leader;
use super::players_in_range;
use super::raid_target_chaos;
use super::set_active;
use super::shuffle_off_a_stacked_mob;
use super::spells;
use super::stop_npc;
use super::summons_in_range;
use super::target_choice::{
    choose_target, fade_hate, follows_c4_target_rules, forget_far_enemies, give_up_long_chase,
    is_in_territory,
};
use super::target_reconsider;
use crate::data::npc_data::AiType;
use crate::data::npc_data::NpcTemplate;
use crate::game_loop;
use crate::game_loop::npc::ordinary::{is_ordinary_monster, sight_range};
use crate::game_loop::upkeep::game_time::game_time_minutes;
use crate::game_loop::{helpers, npc};
use crate::model::components;

use crate::game_loop::combat::ATTACK_TIMEOUT_TICKS;

use crate::game_loop::net::broadcast;
use crate::game_loop::seven_signs::festival;
use crate::game_loop::space::position;
use crate::game_loop::space::position::maybe_position;

use crate::model::npc::AggroList;
use crate::model::npc::NpcAi;
use crate::model::npc::NpcIntention;
use crate::network::server_packets;
use crate::world::World;

/// C4 `SEE_CREATURE` of the script `warrior_aggressive`.
const HATE_ON_SIGHT: f64 = 200.0;
/// Values of the C4 script parameter `HalfAggressive`.
const ATTACKS_BY_DAY: i32 = 1;
const ATTACKS_AT_NIGHT: i32 = 2;
const HALF_AGGRESSIVE_NIGHT_ENDS_AT_HOUR: i32 = 5;
const GUARD_PLACE_TOLERANCE: f64 = 20.0;

pub(super) fn think(world: &mut World, npc_oid: i32) {
    let Some(npc) = world.objects.get_component::<npc::Npc>(&npc_oid) else {
        return;
    };
    if helpers::is_dead(world, npc_oid) {
        return;
    }
    // A stunned, sleeping or paralyzed monster does nothing, and a feared one only runs. A
    // rooted one can still attack a target next to it.
    if game_loop::abnormal::is_blocked_from_actions(world, npc_oid)
        || game_loop::abnormal::is_control_blocked(world, npc_oid)
    {
        game_loop::safe_spots::reset_failed_path_searches(world, npc_oid);
        return;
    }
    // Monsters controlled by a GM do not decide for themselves.
    if let Some(group_id) = world
        .objects
        .get_component::<crate::model::mob_group::Controllable>(&npc_oid)
        .map(|c| c.group_id)
    {
        controllable_think(world, npc_oid, group_id);
        return;
    }
    if npc.core_ai_disabled {
        return;
    }
    // A pet or servitor follows its owner and only fights what the owner orders. It is not
    // a monster, so this comes before the check for monsters.
    if world
        .objects
        .has_component::<components::summons::ServitorOf>(&npc_oid)
    {
        // A pet that is fetching an item does not follow its owner until it is done.
        if game_loop::servitor::pet_pickup_think(world, npc_oid) {
            return;
        }
        game_loop::servitor::servitor_follow_tick(world, npc_oid);
        if world
            .objects
            .get_component::<NpcAi>(&npc_oid)
            .is_some_and(|ai| ai.intention == NpcIntention::Attack)
        {
            think_summon_attack(world, npc_oid);
        }
        return;
    }
    // Only monsters, town guards, and siege guards while their siege is running have this
    // AI.
    if !npc.attackable_ai(world)
        && !(npc.is_defender(world)
            && game_loop::siege::active_siege_guard_field(world, npc_oid).is_some())
    {
        return;
    }
    if follows_c4_target_rules(world, npc_oid) {
        fade_hate(world, npc_oid);
    }
    if game_loop::skills::effects::ct0::keeps_running_away(world, npc_oid) {
        game_loop::safe_spots::reset_failed_path_searches(world, npc_oid);
        return;
    }
    game_loop::skills::effects::ct0::end_distrust_when_over(world, npc_oid);
    let Some(ai) = world.objects.get_component::<NpcAi>(&npc_oid) else {
        return;
    };
    match ai.intention {
        NpcIntention::Active => think_active(world, npc_oid),
        NpcIntention::Attack => think_attack(world, npc_oid),
        // An NPC that is walking somewhere, for example out of fear, thinks about nothing
        // else until it arrives.
        NpcIntention::MoveTo => archer::end_stopped_retreat(world, npc_oid),
    }
}

/// How close a following monster comes to its commander.
const FOLLOW_RANGE: f64 = 150.0;

/// One think of a monster that a GM controls, depending on the state of its group. Fighting
/// works as for wild monsters.
pub(super) fn controllable_think(world: &mut World, npc_oid: i32, group_id: i32) {
    use crate::model::mob_group::MobGroupState;
    let Some(state) = world.mob_groups.get(&group_id).map(|g| g.state) else {
        return;
    };
    match state {
        MobGroupState::Idle | MobGroupState::NoMove => {
            stop_npc(world, npc_oid);
            clear_aggro(world, npc_oid);
        }
        MobGroupState::Random => {
            match world
                .objects
                .get_component::<NpcAi>(&npc_oid)
                .map(|ai| ai.intention)
            {
                Some(NpcIntention::Attack) => think_attack(world, npc_oid),
                _ => think_active(world, npc_oid),
            }
        }
        MobGroupState::Attack(target) | MobGroupState::Cast(target) => {
            seed_attack(world, npc_oid, target);
        }
        MobGroupState::AttackGroup(other) => {
            let victim = nearest_group_member(world, npc_oid, other);
            if let Some(v) = victim {
                seed_attack(world, npc_oid, v);
            } else {
                stop_npc(world, npc_oid);
            }
        }
        MobGroupState::Follow(commander) => {
            let Some((cx, cy, cz)) = position::pos_of(world, commander) else {
                return;
            };
            let dist = distance_2d(world, npc_oid, cx, cy);
            if dist > FOLLOW_RANGE
                && world
                    .objects
                    .get_component::<components::space::Movement>(&npc_oid)
                    .is_none()
            {
                move_npc_to(world, npc_oid, cx, cy, cz);
            } else if dist <= FOLLOW_RANGE {
                stop_npc(world, npc_oid);
            }
        }
        MobGroupState::Return(commander) => {
            if let Some((cx, cy, cz)) = position::pos_of(world, commander)
                && world
                    .objects
                    .get_component::<components::space::Movement>(&npc_oid)
                    .is_none()
            {
                move_npc_to(world, npc_oid, cx, cy, cz);
            }
        }
    }
}

/// Makes the monster hate `target` most and attack it.
pub(crate) fn seed_attack(world: &mut World, npc_oid: i32, target: i32) {
    let target_alive = world
        .objects
        .get_component::<components::stats::Vitals>(&target)
        .is_some_and(|v| !v.dead);
    if !target_alive {
        stop_npc(world, npc_oid);
        return;
    }
    if let Some(aggro) = world.objects.get_component_mut::<AggroList>(&npc_oid) {
        aggro.0.entry(target).or_default().hate = 1_000_000.0;
    }
    if let Some(ai) = world.objects.get_component_mut::<NpcAi>(&npc_oid) {
        ai.intention = NpcIntention::Attack;
        ai.attack_timeout_tick = u64::MAX; // commanded attacks don't time out
    }
    think_attack(world, npc_oid);
}

/// The nearest live member of `group_id` to `npc_oid` (for `//mobgroup_attackgrp`).
fn nearest_group_member(world: &World, npc_oid: i32, group_id: i32) -> Option<i32> {
    let (nx, ny, _) = position::pos_of(world, npc_oid)?;
    world.mob_groups.get(&group_id).and_then(|g| {
        g.members
            .iter()
            .filter(|&&m| {
                world
                    .objects
                    .get_component::<components::stats::Vitals>(&m)
                    .is_some_and(|v| !v.dead)
            })
            .min_by_key(|&&m| {
                position::pos_of(world, m)
                    .map(|(x, y, _)| ((x - nx) as i64).pow(2) + ((y - ny) as i64).pow(2))
                    .unwrap_or(i64::MAX)
            })
            .copied()
    })
}

pub(super) fn distance_2d(world: &World, oid: i32, x: i32, y: i32) -> f64 {
    world
        .objects
        .get_component::<components::space::Position>(&oid)
        .map(|p| (((p.x - x) as f64).powi(2) + ((p.y - y) as f64).powi(2)).sqrt())
        .unwrap_or(f64::MAX)
}

/// A monster without a fight looks for players in sight, attacks the one it hates most, or
/// walks back home.
pub(super) fn think_active(world: &mut World, npc_oid: i32) {
    let now = world.tick;
    let is_ordinary = is_ordinary_monster(world, npc_oid);
    let (aggressive, aggro_range) = {
        let npc_id = world
            .objects
            .get_component::<npc::Npc>(&npc_oid)
            .expect("caller checked")
            .npc_id;
        let ai = world
            .objects
            .get_component_mut::<NpcAi>(&npc_oid)
            .expect("caller checked");
        if ai.global_aggro != 0 {
            ai.global_aggro += if ai.global_aggro < 0 { 1 } else { -1 };
        }
        if ai.memory.calm_until_tick.is_some_and(|until| now >= until) {
            ai.memory.calm_until_tick = None;
            ai.global_aggro = 0;
        }
        let t = world.data.npc_data.get(npc_id);
        // Many peaceful monsters have an aggro range too, so only the flag decides.
        //
        // Guards also have the flag, but they must not attack players without karma.
        // `guard_aggro_scan` handles them.
        //
        // With `ChampionPassive` a champion attacks nobody by itself.
        let champion_passive = world.cfg.champion.enable
            && world.cfg.champion.passive
            && world
                .objects
                .get_component::<npc::Npc>(&npc_oid)
                .is_some_and(|n| n.champion);
        (
            t.map(|t| t.is_monster() && attacks_on_sight(t) && t.aggro_range > 0)
                .unwrap_or(false)
                && !champion_passive
                && !festival::monsters::is_festival_monster(world, npc_oid)
                // A skill such as Requiem (1049) can pacify a monster.
                && !game_loop::abnormal::is_pacified(world, npc_oid),
            t.map_or(0, sight_range),
        )
    };
    let Some(region) = position::region_cell_of(world, npc_oid) else {
        return;
    };

    // While the counter is negative the monster is calm. It neither looks for targets nor
    // attacks somebody it already hates, for example after a call for help. It still walks
    // around and goes home.
    let global_aggro = world
        .objects
        .get_component::<NpcAi>(&npc_oid)
        .map(|ai| ai.global_aggro)
        .unwrap_or(0);

    // As in C4 and aCis a wall does not hide anybody. The monster then walks around it.
    let may_pick_by_sight = global_aggro >= 0 && (!is_ordinary || is_in_territory(world, npc_oid));
    if aggressive && may_pick_by_sight {
        let (nx, ny, nz) = {
            let pos = position::position(world, npc_oid);
            (pos.x, pos.y, pos.z)
        };
        let mut in_range = players_in_range(world, region, nx, ny, nz, aggro_range as f64);
        in_range.extend(summons_in_range(world, region, npc_oid, aggro_range as f64));
        in_range.retain(|&pid| notices_target(world, npc_oid, pid));
        // A script may keep the monster calm, for example towards allies of the Varka or
        // Ketra. It is only asked before the monster hates the player.
        let npc_id = npc::npc_id_of(world, npc_oid).unwrap_or(0);
        in_range.retain(|&pid| {
            let already_hated = world
                .objects
                .get_component::<AggroList>(&npc_oid)
                .is_some_and(|a| a.0.get(&pid).is_some_and(|i| i.hate > 0.0));
            let player = game_loop::combat::pvp::acting_player(world, pid);
            already_hated || game_loop::quests::npc_hate_allows(world, npc_oid, npc_id, player)
        });
        let chance_on_sight = npc::npc_template(world, npc_oid)
            .filter(|_| is_ordinary)
            .map_or(0, |t| t.ai_param_i32("RandomAggressive", 0));
        if chance_on_sight > 0 {
            in_range = attacked_by_chance(world, npc_oid, &in_range, chance_on_sight);
        }
        let hate_on_sight = if is_ordinary { HATE_ON_SIGHT } else { 1.0 };
        let mut newly_seen: Vec<i32> = Vec::new();
        if let Some(aggro) = world.objects.get_component_mut::<AggroList>(&npc_oid) {
            for player_oid in in_range {
                // The first sight gives 1 hate.
                let entry = aggro.0.entry(player_oid).or_default();
                if entry.hate == 0.0 {
                    entry.hate = hate_on_sight;
                    newly_seen.push(player_oid);
                }
            }
        }
        // Tells the script of this monster that it has noticed somebody.
        if !newly_seen.is_empty() {
            let npc_id = npc::npc_id_of(world, npc_oid).unwrap_or(0);
            newly_seen.retain(|oid| world.objects.has_component::<crate::model::Player>(oid));
            for player_oid in newly_seen {
                game_loop::quests::notify_aggro_range_enter(world, npc_oid, npc_id, player_oid);
            }
        }
    }

    // Town guards attack players with karma.
    if world
        .objects
        .get_component::<npc::Npc>(&npc_oid)
        .is_some_and(|n| n.is_guard(world))
    {
        guard_aggro_scan(world, npc_oid, region);
    }

    // The guards of a siege get their hate from `scripts/siege_guards.rs`, which looks for
    // enemies every three seconds.

    // Chooses whom to attack from everyone the monster hates.
    if global_aggro >= 0 {
        check_hate(world, npc_oid);
        let hated = world
            .objects
            .get_component::<AggroList>(&npc_oid)
            .and_then(AggroList::most_hated);
        if let Some(target) = hated {
            let aggro_list = world
                .objects
                .get_component::<AggroList>(&npc_oid)
                .expect("checked");
            let aggro = aggro_list.0.get(&target).map(|a| a.hate).unwrap_or(0.0);
            if aggro + global_aggro as f64 > 0.0 {
                let became_running = {
                    let ai = world
                        .objects
                        .get_component_mut::<NpcAi>(&npc_oid)
                        .expect("checked");
                    ai.intention = NpcIntention::Attack;
                    ai.attack_timeout_tick = world.tick + ATTACK_TIMEOUT_TICKS;
                    let speeds = world
                        .objects
                        .get_component_mut::<components::stats::Speeds>(&npc_oid)
                        .expect("checked");
                    let flip = !speeds.running;
                    speeds.running = true;
                    flip
                };
                if became_running {
                    broadcast::broadcast_near_region_in(
                        world,
                        region,
                        helpers::instance_of(world, npc_oid),
                        &server_packets::change_move_type(npc_oid, true),
                    );
                }
            }
            return;
        }
    }

    if stay_with_leader(world, npc_oid) {
        return;
    }

    // Without a target the monster goes home if it is farther than `MaxDriftRange` from its
    // spawn point. Otherwise it sometimes walks around.
    let max_drift = world.cfg.npc.max_drift_range as f64;
    let (x, y, z, spawn, moving, can_move, random_walk) = {
        let npc = &world
            .objects
            .get_component::<npc::Npc>(&npc_oid)
            .expect("npc");
        let pos = world
            .objects
            .get_component::<components::space::Position>(&npc_oid)
            .expect("caller checked");
        let t = npc.template(world);
        let can_move = t.map(|t| t.can_move).unwrap_or(false);
        let random_walk = t.map(|t| t.random_walk).unwrap_or(false);
        // A script can switch the random walks off for single NPCs.
        let random_walk = npc::spawn_scripts::random_walk_enabled(world, npc_oid, random_walk);
        (
            pos.x,
            pos.y,
            pos.z,
            npc.spawn_loc,
            world
                .objects
                .has_component::<components::space::Movement>(&npc_oid),
            can_move,
            random_walk,
        )
    };
    if !can_move || moving {
        return;
    }
    if world
        .objects
        .get_component::<npc::Npc>(&npc_oid)
        .is_some_and(|n| !n.can_return_to_spawn_point)
    {
        return;
    }
    let dist_sq = ((spawn.0 - x) as f64).powi(2) + ((spawn.1 - y) as f64).powi(2);
    // A guard goes back to its exact place, as in the C4 script `guard_stand`.
    let is_standing_guard = world
        .objects
        .get_component::<npc::Npc>(&npc_oid)
        .is_some_and(|n| n.is_guard(world))
        && !world
            .objects
            .has_component::<npc::walkers::WalkState>(&npc_oid);
    let max_drift = if is_standing_guard {
        GUARD_PLACE_TOLERANCE
    } else {
        max_drift
    };
    if dist_sq > max_drift * max_drift {
        // Too far from its spawn and nobody to chase.
        move_npc_to(world, npc_oid, spawn.0, spawn.1, spawn.2);
    } else if random_walk && world.roll(RANDOM_WALK_RATE) == 0 {
        if is_ordinary && npc::cast::renew_idle_buff(world, npc_oid) {
            return;
        }
        random_walk_move(world, npc_oid, (x, y, z), spawn);
    }
}

fn attacks_on_sight(template: &NpcTemplate) -> bool {
    match template.ai_param_i32("HalfAggressive", 0) {
        ATTACKS_BY_DAY => !is_dark_hour(),
        ATTACKS_AT_NIGHT => is_dark_hour(),
        _ => template.is_aggressive || template.ai_param_i32("RandomAggressive", 0) > 0,
    }
}

fn is_dark_hour() -> bool {
    game_time_minutes() / 60 < HALF_AGGRESSIVE_NIGHT_ENDS_AT_HOUR
}

/// `RandomAggressive`: one roll for each player who comes into view. An entry
/// without hate marks a player that the monster has let pass.
fn attacked_by_chance(
    world: &mut World,
    npc_oid: i32,
    in_range: &[i32],
    chance_percent: i32,
) -> Vec<i32> {
    let mut attacked = Vec::new();
    for &oid in in_range {
        let known_hate = world
            .objects
            .get_component::<AggroList>(&npc_oid)
            .and_then(|aggro| aggro.0.get(&oid))
            .map(|info| info.hate);
        let is_attacked = match known_hate {
            Some(hate) => hate > 0.0,
            None => {
                world.objects.has_component::<crate::model::Player>(&oid)
                    && world.roll(100) < chance_percent
            }
        };
        if is_attacked {
            attacked.push(oid);
        } else if let Some(aggro) = world.objects.get_component_mut::<AggroList>(&npc_oid) {
            aggro.0.entry(oid).or_default();
        }
    }
    attacked
}

/// Walks to a random point at most `MaxDriftRange` from the spawn point. The way must be
/// free.
fn random_walk_move(world: &mut World, npc_oid: i32, cur: (i32, i32, i32), spawn: (i32, i32, i32)) {
    let drift = world.cfg.npc.max_drift_range;
    // Chooses a random point on a quarter circle around the spawn point.
    let delta_x = world.roll(drift * 2);
    let delta_y = delta_x + world.roll(drift * 2 - delta_x + 1);
    let delta_y = (((delta_y as f64).powi(2) - (delta_x as f64).powi(2)).max(0.0)).sqrt() as i32;
    let x1 = (delta_x + spawn.0) - drift;
    let y1 = (delta_y + spawn.1) - drift;
    let z1 = cur.2;

    let is_flying = game_loop::npc::npc_template(world, npc_oid).is_some_and(|t| t.flying);
    let (vx, vy, vz) = if is_flying {
        (x1, y1, z1)
    } else {
        world
            .geo
            .get_valid_location(cur.0, cur.1, cur.2, x1, y1, z1)
    };
    let from_spawn_sq = ((vx - spawn.0) as f64).powi(2) + ((vy - spawn.1) as f64).powi(2);
    if from_spawn_sq <= (drift as f64) * (drift as f64) {
        move_npc_to(world, npc_oid, vx, vy, vz);
    }
}

pub(super) fn think_attack(world: &mut World, npc_oid: i32) {
    let now = world.tick;

    // A casting monster does nothing else until the cast has ended.
    if world
        .objects
        .has_component::<components::combat::Casting>(&npc_oid)
    {
        return;
    }

    // A monster that was pulled too far from its spawn point goes home, if
    // `AggroDistanceCheckEnabled` is on. In our `NPC.ini` it is off, and
    // `give_up_long_chase` applies the C4 rule instead. The monsters of a festival are
    // exempt.
    let is_festival_monster = festival::monsters::is_festival_monster(world, npc_oid);
    if world.cfg.npc.aggro_distance_check_enabled
        && !is_festival_monster
        && npc_leash_return_home(world, npc_oid)
    {
        return;
    }

    // Under Curse Discord (1163) the forced target is the only one. When it is dead, the
    // monster stops fighting.
    if let Some(forced) = world
        .objects
        .get_component::<game_loop::skills::effects::ct0::DistrustTarget>(&npc_oid)
        .map(|d| d.target_oid)
    {
        if helpers::is_dead(world, forced) {
            set_active(world, npc_oid);
            return;
        }
        super::intentions::set_top_hate(world, npc_oid, forced);
    }

    check_hate(world, npc_oid);
    let is_ordinary = is_ordinary_monster(world, npc_oid);
    if is_ordinary && spells::is_wizard(world, npc_oid) {
        forget_far_enemies(world, npc_oid);
    }
    if is_ordinary && give_up_long_chase(world, npc_oid) {
        return;
    }
    let target = if follows_c4_target_rules(world, npc_oid) {
        choose_target(world, npc_oid)
    } else {
        world
            .objects
            .get_component::<AggroList>(&npc_oid)
            .and_then(AggroList::most_hated)
    };
    let Some(target_oid) = target else {
        set_active(world, npc_oid);
        return;
    };

    // A dead or missing target is forgotten.
    let target_alive = world
        .objects
        .get_component::<components::stats::Vitals>(&target_oid)
        .is_some_and(|v| !v.dead);
    if !target_alive {
        if let Some(aggro) = world.objects.get_component_mut::<AggroList>(&npc_oid) {
            aggro.0.remove(&target_oid);
        }
        return;
    }

    // Attack timeout (`thinkAttack`): the monster gives up the hunt and forgets
    // everyone. If it is still in combat, or if no player can see it, it also
    // teleports back to its spawn.
    if world
        .objects
        .get_component::<NpcAi>(&npc_oid)
        .is_some_and(|ai| ai.attack_timeout_tick < now)
    {
        super::clear_aggro(world, npc_oid);
        set_active(world, npc_oid);
        let Some(npc) = world.objects.get_component::<npc::Npc>(&npc_oid) else {
            return;
        };
        let spawn = npc.spawn_loc;
        let is_monster = npc.template(world).is_some_and(|t| t.is_monster());
        // Whether the monster itself has swung its weapon lately.
        let in_combat = game_loop::combat::has_attack_stance(world, npc_oid);
        let players_visible = {
            let Some(region) = position::region_cell_of(world, npc_oid) else {
                return;
            };
            // Players with an offline shop count too.
            world.players_visible_from(region).next().is_some()
        };
        if is_monster
            && helpers::instance_of(world, npc_oid) == 0
            && (in_combat || !players_visible)
        {
            let heading = world
                .objects
                .get_component::<components::space::Position>(&npc_oid)
                .map(|p| p.heading)
                .unwrap_or(0);
            npc::relocate_npc(world, npc_oid, spawn.0, spawn.1, spawn.2, heading);
        }
        return;
    }

    // A monster that is still swinging goes on thinking. It can call for help, walk and
    // cast, and only the next swing has to wait (see `stop_and_swing`). If it stopped here,
    // it would cast much too rarely.

    // If the monster cannot see its target, it only walks towards it, around walls and up
    // the stairs. It must not call for help, cast or attack through them.
    {
        let Some(tpos) = maybe_position(world, target_oid) else {
            return;
        };
        if !crate::game_loop::space::sight::can_see(world, npc_oid, target_oid) {
            let can_move = npc::npc_template(world, npc_oid).is_some_and(|t| t.can_move);
            if can_move {
                move_npc_to(world, npc_oid, tpos.x, tpos.y, tpos.z);
            }
            return;
        }
    }

    faction_call(world, npc_oid, target_oid);

    // Each of these moves ends the think.
    if shuffle_off_a_stacked_mob(world, npc_oid, target_oid) {
        return;
    }
    if !is_festival_monster && !is_ordinary && archer_backs_off(world, npc_oid, target_oid) {
        return;
    }
    // A raid monster can change its target here, so the target is read again below.
    if raid_target_chaos(world, npc_oid) {
        return;
    }

    if is_ordinary && spells::use_skill(world, npc_oid, target_oid) {
        return;
    }

    // A monster that starts a cast now neither walks nor swings.
    let has_cast = if is_festival_monster {
        festival::monsters::cast_instead_of_hitting(world, npc_oid, target_oid)
    } else {
        npc::cast::try_cast(world, npc_oid, target_oid)
    };
    if has_cast {
        return;
    }

    let Some(attacker) = game_loop::combat::combatant(world, npc_oid) else {
        return;
    };
    let Some(victim) = game_loop::combat::combatant(world, target_oid) else {
        return;
    };
    // An ordinary archer shoots from a fixed distance. The range in its template is often
    // only that of a melee attack.
    let combined_collision = attacker.collision_radius + victim.collision_radius;
    let reach = if archer::is_ordinary_archer(world, npc_oid) {
        archer::BOW_RANGE + combined_collision
    } else if ai_type_of(world, npc_oid) == AiType::Archer {
        NPC_BOW_RANGE as f64 + combined_collision
    } else {
        attacker.atk_range as f64 + combined_collision
    };
    let dist_sq =
        ((victim.x - attacker.x) as f64).powi(2) + ((victim.y - attacker.y) as f64).powi(2);

    let can_move = world
        .objects
        .get_component::<npc::Npc>(&npc_oid)
        .expect("npc")
        .template(world)
        .map(|t| t.can_move)
        .unwrap_or(false);
    // Out of range the monster walks to the target. If it cannot move and the target is out
    // of reach, it chooses another one and attacks that at once.
    let mut target_oid = target_oid;
    if dist_sq > reach * reach {
        if can_move && check_target(world, npc_oid, target_oid) {
            chase(world, npc_oid, target_oid, reach);
            return;
        }
        match target_reconsider(world, npc_oid) {
            Some(t) => target_oid = t,
            None => return,
        }
    }

    stop_and_swing(world, npc_oid, target_oid);
}

/// A summon chases and attacks the target that its owner chose. When the target is dead or
/// gone, it follows its owner again.
fn think_summon_attack(world: &mut World, summon_oid: i32) {
    if world
        .objects
        .has_component::<components::combat::Casting>(&summon_oid)
    {
        return;
    }
    check_hate(world, summon_oid);
    let target = world
        .objects
        .get_component::<AggroList>(&summon_oid)
        .and_then(AggroList::most_hated);
    let Some(target_oid) = target else {
        super::set_active_intention(world, summon_oid);
        return;
    };
    let (Some(attacker), Some(victim)) = (
        game_loop::combat::combatant(world, summon_oid),
        game_loop::combat::combatant(world, target_oid),
    ) else {
        return;
    };
    let can_move = npc::npc_template(world, summon_oid).is_some_and(|t| t.can_move);
    if !crate::game_loop::space::sight::can_see(world, summon_oid, target_oid) {
        if can_move {
            move_npc_to(world, summon_oid, victim.x, victim.y, victim.z);
        }
        return;
    }
    let reach = attacker.atk_range as f64 + attacker.collision_radius + victim.collision_radius;
    if game_loop::combat::distance_2d(&attacker, &victim) > reach {
        if can_move {
            chase(world, summon_oid, target_oid, reach);
        }
        return;
    }
    stop_and_swing(world, summon_oid, target_oid);
}

fn stop_and_swing(world: &mut World, npc_oid: i32, target_oid: i32) {
    game_loop::safe_spots::reset_failed_path_searches(world, npc_oid);
    // The running swing only blocks the next swing.
    let is_mid_swing = world
        .objects
        .get_component::<components::combat::AttackState>(&npc_oid)
        .is_some_and(|st| st.attack_end_tick > world.tick);
    if is_mid_swing {
        return;
    }

    if world
        .objects
        .has_component::<components::space::Movement>(&npc_oid)
    {
        world
            .objects
            .remove_component::<components::space::Movement>(&npc_oid);
        let (Some(pos), Some(region)) = (
            maybe_position(world, npc_oid),
            position::region_cell_of(world, npc_oid),
        ) else {
            return;
        };
        broadcast::broadcast_near_region_in(
            world,
            region,
            helpers::instance_of(world, npc_oid),
            &server_packets::stop_move(npc_oid, pos.x, pos.y, pos.z, pos.heading),
        );
    }
    game_loop::combat::do_auto_attack(world, npc_oid, target_oid);
}
