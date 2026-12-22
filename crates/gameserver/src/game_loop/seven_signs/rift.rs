//! The Dimensional Rift (CT_0 `DimensionalRiftManager`, `DimensionalRift`,
//! `DimensionalRiftRoom`, the `Rift` bypass handler and the rift checks of
//! `Party`, `Player`, `EnterWorld` and the party packets).
//!
//! A party leader talks to a rift post in the waiting room; every member pays
//! the area's Dimensional Fragments and the party lands in a free room of the
//! area. Its monsters appear 10 seconds later. Every 8 to 10 minutes (half as
//! long again in a boss room) the party moves to another room, until it has
//! seen `MaxRiftJumps` rooms; then it goes back to the waiting room. The
//! leader can also jump once early or give up through a Guardian of the
//! Border. A party that changes, or whose members are all dead at a jump,
//! goes back too.

use std::collections::BTreeMap;

use models::entity;
use tracing::{info, warn};

use crate::game_loop::character::inventory;
use crate::game_loop::combat::death::restart::teleport_player;
use crate::game_loop::helpers;
use crate::game_loop::npc;
use crate::game_loop::quests::QuestCtx;
use crate::model::Player;
use crate::model::components::social::PartyRef;
use crate::model::components::space::Position;
use crate::model::npc::Npc;
use crate::model::rift::{
    DIMENSIONAL_FRAGMENT, RiftRoom, RiftRun, RiftTimer, RoomSpawn, WAITING_AREA, WAITING_ROOM,
    WHOLE_RIFT,
};
use crate::network::server_packets;
use crate::scheduler::ScheduledTask;
use crate::world::World;

const HTML_DIR: &str = "data/html/seven_signs/rift/";
const RIFT_QUEST: &str = "Q00635_IntoTheDimensionalRift";
/// Monsters stand at least this far inside their room's walls.
const SPAWN_MARGIN: i32 = 128;
/// The earthquake comes this long before a jump.
const EARTHQUAKE_LEAD_MS: i64 = 7_000;
const EARTHQUAKE_INTENSITY: i32 = 65;
const EARTHQUAKE_DURATION: i32 = 9;
const RIFT_FULL: &str = "Rift is full. Try later.";
const CANNOT_LEAVE_PARTY: &str = "You can't exit party when you are in Dimensional Rift.";
const CANNOT_DISMISS: &str = "You can't dismiss party member when you are in Dimensional Rift.";
const CANNOT_INVITE: &str = "You cannot invite a player when you are in the Dimensional Rift.";

// --- loading ------------------------------------------------------------------

/// CT_0 `loadRooms` and `loadSpawns`: the rooms come from the database, and
/// each monster of `DimensionalRift.xml` gets a random place in its room.
pub(crate) fn apply_loaded(world: &mut World, rows: Vec<entity::dimensional_rift::Model>) {
    let mut rooms: BTreeMap<u8, BTreeMap<u8, RiftRoom>> = BTreeMap::new();
    for row in rows {
        let room = RiftRoom {
            area: row.r#type as u8,
            id: row.room_id as u8,
            x_min: row.x_min,
            x_max: row.x_max,
            y_min: row.y_min,
            y_max: row.y_max,
            z_min: row.z_min,
            z_max: row.z_max,
            teleport: (row.x_t, row.y_t, row.z_t),
            is_boss_room: row.boss > 0,
            spawns: Vec::new(),
            party_inside: false,
            generation: 0,
        };
        rooms.entry(room.area).or_default().insert(room.id, room);
    }
    let room_count: usize = rooms.values().map(BTreeMap::len).sum();
    info!(
        "DimensionalRiftManager: Loaded {} room types with {room_count} rooms.",
        rooms.len()
    );
    world.rift.rooms = rooms;
    let (mut placed, mut errors) = (0, 0);
    for line in world.data.dimensional_rift.spawns.clone() {
        let Some(room) = world.rift.room(line.area, line.room) else {
            warn!(
                "DimensionalRiftManager: Room {} in Type {} not found!",
                line.room, line.area
            );
            errors += line.count;
            continue;
        };
        let (x_min, x_max) = (room.x_min + SPAWN_MARGIN, room.x_max - SPAWN_MARGIN);
        let (y_min, y_max) = (room.y_min + SPAWN_MARGIN, room.y_max - SPAWN_MARGIN);
        let z = room.teleport.2;
        for _ in 0..line.count {
            let spawn = RoomSpawn {
                npc_id: line.npc_id,
                x: x_min + world.roll(x_max - x_min + 1),
                y: y_min + world.roll(y_max - y_min + 1),
                z,
                respawn_ms: i64::from(line.respawn_seconds) * 1000,
                oid: None,
            };
            if let Some(room) = world.rift.room_mut(line.area, line.room) {
                room.spawns.push(spawn);
                placed += 1;
            }
        }
    }
    info!("DimensionalRiftManager: Loaded {placed} dimensional rift spawns, {errors} errors.");
}

