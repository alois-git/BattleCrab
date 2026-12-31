//! A festival in one hall, from the witch's arrival to 17 minutes 50 later:
//! the waves of monsters, the harder challenge and the way out.

use super::{is_in_hall, monsters, rooms};
use crate::game_loop::combat::death::restart::teleport_player_within;
use crate::game_loop::helpers;
use crate::game_loop::npc;
use crate::model::festival::{FestivalRun, MonsterKind, PendingSpawn, RoomKey, SpawnSlot};
use crate::network::server_packets;
use crate::world::World;
use rooms::{CORNER_COUNT, Room};

const WAVE_INTERVAL_MS: i64 = 3_000;
const FAREWELL_SECONDS: i64 = 1065;
const END_SECONDS: i64 = 1070;
/// The clock the strength and the delay of the waves are measured against.
const FULL_LENGTH_SECONDS: i64 = 1080;
const FULL_STRENGTH_SECONDS: i64 = 1200;

const FIRST_CORNER_LEADERS_SECONDS: i64 = 10;
const LAST_CORNER_LEADER_RETURN_SECONDS: i64 = 270;
pub(super) const CORNERS_CLOSE_SECONDS: i64 = 300;
const FLAMES_START_SECONDS: i64 = 300;
const FLAME_REST_MS: i64 = 260_000;
const CHESTS_SECONDS: i64 = 600;
const CHEST_COUNT: usize = 10;

const CHALLENGE_REST_MS: i64 = 10_000;
const SUPPORTER_LIMIT: usize = 6;
const LEAVE_DELAY_MS: i64 = 7_000;
const EXIT_SPREAD: i32 = 100;

const FAREWELL: &str =
    "The sacrificial offering was enough! Now I will send you outside, so prepare yourselves!";

/// When each piece of music starts, in seconds.
const MUSIC: [(i64, &str); 8] = [
    (0, "B06_S01"),
    (120, "B06_S01"),
    (300, "B07_S01"),
    (422, "B07_S01"),
    (544, "B07_S01"),
    (666, "B07_S01"),
    (846, "B06_F"),
    (966, "B06_F"),
];

/// How many places of each group should be filled, from a given second on.
struct WantedMonsters {
    after_seconds: i64,
    middle_archers: usize,
    heavy: usize,
    light_set_a: usize,
    light_set_b: usize,
}

const fn wanted(
    after_seconds: i64,
    [middle_archers, heavy, light_set_a, light_set_b]: [usize; 4],
) -> WantedMonsters {
    WantedMonsters {
        after_seconds,
        middle_archers,
        heavy,
        light_set_a,
        light_set_b,
    }
}

const WAVES: [WantedMonsters; 10] = [
    wanted(0, [1, 0, 0, 0]),
    wanted(300, [1, 1, 1, 1]),
    wanted(360, [2, 2, 2, 2]),
    wanted(480, [3, 4, 3, 3]),
    wanted(600, [2, 3, 2, 2]),
    wanted(720, [3, 3, 2, 2]),
    wanted(780, [3, 3, 3, 3]),
    wanted(840, [4, 3, 3, 3]),
    wanted(900, [4, 4, 3, 3]),
    wanted(960, [4, 4, 4, 4]),
];

pub(super) fn seconds_since_opening(world: &World, key: RoomKey) -> Option<i64> {
    let run = world.festival.runs.get(&key)?;
    Some((world.now_millis() - run.opened_at_ms) / 1000)
}

pub(super) fn open_all_rooms(world: &mut World, opened_at_ms: i64) {
    world.seven_signs.festival_cycle += 1;
    for key in RoomKey::all() {
        open_room(world, key, opened_at_ms);
    }
}

fn open_room(world: &mut World, key: RoomKey, opened_at_ms: i64) {
    if world.festival.runs.contains_key(&key) {
        return;
    }
    let Some(room) = rooms::room(&world.data.npc_data, key) else {
        tracing::error!("Festival of Darkness: the NPC files do not describe {key:?} completely.");
        return;
    };
    let (x, y, z) = room.witch;
    let Some(witch) = npc::spawn_unseen_npc_at(world, room.witch_id, x, y, z, 0) else {
        return;
    };
    npc::introduce_npc(world, witch);
    let run = FestivalRun {
        opened_at_ms,
        witch,
        pending_spawns: Vec::new(),
        next_wave_ms: opened_at_ms,
        played_music_count: 0,
        corners_were_cleared: false,
        chests_have_spawned: false,
        farewell_was_said: false,
        last_flame_ms: None,
        last_challenge_ms: opened_at_ms,
        next_focused_attack_ms: opened_at_ms,
        leave_at_ms: None,
    };
    world.festival.runs.insert(key, run);
}

