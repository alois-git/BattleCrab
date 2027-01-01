use super::Combatant;
use super::combatant;
use super::distance_2d;
use super::do_auto_attack;
use super::target;
use super::target_is_dead;
use crate::game_loop::helpers;
use crate::game_loop::net::broadcast;
use crate::game_loop::space::position::maybe_position;
use crate::model::components;

use crate::game_loop::space::position;
use crate::model::PlayerIntent;

use crate::model::movement;
use crate::model::movement::MoveData;
use crate::network::client_packets as cp;
use crate::network::server_packets;
use crate::network::server_packets::sm_ids;
use crate::world::World;

/// `AttackRequest`: the player attacks something, usually with Ctrl.
pub(crate) fn handle_attack_request(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(pkt) = cp::combat::AttackRequest::read(body) else {
        return;
    };
    let Some(object_id) = world.player_oid(client_id) else {
        return;
    };
    let Some(player) = world
        .objects
        .get_component::<crate::model::Player>(&object_id)
    else {
        return;
    };

    if crate::game_loop::space::boats::is_in_boat(world, object_id) {
        helpers::send_sm_and_action_failed(
            world,
            client_id,
            crate::network::server_packets::sm_ids::THIS_IS_NOT_ALLOWED_WHILE_RIDING_A_FERRY_OR_BOAT,
            &[],
        );
        return;
    }

    if helpers::is_dead(world, object_id) {
        helpers::send_action_failed(world, client_id);
        return;
    }

    let _ = player;
    if crate::game_loop::abnormal::is_blocked_from_actions(world, object_id) {
        helpers::send_action_failed(world, client_id);
        return;
    }
    // The client may send only this packet when the player changes the target with Ctrl, so
    // the target is selected here too. If the player is casting or swinging, the attack
    // starts afterwards.
    if target::current(world, object_id) != Some(pkt.object_id) {
        target::set_target(world, client_id, object_id, Some(pkt.object_id));
    }

    // Shift makes no difference for an attack.
    attack_intent(world, client_id, object_id, pkt.object_id, true);
}

/// The player wants to attack the target: a monster, a siege object or a player who may be
/// attacked. If the target is too far away, the player walks to it, also when Shift is
/// held.
pub(crate) fn start_attack_intent(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    target_object_id: i32,
) {
    attack_intent(world, client_id, object_id, target_object_id, false);
}

/// With `forced` (Ctrl) the player can also attack other NPCs, see
/// [`super::target::npc_can_be_attacked`].
fn attack_intent(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    target_object_id: i32,
    forced: bool,
) {
    // A sitting player cannot attack. The click is ignored without an answer.
    if crate::game_loop::character::sit_stand::is_resting(world, object_id) {
        return;
    }
    if crate::game_loop::abnormal::is_control_blocked(world, object_id) {
        helpers::send_action_failed(world, client_id);
        return;
    }
    // Blessing of Protection can stop the attack.
    let target_is_playable = world
        .objects
        .has_component::<crate::model::Player>(&target_object_id)
        || world
            .objects
            .has_component::<crate::model::components::summons::ServitorOf>(&target_object_id);
    if target_is_playable
        && crate::game_loop::combat::pvp::protection_blessing_blocks(
            world,
            object_id,
            target_object_id,
        )
    {
        crate::game_loop::helpers::send_sm_and_action_failed(
            world,
            client_id,
            sm_ids::THAT_IS_THE_INCORRECT_TARGET,
            &[],
        );
        return;
    }
    if super::pvp::may_never_attack(world, object_id, target_object_id) {
        helpers::send_action_failed(world, client_id);
        return;
    }
    let target_is_player = world
        .objects
        .has_component::<crate::model::Player>(&target_object_id);
    let target_dead = target_is_dead(world, target_object_id);
    // Players and summons cannot be attacked across a peace zone.
    if target_is_playable
        && !target_dead
        && crate::game_loop::space::zones::peace_zone_forbids_attack(
            world,
            object_id,
            target_object_id,
        )
    {
        crate::game_loop::helpers::send_sm_and_action_failed(
            world,
            client_id,
            sm_ids::YOU_MAY_NOT_ATTACK_THIS_TARGET_IN_A_PEACEFUL_ZONE,
            &[],
        );
        return;
    }
    if target_is_player {
        // The client itself asks for Ctrl before it attacks a player who is not flagged.
        if target_dead {
            helpers::send_action_failed(world, client_id);
            return;
        }
    } else {
        // Monsters, siege towers, flags and guards can be attacked freely. Other NPCs need
        // Ctrl.
        let attackable = super::target::is_auto_attackable(world, object_id, target_object_id)
            || (forced && forced_npc_attack_allowed(world, object_id, target_object_id));
        if !attackable || target_dead {
            helpers::send_action_failed(world, client_id);
            return;
        }
    }
    stop_follow(world, object_id);
    world.objects.add_components(
        &object_id,
        components::combat::Intent(PlayerIntent::Attack { target_object_id }),
    );
    // The first swing does not wait for the next tick.
    player_attack_think(world, object_id);
}

