//! The Four Sepulchers: a party enters one of the four sepulchers between minute 55 and the
//! full hour, fights through its rooms and is thrown out at minute 50 of the next hour.
//!
//! [`prepare_for_new_run`] resets a sepulcher before the next party enters it.

use crate::game_loop::character::inventory;
use crate::game_loop::combat::death;
use crate::game_loop::helpers;
use crate::game_loop::items::ground_items::{self, DropSource, LOOT_PROTECTION_TICKS};
use crate::game_loop::npc;
use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::game_loop::skills::effects;
use crate::game_loop::space::position::maybe_position;
use crate::game_loop::space::zones::players_in_zone;
use crate::game_loop::stats::weight;
use crate::geo::distance::within_3d;
use crate::model::components::space::Position;
use crate::model::npc::Npc;
use crate::model::quest::state;
use crate::network::server_packets::sm_ids;
use crate::world::World;

const SCRIPT_NAME: &str = "FourSepulchers";
const FOUR_GOBLETS: &str = "Q00620_FourGoblets";

const CONQUEROR_MANAGER: i32 = 31921;
const EMPEROR_MANAGER: i32 = 31922;
const GREAT_SAGES_MANAGER: i32 = 31923;
const JUDGE_MANAGER: i32 = 31924;
const MYSTERIOUS_CHEST: i32 = 31468;
const KEY_CHEST: i32 = 31467;
const TELEPORTER: i32 = 31452;
const FIRST_HALL_GATEKEEPER: i32 = 31925;
const LAST_HALL_GATEKEEPER: i32 = 31944;
const GATEKEEPERS_PER_SEPULCHER: i32 = 5;

const ROOM_3_VICTIM: i32 = 18150;
const ROOM_3_CHEST_REWARDER: i32 = 18158;
const ROOM_5_STATUE_GUARD: i32 = 18232;
const ROOM_6_REWARD_CHEST: i32 = 18256;
const BOSSES: [i32; 4] = [25346, 25342, 25339, 25349];

const ADENA: i32 = 57;
const ENTRANCE_PASS: i32 = 7075;
const USED_PASS: i32 = 7261;
const CHAPEL_KEY: i32 = 7260;
const ANTIQUE_BROOCH: i32 = 7262;
/// The goblet of sepulcher N is item `7255 + N`.
const GOBLET_BASE: i32 = 7255;

const PETRIFY: (i32, i32) = (4616, 1);

const PARTY_MEMBER_COUNT: usize = 4;
const ENTRY_RANGE: f64 = 1000.0;
const ENTRY_SPREAD: i32 = 80;
const ENTRY_MINUTE: i64 = 55;
const EVICTION_MINUTE: i64 = 50;
const MINUTE_MS: i64 = 60_000;
const HOUR_MS: i64 = 60 * MINUTE_MS;

const GATE_OPEN_TICKS: u64 = 15 * 10;
const WAVE_CHECK_MS: u64 = 5000;
/// Followed by the number of the sepulcher.
const WAVE_CHECK_TIMER: &str = "WAVE_DEFEATED_CHECK_";
const VICTIM_FLEE_MS: u64 = 3000;
const VICTIM_FLEE_RANGE: i32 = 400;
const VICTIM_MAX_DISTANCE: f64 = 600.0;
const PETRIFIED_MS: u64 = 5 * 60 * 1000;

const LAST_ROOM: i32 = 7;

const VICTIM_LINES: [&str; 3] = ["Help me!", "Don't miss!", "Keep pushing!"];
const MANAGER_LINES: [&str; 2] = [
    "You may now enter the Sepulcher.",
    "If you place your hand on the stone statue in front of each sepulcher, you will be able to enter.",
];

struct Sepulcher {
    id: i32,
    manager: i32,
    zone: i32,
    start_hall: (i32, i32, i32),
}

const SEPULCHERS: [Sepulcher; 4] = [
    Sepulcher {
        id: 1,
        manager: CONQUEROR_MANAGER,
        zone: 200221,
        start_hall: (181632, -85587, -7218),
    },
    Sepulcher {
        id: 2,
        manager: EMPEROR_MANAGER,
        zone: 200222,
        start_hall: (179963, -88978, -7218),
    },
    Sepulcher {
        id: 3,
        manager: GREAT_SAGES_MANAGER,
        zone: 200224,
        start_hall: (173217, -86132, -7218),
    },
    Sepulcher {
        id: 4,
        manager: JUDGE_MANAGER,
        zone: 200223,
        start_hall: (175608, -82296, -7218),
    },
];