// --- where players stand ----------------------------------------------------------

fn position_of(world: &World, player: i32) -> Option<(i32, i32, i32)> {
    world
        .objects
        .get_component::<Position>(&player)
        .map(|p| (p.x, p.y, p.z))
}

/// CT_0 `checkIfInPeaceZone`: inside the waiting room.
pub(crate) fn is_in_waiting_room(world: &World, (x, y, z): (i32, i32, i32)) -> bool {
    world
        .rift
        .room(WAITING_AREA, WAITING_ROOM)
        .is_some_and(|room| room.contains(x, y, z))
}

/// CT_0 `checkIfInRiftZone(…, false)`: inside the rift but not in the
/// waiting room.
pub(crate) fn is_in_rooms(world: &World, (x, y, z): (i32, i32, i32)) -> bool {
    world
        .rift
        .room(WAITING_AREA, WHOLE_RIFT)
        .is_some_and(|room| room.contains(x, y, z))
        && !is_in_waiting_room(world, (x, y, z))
}

fn party_of(world: &World, player: i32) -> Option<u32> {
    world
        .objects
        .get_component::<PartyRef>(&player)
        .map(|&PartyRef(id)| id)
}

fn members_of(world: &World, party_id: u32) -> Vec<i32> {
    world
        .parties
        .get(&party_id)
        .map(|p| p.members.clone())
        .unwrap_or_default()
}

/// CT_0 `Party.isInDimensionalRift`, for the player's party.
pub(crate) fn is_party_in_rift(world: &World, player: i32) -> bool {
    party_of(world, player).is_some_and(|id| world.rift.runs.contains_key(&id))
}

// --- the bypass -------------------------------------------------------------------

/// CT_0 `Rift.onCommand`: `EnterRift <area>`, `ChangeRiftRoom` and
/// `ExitRift`, from any NPC. Returns false for anything else.
pub(crate) fn npc_bypass(
    world: &mut World,
    client_id: u32,
    player: i32,
    npc: i32,
    command: &str,
) -> bool {
    let lower = command.to_lowercase();
    if lower.starts_with("enterrift") {
        // Java `Byte.parseByte(command.substring(10))`.
        let Some(area) = command.get(10..).and_then(|s| s.parse::<u8>().ok()) else {
            return false;
        };
        start(world, client_id, player, npc, area);
        return true;
    }
    let change_room = lower.starts_with("changeriftroom");
    if !change_room && !lower.starts_with("exitrift") {
        return false;
    }
    let talk = Talk {
        client_id,
        player,
        npc,
    };
    match party_of(world, player).filter(|id| world.rift.runs.contains_key(id)) {
        Some(party_id) if change_room => manual_teleport(world, &talk, party_id),
        Some(party_id) => manual_exit(world, &talk, party_id),
        None => handle_cheat(world, &talk),
    }
    true
}

struct Talk {
    client_id: u32,
    player: i32,
    npc: i32,
}

/// CT_0 `showHtmlFile`, with `%count%` for the pages that have it.
fn show_page(world: &World, talk: &Talk, file: &str, count: Option<i64>) {
    let path = format!("{}{HTML_DIR}{file}", world.data.root);
    let npc_name = world
        .objects
        .get_component::<Npc>(&talk.npc)
        .and_then(|n| world.data.npc_data.get(n.npc_id))
        .map(|t| t.name.clone())
        .unwrap_or_default();
    let mut html = crate::data::htm_cache::read_htm_for(world, talk.player, path)
        .unwrap_or_else(|| {
            format!("<html><body>My Text is missing:<br>{HTML_DIR}{file}</body></html>")
        })
        .replace("%npc_name%", &npc_name)
        .replace("%objectId%", &talk.npc.to_string());
    if let Some(count) = count {
        html = html.replace("%count%", &count.to_string());
    }
    helpers::send_to_client(
        world,
        talk.client_id,
        server_packets::npc_html_message(talk.npc, &html),
    );
}