/// Whether an attack with Ctrl on this NPC is allowed. The holy artifact of a castle can
/// never be attacked.
fn forced_npc_attack_allowed(world: &World, attacker_oid: i32, target_oid: i32) -> bool {
    if crate::game_loop::npc::npc_template(world, target_oid)
        .is_some_and(|t| t.type_name == "Artefact")
    {
        return false;
    }
    super::target::npc_can_be_attacked(world, target_oid)
        || world
            .objects
            .get_component::<crate::model::Player>(&attacker_oid)
            .is_some_and(|p| p.access_level_def(&world.data).allow_peace_attack)
}

/// Starts the attack that follows a skill. The checks of a click are left out, because they
/// were made for the skill.
pub(crate) fn resume_attack_intent(world: &mut World, object_id: i32, target_object_id: i32) {
    if crate::game_loop::abnormal::is_control_blocked(world, object_id) {
        return;
    }
    stop_follow(world, object_id);
    world.objects.add_components(
        &object_id,
        components::combat::Intent(PlayerIntent::Attack { target_object_id }),
    );
    player_attack_think(world, object_id);
}

/// Damages a siege door and shows its HP to everyone nearby. At 0 HP the gate is broken.
/// Normal hits and skills use this.
pub(crate) fn apply_door_damage(world: &mut World, attacker_oid: i32, door_oid: i32, damage: i32) {
    crate::game_loop::siege::damage_door(world, attacker_oid, door_oid, damage);
    let (cur_hp, max_hp) = {
        let d = world
            .objects
            .get_component::<crate::model::door::Door>(&door_oid);
        (
            d.map(|d| d.current_hp).unwrap_or(0),
            d.and_then(|d| world.data.door_data.get(d.door_id))
                .map(|t| t.hp_max)
                .unwrap_or(1),
        )
    };
    if let Some(region) = position::region_cell_of(world, door_oid) {
        broadcast::broadcast_near_region_in(
            world,
            region,
            helpers::instance_of(world, door_oid),
            &server_packets::status_update(
                door_oid,
                &[
                    (server_packets::status_update_type::MAX_HP, max_hp),
                    (server_packets::status_update_type::CUR_HP, cur_hp),
                ],
            ),
        );
    }
}

/// One tick for every player who is attacking, casting or walking to something.
pub(crate) fn player_combat_tick(world: &mut World) {
    // A player who is no longer attacking, casting or walking to something also stops
    // following. Checking it here once per tick covers every way in which that can end.
    let mut orphaned: Vec<i32> = Vec::new();
    world
        .objects
        .for_each_mut::<(&crate::model::Player, &components::space::Following)>(|(p, _)| {
            orphaned.push(p.object_id)
        });
    for object_id in orphaned {
        if !world
            .objects
            .has_component::<components::combat::Intent>(&object_id)
        {
            stop_follow(world, object_id);
        }
    }

    let mut ids: Vec<i32> = Vec::new();
    world
        .objects
        .for_each_mut::<(&crate::model::Player, &components::combat::Intent)>(|(p, _)| {
            ids.push(p.object_id)
        });
    for object_id in ids {
        match world
            .objects
            .get_component::<components::combat::Intent>(&object_id)
            .copied()
        {
            Some(components::combat::Intent(PlayerIntent::Attack { .. })) => {
                player_attack_think(world, object_id)
            }
            Some(components::combat::Intent(PlayerIntent::Cast { .. })) => {
                player_cast_think(world, object_id)
            }
            Some(components::combat::Intent(PlayerIntent::CastItemSkill { .. })) => {
                player_item_cast_think(world, object_id)
            }
            Some(components::combat::Intent(PlayerIntent::Interact { .. })) => {
                player_interact_think(world, object_id)
            }
            Some(components::combat::Intent(PlayerIntent::PickUp { .. })) => {
                player_pickup_think(world, object_id)
            }
            None => {}
        }
    }
}