/// (sepulcher, wave, door). There is no door for wave 6: it follows wave 5 in
/// the same room.
const DOORS: [(i32, i32, i32); 20] = [
    (1, 2, 25150012),
    (1, 3, 25150013),
    (1, 4, 25150014),
    (1, 5, 25150015),
    (1, 7, 25150016),
    (2, 2, 25150002),
    (2, 3, 25150003),
    (2, 4, 25150004),
    (2, 5, 25150005),
    (2, 7, 25150006),
    (3, 2, 25150032),
    (3, 3, 25150033),
    (3, 4, 25150034),
    (3, 5, 25150035),
    (3, 7, 25150036),
    (4, 2, 25150022),
    (4, 3, 25150023),
    (4, 4, 25150024),
    (4, 5, 25150025),
    (4, 7, 25150026),
];

/// (sepulcher, room, x, y, z, heading).
const MYSTERIOUS_CHEST_SPAWNS: [(i32, i32, i32, i32, i32, i32); 20] = [
    (1, 1, 182074, -85579, -7216, 32768),
    (1, 2, 183868, -85577, -7216, 32768),
    (1, 3, 185681, -85573, -7216, 32768),
    (1, 4, 187498, -85566, -7216, 32768),
    (1, 5, 189306, -85571, -7216, 32768),
    (2, 1, 180375, -88968, -7216, 32768),
    (2, 2, 182151, -88962, -7216, 32768),
    (2, 3, 183960, -88964, -7216, 32768),
    (2, 4, 185792, -88966, -7216, 32768),
    (2, 5, 187625, -88953, -7216, 32768),
    (3, 1, 173218, -85703, -7216, 49152),
    (3, 2, 173206, -83929, -7216, 49152),
    (3, 3, 173208, -82085, -7216, 49152),
    (3, 4, 173191, -80290, -7216, 49152),
    (3, 5, 173198, -78465, -7216, 49152),
    (4, 1, 175601, -81905, -7216, 49152),
    (4, 2, 175619, -80094, -7216, 49152),
    (4, 3, 175608, -78268, -7216, 49152),
    (4, 4, 175588, -76472, -7216, 49152),
    (4, 5, 175594, -74655, -7216, 49152),
];

const TALK_NPCS: [i32; 31] = [
    CONQUEROR_MANAGER,
    EMPEROR_MANAGER,
    GREAT_SAGES_MANAGER,
    JUDGE_MANAGER,
    MYSTERIOUS_CHEST,
    KEY_CHEST,
    TELEPORTER,
    31453,
    31454,
    31919,
    31920,
    31925,
    31926,
    31927,
    31928,
    31929,
    31930,
    31931,
    31932,
    31933,
    31934,
    31935,
    31936,
    31937,
    31938,
    31939,
    31940,
    31941,
    31942,
    31943,
    31944,
];

const KILL_NPCS: [i32; 14] = [
    18120, // room 1 rewarder
    ROOM_3_CHEST_REWARDER,
    18177, // room 4 rewarder
    18212, // room 5 rewarder, second wave
    ROOM_3_VICTIM,
    18196,
    18197,
    18198,
    18199,
    ROOM_6_REWARD_CHEST,
    25346,
    25342,
    25339,
    25349,
];

const SPAWN_NPCS: [i32; 11] = [
    ROOM_3_VICTIM,
    18196,
    18197,
    18198,
    18199,
    ROOM_5_STATUE_GUARD,
    ROOM_6_REWARD_CHEST,
    25346,
    25342,
    25339,
    25349,
];

/// The skill of the effect zone a charm keeps up, and what it says when it is
/// destroyed.
fn charm_device(npc_id: i32) -> Option<(i32, &'static str)> {
    Some(match npc_id {
        18196 => (4146, "The P. Atk. reduction device has now been destroyed."),
        18197 => (4145, "The Defense reduction device has been destroyed."),
        18198 => (4148, "The poison device has now been destroyed."),
        18199 => (4624, "The poison device has now been destroyed."),
        _ => return None,
    })
}

#[derive(Debug)]
pub struct SepulcherRuns {
    /// The wave each sepulcher is at. Index 0 stands for "in no sepulcher".
    pub progress: [i32; 5],
    /// The monsters of a wave that has to be killed off, same index.
    pub wave_monsters: [Vec<i32>; 5],
}