/// CT_0 `handleCheat`: a rift link used from outside the rift, or a second
/// entry, is punished unless the player is a GM.
fn handle_cheat(world: &mut World, talk: &Talk) {
    show_page(world, talk, "Cheater.htm", None);
    if helpers::is_gm(world, talk.player) {
        return;
    }
    let name = crate::game_loop::social::char_names::char_name_by_id(world, talk.player);
    warn!("{name} was cheating in dimension rift area!");
    let message = format!("Warning!! Character {name} tried to cheat in dimensional rift.");
    let punishment = world.cfg.general.default_punish;
    crate::game_loop::moderation::punishment::handle_illegal_player_action(
        world,
        talk.player,
        &message,
        punishment,
    );
}

/// CT_0 `isAllowedEnter`: one room of the area always stays free.
fn is_allowed_enter(world: &World, area: u8) -> bool {
    let Some(rooms) = world.rift.rooms.get(&area) else {
        return false;
    };
    let taken = rooms.values().filter(|r| r.party_inside).count();
    taken + 1 < rooms.len()
}

/// CT_0 `getFreeRooms`.
fn free_rooms(world: &World, area: u8) -> Vec<u8> {
    world.rift.rooms.get(&area).map_or_else(Vec::new, |rooms| {
        rooms
            .values()
            .filter(|r| !r.party_inside)
            .map(|r| r.id)
            .collect()
    })
}

/// CT_0 `DimensionalRiftManager.start`.
fn start(world: &mut World, client_id: u32, player: i32, npc: i32, area: u8) {
    let talk = Talk {
        client_id,
        player,
        npc,
    };
    let Some(party_id) = party_of(world, player) else {
        show_page(world, &talk, "NoParty.htm", None);
        return;
    };
    let members = members_of(world, party_id);
    if members.first() != Some(&player) {
        show_page(world, &talk, "NotPartyLeader.htm", None);
        return;
    }
    if world.rift.runs.contains_key(&party_id) {
        handle_cheat(world, &talk);
        return;
    }
    let min_party_size = world.cfg.general.rift.min_party_size;
    if members.len() < min_party_size {
        show_page(world, &talk, "SmallParty.htm", Some(min_party_size as i64));
        return;
    }
    // CT_0 throws on an area it has no fee for.
    let Some(&cost) = usize::from(area)
        .checked_sub(1)
        .and_then(|index| world.cfg.general.rift.enter_costs.get(index))
    else {
        return;
    };
    if !is_allowed_enter(world, area) {
        helpers::send_message_to_player(world, player, RIFT_FULL);
        return;
    }
    let all_waiting = members
        .iter()
        .all(|&m| position_of(world, m).is_some_and(|pos| is_in_waiting_room(world, pos)));
    if !all_waiting {
        show_page(world, &talk, "NotInWaitingRoom.htm", None);
        return;
    }
    let all_paying = members.iter().all(|&m| {
        let fragments = inventory::count_of(world, m, DIMENSIONAL_FRAGMENT);
        fragments > 0 && fragments >= cost
    });
    if !all_paying {
        show_page(world, &talk, "NoFragments.htm", Some(cost));
        return;
    }
    for &member in &members {
        if let Some(member_client) = helpers::client_for_player(world, member) {
            inventory::take_items(world, member_client, member, DIMENSIONAL_FRAGMENT, cost);
        }
    }
    let free = free_rooms(world, area);
    let room = free[world.roll(free.len() as i32) as usize];
    enter(world, party_id, area, room);
}

/// CT_0 `new DimensionalRift`: the party lands in its first room and Q635
/// starts for every member.
fn enter(world: &mut World, party_id: u32, area: u8, room: u8) {
    let Some(target) = world.rift.room_mut(area, room).map(|r| {
        r.party_inside = true;
        r.teleport
    }) else {
        return;
    };
    world.rift.runs.insert(
        party_id,
        RiftRun {
            area,
            room: Some(room),
            jumps: 1,
            ..RiftRun::default()
        },
    );
    for member in members_of(world, party_id) {
        if let Some(mut ctx) = QuestCtx::for_player(world, member, RIFT_QUEST) {
            ctx.start_quest();
        }
        teleport_player(world, member, target.0, target.1, target.2);
    }
    schedule_spawn(world, party_id, room);
    schedule_jump(world, party_id);
}

// --- timers -------------------------------------------------------------------

fn schedule(world: &mut World, party_id: u32, timer: RiftTimer, delay_ms: i64, generation: u32) {
    let ticks = crate::scheduler::ms_to_ticks(delay_ms.max(0)).max(1);
    world.scheduler.schedule(
        world.tick + ticks,
        ScheduledTask::RiftTimer {
            party_id,
            timer,
            generation,
        },
    );
}

