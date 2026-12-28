//! CT_0 boats — `managers/BoatManager` sailing `entity/actor/instance/Boat`
//! along the station routes of `data/BoatData.xml` (`world.data.boats`), and
//! the passenger client packets (`RequestGetOnVehicle`,
//! `RequestGetOffVehicle`, `RequestMoveToLocationInVehicle`).
//!
//! A boat sails station to station. At each one `executeStation` runs the
//! station's announcement actions (an action with a wait pauses the station),
//! waits the departure delay, waits for the next station's dock to be free,
//! collects the fare (`Vehicle.payForRide`) and departs for the next station at
//! this station's speeds. Arriving stops the boat and runs the next station
//! 10 ms later.
//!
//! Java moves the boat on the movement task. Here a leg is linear from its
//! departure tick to its arrival tick, and `BoatMove` advances it once a second
//! and carries the passengers along (`Vehicle.updatePosition`).

use tracing::info;

use crate::data::boat_data::{BoatAction, BoatStation};
use crate::enums::ChatType;
use crate::game_loop::character::inventory::send_inventory_update;
use crate::game_loop::helpers::{send_sm_bare_to_player, send_sm_to_player, send_to_player};
use crate::game_loop::net::broadcast;
use crate::game_loop::space::position::{maybe_position, region_cell_of, set_position};
use crate::game_loop::space::{visibility, zones};
use crate::geo::distance::dist3d_xyz;
use crate::model::boat::{Boat, InVehicle};
use crate::model::components::space::{Position, RegionCell};
use crate::network::server_packets as sp;
use crate::scheduler::{ScheduledTask, ms_to_ticks};
use crate::session::ClientSession;
use crate::world::{World, region_of, regions_adjacent};

/// The `CreatureSay` sender id of every boat announcement
/// (`BoatManager.BOAT_TALKER_ID`).
const BOAT_TALKER_ID: i32 = 801;
/// `BoatManager.BUSY_RETRY_DELAY` — how often a boat re-checks a busy dock.
const BUSY_RETRY_DELAY_MS: u64 = 5000;
/// `BoatManager.BUSY_SHOUT_RESET` — retries after which the busy message is
/// shouted again.
const BUSY_SHOUT_RESET: i32 = 35;
/// `Vehicle.moveToNextRoutePoint`'s `runEngine(10)` once a leg ends.
const ENGINE_AFTER_ARRIVAL_MS: u64 = 10;
/// How often a sailing boat's position (and its passengers') is advanced.
const MOVE_STEP_MS: u64 = 1000;
/// `payForRide`'s `forEachVisibleObjectInRange(this, Player.class, 1000)`, and
/// the 1000-unit reach of `RequestGetOnVehicle`/`RequestGetOffVehicle`.
const BOAT_RANGE: f64 = 1000.0;

/// CT_0 `Player.isInBoat()` (also `isInVehicle()`: boats are the only
/// vehicles): the player is a passenger of a boat.
pub(crate) fn is_in_boat(world: &World, player: i32) -> bool {
    world
        .objects
        .has_component::<crate::model::boat::InVehicle>(&player)
}

/// `BoatManager()` — spawn one boat per `BoatData` route at its first station
/// and start its engine after the route's initial delay.
pub(crate) fn spawn_boats(world: &mut World) {
    let count = world.data.boats.boats.len();
    if count == 0 {
        return;
    }
    for holder in 0..count {
        spawn_boat(world, holder);
    }
    info!("BoatManager: Spawned {count} boats.");
}

/// `BoatManager.createBoat` + the route registration for the `BoatData` route
/// at `holder`: the boat appears at station 0 with the route's heading, holds
/// that station's dock and runs its engine after `initialDelay`. Returns the
/// boat's object id.
pub(crate) fn spawn_boat(world: &mut World, holder: usize) -> i32 {
    let h = &world.data.boats.boats[holder];
    let (heading, initial_delay) = (h.heading, h.initial_delay);
    let spawn = &h.stations[0];
    let (x, y, z, dock) = (spawn.x, spawn.y, spawn.z, spawn.dock_id);

    let oid = world.next_npc_object_id;
    world.next_npc_object_id += 1;
    let mut boat = Boat::moored(holder, dock);
    boat.destination = (x, y, z);
    world.objects.spawn(
        oid,
        (
            boat,
            Position { x, y, z, heading },
            RegionCell(region_of(x, y)),
        ),
    );
    world.boats.push(oid);
    // `spawnMe` → `Boat.sendInfo` to everyone already in view.
    broadcast::broadcast_near_region(
        world,
        region_of(x, y),
        &sp::vehicle_info(oid, x, y, z, heading),
    );
    schedule_engine(world, oid, initial_delay.max(0) as u64);
    oid
}