/// One tick of an attacking player: walk to the target if it is out of reach, otherwise
/// swing when the weapon is ready.
fn player_attack_think(world: &mut World, object_id: i32) {
    let Some(player) = world
        .objects
        .get_component::<crate::model::Player>(&object_id)
    else {
        return;
    };
    let Some(components::combat::Intent(PlayerIntent::Attack { target_object_id })) = world
        .objects
        .get_component::<components::combat::Intent>(&object_id)
        .copied()
    else {
        return;
    };

    let dead = helpers::is_dead(world, object_id);
    if dead
        || world
            .objects
            .has_component::<components::combat::Casting>(&object_id)
    {
        return;
    }
    // The attack ends when the target is dead or gone. A broken gate counts as dead.
    if target_is_dead(world, target_object_id) {
        world
            .objects
            .remove_component::<components::combat::Intent>(&object_id);
        return;
    }
    // Wait for the end of the running swing.
    let _ = player;
    if world
        .objects
        .get_component::<components::combat::AttackState>(&object_id)
        .is_some_and(|st| st.attack_end_tick > world.tick)
    {
        return;
    }
    // A queued skill comes before the next swing.
    if world
        .objects
        .has_component::<crate::model::components::combat::QueuedAction>(&object_id)
    {
        run_queued_action(world, object_id);
        if world
            .objects
            .has_component::<components::combat::Casting>(&object_id)
        {
            return;
        }
    }

    let Some(attacker) = combatant(world, object_id) else {
        return;
    };
    let Some(target) = combatant(world, target_object_id) else {
        return;
    };
    if maybe_move_to_pawn(
        world,
        object_id,
        target_object_id,
        &target,
        attacker.atk_range,
    ) {
        return;
    }
    position::stop_movement(world, object_id);
    if super::ranged::is_reloading(world, object_id) {
        return;
    }
    // The siege can end while a player keeps hitting the gate.
    let is_door = world
        .objects
        .has_component::<crate::model::door::Door>(&target_object_id);
    if is_door && !crate::game_loop::siege::attackable_door(world, object_id, target_object_id) {
        world
            .objects
            .remove_component::<components::combat::Intent>(&object_id);
        return;
    }
    do_auto_attack(world, object_id, target_object_id);
}

/// While following a moving target, the player may act from this much farther away. This is
/// only checked when a walk ends or every 2 seconds, so that the player does not always act
/// too early. A normal attack does not get this bonus, as on official C4.
const FOLLOW_ENGAGE_SLACK: f64 = 100.0;

/// How much closer the player aims when the target is moving, at least
/// [`FOLLOW_MIN_OFFSET`]. This way they catch up with a runner instead of staying behind.
const FOLLOW_MOVING_OFFSET: i32 = 100;

const FOLLOW_MIN_OFFSET: i32 = 5;

/// A walk to a target never aims closer than this.
const MOVE_TO_PAWN_MIN_OFFSET: i32 = 10;

/// How long the player keeps walking on the same path to the same target before a new one
/// is computed.
const MOVE_TO_PAWN_TIMEOUT_TICKS: u64 = 10;

/// The extra time before a new path when the current one was found around obstacles.
const GEODATA_REPATH_EXTRA_TICKS: u64 = 10;

/// A walk of more than 3 seconds is checked once after 2 seconds.
const REVALIDATE_MIN_LEG_TICKS: u64 = 30;
const REVALIDATE_DELAY_TICKS: u64 = 20;

/// Beyond this distance the player gives up following, for example when the target has
/// teleported.
const FOLLOW_ABANDON_DISTANCE: f64 = 3000.0;

/// A walk that an obstacle stopped is tried again every 500 ms.
const BLOCKED_CHASE_RETRY_TICKS: u64 = 5;

pub(crate) fn stop_follow(world: &mut World, object_id: i32) {
    world
        .objects
        .remove_component::<components::space::Following>(&object_id);
    world
        .objects
        .remove_component::<components::space::FollowRevalidate>(&object_id);
}

/// No way leads closer to the target. A walk to talk or to pick up ends, and a
/// walk to cast is tried again later.
pub(crate) fn pause_blocked_chase(world: &mut World, object_id: i32) {
    let intent = world
        .objects
        .get_component::<components::combat::Intent>(&object_id)
        .map(|intent| intent.0);
    match intent {
        Some(PlayerIntent::Interact { .. } | PlayerIntent::PickUp { .. }) => {
            world
                .objects
                .remove_component::<components::combat::Intent>(&object_id);
            stop_follow(world, object_id);
        }
        Some(_) => {
            if let Some(state) = world
                .objects
                .get_component_mut::<components::space::MoveToPawnState>(&object_id)
            {
                state.is_blocked = true;
                state.timeout_tick = world.tick + MOVE_TO_PAWN_TIMEOUT_TICKS;
            }
        }
        None => {}
    }
}

/// Lets the next think check the range although the player is still walking.
pub(crate) fn arrived_revalidate(world: &mut World, object_id: i32) {
    if world
        .objects
        .has_component::<components::space::Following>(&object_id)
        && world
            .objects
            .has_component::<components::space::Movement>(&object_id)
    {
        world
            .objects
            .add_components(&object_id, components::space::FollowRevalidate);
    }
}