/// A party that paid for a festival that never opened must not block the hall.
pub(super) fn free_halls_without_a_run(world: &mut World) {
    let state = &mut world.festival;
    state.parties.retain(|key, _| state.runs.contains_key(key));
}

pub(crate) fn close_all_rooms(world: &mut World) {
    let keys: Vec<RoomKey> = world.festival.runs.keys().copied().collect();
    for key in keys {
        close_room(world, key);
    }
    world.festival.parties.clear();
}

fn close_room(world: &mut World, key: RoomKey) {
    send_everyone_out(world, key);
    let Some(run) = world.festival.runs.remove(&key) else {
        return;
    };
    world.festival.parties.remove(&key);
    for monster in monsters::of_room(world, key) {
        monsters::vanish(world, monster);
    }
    npc::despawn_npc_by_oid(world, run.witch);
}

fn send_everyone_out(world: &mut World, key: RoomKey) {
    for player in super::super::online_players(world) {
        if is_in_hall(world, player, key) {
            send_out(world, key, player);
        }
    }
}

pub(super) fn send_out(world: &mut World, key: RoomKey, player: i32) {
    if let Some(room) = rooms::room(&world.data.npc_data, key) {
        teleport_player_within(world, player, room.exit, EXIT_SPREAD);
    }
}

pub(super) fn update_all_rooms(world: &mut World) {
    let keys: Vec<RoomKey> = world.festival.runs.keys().copied().collect();
    for key in keys {
        update_room(world, key);
    }
}

fn update_room(world: &mut World, key: RoomKey) {
    let now = world.now_millis();
    let Some(seconds) = seconds_since_opening(world, key) else {
        return;
    };
    if seconds > END_SECONDS {
        close_room(world, key);
        return;
    }
    play_due_music(world, key, seconds);
    if world.festival.runs[&key]
        .leave_at_ms
        .is_some_and(|due| now >= due)
    {
        run_mut(world, key).leave_at_ms = None;
        send_everyone_out(world, key);
        world.festival.parties.remove(&key);
    }
    if seconds > FAREWELL_SECONDS && !world.festival.runs[&key].farewell_was_said {
        run_mut(world, key).farewell_was_said = true;
        npc::say::npc_shout_text(world, world.festival.runs[&key].witch, FAREWELL);
    }
    let Some(room) = rooms::room(&world.data.npc_data, key) else {
        return;
    };
    monsters::update_room(world, key);
    if seconds >= CORNERS_CLOSE_SECONDS && !world.festival.runs[&key].corners_were_cleared {
        run_mut(world, key).corners_were_cleared = true;
        monsters::clear_corners(world, key);
    }
    spawn_due_monsters(world, key, &room, seconds);
    if now >= world.festival.runs[&key].next_wave_ms {
        run_mut(world, key).next_wave_ms = now + WAVE_INTERVAL_MS;
        update_waves(world, key, &room, seconds);
        monsters::send_idle_troops_to_the_witch(world, key, room.witch);
    }
}

pub(super) fn run_mut(world: &mut World, key: RoomKey) -> &mut FestivalRun {
    world
        .festival
        .runs
        .get_mut(&key)
        .expect("the caller found this run")
}

fn play_due_music(world: &mut World, key: RoomKey, seconds: i64) {
    let started_count = MUSIC.iter().filter(|(start, _)| seconds >= *start).count();
    if started_count <= world.festival.runs[&key].played_music_count {
        return;
    }
    run_mut(world, key).played_music_count = started_count;
    let packet = server_packets::play_music(MUSIC[started_count - 1].1);
    for player in super::super::online_players(world) {
        if is_in_hall(world, player, key) {
            helpers::send_to_player(world, player, packet.clone());
        }
    }
}