/// `Vehicle.runEngine(delay)`.
fn schedule_engine(world: &mut World, boat_oid: i32, delay_ms: u64) {
    world.scheduler.schedule(
        world.tick + ms_to_ticks(delay_ms),
        ScheduledTask::BoatEngine {
            boat_object_id: boat_oid,
        },
    );
}

/// `BoatManager.executeStation` — run the boat's current station one step:
/// the pending announcement actions, the departure delay, the wait for the
/// next dock, then the fare and the departure. Driven by `BoatEngine`.
pub(crate) fn execute_station(world: &mut World, boat_oid: i32) {
    let Some(mut boat) = world.objects.get_component::<Boat>(&boat_oid).copied() else {
        return;
    };
    let Some(holder) = world.data.boats.boats.get(boat.holder) else {
        return;
    };
    let station_count = holder.stations.len();
    let station = holder.stations[boat.station].clone();
    let next_index = (boat.station + 1) % station_count;
    let next = holder.stations[next_index].clone();
    let points = holder.broadcast_points.clone();

    // Arrival handling: Java points the boat's oust location at the station's
    // kick point here. Its only reader is `Boat.oustPlayer` on `deleteMe`,
    // which neither a boat nor a passenger logout reaches before the save.
    boat.arriving = false;

    // Announcement actions.
    while let Some(action) = station.actions.get(boat.action).cloned() {
        boat.action += 1;
        broadcast_action(world, boat_oid, &points, &station, &action);
        if action.wait > 0 {
            store(world, boat_oid, boat);
            schedule_engine(world, boat_oid, action.wait as u64);
            return;
        }
    }

    // Departure delay.
    if !boat.waited_depart_delay && station.depart_delay > 0 {
        boat.waited_depart_delay = true;
        store(world, boat_oid, boat);
        schedule_engine(world, boat_oid, station.depart_delay as u64);
        return;
    }

    // Wait until the next dock is freed by the other boat.
    if next.dock_id > 0
        && dock_occupant(world, next.dock_id).is_some_and(|occupant| occupant != boat_oid)
    {
        boat.shout_count += 1;
        if boat.shout_count > BUSY_SHOUT_RESET {
            boat.shout_count = 1;
        }
        if boat.shout_count == 1 && station.busy_message_id > 0 {
            let say =
                sp::creature_say_system(ChatType::Boat, BOAT_TALKER_ID, station.busy_message_id);
            broadcast_packets(world, &points, &[say]);
        }
        store(world, boat_oid, boat);
        schedule_engine(world, boat_oid, BUSY_RETRY_DELAY_MS);
        return;
    }

    // Depart to the next station.
    boat.shout_count = 0;
    if station.dock_id > 0 && boat.dock == station.dock_id {
        boat.dock = 0;
    }
    if next.dock_id > 0 {
        boat.dock = next.dock_id;
    }
    store(world, boat_oid, boat);

    if let Some((ticket_id, x, y, z)) = station.ticket.filter(|t| t.0 > 0) {
        pay_for_ride(world, boat_oid, ticket_id, (x, y, z));
    } else if let Some(kick) = station.kick {
        pay_for_ride(world, boat_oid, 0, kick);
    }

    // `BoatRoute.departTo`.
    if let Some(b) = world.objects.get_component_mut::<Boat>(&boat_oid) {
        b.station = next_index;
        b.action = 0;
        b.arriving = true;
        b.waited_depart_delay = false;
    }
    sail_to(
        world,
        boat_oid,
        (next.x, next.y, next.z),
        station.move_speed,
        station.rotation_speed,
    );
}