/// Walks to a target until it is within `offset`, whether for an attack, a skill, a talk or
/// picking something up. The callers only differ in the distance.
///
/// Returns true while the player still has to walk, and false when they can act. A creature
/// is followed when it moves. A ground item has no collision radius.
fn maybe_move_to_pawn(
    world: &mut World,
    object_id: i32,
    target_object_id: i32,
    target: &Combatant,
    offset_value: i32,
) -> bool {
    if offset_value < 0 {
        return false; // skill radius -1: unlimited, never walk
    }
    let Some(actor) = combatant(world, object_id) else {
        return false;
    };
    let reach = offset_value as f64 + actor.collision_radius + target.collision_radius;
    let distance = distance_2d(&actor, target);
    let is_attacking = matches!(
        world
            .objects
            .get_component::<components::combat::Intent>(&object_id),
        Some(components::combat::Intent(PlayerIntent::Attack { .. }))
    );
    let is_in_reach = if is_attacking {
        super::is_in_attack_range(&actor, target, offset_value as f64)
    } else {
        distance <= reach
    };

    // Only a living creature is followed. A gate or an item does not move.
    let followable = world
        .objects
        .has_component::<components::stats::Vitals>(&target_object_id)
        && !world
            .objects
            .has_component::<crate::model::door::Door>(&target_object_id);

    let following = world
        .objects
        .get_component::<components::space::Following>(&object_id)
        .copied()
        .filter(|f| f.target_object_id == target_object_id);
    if followable && let Some(follow) = following {
        // While the player is walking, the range is only checked every 2 seconds. Until
        // then the walk goes on, even if the target is already in range.
        let walking = world
            .objects
            .has_component::<components::space::Movement>(&object_id);
        let revalidate = world
            .objects
            .has_component::<components::space::FollowRevalidate>(&object_id);
        // The official C4 server has no extra reach after a chase: an attacker
        // strikes as soon as the target is in the exact range of his weapon.
        if is_attacking {
            if is_in_reach {
                stop_follow(world, object_id);
                return false;
            }
            follow_step(world, object_id, target_object_id, target, follow.offset);
            return true;
        }
        if walking && !revalidate {
            follow_step(world, object_id, target_object_id, target, follow.offset);
            return true;
        }
        world
            .objects
            .remove_component::<components::space::FollowRevalidate>(&object_id);
        // The next attack or cast checks the exact range again.
        if distance > reach + FOLLOW_ENGAGE_SLACK {
            follow_step(world, object_id, target_object_id, target, follow.offset);
            return true;
        }
        stop_follow(world, object_id);
        return false;
    }

    if is_in_reach {
        stop_follow(world, object_id);
        return false;
    }

    // The player cannot move, for example because of a root. An attack ends then,
    // everything else waits.
    if crate::game_loop::abnormal::is_movement_disabled(world, object_id)
        || world
            .objects
            .get_component::<components::stats::Speeds>(&object_id)
            .is_none_or(|s| s.move_speed() <= 0.0)
    {
        if matches!(
            world
                .objects
                .get_component::<components::combat::Intent>(&object_id),
            Some(components::combat::Intent(PlayerIntent::Attack { .. }))
        ) {
            world
                .objects
                .remove_component::<components::combat::Intent>(&object_id);
        }
        stop_follow(world, object_id);
        return true;
    }

    let mut offset = offset_value;
    if followable {
        // A moving target is followed 100 units closer, so that the player really catches
        // up.
        if world
            .objects
            .has_component::<components::space::Movement>(&target_object_id)
        {
            offset -= FOLLOW_MOVING_OFFSET;
        }
        offset = offset.max(FOLLOW_MIN_OFFSET);
        world.objects.add_components(
            &object_id,
            components::space::Following {
                target_object_id,
                offset,
            },
        );
        // The walk starts at once.
        follow_step(world, object_id, target_object_id, target, offset);
    } else {
        stop_follow(world, object_id);
        chase_pawn(world, object_id, target_object_id, target, offset);
    }
    true
}

/// Walks after a followed target. It runs every 500 ms.
///
/// This distance is measured in 3D from centre to centre, without the collision radii.
/// Beyond [`FOLLOW_ABANDON_DISTANCE`] the player gives up, for example when the target has
/// teleported.
fn follow_step(
    world: &mut World,
    object_id: i32,
    target_object_id: i32,
    target: &Combatant,
    follow_range: i32,
) {
    let Some(actor) = combatant(world, object_id) else {
        return;
    };
    let (dx, dy, dz) = (
        (target.x - actor.x) as f64,
        (target.y - actor.y) as f64,
        (target.z - actor.z) as f64,
    );
    let distance_3d = (dx * dx + dy * dy + dz * dz).sqrt();
    if distance_3d <= follow_range as f64 {
        return; // already inside the follow range: the task does nothing
    }
    if distance_3d > FOLLOW_ABANDON_DISTANCE {
        world
            .objects
            .remove_component::<components::combat::Intent>(&object_id);
        stop_follow(world, object_id);
        return;
    }
    chase_pawn(world, object_id, target_object_id, target, follow_range);
}