fn update_waves(world: &mut World, key: RoomKey, room: &Room, seconds: i64) {
    if seconds > FIRST_CORNER_LEADERS_SECONDS && seconds < LAST_CORNER_LEADER_RETURN_SECONDS {
        for corner in 0..CORNER_COUNT {
            let slot = SpawnSlot::CornerLeader(corner);
            if !is_slot_used(world, key, slot) {
                spawn_in_slot(world, key, room, slot, seconds);
            }
        }
    }
    if let Some(wave) = WAVES.iter().rev().find(|wave| seconds > wave.after_seconds) {
        fill_one_slot(
            world,
            key,
            wave.middle_archers,
            SpawnSlot::MiddleArcher,
            seconds,
        );
        fill_one_slot(world, key, wave.heavy, SpawnSlot::Heavy, seconds);
        fill_one_slot(world, key, wave.light_set_a, SpawnSlot::LightSetA, seconds);
        fill_one_slot(world, key, wave.light_set_b, SpawnSlot::LightSetB, seconds);
    }
    if seconds > FLAMES_START_SECONDS {
        maybe_spawn_flame(world, key, room);
    }
    if seconds > CHESTS_SECONDS && !world.festival.runs[&key].chests_have_spawned {
        run_mut(world, key).chests_have_spawned = true;
        for _ in 0..CHEST_COUNT {
            let place = chest_place(world, room);
            monsters::spawn(world, key, room.monsters.chest, place, MonsterKind::Chest);
        }
    }
}

fn is_slot_used(world: &World, key: RoomKey, slot: SpawnSlot) -> bool {
    let is_pending = world.festival.runs[&key]
        .pending_spawns
        .iter()
        .any(|p| p.slot == slot);
    is_pending
        || world
            .festival
            .monsters
            .values()
            .any(|m| m.room == key && m.slot == Some(slot))
}

/// Sends for one monster when fewer than `wanted_count` of the group's four
/// places are used: a random place when it is free, else the next free one.
fn fill_one_slot(
    world: &mut World,
    key: RoomKey,
    wanted_count: usize,
    group: fn(usize) -> SpawnSlot,
    seconds: i64,
) {
    const SLOTS_PER_GROUP: usize = 4;
    let is_used: Vec<bool> = (0..SLOTS_PER_GROUP)
        .map(|index| is_slot_used(world, key, group(index)))
        .collect();
    if is_used.iter().filter(|&&used| used).count() >= wanted_count {
        return;
    }
    let first_try = world.roll(SLOTS_PER_GROUP as i32) as usize;
    let free_index = (0..SLOTS_PER_GROUP)
        .map(|step| (first_try + step) % SLOTS_PER_GROUP)
        .find(|&index| !is_used[index]);
    if let Some(index) = free_index {
        let delay_ms = 3_000 + (FULL_LENGTH_SECONDS - seconds) * 10;
        let due_ms = world.now_millis() + delay_ms;
        run_mut(world, key).pending_spawns.push(PendingSpawn {
            slot: group(index),
            due_ms,
        });
    }
}

fn spawn_due_monsters(world: &mut World, key: RoomKey, room: &Room, seconds: i64) {
    let now = world.now_millis();
    let pending = std::mem::take(&mut run_mut(world, key).pending_spawns);
    let (due, waiting): (Vec<_>, Vec<_>) = pending.into_iter().partition(|p| p.due_ms <= now);
    run_mut(world, key).pending_spawns = waiting;
    for spawn in due {
        spawn_in_slot(world, key, room, spawn.slot, seconds);
    }
}

fn spawn_in_slot(world: &mut World, key: RoomKey, room: &Room, slot: SpawnSlot, seconds: i64) {
    let ids = &room.monsters;
    let is_strong = seconds * 100 / FULL_STRENGTH_SECONDS >= i64::from(world.roll(100));
    let (npc_id, place, kind, is_strong) = match slot {
        SpawnSlot::CornerLeader(corner) => {
            let place = room.corner_leaders[corner];
            (ids.corner_leader, place, MonsterKind::CornerLeader, false)
        }
        SpawnSlot::MiddleArcher(index) => {
            let place = room.middle_archers[index];
            (ids.middle_archer, place, MonsterKind::MiddleArcher, false)
        }
        SpawnSlot::Heavy(index) => {
            let npc_id = if is_strong {
                ids.strong_heavy
            } else {
                ids.weak_heavy
            };
            let place = scattered(world, room.troops[index], 80);
            (npc_id, place, MonsterKind::Heavy, is_strong)
        }
        SpawnSlot::LightSetA(index) | SpawnSlot::LightSetB(index) => {
            let npc_id = if is_strong {
                ids.strong_light
            } else {
                ids.weak_light
            };
            let place = scattered(world, room.troops[index], 80);
            (npc_id, place, MonsterKind::Light, is_strong)
        }
    };
    let Some(monster) = monsters::spawn(world, key, npc_id, place, kind) else {
        return;
    };
    let details = world
        .festival
        .monsters
        .get_mut(&monster)
        .expect("just spawned");
    details.slot = Some(slot);
    details.is_strong = is_strong;
    if let SpawnSlot::CornerLeader(corner) = slot {
        details.corner = Some(corner);
        monsters::take_in_escort(world, monster, corner);
    }
}