impl Default for SepulcherRuns {
    fn default() -> Self {
        Self {
            progress: [1; 5],
            wave_monsters: Default::default(),
        }
    }
}

fn sepulcher_of_manager(npc_id: i32) -> Option<&'static Sepulcher> {
    SEPULCHERS.iter().find(|s| s.manager == npc_id)
}

/// The sepulcher the player is in, 0 for none.
fn sepulcher_id(world: &World, player: i32) -> i32 {
    let is_inside = |zone: i32| {
        world
            .data
            .zone_data
            .by_id(zone)
            .is_some_and(|zone| helpers::in_zone(world, player, zone))
    };
    SEPULCHERS
        .iter()
        .find(|s| is_inside(s.zone))
        .map_or(0, |s| s.id)
}

fn four_goblets_state(world: &World, player: i32) -> Option<u8> {
    world
        .objects
        .get_component::<crate::model::components::social::Quests>(&player)
        .and_then(|quests| quests.0.get(FOUR_GOBLETS))
        .map(|quest| quest.state)
}

fn minute_of_hour(now_ms: i64) -> i64 {
    now_ms / MINUTE_MS % 60
}

fn ms_until_next_announcement(now_ms: i64) -> i64 {
    let this_hour = now_ms - now_ms % HOUR_MS;
    let announcement = this_hour + ENTRY_MINUTE * MINUTE_MS;
    if now_ms < announcement {
        announcement - now_ms
    } else {
        announcement + HOUR_MS - now_ms
    }
}

fn ms_until_eviction(now_ms: i64) -> i64 {
    HOUR_MS - now_ms % HOUR_MS + EVICTION_MINUTE * MINUTE_MS
}

fn schedule_announcement(ctx: &mut QuestCtx) {
    // Timers count in ticks of 100 ms and could fire just before minute 55,
    // which would announce twice.
    const ONE_TICK_MS: i64 = 100;
    let delay = ms_until_next_announcement(ctx.wall_clock_ms()) + ONE_TICK_MS;
    ctx.start_script_timer("ANNOUNCE", delay as u64, 0, 0, false);
}

fn announce_entry(world: &World) {
    for sepulcher in &SEPULCHERS {
        match world.npcs_with_id(sepulcher.manager).first() {
            Some(&manager) => {
                for line in MANAGER_LINES {
                    npc::say::npc_shout_text(world, manager, line);
                }
            }
            None => tracing::warn!(
                "Four Sepulcher Manager with ID {} is missing!",
                sepulcher.manager
            ),
        }
    }
}

/// Returns the page to show, if any.
pub(crate) fn enter(ctx: &mut QuestCtx, now_ms: i64) -> Option<String> {
    let manager = ctx.npc_id;
    let target = sepulcher_of_manager(manager)?;
    let page = |suffix: &str| Some(format!("{manager}-{suffix}.html"));
    let leader = ctx.player;

    let Some(members) = ctx.party_members() else {
        return page("SP");
    };
    if members.first() != Some(&leader) {
        return page("NL");
    }
    if !players_in_zone(ctx.world, target.zone).is_empty() {
        return page("FULL");
    }
    if members.len() < PARTY_MEMBER_COUNT {
        return page("SP");
    }
    let minute = minute_of_hour(now_ms);
    if minute < ENTRY_MINUTE {
        return page("NE");
    }

    let manager_oid = ctx.npc;
    let ms_until_start = (60 - minute) * MINUTE_MS;
    ctx.start_script_timer(
        "SPAWN_MYSTERIOUS_CHEST",
        ms_until_start as u64,
        manager_oid,
        leader,
        false,
    );

    for &member in &members {
        let missing = if !matches!(
            four_goblets_state(ctx.world, member),
            Some(state::STARTED | state::COMPLETED)
        ) {
            Some("NS")
        } else if inventory::count_of(ctx.world, member, ENTRANCE_PASS) == 0 {
            Some("SE")
        } else {
            None
        };
        if let Some(suffix) = missing {
            let name = helpers::player_name_or_empty(ctx.world, member);
            let html = ctx.get_htm(&page(suffix)?);
            return Some(html.replace("%member%", &name));
        }
        if weight::current_penalty(ctx.world, member) >= 3 {
            if let Some(member_ctx) = QuestCtx::for_player(ctx.world, member, SCRIPT_NAME) {
                member_ctx.send_sm(sm_ids::PROGRESS_IN_A_QUEST_IS_POSSIBLE_ONLY_WHEN_YOUR_INVENTORY_S_WEIGHT_AND_VOLUME_ARE_LESS_THAN_80_PERCENT_OF_CAPACITY);
            }
            return None;
        }
    }

    prepare_for_new_run(ctx.world, target);

    let nearby: Vec<i32> = members
        .into_iter()
        .filter(|&member| within_3d(ctx.world, leader, member, ENTRY_RANGE))
        .collect();
    for member in nearby {
        death::teleport_player_within(ctx.world, member, target.start_hall, ENTRY_SPREAD);
        let Some(mut member) = QuestCtx::for_player(ctx.world, member, SCRIPT_NAME) else {
            continue;
        };
        member.take_items(ENTRANCE_PASS, 1);
        member.take_items(CHAPEL_KEY, -1);
        super::q00620_four_goblets::set_halisha_defeated(&mut member, false);
        if !member.has_quest_items(&[ANTIQUE_BROOCH]) {
            member.give_items(USED_PASS, 1);
        }
    }

    ctx.start_script_timer(
        &format!("OUST_PLAYERS_{manager}"),
        ms_until_eviction(now_ms) as u64,
        manager_oid,
        0,
        false,
    );
    page("OK")
}