/// [`maybe_move_to_pawn`] for a target that is a creature or a door.
fn maybe_move_to_pawn_oid(
    world: &mut World,
    object_id: i32,
    target_object_id: i32,
    offset_value: i32,
) -> bool {
    let Some(target) = combatant(world, target_object_id) else {
        return false;
    };
    maybe_move_to_pawn(world, object_id, target_object_id, &target, offset_value)
}

/// Starts walking to a point `offset_value` away from the target's centre and tells the
/// clients with `MoveToPawn`. The collision radii are not included, so a caller that wants
/// them must add them.
fn chase_pawn(
    world: &mut World,
    object_id: i32,
    target_object_id: i32,
    target: &Combatant,
    offset_value: i32,
) {
    let offset = offset_value.max(MOVE_TO_PAWN_MIN_OFFSET);

    // A walk to the same target is not computed again too soon. The wait is 1 second, or 2
    // if the distance has changed while the path leads around obstacles. The same is true
    // while the path is still being computed or a wall has stopped the player.
    let is_walking = world
        .objects
        .has_component::<components::space::Movement>(&object_id);
    let is_waiting_for_path = world
        .objects
        .has_component::<components::space::PathWait>(&object_id);
    if let Some(state) = world
        .objects
        .get_component::<components::space::MoveToPawnState>(&object_id)
        .copied()
        && state.target_object_id == target_object_id
        && (is_walking || is_waiting_for_path || state.is_blocked)
    {
        let on_geodata_path = world
            .objects
            .get_component::<components::space::Movement>(&object_id)
            .is_some_and(|components::space::Movement(m)| m.geo_path.is_some());
        if state.offset == offset {
            if world.tick < state.timeout_tick {
                return;
            }
        } else if on_geodata_path && world.tick < state.timeout_tick + GEODATA_REPATH_EXTRA_TICKS {
            return;
        }
    }

    let Some(attacker) = combatant(world, object_id) else {
        return;
    };
    let Some((mut dest_x, mut dest_y, mut dest_z, heading)) =
        pawn_destination(&attacker, target, offset as f64)
    else {
        return;
    };

    let (speed, start) = {
        let Some(speeds) = world
            .objects
            .get_component::<components::stats::Speeds>(&object_id)
        else {
            return;
        };
        let pos = maybe_position(world, object_id).unwrap_or(components::space::Position {
            x: 0,
            y: 0,
            z: 0,
            heading: 0,
        });
        (speeds.move_speed(), (pos.x, pos.y, pos.z))
    };
    if speed <= 0.0 {
        return;
    }
    if world
        .objects
        .has_component::<crate::model::door::Door>(&target_object_id)
    {
        (dest_x, dest_y) = position::walk_end_before_door(world, start, (dest_x, dest_y));
    }
    let (wanted_x, wanted_y, wanted_z) = (dest_x, dest_y, dest_z);
    let wanted_distance =
        (((dest_x - start.0) as f64).powi(2) + ((dest_y - start.1) as f64).powi(2)).sqrt();
    if world.path_finding > 0 && !position::is_flying_or_swimming(world, object_id) {
        // The height comes from the reachable point too. With the height of the target, clients
        // would show the walker up on the rock that stopped it.
        (dest_x, dest_y, dest_z) = world
            .geo
            .get_valid_location(start.0, start.1, start.2, dest_x, dest_y, dest_z);
    }
    let distance =
        (((dest_x - start.0) as f64).powi(2) + ((dest_y - start.1) as f64).powi(2)).sqrt();
    let is_cut_short = wanted_distance - distance > 30.0;
    // An attacker walks straight up to the obstacle. Only the other walks (to cast, talk or
    // pick up) look for a way round it.
    let is_attacking = matches!(
        world
            .objects
            .get_component::<components::combat::Intent>(&object_id),
        Some(components::combat::Intent(PlayerIntent::Attack { .. }))
    );
    let looks_for_path = is_cut_short && !is_attacking;
    let is_blocked = !looks_for_path && distance < 1.0;
    world.objects.add_components(
        &object_id,
        components::space::MoveToPawnState {
            target_object_id,
            offset,
            timeout_tick: world.tick
                + if is_blocked {
                    BLOCKED_CHASE_RETRY_TICKS
                } else {
                    MOVE_TO_PAWN_TIMEOUT_TICKS
                },
            is_blocked,
        },
    );
    if looks_for_path {
        let Some(client_id) = helpers::client_for_player(world, object_id) else {
            return;
        };
        position::request_path(
            world,
            client_id,
            object_id,
            start,
            (wanted_x, wanted_y, wanted_z),
        );
        return;
    }
    world
        .objects
        .remove_component::<components::space::PathWait>(&object_id);
    if is_blocked {
        if let Some(client_id) = helpers::client_for_player(world, object_id) {
            helpers::send_action_failed(world, client_id);
        }
        return;
    }
    if movement::walk_duration_ticks(distance, speed) > REVALIDATE_MIN_LEG_TICKS {
        world.scheduler.schedule(
            world.tick + REVALIDATE_DELAY_TICKS,
            crate::scheduler::ScheduledTask::ArrivedRevalidate { object_id },
        );
    }
    if let Some(pos) = world
        .objects
        .get_component_mut::<components::space::Position>(&object_id)
    {
        pos.heading = heading;
    }
    world.objects.add_components(
        &object_id,
        components::space::Movement(MoveData::new(
            start,
            (dest_x, dest_y, dest_z),
            distance,
            world.tick,
        )),
    );
    // `MoveToPawn` would make the clients walk on through the obstacle. It also needs a
    // creature: when it names an item, the clients do not show the walk.
    let is_item = world
        .objects
        .has_component::<components::commerce::GroundItem>(&target_object_id);
    let pkt = if is_cut_short || is_item {
        server_packets::move_to_location(
            object_id, dest_x, dest_y, dest_z, start.0, start.1, start.2,
        )
    } else {
        server_packets::move_to_pawn(
            object_id,
            target_object_id,
            offset,
            start.0,
            start.1,
            start.2,
            target.x,
            target.y,
            target.z,
        )
    };
    broadcast::broadcast_including_self(world, object_id, &pkt);
}