fn store(world: &mut World, boat_oid: i32, boat: Boat) {
    if let Some(b) = world.objects.get_component_mut::<Boat>(&boat_oid) {
        *b = boat;
    }
}

/// `BoatManager._docks.get(dockId)` — the boat holding `dock_id`, if any.
fn dock_occupant(world: &World, dock_id: i32) -> Option<i32> {
    world.boats.iter().copied().find(|oid| {
        world
            .objects
            .get_component::<Boat>(oid)
            .is_some_and(|b| b.dock == dock_id)
    })
}

/// `BoatManager.broadcastAction` — the station's horn (when it has one) and
/// its one or two system-message announcements, heard around the route's
/// broadcast points.
fn broadcast_action(
    world: &World,
    boat_oid: i32,
    points: &[(i32, i32, i32)],
    station: &BoatStation,
    action: &BoatAction,
) {
    let mut packets = Vec::with_capacity(3);
    if let Some(sound) = &action.sound {
        packets.push(sp::play_ship_sound(
            sound, boat_oid, station.x, station.y, station.z,
        ));
    }
    packets.push(sp::creature_say_system(
        ChatType::Boat,
        BOAT_TALKER_ID,
        action.message_id,
    ));
    if action.message_id2 > 0 {
        packets.push(sp::creature_say_system(
            ChatType::Boat,
            BOAT_TALKER_ID,
            action.message_id2,
        ));
    }
    broadcast_packets(world, points, &packets);
}

/// `BoatManager.broadcastPackets` — every online player within
/// `BoatBroadcastRadius` (2D) of the route's first or second broadcast point.
fn broadcast_packets(world: &World, points: &[(i32, i32, i32)], packets: &[Vec<u8>]) {
    let Some(&first) = points.first() else {
        return;
    };
    let second = points.get(1).copied().unwrap_or(first);
    let radius = world.cfg.general.boat_broadcast_radius as f64;
    let radius_sq = radius * radius;
    let near = |(px, py): (i32, i32), (bx, by, _): (i32, i32, i32)| {
        let (dx, dy) = ((px - bx) as f64, (py - by) as f64);
        dx * dx + dy * dy < radius_sq
    };
    for player in world.in_game_player_oids() {
        let Some(p) = maybe_position(world, player) else {
            continue;
        };
        if near((p.x, p.y), first) || near((p.x, p.y), second) {
            for packet in packets {
                send_to_player(world, player, packet.clone());
            }
        }
    }
}

/// `Vehicle.payForRide(itemId, 1, oustX, oustY, oustZ)`: every player aboard
/// within 1000 units pays one ticket and becomes a passenger. Without the
/// ticket they are told so, shown getting off and put ashore at `oust`. A
/// ticket id of 0 (a kick point but no fare) only registers the passengers.
fn pay_for_ride(world: &mut World, boat_oid: i32, ticket_id: i32, oust: (i32, i32, i32)) {
    let Some(boat_pos) = maybe_position(world, boat_oid) else {
        return;
    };
    for player in riders_of(world, boat_oid) {
        let in_range = maybe_position(world, player).is_some_and(|p| {
            dist3d_xyz(p.x, p.y, p.z, boat_pos.x, boat_pos.y, boat_pos.z) <= BOAT_RANGE
        });
        if !in_range {
            continue;
        }
        if ticket_id > 0 {
            let changes = crate::game_loop::items::destroy_item_by_id(world, player, ticket_id, 1);
            if changes.is_empty() {
                send_sm_bare_to_player(
                    world,
                    player,
                    sp::sm_ids::YOU_DO_NOT_POSSESS_THE_CORRECT_TICKET_TO_BOARD_THE_BOAT,
                );
                // The client still counts the player as aboard unless it is
                // told the player got off.
                let off = sp::get_off_vehicle(player, boat_oid, oust.0, oust.1, oust.2);
                broadcast::broadcast_including_self(world, player, &off);
                // `teleToLocation(…, true)`, which also takes them off the boat.
                crate::game_loop::combat::death::teleport_player_scattered(
                    world, player, oust.0, oust.1, oust.2,
                );
                continue;
            }
            // `destroyItem(FEE, ticket, 1, this, true)`.
            send_inventory_update(world, player, changes);
            send_sm_to_player(
                world,
                player,
                sp::sm_ids::S1_HAS_DISAPPEARED,
                &[sp::SmParam::ItemName(ticket_id)],
            );
        }
        // `addPassenger`.
        if let Some(v) = world.objects.get_component_mut::<InVehicle>(&player) {
            v.passenger = true;
        }
    }
}