fn prepare_for_new_run(world: &mut World, target: &Sepulcher) {
    remove_leftovers(world, target.zone);
    disable_effect_zones_of_room_4(world, target.id);
    for (sepulcher, _, door) in DOORS {
        if sepulcher == target.id {
            npc::doors::set_door_by_id(world, door, false);
        }
    }
    for gatekeeper_id in gatekeepers_of(target.id) {
        for gatekeeper in world.npcs_with_id(gatekeeper_id).to_vec() {
            if let Some(npc) = world.objects.get_component_mut::<Npc>(&gatekeeper) {
                npc.script_value = 0;
            }
        }
    }
    let slot = target.id as usize;
    world.sepulcher_runs.progress[slot] = 1;
    world.sepulcher_runs.wave_monsters[slot].clear();
}

fn gatekeepers_of(sepulcher: i32) -> std::ops::Range<i32> {
    let first = FIRST_HALL_GATEKEEPER + (sepulcher - 1) * GATEKEEPERS_PER_SEPULCHER;
    first..first + GATEKEEPERS_PER_SEPULCHER
}

fn remove_leftovers(world: &mut World, zone_id: i32) {
    let mut leftovers = Vec::new();
    let World { objects, data, .. } = world;
    let Some(zone) = data.zone_data.by_id(zone_id) else {
        return;
    };
    objects.for_each_mut::<(&Npc, &Position)>(|(npc, pos)| {
        let is_from_a_run = matches!(npc.npc_id, MYSTERIOUS_CHEST | KEY_CHEST | TELEPORTER)
            || data
                .npc_data
                .get(npc.npc_id)
                .is_some_and(|template| template.is_monster());
        if is_from_a_run && zone.contains(pos.x, pos.y, pos.z) {
            leftovers.push(npc.object_id);
        }
    });
    for npc_oid in leftovers {
        npc::despawn_npc_by_oid(world, npc_oid);
    }
}

fn disable_effect_zones_of_room_4(world: &mut World, sepulcher: i32) {
    let room_4 = MYSTERIOUS_CHEST_SPAWNS
        .iter()
        .find(|(s, room, ..)| *s == sepulcher && *room == 4);
    if let Some(&(_, _, x, y, z, _)) = room_4 {
        set_effect_zones_at(world, (x, y, z), false);
    }
}

fn set_effect_zones_at(world: &mut World, (x, y, z): (i32, i32, i32), enabled: bool) {
    let zone_data = &mut world.data.zone_data;
    let here: Vec<usize> = zone_data.zone_indices_at(x, y, z).collect();
    for index in here {
        if let Some(effect) = zone_data.zones[index].effect.as_mut() {
            effect.enabled = enabled;
        }
    }
}