/// CT_0 `createSpawnTimer`: replaces the pending one.
fn schedule_spawn(world: &mut World, party_id: u32, room: u8) {
    let generation = world.rift.new_generation();
    let Some(run) = world.rift.runs.get_mut(&party_id) else {
        return;
    };
    run.spawn_generation = generation;
    let delay = world.cfg.general.rift.spawn_delay_ms;
    schedule(
        world,
        party_id,
        RiftTimer::Spawn { room },
        delay,
        generation,
    );
}

/// CT_0 `createTeleporterTimer(true)`: replaces the pending jump and its
/// earthquake.
fn schedule_jump(world: &mut World, party_id: u32) {
    let generation = world.rift.new_generation();
    let Some(run) = world.rift.runs.get_mut(&party_id) else {
        return;
    };
    run.jump_generation = generation;
    let in_boss_room = run.in_boss_room;
    let config = &world.cfg.general.rift;
    let (min, max) = (config.auto_jump_min_seconds, config.auto_jump_max_seconds);
    let multiplier = config.boss_room_time_multiplier;
    let seconds = min + world.roll((max - min + 1).max(1));
    let mut delay_ms = i64::from(seconds) * 1000;
    if in_boss_room {
        delay_ms = (delay_ms as f32 * multiplier) as i64;
    }
    schedule(world, party_id, RiftTimer::Jump, delay_ms, generation);
    schedule(
        world,
        party_id,
        RiftTimer::Earthquake,
        delay_ms - EARTHQUAKE_LEAD_MS,
        generation,
    );
}

pub(crate) fn handle_timer(world: &mut World, party_id: u32, timer: RiftTimer, generation: u32) {
    let Some(run) = world.rift.runs.get(&party_id) else {
        return;
    };
    match timer {
        RiftTimer::Spawn { room } if generation == run.spawn_generation => {
            let area = run.area;
            spawn_room(world, area, room);
        }
        RiftTimer::Earthquake if generation == run.jump_generation => {
            for member in members_of(world, party_id) {
                if let Some((x, y, z)) = position_of(world, member) {
                    let packet = server_packets::earthquake(
                        x,
                        y,
                        z,
                        EARTHQUAKE_INTENSITY,
                        EARTHQUAKE_DURATION,
                    );
                    helpers::send_to_player(world, member, packet);
                }
            }
        }
        RiftTimer::Jump if generation == run.jump_generation => auto_jump(world, party_id),
        _ => {}
    }
}

/// CT_0's teleporter task: on to the next room while jumps are left and
/// someone is alive, else back to the waiting room.
fn auto_jump(world: &mut World, party_id: u32) {
    let Some(run) = world.rift.runs.get(&party_id) else {
        return;
    };
    let (area, room) = (run.area, run.room);
    if let Some(room) = room {
        leave_room(world, area, room);
    }
    let members = members_of(world, party_id);
    let max_jumps = world.cfg.general.rift.max_jumps;
    let run = world.rift.runs.get_mut(&party_id).expect("checked above");
    if run.jumps < max_jumps && members.len() > run.dead_members.len() {
        run.jumps += 1;
        run.completed_rooms.extend(room);
        run.room = None;
        let Some((next, target)) = choose_next_room(world, party_id) else {
            end_run(world, party_id);
            return;
        };
        for member in members {
            teleport_player(world, member, target.0, target.1, target.2);
        }
        schedule_jump(world, party_id);
        schedule_spawn(world, party_id, next);
    } else {
        for member in members {
            send_to_waiting_room(world, member);
        }
        kill_run(world, party_id);
    }
}

/// CT_0 `teleportToNextRoom`'s room choice: a free room the party has not
/// seen, or any free room when it has seen them all. The room is taken.
fn choose_next_room(world: &mut World, party_id: u32) -> Option<(u8, (i32, i32, i32))> {
    let run = world.rift.runs.get(&party_id)?;
    let area = run.area;
    let mut candidates: Vec<u8> = free_rooms(world, area)
        .into_iter()
        .filter(|id| !run.completed_rooms.contains(id))
        .collect();
    if candidates.is_empty() {
        candidates = free_rooms(world, area);
    }
    if candidates.is_empty() {
        return None;
    }
    let next = candidates[world.roll(candidates.len() as i32) as usize];
    let room = world.rift.room_mut(area, next)?;
    room.party_inside = true;
    let (target, boss) = (room.teleport, room.is_boss_room);
    let run = world.rift.runs.get_mut(&party_id)?;
    run.room = Some(next);
    run.in_boss_room = boss;
    Some((next, target))
}