/// Every player aboard `boat_oid` (`isInBoat() && getBoat() == this`).
fn riders_of(world: &mut World, boat_oid: i32) -> Vec<i32> {
    let mut riders = Vec::new();
    world
        .objects
        .for_each_mut::<(&crate::model::Player, &InVehicle)>(|(p, v)| {
            if v.boat_object_id == boat_oid {
                riders.push(p.object_id);
            }
        });
    riders
}

/// `Vehicle.executePath` with the one point to the next station →
/// `BoatAI.moveTo`: a boat setting off from a standstill announces
/// `VehicleStarted(1)`, turns toward the station and broadcasts the
/// `VehicleDeparture` the client animates.
fn sail_to(
    world: &mut World,
    boat_oid: i32,
    destination: (i32, i32, i32),
    move_speed: i32,
    rotation_speed: i32,
) {
    let Some(cur) = maybe_position(world, boat_oid) else {
        return;
    };
    let Some(mut boat) = world.objects.get_component::<Boat>(&boat_oid).copied() else {
        return;
    };
    if move_speed > 0 {
        boat.move_speed = move_speed;
    }
    if rotation_speed > 0 {
        boat.rotation_speed = rotation_speed;
    }
    if !boat.moving {
        broadcast::broadcast_from(world, boat_oid, &sp::vehicle_started(boat_oid, 1));
    }
    let (dx, dy, dz) = destination;
    let distance = dist3d_xyz(cur.x, cur.y, cur.z, dx, dy, dz);
    let travel_ms = (distance / boat.move_speed.max(1) as f64 * 1000.0) as u64;
    boat.moving = true;
    boat.origin = (cur.x, cur.y, cur.z);
    boat.destination = destination;
    boat.depart_tick = world.tick;
    boat.arrive_tick = world.tick + ms_to_ticks(travel_ms);
    store(world, boat_oid, boat);
    if distance > 1.0
        && let Some(p) = world.objects.get_component_mut::<Position>(&boat_oid)
    {
        p.heading = heading_toward(cur.x, cur.y, dx, dy);
    }
    let departure =
        sp::vehicle_departure(boat_oid, boat.move_speed, boat.rotation_speed, dx, dy, dz);
    broadcast::broadcast_from(world, boat_oid, &departure);
    schedule_move_step(world, boat_oid, boat.arrive_tick);
}

fn schedule_move_step(world: &mut World, boat_oid: i32, arrive_tick: u64) {
    let at = (world.tick + ms_to_ticks(MOVE_STEP_MS)).min(arrive_tick);
    world.scheduler.schedule(
        at,
        ScheduledTask::BoatMove {
            boat_object_id: boat_oid,
        },
    );
}

/// The `BoatMove` task: advance a sailing boat to where it is now on its leg,
/// carrying its passengers; at the end of the leg the boat stops.
pub(crate) fn handle_move(world: &mut World, boat_oid: i32) {
    let Some(boat) = world.objects.get_component::<Boat>(&boat_oid).copied() else {
        return;
    };
    if !boat.moving {
        return;
    }
    relocate(world, boat_oid, boat.position_at(world.tick));
    if world.tick >= boat.arrive_tick {
        arrive(world, boat_oid);
    } else {
        schedule_move_step(world, boat_oid, boat.arrive_tick);
    }
}

/// The end of a leg: `Vehicle.moveToNextRoutePoint` finds the path done and
/// runs the engine 10 ms later, then `BoatAI.clientStoppedMoving` broadcasts
/// `VehicleStarted(0)` and the `VehicleInfo` that pins the stop.
fn arrive(world: &mut World, boat_oid: i32) {
    if let Some(b) = world.objects.get_component_mut::<Boat>(&boat_oid) {
        b.moving = false;
    }
    schedule_engine(world, boat_oid, ENGINE_AFTER_ARRIVAL_MS);
    let Some(p) = maybe_position(world, boat_oid) else {
        return;
    };
    broadcast::broadcast_from(world, boat_oid, &sp::vehicle_started(boat_oid, 0));
    broadcast::broadcast_from(
        world,
        boat_oid,
        &sp::vehicle_info(boat_oid, p.x, p.y, p.z, p.heading),
    );
}