fn disable_effect_zone_of_charm(world: &mut World, killer: i32, zone_skill: i32) {
    let Some(pos) = maybe_position(world, killer) else {
        return;
    };
    let zone_data = &mut world.data.zone_data;
    let here: Vec<usize> = zone_data.zone_indices_at(pos.x, pos.y, pos.z).collect();
    for index in here {
        if let Some(effect) = zone_data.zones[index].effect.as_mut()
            && effect.skills.iter().any(|&(id, _)| id == zone_skill)
        {
            effect.enabled = false;
            break;
        }
    }
}

fn open_gate(ctx: &mut QuestCtx) {
    ctx.set_npc_script_value(1);
    ctx.take_items(CHAPEL_KEY, -1);
    let sepulcher = sepulcher_id(ctx.world, ctx.player);
    let wave = ctx.world.sepulcher_runs.progress[sepulcher as usize] + 1;
    ctx.world.sepulcher_runs.progress[sepulcher as usize] = wave;
    let gate = DOORS.iter().find(|(s, w, _)| *s == sepulcher && *w == wave);
    if let Some(&(_, _, door)) = gate {
        npc::doors::open_door_timed(ctx.world, door, GATE_OPEN_TICKS);
    }
    if wave < LAST_ROOM {
        spawn_mysterious_chest(ctx);
    } else {
        spawn_next_wave(ctx);
    }
    ctx.npc_say_text("The monsters have spawned!");
}

fn spawn_mysterious_chest(ctx: &mut QuestCtx) {
    let sepulcher = sepulcher_id(ctx.world, ctx.player);
    let wave = ctx.world.sepulcher_runs.progress[sepulcher as usize];
    let place = MYSTERIOUS_CHEST_SPAWNS
        .iter()
        .find(|(s, room, ..)| *s == sepulcher && *room == wave);
    if let Some(&(_, _, x, y, z, heading)) = place {
        ctx.add_spawn(MYSTERIOUS_CHEST, x, y, z, heading, false, 0);
    }
}

fn spawn_next_wave(ctx: &mut QuestCtx) {
    let player = ctx.player;
    let sepulcher = sepulcher_id(ctx.world, player);
    if sepulcher == 0 {
        return;
    }
    let slot = sepulcher as usize;
    let wave = ctx.world.sepulcher_runs.progress[slot];
    let monsters: Vec<_> = ctx
        .world
        .data
        .four_sepulchers
        .spawns
        .iter()
        .filter(|s| s.sepulcher == sepulcher && s.wave == wave)
        .copied()
        .collect();
    for m in monsters {
        if let Some(oid) = ctx.add_spawn(m.npc_id, m.x, m.y, m.z, m.heading, false, 0) {
            ctx.world.sepulcher_runs.wave_monsters[slot].push(oid);
        }
    }
    if wave == 4
        && let Some(pos) = maybe_position(ctx.world, player)
    {
        set_effect_zones_at(ctx.world, (pos.x, pos.y, pos.z), true);
    }
    if wave == 2 || wave == 5 {
        schedule_wave_check(ctx, sepulcher);
    } else {
        ctx.world.sepulcher_runs.wave_monsters[slot].clear();
    }
}

fn schedule_wave_check(ctx: &mut QuestCtx, sepulcher: i32) {
    let timer = format!("{WAVE_CHECK_TIMER}{sepulcher}");
    ctx.start_script_timer(&timer, WAVE_CHECK_MS, 0, 0, false);
}

/// Goes on as long as anyone is in the sepulcher. The player who opened the chest may have
/// died and returned to town.
fn check_wave_defeated(ctx: &mut QuestCtx, sepulcher: &Sepulcher) {
    let Some(&player) = players_in_zone(ctx.world, sepulcher.zone).first() else {
        return;
    };
    ctx.player = player;
    let slot = sepulcher.id as usize;
    let mut monsters = std::mem::take(&mut ctx.world.sepulcher_runs.wave_monsters[slot]);
    let last_location = monsters.last().and_then(|&oid| ctx.npc_location(oid));
    monsters.retain(|&oid| !helpers::is_dead(ctx.world, oid));
    if !monsters.is_empty() {
        ctx.world.sepulcher_runs.wave_monsters[slot] = monsters;
        schedule_wave_check(ctx, sepulcher.id);
        return;
    }
    match ctx.world.sepulcher_runs.progress[slot] {
        2 if ctx.roll_bool() => spawn_next_wave(ctx),
        2 => spawn_key_chest(ctx, last_location),
        5 => {
            ctx.world.sepulcher_runs.progress[slot] = 6;
            spawn_next_wave(ctx);
        }
        _ => {}
    }
}