/// The point where a walk to the target ends, and the direction the walker looks. `None` if
/// the walker is already close enough.
///
/// `offset_value` is the distance to the target's centre.
pub(crate) fn pawn_destination(
    mover: &Combatant,
    target: &Combatant,
    offset_value: f64,
) -> Option<(i32, i32, i32, i32)> {
    let dx = (target.x - mover.x) as f64;
    let dy = (target.y - mover.y) as f64;
    let dz = (target.z - mover.z) as f64;
    let distance = (dx * dx + dy * dy).sqrt();
    // On a slope the player walks closer, because the difference in height also counts for
    // the range.
    let offset = (offset_value - dz.abs()).max(5.0);
    if distance < 1.0 || distance - offset <= 0.0 {
        return None;
    }
    // The walk goes 5 units farther than necessary. Otherwise rounding could end it just
    // outside the range, again and again.
    let frac = (distance - (offset - 5.0)) / distance;
    let dest_x = mover.x + (dx * frac).round() as i32;
    let dest_y = mover.y + (dy * frac).round() as i32;
    let heading = movement::calculate_heading(dx, dy);
    Some((dest_x, dest_y, target.z, heading))
}

/// One tick of a player who walks to a target to cast on it. In range the skill is checked
/// again completely and then cast. Its target stays the one of the original click, even if
/// the player has selected another one.
pub(crate) fn player_cast_think(world: &mut World, object_id: i32) {
    let Some(components::combat::Intent(PlayerIntent::Cast {
        skill_id,
        ctrl,
        shift,
        target_object_id,
    })) = world
        .objects
        .get_component::<components::combat::Intent>(&object_id)
        .copied()
    else {
        return;
    };
    if helpers::is_dead(world, object_id)
        || world
            .objects
            .has_component::<components::combat::Casting>(&object_id)
    {
        return;
    }
    let skill = crate::game_loop::skills::cast::known_skill_level(world, object_id, skill_id)
        .and_then(|level| world.data.skill_data.get(skill_id, level))
        .map(|s| (s.cast_range, s.target_type.is_corpse()));
    // The walk ends when the target is gone, or when it dies and the skill needs a living one.
    // Sweeper and Resurrection walk to a corpse. The HP of a door are not in `Vitals`, so
    // this needs the check that knows doors.
    let cast_range = skill
        .filter(|&(_, is_for_corpses)| {
            if is_for_corpses {
                maybe_position(world, target_object_id).is_some()
            } else {
                !target_is_dead(world, target_object_id)
            }
        })
        .map(|(cast_range, _)| cast_range);
    let Some(cast_range) = cast_range else {
        world
            .objects
            .remove_component::<components::combat::Intent>(&object_id);
        return;
    };
    // The range here is the same as in `use_magic_on`, so the cast is not refused for its
    // range on arrival.
    if maybe_move_to_pawn_oid(world, object_id, target_object_id, cast_range) {
        return;
    }
    // On arrival the walk ends and the skill is cast.
    world
        .objects
        .remove_component::<components::combat::Intent>(&object_id);
    position::stop_movement(world, object_id);
    let Some(client_id) = helpers::client_for_player(world, object_id) else {
        return;
    };
    crate::game_loop::skills::cast::use_magic_on(
        world,
        client_id,
        object_id,
        skill_id,
        ctrl,
        shift,
        Some(target_object_id),
    );
}