/// Move the boat to `(x, y, z)`: re-index its region (describing it to the
/// players it comes into view of, deleting it for those it leaves), then
/// `Vehicle.updatePosition` — every passenger stands where the boat is.
fn relocate(world: &mut World, boat_oid: i32, (x, y, z): (i32, i32, i32)) {
    let old = region_cell_of(world, boat_oid);
    set_position(world, boat_oid, (x, y, z));
    let new = region_of(x, y);
    if let Some(old) = old
        && old != new
    {
        if let Some(cell) = world.objects.get_component_mut::<RegionCell>(&boat_oid) {
            cell.0 = new;
        }
        let entering: Vec<i32> = world
            .in_game_players_visible_from(new)
            .filter(|&p| region_cell_of(world, p).is_some_and(|r| !regions_adjacent(old, r)))
            .collect();
        let leaving: Vec<i32> = world
            .in_game_players_visible_from(old)
            .filter(|&p| region_cell_of(world, p).is_some_and(|r| !regions_adjacent(new, r)))
            .collect();
        for player in entering {
            for packet in boat_info_packets(world, boat_oid) {
                send_to_player(world, player, packet);
            }
        }
        for player in leaving {
            send_to_player(world, player, sp::delete_object(boat_oid));
        }
    }
    for player in riders_of(world, boat_oid) {
        let passenger = world
            .objects
            .get_component::<InVehicle>(&player)
            .is_some_and(|v| v.passenger);
        if !passenger {
            continue;
        }
        set_position(world, player, (x, y, z));
        visibility::update_region(world, player);
        zones::revalidate_zone(world, player, false);
    }
}

/// `Boat.sendInfo` (`VehicleInfo`) followed by `BoatAI.describeStateToPlayer`
/// (`VehicleDeparture` while under way) — what a player is told about a boat
/// that comes into view.
fn boat_info_packets(world: &World, boat_oid: i32) -> Vec<Vec<u8>> {
    let (Some(boat), Some(p)) = (
        world.objects.get_component::<Boat>(&boat_oid),
        maybe_position(world, boat_oid),
    ) else {
        return Vec::new();
    };
    let mut packets = vec![sp::vehicle_info(boat_oid, p.x, p.y, p.z, p.heading)];
    if boat.moving {
        let (x, y, z) = boat.destination;
        packets.push(sp::vehicle_departure(
            boat_oid,
            boat.move_speed,
            boat.rotation_speed,
            x,
            y,
            z,
        ));
    }
    packets
}

/// Describe every boat visible from `region` to a player entering the world
/// or arriving there.
pub(in crate::game_loop) fn send_boats_in_view(
    world: &World,
    session: &ClientSession,
    region: (i32, i32),
) {
    for &boat_oid in &world.boats {
        if region_cell_of(world, boat_oid).is_some_and(|r| regions_adjacent(region, r)) {
            for packet in boat_info_packets(world, boat_oid) {
                session.send(packet);
            }
        }
    }
}

/// The boat half of a player's region change from `old` to `new`: describe the
/// boats coming into view, delete the ones going out of it.
pub(in crate::game_loop) fn send_boat_view_deltas(
    world: &World,
    session: &ClientSession,
    old: (i32, i32),
    new: (i32, i32),
) {
    for &boat_oid in &world.boats {
        let Some(r) = region_cell_of(world, boat_oid) else {
            continue;
        };
        match (regions_adjacent(old, r), regions_adjacent(new, r)) {
            (false, true) => {
                for packet in boat_info_packets(world, boat_oid) {
                    session.send(packet);
                }
            }
            (true, false) => session.send(sp::delete_object(boat_oid)),
            _ => {}
        }
    }
}

/// A boat's `(x, y, z, moving)`, if the object is a boat.
fn boat_state(world: &World, boat_oid: i32) -> Option<(i32, i32, i32, bool)> {
    let moving = world.objects.get_component::<Boat>(&boat_oid)?.moving;
    let p = world.objects.get_component::<Position>(&boat_oid)?;
    Some((p.x, p.y, p.z, moving))
}