/// Without a location the chest appears at the player.
fn spawn_key_chest(ctx: &mut QuestCtx, location: Option<(i32, i32, i32, i32)>) {
    match location {
        Some((x, y, z, heading)) => {
            ctx.add_spawn(KEY_CHEST, x, y, z, heading, false, 0);
        }
        None => {
            let player = ctx.player;
            ctx.add_spawn_at_object(KEY_CHEST, player, false, 0);
        }
    }
}

fn victim_flees(ctx: &mut QuestCtx) {
    let victim = ctx.npc;
    if ctx.npc_is_dead() {
        return;
    }
    let (Some((x, y, z)), Some(spawn)) = (
        ctx.object_pos(victim),
        ctx.world
            .objects
            .get_component::<Npc>(&victim)
            .map(|npc| npc.spawn_loc),
    ) else {
        return;
    };
    let to_x = spawn.0 + ctx.roll_range(-VICTIM_FLEE_RANGE, VICTIM_FLEE_RANGE);
    let to_y = spawn.1 + ctx.roll_range(-VICTIM_FLEE_RANGE, VICTIM_FLEE_RANGE);
    let distance_from_spawn = f64::from(x - spawn.0).hypot(f64::from(y - spawn.1));
    if distance_from_spawn < VICTIM_MAX_DISTANCE {
        let (to_x, to_y, to_z) = ctx.world.geo.get_valid_location(x, y, z, to_x, to_y, z);
        ctx.npc_move_to(victim, to_x, to_y, to_z);
    }
    let line = VICTIM_LINES[ctx.roll(VICTIM_LINES.len() as i32) as usize];
    ctx.npc_say_text(line);
    ctx.start_script_timer("VICTIM_FLEE", VICTIM_FLEE_MS, victim, 0, false);
}

fn boss_killed(ctx: &mut QuestCtx) {
    let killer = ctx.player;
    let sepulcher = sepulcher_id(ctx.world, killer);
    if sepulcher == 0 {
        return;
    }
    ctx.world.sepulcher_runs.progress[sepulcher as usize] += 1;

    let goblet = GOBLET_BASE + sepulcher;
    for member in ctx.party_members().unwrap_or_default() {
        if !ctx.within_party_range_of_player(member)
            || four_goblets_state(ctx.world, member) != Some(state::STARTED)
        {
            continue;
        }
        let Some(mut member) = QuestCtx::for_player(ctx.world, member, SCRIPT_NAME) else {
            continue;
        };
        super::q00620_four_goblets::set_halisha_defeated(&mut member, true);
        if !member.has_at_least_one_quest_item(&[ANTIQUE_BROOCH, goblet]) {
            member.give_items(goblet, 1);
            member.play_sound("ItemSound.quest_middle");
        }
    }

    spawn_next_wave(ctx);
    ctx.spawn_near_npc(TELEPORTER, true);
}

fn drop_adena(ctx: &mut QuestCtx) {
    let (chest, killer) = (ctx.npc, ctx.player);
    let Some((x, y, z)) = ctx.object_pos(chest) else {
        return;
    };
    let adena = i64::from(ctx.roll_range(300, 1300));
    let pile = ground_items::spawn_ground_item(
        ctx.world,
        ADENA,
        adena,
        0,
        x,
        y,
        z,
        chest,
        DropSource::Npc,
    );
    ground_items::reserve_for(ctx.world, pile, killer, LOOT_PROTECTION_TICKS);
}

pub struct FourSepulchers;