/// [`player_cast_think`] for a skill that belongs to an item. The target may be
/// a corpse: the Harvester works on dead monsters.
pub(crate) fn player_item_cast_think(world: &mut World, object_id: i32) {
    let Some(components::combat::Intent(PlayerIntent::CastItemSkill {
        skill_id,
        skill_level,
        item_object_id,
        target_object_id,
    })) = world
        .objects
        .get_component::<components::combat::Intent>(&object_id)
        .copied()
    else {
        return;
    };
    if helpers::is_dead(world, object_id)
        || world
            .objects
            .has_component::<components::combat::Casting>(&object_id)
    {
        return;
    }
    let skill = world
        .data
        .skill_data
        .get(skill_id, skill_level)
        .filter(|_| maybe_position(world, target_object_id).is_some())
        .cloned();
    if let Some(skill) = &skill
        && maybe_move_to_pawn_oid(world, object_id, target_object_id, skill.cast_range)
    {
        return;
    }
    world
        .objects
        .remove_component::<components::combat::Intent>(&object_id);
    position::stop_movement(world, object_id);
    if let Some(skill) = skill
        && let Some(client_id) = helpers::client_for_player(world, object_id)
    {
        crate::game_loop::skills::cast::use_item_skill_on(
            world,
            client_id,
            object_id,
            &skill,
            target_object_id,
            item_object_id,
        );
    }
}

/// The player wants to talk to an NPC that is too far away, so they walk there first.
pub(crate) fn start_interact_intent(world: &mut World, object_id: i32, target_object_id: i32) {
    // A sitting player does not walk to the NPC, so the click does nothing.
    if crate::game_loop::character::sit_stand::is_resting(world, object_id) {
        return;
    }
    stop_follow(world, object_id);
    world.objects.add_components(
        &object_id,
        components::combat::Intent(PlayerIntent::Interact { target_object_id }),
    );
    player_interact_think(world, object_id);
}

/// One tick of a player who walks to an NPC to talk to it. On arrival the click is handled
/// again from the start.
fn player_interact_think(world: &mut World, object_id: i32) {
    let Some(components::combat::Intent(PlayerIntent::Interact { target_object_id })) = world
        .objects
        .get_component::<components::combat::Intent>(&object_id)
        .copied()
    else {
        return;
    };
    if helpers::is_dead(world, object_id)
        || world
            .objects
            .has_component::<components::combat::Casting>(&object_id)
    {
        return;
    }
    // The walk ends when the target is gone. A town map or a signboard is only walked to.
    // The player must click it again to read it.
    let static_object = world
        .objects
        .has_component::<crate::model::static_object::StaticObj>(&target_object_id)
        .then(|| position::maybe_position(world, target_object_id))
        .flatten();
    let target = static_object
        .map(stationary_pawn)
        .or_else(|| combatant(world, target_object_id));
    let Some(target) = target else {
        world
            .objects
            .remove_component::<components::combat::Intent>(&object_id);
        return;
    };
    const INTERACT_APPROACH_RANGE: i32 = 36;
    if maybe_move_to_pawn(
        world,
        object_id,
        target_object_id,
        &target,
        INTERACT_APPROACH_RANGE,
    ) {
        return;
    }
    // On arrival the click is handled again.
    world
        .objects
        .remove_component::<components::combat::Intent>(&object_id);
    position::stop_movement(world, object_id);
    let Some(client_id) = helpers::client_for_player(world, object_id) else {
        return;
    };
    // The walk only looks at the distance on the map. An NPC on another floor can be right
    // above the player and still be too far away, and walking again would never end.
    if super::target::is_too_far_to_open(world, object_id, target_object_id) {
        helpers::send_action_failed(world, client_id);
        return;
    }
    // The player has walked up to the NPC. Attackable targets never come here.
    super::target::interact_with_npc(world, client_id, object_id, target_object_id);
}

/// How close a player must come to pick up an item or talk to an NPC, plus the player's
/// collision radius.
const PICKUP_APPROACH_RANGE: i32 = 36;