/// `isInsideRadius3D(x, y, z, 1000)` for a player.
fn within_boat_range(world: &World, player: i32, (x, y, z): (i32, i32, i32)) -> bool {
    maybe_position(world, player).is_some_and(|p| dist3d_xyz(p.x, p.y, p.z, x, y, z) < BOAT_RANGE)
}

/// Whether the player is on this boat already, or may step onto it: it exists,
/// is stopped and is within 1000 units.
fn may_be_aboard(world: &World, player: i32, aboard: Option<InVehicle>, boat_oid: i32) -> bool {
    let Some((x, y, z, moving)) = boat_state(world, boat_oid) else {
        return false;
    };
    match aboard {
        Some(v) => v.boat_object_id == boat_oid,
        None => !moving && within_boat_range(world, player, (x, y, z)),
    }
}

fn action_failed(world: &World, player: i32) {
    send_to_player(world, player, sp::action_failed());
}

/// `RequestGetOnVehicle`: board the boat at deck position `pos`. Someone
/// already aboard may only re-board the same boat; anyone else needs the boat
/// to exist, be stopped and be within 1000 units. The boarded player stands
/// where the boat is and counts as inside a peace zone.
pub(crate) fn get_on(world: &mut World, player: i32, boat_oid: i32, pos: (i32, i32, i32)) {
    let aboard = world.objects.get_component::<InVehicle>(&player).copied();
    if !may_be_aboard(world, player, aboard, boat_oid) {
        action_failed(world, player);
        return;
    }
    let Some((bx, by, bz, _)) = boat_state(world, boat_oid) else {
        return;
    };
    world.objects.add_components(
        &player,
        InVehicle {
            boat_object_id: boat_oid,
            seat_x: pos.0,
            seat_y: pos.1,
            seat_z: pos.2,
            passenger: aboard.is_some_and(|v| v.passenger),
        },
    );
    let on = sp::get_on_vehicle(player, boat_oid, pos.0, pos.1, pos.2);
    broadcast::broadcast_including_self(world, player, &on);
    set_position(world, player, (bx, by, bz));
    visibility::update_region(world, player);
    zones::revalidate_zone(world, player, true);
}

/// `RequestGetOffVehicle`: step off the boat onto `exit`. Only from the boat
/// the player is on, while it is stopped, and to a point within 1000 units.
pub(crate) fn get_off(world: &mut World, player: i32, boat_oid: i32, exit: (i32, i32, i32)) {
    let Some(aboard) = world.objects.get_component::<InVehicle>(&player).copied() else {
        action_failed(world, player);
        return;
    };
    let boat_moving = boat_state(world, boat_oid).is_some_and(|(_, _, _, moving)| moving);
    if aboard.boat_object_id != boat_oid || boat_moving || !within_boat_range(world, player, exit) {
        action_failed(world, player);
        return;
    }
    let heading = maybe_position(world, player).map_or(0, |p| p.heading);
    let stop = sp::stop_move_in_vehicle(
        player,
        boat_oid,
        aboard.seat_x,
        aboard.seat_y,
        aboard.seat_z,
        heading,
    );
    broadcast::broadcast_including_self(world, player, &stop);
    world.objects.remove_component::<InVehicle>(&player);
    action_failed(world, player);
    let off = sp::get_off_vehicle(player, boat_oid, exit.0, exit.1, exit.2);
    broadcast::broadcast_including_self(world, player, &off);
    set_position(world, player, exit);
    visibility::update_region(world, player);
    zones::revalidate_zone(world, player, true);
}