/// CT_0 `manualTeleport`: the leader spends a jump early.
fn manual_teleport(world: &mut World, talk: &Talk, party_id: u32) {
    if members_of(world, party_id).first() != Some(&talk.player) {
        show_page(world, talk, "NotPartyLeader.htm", None);
        return;
    }
    let max_jumps = world.cfg.general.rift.max_jumps;
    let Some(run) = world.rift.runs.get_mut(&party_id) else {
        return;
    };
    if run.jumps >= max_jumps {
        show_page(world, talk, "AlreadyTeleported.htm", None);
        return;
    }
    run.jumps += 1;
    let (area, room) = (run.area, run.room.take());
    run.completed_rooms.extend(room);
    if let Some(room) = room {
        leave_room(world, area, room);
    }
    let Some((next, target)) = choose_next_room(world, party_id) else {
        end_run(world, party_id);
        return;
    };
    for member in members_of(world, party_id) {
        teleport_player(world, member, target.0, target.1, target.2);
    }
    schedule_spawn(world, party_id, next);
    schedule_jump(world, party_id);
}

/// CT_0 `manualExitRift`: the leader gives up.
fn manual_exit(world: &mut World, talk: &Talk, party_id: u32) {
    if members_of(world, party_id).first() != Some(&talk.player) {
        show_page(world, talk, "NotPartyLeader.htm", None);
        return;
    }
    end_run(world, party_id);
}

/// Every member back to the waiting room, and the run is over.
fn end_run(world: &mut World, party_id: u32) {
    for member in members_of(world, party_id) {
        send_to_waiting_room(world, member);
    }
    kill_run(world, party_id);
}

/// CT_0 `DimensionalRift.teleportToWaitingRoom`: Q635 ends with the trip.
fn send_to_waiting_room(world: &mut World, player: i32) {
    teleport_to_waiting_room(world, player);
    if let Some(mut ctx) = QuestCtx::for_player(world, player, RIFT_QUEST)
        && ctx.cond() == 1
    {
        ctx.exit_quest(true, true);
    }
}

/// CT_0 `DimensionalRiftManager.teleportToWaitingRoom`.
fn teleport_to_waiting_room(world: &mut World, player: i32) {
    if let Some((x, y, z)) = world
        .rift
        .room(WAITING_AREA, WAITING_ROOM)
        .map(|r| r.teleport)
    {
        teleport_player(world, player, x, y, z);
    }
}

/// CT_0 `killRift`: the party's room empties and its timers stop.
fn kill_run(world: &mut World, party_id: u32) {
    let Some(run) = world.rift.runs.remove(&party_id) else {
        return;
    };
    if let Some(room) = run.room {
        leave_room(world, run.area, room);
    }
}

// --- the rooms' monsters --------------------------------------------------------

/// CT_0 `DimensionalRiftRoom.spawn`.
fn spawn_room(world: &mut World, area: u8, room: u8) {
    let Some(spots) = world.rift.room(area, room).map(|r| r.spawns.clone()) else {
        return;
    };
    for (spot, spawn) in spots.iter().enumerate() {
        spawn_spot(world, area, room, spot, spawn);
    }
}

fn spawn_spot(world: &mut World, area: u8, room: u8, spot: usize, spawn: &RoomSpawn) {
    let heading = world.roll(65536);
    let Some(oid) = npc::spawn_npc_at(world, spawn.npc_id, spawn.x, spawn.y, spawn.z, heading)
    else {
        return;
    };
    if let Some(room_data) = world.rift.room_mut(area, room) {
        room_data.spawns[spot].oid = Some(oid);
    }
    world.rift.monster_spots.insert(oid, (area, room, spot));
}

/// CT_0 `unspawn().setPartyInside(false)`: the monsters go, alive or dead,
/// and stop coming back.
fn leave_room(world: &mut World, area: u8, room: u8) {
    let Some(room_data) = world.rift.room_mut(area, room) else {
        return;
    };
    room_data.party_inside = false;
    room_data.generation = room_data.generation.wrapping_add(1);
    let oids: Vec<i32> = room_data
        .spawns
        .iter_mut()
        .filter_map(|s| s.oid.take())
        .collect();
    for oid in oids {
        world.rift.monster_spots.remove(&oid);
        if world.objects.contains_id(&oid) {
            npc::despawn_npc_by_oid(world, oid);
        }
    }
}