/// A dead corner leader comes back after 8 to 15 seconds in the first part of
/// the festival.
pub(super) fn schedule_corner_leader_return(world: &mut World, key: RoomKey, slot: SpawnSlot) {
    let may_return = seconds_since_opening(world, key)
        .is_some_and(|seconds| seconds < LAST_CORNER_LEADER_RETURN_SECONDS);
    if may_return {
        let due_ms = world.now_millis() + 8_000 + i64::from(world.roll(8)) * 1_000;
        run_mut(world, key)
            .pending_spawns
            .push(PendingSpawn { slot, due_ms });
    }
}

fn scattered(world: &mut World, (x, y): (i32, i32), spread: i32) -> (i32, i32) {
    let span = spread * 2 + 1;
    (x - spread + world.roll(span), y - spread + world.roll(span))
}

/// The first flame comes from one side of the witch, the later ones from the
/// other.
fn maybe_spawn_flame(world: &mut World, key: RoomKey, room: &Room) {
    let now = world.now_millis();
    let last_flame_ms = world.festival.runs[&key].last_flame_ms;
    let (chance_percent, direction) = match last_flame_ms {
        None => (10, 1),
        Some(last) if now - last > FLAME_REST_MS => (30, -1),
        Some(_) => return,
    };
    if world.roll(100) >= chance_percent {
        return;
    }
    run_mut(world, key).last_flame_ms = Some(now);
    let place = (
        room.witch.0 + direction * (250 + world.roll(100)),
        room.witch.1 + direction * (250 + world.roll(100)),
    );
    monsters::spawn(world, key, room.monsters.flame, place, MonsterKind::Flame);
}

fn chest_place(world: &mut World, room: &Room) -> (i32, i32) {
    let offset = || {
        let side = if world.roll(2) == 0 { 200 } else { -200 };
        side + 50 - world.roll(100)
    };
    (room.witch.0 + offset(), room.witch.1 + offset())
}

/// Calls one more monster beside the witch. Refused shortly after the last
/// call, and while six of them are alive.
pub(super) fn call_supporter(world: &mut World, key: RoomKey) -> bool {
    let now = world.now_millis();
    let supporter_count = world
        .festival
        .monsters
        .values()
        .filter(|m| m.room == key && m.kind == MonsterKind::Supporter)
        .count();
    let has_rested = world
        .festival
        .runs
        .get(&key)
        .is_some_and(|run| now - run.last_challenge_ms >= CHALLENGE_REST_MS);
    let Some(room) = rooms::room(&world.data.npc_data, key) else {
        return false;
    };
    if !has_rested || supporter_count >= SUPPORTER_LIMIT {
        return false;
    }
    let is_strong = world.roll(100) >= 40;
    let ids = &room.monsters;
    let npc_id = if is_strong {
        ids.strong_supporter
    } else {
        ids.weak_supporter
    };
    let (wanted_x, wanted_y) = scattered(world, (room.witch.0, room.witch.1), 500);
    let (x, y, _) = world.geo.get_valid_location(
        room.witch.0,
        room.witch.1,
        room.witch.2,
        wanted_x,
        wanted_y,
        room.witch.2,
    );
    let Some(supporter) = monsters::spawn(world, key, npc_id, (x, y), MonsterKind::Supporter)
    else {
        return false;
    };
    world
        .festival
        .monsters
        .get_mut(&supporter)
        .expect("just spawned")
        .is_strong = is_strong;
    run_mut(world, key).last_challenge_ms = now;
    true
}

/// The party gives up. It is sent out a few seconds later and the hall counts
/// as free, but the witch and the monsters stay until the end.
pub(super) fn give_up(world: &mut World, key: RoomKey) {
    let leave_at_ms = world.now_millis() + LEAVE_DELAY_MS;
    if let Some(run) = world.festival.runs.get_mut(&key) {
        run.leave_at_ms.get_or_insert(leave_at_ms);
        monsters::stop_ranged_attackers(world, key);
    }
}