/// The player clicked an item on the ground and walks to it.
pub(crate) fn start_pickup_intent(world: &mut World, object_id: i32, item_object_id: i32) {
    // A sitting player cannot pick anything up.
    if crate::game_loop::character::sit_stand::is_resting(world, object_id) {
        if let Some(client_id) = helpers::client_for_player(world, object_id) {
            helpers::send_action_failed(world, client_id);
        }
        return;
    }
    if world
        .objects
        .has_component::<components::combat::Casting>(&object_id)
    {
        if let Some(client_id) = helpers::client_for_player(world, object_id) {
            helpers::send_action_failed(world, client_id);
        }
        return;
    }
    // This replaces what the player was doing, such as an attack.
    stop_follow(world, object_id);
    world.objects.add_components(
        &object_id,
        components::combat::Intent(PlayerIntent::PickUp { item_object_id }),
    );
    // If the player already stands on the item, it is picked up at once.
    player_pickup_think(world, object_id);
}

/// One tick of a player who walks to an item and picks it up on arrival.
fn player_pickup_think(world: &mut World, object_id: i32) {
    let Some(components::combat::Intent(PlayerIntent::PickUp { item_object_id })) = world
        .objects
        .get_component::<components::combat::Intent>(&object_id)
        .copied()
    else {
        return;
    };
    // A player who cannot act or is casting waits and goes on afterwards.
    if helpers::is_dead(world, object_id)
        || world
            .objects
            .has_component::<components::combat::Casting>(&object_id)
    {
        return;
    }
    // Somebody else has picked it up, or it has disappeared.
    let (Some(item_pos), true) = (
        maybe_position(world, item_object_id),
        world
            .objects
            .has_component::<crate::model::components::commerce::GroundItem>(&item_object_id),
    ) else {
        world
            .objects
            .remove_component::<components::combat::Intent>(&object_id);
        return;
    };
    let item = stationary_pawn(item_pos);
    if maybe_move_to_pawn(
        world,
        object_id,
        item_object_id,
        &item,
        PICKUP_APPROACH_RANGE,
    ) {
        return;
    }
    // Picking the item up also stops the walk on the player's client.
    world
        .objects
        .remove_component::<components::combat::Intent>(&object_id);
    position::stop_movement(world, object_id);
    let Some(client_id) = helpers::client_for_player(world, object_id) else {
        return;
    };
    crate::game_loop::items::ground_items::pickup_ground_item(
        world,
        client_id,
        object_id,
        item_object_id,
    );
}

/// Stands in for something without combat stats, such as an item on the ground, when a
/// player walks to it. Only its position is used.
pub(crate) fn stationary_pawn(pos: components::space::Position) -> Combatant {
    Combatant {
        x: pos.x,
        y: pos.y,
        z: pos.z,
        collision_radius: 0.0,
        collision_height: 0.0,
        dead: false,
        accuracy: 0,
        evasion: 0,
        p_atk_spd: 0,
        atk_range: 0,
    }
}

/// The end of a player's swing: the soulshot is charged again, and then the queued order
/// runs. A skill used now therefore has its soulshot.
pub(crate) fn on_player_swing_end(world: &mut World, object_id: i32) {
    if !helpers::is_dead(world, object_id) {
        crate::game_loop::items::recharge_shots(world, object_id, true, false, false);
    }
    run_queued_action(world, object_id);
}

/// Does what the player ordered during a cast or a swing: a skill, a walk and so on. It is
/// checked again like a new click. If the player is still busy or dead, nothing happens and
/// the order stays in the queue.
pub(crate) fn run_queued_action(world: &mut World, object_id: i32) {
    use crate::model::components::combat::{AttackState, Casting, QueuedAction};
    let Some(&action) = world.objects.get_component::<QueuedAction>(&object_id) else {
        return;
    };
    if world.objects.has_component::<Casting>(&object_id)
        || world
            .objects
            .get_component::<AttackState>(&object_id)
            .is_some_and(|st| st.attack_end_tick > world.tick)
        || helpers::is_dead(world, object_id)
    {
        return;
    }
    world.objects.remove_component::<QueuedAction>(&object_id);
    let Some(client_id) = helpers::client_for_player(world, object_id) else {
        return;
    };
    match action {
        QueuedAction::Move { x, y, z } => {
            if crate::game_loop::abnormal::is_movement_disabled(world, object_id) {
                helpers::send_action_failed(world, client_id);
                return;
            }
            let Some(cur) = maybe_position(world, object_id) else {
                return;
            };
            crate::game_loop::space::position::intention_move_to(
                world,
                client_id,
                object_id,
                cur,
                (x, y, z),
                false,
            );
        }
        QueuedAction::Skill {
            skill_id,
            ctrl,
            shift,
        } => {
            crate::game_loop::skills::cast::use_magic(
                world, client_id, object_id, skill_id, ctrl, shift,
            );
        }
        QueuedAction::UseItem { item_object_id } => {
            crate::game_loop::items::use_equipable_item(
                world,
                client_id,
                object_id,
                item_object_id,
            );
        }
    }
}