/// CT_0 `Spawn.decreaseCount` for a room monster: when its corpse decays,
/// its spot fills again after the spot's delay.
pub(crate) fn on_monster_decayed(world: &mut World, npc_oid: i32) {
    let Some((area, room, spot)) = world.rift.monster_spots.remove(&npc_oid) else {
        return;
    };
    let Some(room_data) = world.rift.room_mut(area, room) else {
        return;
    };
    let Some(spawn) = room_data.spawns.get_mut(spot) else {
        return;
    };
    spawn.oid = None;
    let delay_ms = spawn.respawn_ms;
    let generation = room_data.generation;
    let ticks = crate::scheduler::ms_to_ticks(delay_ms).max(1);
    world.scheduler.schedule(
        world.tick + ticks,
        ScheduledTask::RiftRespawn {
            area,
            room,
            spot,
            generation,
        },
    );
}

/// A room monster's spot fills again, unless the room emptied meanwhile.
pub(crate) fn handle_respawn(world: &mut World, area: u8, room: u8, spot: usize, generation: u32) {
    let Some(room_data) = world.rift.room(area, room) else {
        return;
    };
    if room_data.generation != generation {
        return;
    }
    let Some(spawn) = room_data.spawns.get(spot).cloned() else {
        return;
    };
    spawn_spot(world, area, room, spot, &spawn);
}

// --- the checks elsewhere -----------------------------------------------------------

/// CT_0 `EnterWorld`: a player who logs in among the rooms starts in the
/// waiting room.
pub(crate) fn on_enter_world(world: &mut World, player: i32) {
    if position_of(world, player).is_some_and(|pos| is_in_rooms(world, pos)) {
        teleport_to_waiting_room(world, player);
    }
}

/// CT_0 `Player.doDie`: the death counts against the party's next jump.
pub(crate) fn on_player_died(world: &mut World, player: i32) {
    if let Some(run) = party_of(world, player).and_then(|id| world.rift.runs.get_mut(&id)) {
        run.dead_members.insert(player);
    }
}

/// CT_0 `Player.doRevive`: revived inside a room, the member counts again;
/// one who restarted to the waiting room does not.
pub(crate) fn on_player_revived(world: &mut World, player: i32) {
    let Some(pos) = position_of(world, player) else {
        return;
    };
    if is_in_waiting_room(world, pos) {
        return;
    }
    if let Some(run) = party_of(world, player).and_then(|id| world.rift.runs.get_mut(&id)) {
        run.dead_members.remove(&player);
    }
}

/// CT_0 `RequestWithDrawalParty`: nobody leaves a party in the rift.
pub(crate) fn may_leave_party(world: &World, player: i32) -> bool {
    if is_party_in_rift(world, player) {
        helpers::send_message_to_player(world, player, CANNOT_LEAVE_PARTY);
        return false;
    }
    true
}

/// CT_0 `RequestOustPartyMember`: nor is dismissed from one.
pub(crate) fn may_dismiss_member(world: &World, leader: i32) -> bool {
    if is_party_in_rift(world, leader) {
        helpers::send_message_to_player(world, leader, CANNOT_DISMISS);
        return false;
    }
    true
}

/// CT_0 `RequestJoinParty`: nor invited into one.
pub(crate) fn refuse_invite(world: &World, leader: i32) {
    helpers::send_message_to_player(world, leader, CANNOT_INVITE);
}

/// CT_0 `partyMemberInvited`: a new member sends the party back.
pub(crate) fn on_member_joined(world: &mut World, party_id: u32) {
    if world.rift.runs.contains_key(&party_id) {
        end_run(world, party_id);
    }
}

/// CT_0 `partyMemberExited`: a member leaving sends them and the party back.
/// A member who disconnected is not moved; the login check places them.
pub(crate) fn on_member_left(world: &mut World, party_id: u32, leaver: i32, disconnected: bool) {
    if !world.rift.runs.contains_key(&party_id) {
        return;
    }
    if !disconnected && world.objects.get_component::<Player>(&leaver).is_some() {
        send_to_waiting_room(world, leaver);
    }
    end_run(world, party_id);
}

/// CT_0 `disbandParty`, whose first `removePartyMember` sends everyone back.
pub(crate) fn on_party_disbanded(world: &mut World, party_id: u32, members: &[i32]) {
    if world.rift.runs.contains_key(&party_id) {
        for &member in members {
            send_to_waiting_room(world, member);
        }
        kill_run(world, party_id);
    }
}