/// `RequestMoveToLocationInVehicle`: the player walks on a boat's deck from
/// `origin` to `dest` (both relative to the boat). Someone ashore boards with
/// it only where [`get_on`] would let them, and a move naming another boat than
/// the one the player is on is refused. CT_0's `setVehicle` puts them on any
/// boat unchecked, so a forged packet could reach a ferry across the world and
/// count as inside a peace zone on the way.
pub(crate) fn move_in_vehicle(
    world: &mut World,
    player: i32,
    boat_oid: i32,
    dest: (i32, i32, i32),
    origin: (i32, i32, i32),
) {
    // `PlayerConfig.PLAYER_MOVEMENT_BLOCK_TIME` has no `notMoveUntil` here to
    // check: the NPC-dialog movement block is not ported.
    let aboard = world.objects.get_component::<InVehicle>(&player).copied();
    if dest == origin {
        // `StopMoveInVehicle(player, _boatId)` reports the stored deck spot.
        if let Some(v) = aboard {
            let heading = maybe_position(world, player).map_or(0, |p| p.heading);
            let stop =
                sp::stop_move_in_vehicle(player, boat_oid, v.seat_x, v.seat_y, v.seat_z, heading);
            send_to_player(world, player, stop);
        }
        return;
    }
    let mid_swing = world
        .objects
        .get_component::<crate::model::components::combat::AttackState>(&player)
        .is_some_and(|st| st.attack_end_tick > world.tick);
    if mid_swing
        && crate::game_loop::combat::ranged::equipped_weapon_type(world, player)
            == Some(crate::data::item_data::kinds::WeaponType::Bow)
    {
        action_failed(world, player);
        return;
    }
    if crate::game_loop::character::sit_stand::is_sitting(world, player)
        || crate::game_loop::abnormal::is_movement_disabled(world, player)
    {
        action_failed(world, player);
        return;
    }
    if crate::game_loop::servitor::pet::pet_of(world, player).is_some()
        || crate::game_loop::servitor::servitor_of(world, player).is_some()
    {
        send_sm_bare_to_player(
            world,
            player,
            sp::sm_ids::YOU_SHOULD_RELEASE_YOUR_PET_OR_SERVITOR_SO_THAT_IT_DOES_NOT_FALL_OFF_OF_THE_BOAT_AND_DROWN,
        );
        action_failed(world, player);
        return;
    }
    if !may_be_aboard(world, player, aboard, boat_oid) {
        action_failed(world, player);
        return;
    }
    world.objects.add_components(
        &player,
        InVehicle {
            boat_object_id: boat_oid,
            seat_x: dest.0,
            seat_y: dest.1,
            seat_z: dest.2,
            passenger: aboard.is_some_and(|v| v.boat_object_id == boat_oid && v.passenger),
        },
    );
    let mov = sp::move_to_location_in_vehicle(player, boat_oid, dest, origin);
    broadcast::broadcast_including_self(world, player, &mov);
}

/// L2 heading (`0..65536`) from `(x1,y1)` toward `(x2,y2)`
/// (`LocationUtil.calculateHeadingFrom`).
fn heading_toward(x1: i32, y1: i32, x2: i32, y2: i32) -> i32 {
    let angle = ((y2 - y1) as f64).atan2((x2 - x1) as f64);
    let units = angle / std::f64::consts::TAU * 65536.0;
    (units as i32).rem_euclid(65536)
}

/// `RequestGetOnVehicle` / `RequestGetOffVehicle`: `boatId` and an `(x, y, z)`
/// — the deck position when boarding, the landing point when leaving.
pub(crate) fn handle_get_on_off_vehicle(
    world: &mut World,
    client_id: u32,
    body: &[u8],
    boarding: bool,
) {
    let Some(player) = world.player_oid(client_id) else {
        return;
    };
    let mut r = commons::network::PacketReader::new(body);
    let Some([boat_oid, x, y, z]) = r.read_i32_array::<4>() else {
        return;
    };
    if boarding {
        get_on(world, player, boat_oid, (x, y, z));
    } else {
        get_off(world, player, boat_oid, (x, y, z));
    }
}

/// `RequestMoveToLocationInVehicle`: `boatId`, target `(x, y, z)`, origin
/// `(x, y, z)`, the points relative to the boat.
pub(crate) fn handle_move_in_vehicle(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(player) = world.player_oid(client_id) else {
        return;
    };
    let mut r = commons::network::PacketReader::new(body);
    let Some([boat_oid, tx, ty, tz, ox, oy, oz]) = r.read_i32_array::<7>() else {
        return;
    };
    move_in_vehicle(world, player, boat_oid, (tx, ty, tz), (ox, oy, oz));
}