impl QuestScript for FourSepulchers {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        SCRIPT_NAME
    }
    fn html_dir(&self) -> &'static str {
        "ai/areas/ImperialTomb/FourSepulchers"
    }
    fn start_npcs(&self) -> &[i32] {
        &[]
    }
    fn talk_npcs(&self) -> &[i32] {
        &TALK_NPCS
    }
    fn first_talk_npcs(&self) -> &[i32] {
        &TALK_NPCS
    }
    fn kill_npcs(&self) -> &[i32] {
        &KILL_NPCS
    }
    fn spawn_npcs(&self) -> &[i32] {
        &SPAWN_NPCS
    }

    fn on_load(&self, ctx: &mut QuestCtx) {
        schedule_announcement(ctx);
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_first_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let npc_id = ctx.npc_id;
        if npc_id != MYSTERIOUS_CHEST && npc_id != KEY_CHEST {
            return Some(format!("{npc_id}.html"));
        }
        if ctx.npc_script_value() == 0 {
            ctx.set_npc_script_value(1);
            ctx.delete_npc();
            if npc_id == MYSTERIOUS_CHEST {
                spawn_next_wave(ctx);
            } else {
                ctx.give_items(CHAPEL_KEY, 1);
            }
        }
        None
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let quest_state = four_goblets_state(ctx.world, ctx.player);
        match event {
            "ENTER" => match quest_state {
                None => Some(ctx.no_quest_html()),
                Some(state::STARTED) => {
                    let now_ms = ctx.wall_clock_ms();
                    enter(ctx, now_ms)
                }
                Some(_) => Some(event.to_string()),
            },
            "OPEN_GATE" => {
                // The client can send this link from any NPC.
                if !(FIRST_HALL_GATEKEEPER..=LAST_HALL_GATEKEEPER).contains(&ctx.npc_id) {
                    return None;
                }
                if quest_state != Some(state::STARTED) || ctx.npc_script_value() != 0 {
                    return Some(ctx.no_quest_html());
                }
                if ctx.has_quest_items(&[CHAPEL_KEY]) {
                    open_gate(ctx);
                    return None;
                }
                let html = ctx.get_htm("Gatekeeper-no.html");
                Some(html.replace("%npcname%", &ctx.npc_name()))
            }
            _ => Some(event.to_string()),
        }
    }

    fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        match name {
            "SPAWN_MYSTERIOUS_CHEST" => spawn_mysterious_chest(ctx),
            "VICTIM_FLEE" => victim_flees(ctx),
            "REMOVE_PETRIFY" => {
                let statue = ctx.npc;
                effects::handle_buff_expire(ctx.world, statue, PETRIFY.0);
            }
            "ANNOUNCE" => {
                announce_entry(ctx.world);
                schedule_announcement(ctx);
            }
            _ if name.starts_with(WAVE_CHECK_TIMER) => {
                let sepulcher = SEPULCHERS
                    .iter()
                    .find(|s| name == format!("{WAVE_CHECK_TIMER}{}", s.id));
                if let Some(sepulcher) = sepulcher {
                    check_wave_defeated(ctx, sepulcher);
                }
            }
            _ if name.starts_with("OUST_PLAYERS_") => {
                let Some(sepulcher) = sepulcher_of_manager(ctx.npc_id) else {
                    return;
                };
                for player in players_in_zone(ctx.world, sepulcher.zone) {
                    let town_point = ctx.roll(i32::MAX) as usize;
                    death::teleport_to_town(ctx.world, player, town_point);
                }
            }
            _ => {}
        }
    }

    fn on_spawn(&self, ctx: &mut QuestCtx) {
        let npc_oid = ctx.npc;
        npc::spawn_scripts::disable_random_walk(ctx.world, npc_oid);
        match ctx.npc_id {
            ROOM_3_VICTIM => {
                if let Some(victim) = ctx.world.objects.get_component_mut::<Npc>(&npc_oid) {
                    victim.core_ai_disabled = true;
                }
                ctx.npc_set_running(npc_oid);
                ctx.start_script_timer("VICTIM_FLEE", 1000, npc_oid, 0, false);
            }
            ROOM_5_STATUE_GUARD => {
                npc::cast::do_cast(ctx.world, npc_oid, Some(npc_oid), PETRIFY.0, PETRIFY.1);
                ctx.set_npc_can_return_to_spawn_point(npc_oid, false);
                ctx.start_script_timer("REMOVE_PETRIFY", PETRIFIED_MS, npc_oid, 0, false);
            }
            _ => {}
        }
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let npc_id = ctx.npc_id;
        if let Some((zone_skill, line)) = charm_device(npc_id) {
            let killer = ctx.player;
            disable_effect_zone_of_charm(ctx.world, killer, zone_skill);
            ctx.npc_say_text(line);
            return;
        }
        match npc_id {
            ROOM_3_VICTIM => {
                ctx.spawn_near_npc(ROOM_3_CHEST_REWARDER, false);
            }
            ROOM_6_REWARD_CHEST => drop_adena(ctx),
            _ if BOSSES.contains(&npc_id) => boss_killed(ctx),
            _ => {
                let corpse = ctx.npc_location(ctx.npc);
                spawn_key_chest(ctx, corpse);
            }
        }
    }
}
