//! CT_0 `conquerablehalls/RainbowSpringsChateau`: the clan hall won in a
//! mini-game instead of a battle.
//!
//! While registration is open, clan leaders hand all their Clan Hall War
//! Decrees to the messenger. An hour before the game the owner and the three
//! clans that handed in the most decrees are selected, one arena each. The
//! coordinator sends each clan's party into its arena. There the players break
//! treasure boxes for letters, spell the word their arena's yeti calls every
//! five minutes, and get an item to use on the yeti: Nectar hurts the clan's
//! own gourd, Mineral Water heals another arena's gourd, Water swaps gourds
//! and Sulfur would curse another arena. The clan that breaks its own gourd
//! takes the hall; after 58 minutes the game ends in a draw. Either way the
//! owner loses the hall at the end.
//!
//! The messenger, coordinator and yeti pages are the script in
//! `scripts/rainbow_springs_chateau.rs`.

use commons::system_messages::SmParam;
use models::entity::rainbowsprings_attacker_list;

use crate::db::DbCommand;
use crate::model::hall_siege::{HallSiegeStatus, HallSiegeStep, RAINBOW_SPRINGS, RainbowChest};
use crate::network::server_packets::{self, sm_ids};
use crate::scheduler::ScheduledTask;
use crate::world::World;

pub(crate) const WAR_DECREES: i32 = 8034;
pub(crate) const RAINBOW_NECTAR: i32 = 8030;
pub(crate) const RAINBOW_MINERAL_WATER: i32 = 8031;
pub(crate) const RAINBOW_WATER: i32 = 8032;
pub(crate) const RAINBOW_SULFUR: i32 = 8033;

pub(crate) const MESSENGER: i32 = 35604;
pub(crate) const CARETAKER: i32 = 35603;
pub(crate) const CHEST: i32 = 35593;
pub(crate) const CHEST_MIMIC_B: i32 = 35594;
pub(crate) const TREASURE_BOX: i32 = 35595;
const SWEEPER_YETI: i32 = 35600;
pub(crate) const ENRAGED_YETI: i32 = 35592;
const TREASURE_BOXES_PER_ARENA: usize = 10;

pub(crate) const GOURDS: [i32; 4] = [35588, 35589, 35590, 35591];
pub(crate) const YETIS: [i32; 4] = [35596, 35597, 35598, 35599];

/// The skill CT_0 would cast on the Sulfur user's party.
const DEBUFF_SKILL: i32 = 4991;

const ARENAS: [(i32, i32, i32); 4] = [
    (151562, -127080, -2214),
    (153141, -125335, -2214),
    (153892, -127530, -2214),
    (155657, -125752, -2214),
];
/// CT_0's fourth yeti stands at x 156657, a thousand units east of its arena
/// (155657); kept.
const YETIS_SPAWN: [(i32, i32, i32); 4] = [
    (151560, -127075, -2221),
    (153129, -125337, -2221),
    (153884, -127534, -2221),
    (156657, -125753, -2221),
];
const CHESTS_SPAWN: [(i32, i32, i32); 4] = [
    (151560, -127075, -2221),
    (153129, -125337, -2221),
    (153884, -127534, -2221),
    (155657, -125753, -2221),
];
const SWEEPER_YETIS_SPAWN: [(i32, i32, i32, i32); 4] = [
    (151556, -127202, -2208, 16384),
    (153136, -125219, -2208, 16384),
    (153887, -127654, -2208, 16384),
    (155658, -125638, -2208, 16384),
];
/// A treasure box lands up to this far from its arena's point on each axis.
const CHEST_SCATTER: i32 = 400;

const LETTER_A: i32 = 8035;
const LETTER_B: i32 = 8036;
const LETTER_C: i32 = 8037;
const LETTER_D: i32 = 8038;
const LETTER_E: i32 = 8039;
const LETTER_F: i32 = 8040;
const LETTER_G: i32 = 8041;
const LETTER_H: i32 = 8042;
const LETTER_I: i32 = 8043;
const LETTER_K: i32 = 8045;
const LETTER_L: i32 = 8046;
const LETTER_N: i32 = 8047;
const LETTER_O: i32 = 8048;
const LETTER_P: i32 = 8049;
const LETTER_R: i32 = 8050;
const LETTER_S: i32 = 8051;
const LETTER_T: i32 = 8052;
const LETTER_U: i32 = 8053;
const LETTER_W: i32 = 8054;
const LETTER_Y: i32 = 8055;

/// The letters a broken treasure box drops, one per five points of a
/// 0..100 roll (the first takes 0 to 5).
const CHEST_LETTERS: [i32; 20] = [
    LETTER_A, LETTER_B, LETTER_C, LETTER_D, LETTER_E, LETTER_F, LETTER_G, LETTER_H, LETTER_I,
    LETTER_K, LETTER_L, LETTER_N, LETTER_O, LETTER_P, LETTER_R, LETTER_S, LETTER_T, LETTER_U,
    LETTER_W, LETTER_Y,
];

/// A word the yetis call, with the letters it takes.
pub(crate) struct Word {
    pub name: &'static str,
    pub letters: &'static [(i32, i64)],
}

pub(crate) const WORDS: [Word; 8] = [
    Word {
        name: "BABYDUCK",
        letters: &[
            (LETTER_B, 2),
            (LETTER_A, 1),
            (LETTER_Y, 1),
            (LETTER_D, 1),
            (LETTER_U, 1),
            (LETTER_C, 1),
            (LETTER_K, 1),
        ],
    },
    Word {
        name: "ALBATROS",
        letters: &[
            (LETTER_A, 2),
            (LETTER_L, 1),
            (LETTER_B, 1),
            (LETTER_T, 1),
            (LETTER_R, 1),
            (LETTER_O, 1),
            (LETTER_S, 1),
        ],
    },
    Word {
        name: "PELICAN",
        letters: &[
            (LETTER_P, 1),
            (LETTER_E, 1),
            (LETTER_L, 1),
            (LETTER_I, 1),
            (LETTER_C, 1),
            (LETTER_A, 1),
            (LETTER_N, 1),
        ],
    },
    Word {
        name: "KINGFISHER",
        letters: &[
            (LETTER_K, 1),
            (LETTER_I, 1),
            (LETTER_N, 1),
            (LETTER_G, 1),
            (LETTER_F, 1),
            (LETTER_I, 1),
            (LETTER_S, 1),
            (LETTER_H, 1),
            (LETTER_E, 1),
            (LETTER_R, 1),
        ],
    },
    Word {
        name: "CYGNUS",
        letters: &[
            (LETTER_C, 1),
            (LETTER_Y, 1),
            (LETTER_G, 1),
            (LETTER_N, 1),
            (LETTER_U, 1),
            (LETTER_S, 1),
        ],
    },
    // CT_0 checks TRITON for an O too, but does not take it.
    Word {
        name: "TRITON",
        letters: &[(LETTER_T, 2), (LETTER_R, 1), (LETTER_I, 1), (LETTER_N, 1)],
    },
    Word {
        name: "RAINBOW",
        letters: &[
            (LETTER_R, 1),
            (LETTER_A, 1),
            (LETTER_I, 1),
            (LETTER_N, 1),
            (LETTER_B, 1),
            (LETTER_O, 1),
            (LETTER_W, 1),
        ],
    },
    Word {
        name: "SPRING",
        letters: &[
            (LETTER_S, 1),
            (LETTER_P, 1),
            (LETTER_R, 1),
            (LETTER_I, 1),
            (LETTER_N, 1),
            (LETTER_G, 1),
        ],
    },
];

/// TRITON's index in [`WORDS`].
const TRITON: i32 = 5;

/// The owner is put on the list with this many decrees.
const OWNER_WAR_DECREES: i64 = 10_000;
/// The game takes four clans at most.
pub(crate) const MAX_CLANS: usize = 4;
/// The game starts an hour after registration closes and lasts 58 minutes;
/// its players leave the arenas two minutes after it ends.
const START_DELAY_MS: i64 = 3_600_000;
const GAME_LENGTH_MS: i64 = 3_480_000;
const ARENA_EXIT_DELAY_MS: i64 = 120_000;
/// The chest refill runs five seconds into the game, then every minute.
const CHEST_FIRST_MS: i64 = 5_000;
const CHEST_PERIOD_MS: i64 = 60_000;
/// Each yeti calls its first word ten seconds into the game, then every five
/// minutes, to the players within 750 of it.
const WORD_FIRST_MS: i64 = 10_000;
const WORD_PERIOD_MS: i64 = 300_000;
const WORD_RANGE: f64 = 750.0;
const WORD_SHOWN_MS: i32 = 5_000;
const TOP_CENTER: i32 = 2;
/// A Hot Spring item works on a yeti within 60 of its user.
const ITEM_RANGE: f64 = 60.0;
/// What Nectar takes from a gourd and Mineral Water gives back.
const GOURD_HP_STEP: f64 = 1000.0;

pub(crate) fn is_rainbow_springs(hall_id: i32) -> bool {
    hall_id == RAINBOW_SPRINGS
}

fn state(world: &World) -> Option<&crate::model::hall_siege::RainbowSprings> {
    world.hall_sieges.get(&RAINBOW_SPRINGS).map(|s| &s.rainbow)
}

fn state_mut(world: &mut World) -> Option<&mut crate::model::hall_siege::RainbowSprings> {
    world
        .hall_sieges
        .get_mut(&RAINBOW_SPRINGS)
        .map(|s| &mut s.rainbow)
}

/// The clans in the game, by arena.
pub(crate) fn accepted(world: &World) -> Vec<i32> {
    state(world).map(|r| r.accepted.clone()).unwrap_or_default()
}

/// The arena of a clan in the game.
pub(crate) fn arena_of(world: &World, clan_id: i32) -> Option<usize> {
    if clan_id == 0 {
        return None;
    }
    state(world)?.accepted.iter().position(|&c| c == clan_id)
}

/// The constructor's `_winner` and `loadAttackers`: the decrees handed in
/// before a restart. After a restart while waiting for the game, the clans
/// are selected again.
pub(crate) fn apply_loaded(world: &mut World, rows: Vec<rainbowsprings_attacker_list::Model>) {
    let owner = super::owner_of(world, RAINBOW_SPRINGS);
    let Some(siege) = world.hall_sieges.get_mut(&RAINBOW_SPRINGS) else {
        return;
    };
    siege.rainbow.winner = owner;
    for row in rows {
        let count = row.war_decrees_count.unwrap_or(0.0) as i64;
        siege.rainbow.war_decrees.insert(row.clan_id, count);
    }
    if siege.is_waiting_battle() {
        select_clans(world);
    }
}

/// Whether the clan handed in decrees.
pub(crate) fn has_decrees(world: &World, clan_id: i32) -> bool {
    state(world).is_some_and(|r| r.war_decrees.contains_key(&clan_id))
}

/// `Register`: the clan's decrees are taken and it joins the attackers.
pub(crate) fn register_with_decrees(world: &mut World, clan_id: i32, count: i64) {
    if let Some(r) = state_mut(world) {
        r.war_decrees.insert(clan_id, count);
    }
    register_clan(world, clan_id, count);
}

/// `registerClan(clan, count, true)`: on the attacker list and saved.
fn register_clan(world: &mut World, clan_id: i32, count: i64) {
    if let Some(siege) = world.hall_sieges.get_mut(&RAINBOW_SPRINGS) {
        siege.attackers.insert(clan_id);
    }
    let _ = world.db.send(DbCommand::SaveRainbowSpringsAttacker {
        clan_id,
        war_decrees: count,
    });
}

/// `Cancel`: `registerClan(clan, 0, false)`, which only deletes the saved row.
/// The clan keeps its place and its decrees until it takes the refund.
pub(crate) fn cancel_registration(world: &mut World, clan_id: i32) {
    let _ = world
        .db
        .send(DbCommand::RemoveRainbowSpringsAttacker { clan_id });
}

/// `Unregister` while registering: the clan's decrees leave the list; returns
/// how many it had.
pub(crate) fn take_back_decrees(world: &mut World, clan_id: i32) -> Option<i64> {
    state_mut(world)?.war_decrees.remove(&clan_id)
}

/// `Unregister` while waiting for the game: the clan leaves the game.
pub(crate) fn leave_game(world: &mut World, clan_id: i32) {
    if let Some(r) = state_mut(world) {
        r.accepted.retain(|&c| c != clan_id);
    }
}

/// `selectClans`: the owner, then the clans with the most decrees, up to
/// four. A clan that is gone or being dissolved loses its decrees. Ties go to
/// the lowest clan id.
fn select_clans(world: &mut World) {
    let owner = super::owner_of(world, RAINBOW_SPRINGS);
    let mut accepted = Vec::new();
    if world.clans.contains_key(&owner) {
        accepted.push(owner);
    }
    let mut candidates = state(world)
        .map(|r| r.war_decrees.clone())
        .unwrap_or_default();
    while accepted.len() < MAX_CLANS && !candidates.is_empty() {
        let mut best = (0, -1);
        for (&clan_id, &count) in &candidates {
            if count > best.1 {
                best = (clan_id, count);
            }
        }
        candidates.remove(&best.0);
        let usable = world
            .clans
            .get(&best.0)
            .is_some_and(|c| c.dissolving_expiry_time <= 0);
        if !usable {
            if let Some(r) = state_mut(world) {
                r.war_decrees.remove(&best.0);
            }
            continue;
        }
        if !accepted.contains(&best.0) {
            accepted.push(best.0);
        }
    }
    let pkt = server_packets::system_message_with(
        sm_ids::YOU_HAVE_BEEN_REGISTERED_FOR_A_CLAN_HALL_WAR_PLEASE_MOVE_TO_THE_LEFT_SIDE_OF_THE_CLAN_HALL_S_ARENA_AND_GET_READY,
        &[],
    );
    for &clan_id in &accepted {
        for member in crate::game_loop::clans::online_members(world, clan_id) {
            crate::game_loop::helpers::send_to_player(world, member, pkt.clone());
        }
    }
    if let Some(r) = state_mut(world) {
        r.accepted = accepted;
    }
}

/// The Rainbow Springs `prepareOwner`: the owner goes on the list (and keeps
/// the hall until the game ends), the clans are selected, the hall is
/// emptied, and the game starts in an hour.
pub(crate) fn prepare_owner(world: &mut World) {
    let owner = super::owner_of(world, RAINBOW_SPRINGS);
    // CT_0 fails here when the owner's clan is gone.
    if owner > 0 && world.clans.contains_key(&owner) {
        register_clan(world, owner, OWNER_WAR_DECREES);
    }
    select_clans(world);
    super::banish_foreigners(world, RAINBOW_SPRINGS);
    let pkt = server_packets::system_message_with(
        sm_ids::THE_REGISTRATION_TERM_FOR_S1_HAS_ENDED,
        &[SmParam::Text(super::hall_name(world, RAINBOW_SPRINGS))],
    );
    world.broadcast_to_all_online(&pkt);
    super::set_status(world, RAINBOW_SPRINGS, HallSiegeStatus::WaitingBattle);
    super::schedule_step(world, RAINBOW_SPRINGS, HallSiegeStep::Start, START_DELAY_MS);
}

/// The Rainbow Springs `startSiege`: fewer than two clans cancel the game
/// (CT_0 then schedules nothing, so the hall waits for battle until a
/// restart). Otherwise the gourds, yetis and chests come and the game runs 58
/// minutes. The hall's status stays "waiting for battle" all along.
pub(crate) fn start_siege(world: &mut World) {
    if accepted(world).len() < 2 {
        on_siege_ends(world);
        if let Some(r) = state_mut(world) {
            r.accepted.clear();
        }
        super::update_next_siege(world, RAINBOW_SPRINGS, commons::util::now_millis());
        let pkt = server_packets::system_message_with(
            sm_ids::THE_SIEGE_OF_S1_HAS_BEEN_CANCELED_DUE_TO_LACK_OF_INTEREST,
            &[SmParam::Text(super::hall_name(world, RAINBOW_SPRINGS))],
        );
        world.broadcast_to_all_online(&pkt);
        return;
    }
    spawn_gourds(world);
    spawn_yetis(world);
    super::schedule_step(
        world,
        RAINBOW_SPRINGS,
        HallSiegeStep::FinishGame,
        GAME_LENGTH_MS,
    );
}

/// `finishGame`: the siege ends, and two minutes later the players still
/// listed as in the arenas go to town.
pub(crate) fn finish_game(world: &mut World) {
    super::end_siege(world, RAINBOW_SPRINGS);
    crate::game_loop::time::schedule_in_ms(
        world,
        ARENA_EXIT_DELAY_MS,
        ScheduledTask::RainbowSpringsArenaExit,
    );
}

/// The arena-exit timer fired.
pub(crate) fn send_players_home(world: &mut World) {
    let players = state_mut(world)
        .map(|r| std::mem::take(&mut r.players_on_arena))
        .unwrap_or_default();
    for oid in players {
        if crate::game_loop::helpers::client_for_player(world, oid).is_some() {
            crate::game_loop::combat::death::restart::teleport_to_town(world, oid, 0);
        }
    }
}

/// The Rainbow Springs `endSiege` prelude: the owner loses the hall, win,
/// lose or draw; a winner gets it back from the base `endSiege`.
pub(crate) fn before_end(world: &mut World) {
    if super::owner_of(world, RAINBOW_SPRINGS) > 0 {
        super::free_hall(world, RAINBOW_SPRINGS);
    }
}

/// The Rainbow Springs `getWinner`.
pub(crate) fn winner(world: &World) -> Option<i32> {
    state(world).map(|r| r.winner).filter(|&id| id > 0)
}

/// The Rainbow Springs `onSiegeEnds`: gourds, yetis and chests go and the
/// saved list is cleared. The clans keep their decrees and their places in
/// memory, as in CT_0, until the next selection.
pub(crate) fn on_siege_ends(world: &mut World) {
    unspawn_gourds(world);
    unspawn_yetis(world);
    unspawn_chests(world);
    let _ = world.db.send(DbCommand::ClearRainbowSpringsAttackers);
}

fn spawn(world: &mut World, npc_id: i32, x: i32, y: i32, z: i32, heading: i32) -> Option<i32> {
    let oid = crate::game_loop::npc::spawn_npc_at(world, npc_id, x, y, z, heading)?;
    crate::game_loop::npc::introduce_npc(world, oid);
    Some(oid)
}

/// `spawnGourds`: a gourd in each clan's arena, a sweeper yeti in every
/// arena, and the chest refill.
fn spawn_gourds(world: &mut World) {
    let clans = accepted(world).len();
    if clans < 2 {
        return;
    }
    for (arena, &(x, y, z)) in ARENAS.iter().enumerate().take(clans) {
        let oid = spawn(world, GOURDS[arena], x + 150, y + 150, z, 1);
        if let Some(r) = state_mut(world) {
            r.gourds[arena] = oid;
        }
    }
    for (x, y, z, heading) in SWEEPER_YETIS_SPAWN {
        if let Some(oid) = spawn(world, SWEEPER_YETI, x, y, z, heading)
            && let Some(r) = state_mut(world)
        {
            r.chests.push(RainbowChest {
                oid,
                npc_id: SWEEPER_YETI,
                arena: -1,
            });
        }
    }
    let Some(generation) = state_mut(world).map(|r| {
        r.chest_task_generation += 1;
        r.chest_task_generation
    }) else {
        return;
    };
    crate::game_loop::time::schedule_in_ms(
        world,
        CHEST_FIRST_MS,
        ScheduledTask::RainbowSpringsChests { generation },
    );
}

/// `spawnYetis`: each clan's yeti, which calls a word every five minutes.
/// CT_0 keeps a handle on the last yeti's word task only, so the others go
/// on calling words after the game.
fn spawn_yetis(world: &mut World) {
    let clans = accepted(world).len();
    let Some(generation) = state_mut(world).map(|r| {
        r.word_task_generation += 1;
        r.word_task_generation
    }) else {
        return;
    };
    let mut spawned = Vec::new();
    for (arena, &(x, y, z)) in YETIS_SPAWN.iter().enumerate().take(clans) {
        if state(world).is_some_and(|r| r.yetis[arena].is_some()) {
            continue;
        }
        let Some(oid) = spawn(world, YETIS[arena], x, y, z, 1) else {
            continue;
        };
        if let Some(r) = state_mut(world) {
            r.yetis[arena] = Some(oid);
        }
        spawned.push((oid, x, y));
    }
    let last = spawned.len().saturating_sub(1);
    for (i, (yeti_oid, x, y)) in spawned.into_iter().enumerate() {
        crate::game_loop::time::schedule_in_ms(
            world,
            WORD_FIRST_MS,
            ScheduledTask::RainbowSpringsWord {
                yeti_oid,
                x,
                y,
                generation: (i == last).then_some(generation),
            },
        );
    }
}

/// `unSpawnYetis`. CT_0 never forgets a yeti it deleted, so no yeti would
/// come in any later game until a restart; the port forgets them (see
/// PURE_INTERLUDE "Clan-hall sieges").
fn unspawn_yetis(world: &mut World) {
    let clans = accepted(world).len();
    let yetis: Vec<i32> = match state_mut(world) {
        Some(r) => {
            r.word_task_generation += 1;
            r.yetis
                .iter_mut()
                .take(clans)
                .filter_map(Option::take)
                .collect()
        }
        None => return,
    };
    for oid in yetis {
        crate::game_loop::npc::despawn_npc_by_oid(world, oid);
    }
}

/// `unSpawnGourds`: the gourds of the arenas in the game.
fn unspawn_gourds(world: &mut World) {
    let clans = accepted(world).len();
    let gourds: Vec<i32> = state(world)
        .map(|r| r.gourds.iter().take(clans).flatten().copied().collect())
        .unwrap_or_default();
    for oid in gourds {
        crate::game_loop::npc::despawn_npc_by_oid(world, oid);
    }
}

/// `unSpawnChests`: the refill stops and every chest and sweeper yeti goes.
fn unspawn_chests(world: &mut World) {
    let chests = match state_mut(world) {
        Some(r) => {
            r.chest_task_generation += 1;
            std::mem::take(&mut r.chests)
        }
        None => return,
    };
    for chest in chests {
        crate::game_loop::npc::despawn_npc_by_oid(world, chest.oid);
    }
}

/// `ChestsSpawn`: every arena in the game gets back to ten treasure boxes and
/// one mimic of each kind. A box broken by someone outside the game stays
/// counted.
pub(crate) fn refill_chests(world: &mut World, generation: u64) {
    let Some(r) = state(world) else {
        return;
    };
    if r.chest_task_generation != generation {
        return;
    }
    let clans = r.accepted.len();
    for arena in 0..clans {
        let (boxes, has_mimic_a, has_mimic_b) = state(world).map_or((0, true, true), |r| {
            let here = r.chests.iter().filter(|c| c.arena == arena as i32);
            let mut counts = (0, false, false);
            for chest in here {
                match chest.npc_id {
                    TREASURE_BOX => counts.0 += 1,
                    CHEST => counts.1 = true,
                    CHEST_MIMIC_B => counts.2 = true,
                    _ => {}
                }
            }
            counts
        });
        for _ in boxes..TREASURE_BOXES_PER_ARENA {
            spawn_chest(world, TREASURE_BOX, arena);
        }
        if !has_mimic_a {
            spawn_chest(world, CHEST, arena);
        }
        if !has_mimic_b {
            spawn_chest(world, CHEST_MIMIC_B, arena);
        }
    }
    crate::game_loop::time::schedule_in_ms(
        world,
        CHEST_PERIOD_MS,
        ScheduledTask::RainbowSpringsChests { generation },
    );
}

fn spawn_chest(world: &mut World, npc_id: i32, arena: usize) {
    let (x, y, z) = CHESTS_SPAWN[arena];
    let x = x - CHEST_SCATTER + world.roll(CHEST_SCATTER * 2 + 1);
    let y = y - CHEST_SCATTER + world.roll(CHEST_SCATTER * 2 + 1);
    if let Some(oid) = spawn(world, npc_id, x, y, z, 0)
        && let Some(r) = state_mut(world)
    {
        r.chests.push(RainbowChest {
            oid,
            npc_id,
            arena: arena as i32,
        });
    }
}

/// `GenerateTask`: the yeti picks the word to spell and shows it to the
/// players within 750 of it in its map region. Every yeti picks its own, and
/// the last one picked is the one that counts.
pub(crate) fn call_word(world: &mut World, yeti_oid: i32, x: i32, y: i32, generation: Option<u64>) {
    let current = state(world).map(|r| r.word_task_generation);
    if current.is_none() || generation.is_some_and(|g| Some(g) != current) {
        return;
    }
    // A deleted yeti keeps its last place in CT_0.
    let (x, y) = crate::game_loop::space::position::maybe_position(world, yeti_oid)
        .map_or((x, y), |p| (p.x, p.y));
    let word = world.roll(WORDS.len() as i32);
    if let Some(r) = state_mut(world) {
        r.generated = word;
    }
    let pkt = server_packets::ex_show_screen_message(
        WORDS[word as usize].name,
        TOP_CENTER,
        WORD_SHOWN_MS,
    );
    let region = region_loc_id(world, x, y);
    let near: Vec<i32> = world
        .in_game_player_oids()
        .filter(|&oid| {
            crate::game_loop::space::position::maybe_position(world, oid).is_some_and(|p| {
                region_loc_id(world, p.x, p.y) == region
                    && crate::geo::distance::within_2d_xy(world, oid, x, y, WORD_RANGE)
            })
        })
        .collect();
    for oid in near {
        crate::game_loop::helpers::send_to_player(world, oid, pkt.clone());
    }
    crate::game_loop::time::schedule_in_ms(
        world,
        WORD_PERIOD_MS,
        ScheduledTask::RainbowSpringsWord {
            yeti_oid,
            x,
            y,
            generation,
        },
    );
}

/// `MapRegionData.getMapRegionLocId`.
fn region_loc_id(world: &World, x: i32, y: i32) -> i32 {
    world
        .data
        .map_region
        .region_at(x, y)
        .map_or(0, |r| r.loc_id)
}

/// The word the yetis want now, `None` before the first call.
pub(crate) fn current_word(world: &World) -> Option<&'static Word> {
    let generated = state(world)?.generated;
    usize::try_from(generated).ok().and_then(|i| WORDS.get(i))
}

/// The letters `getItem` checks for: the word's, plus TRITON's O.
pub(crate) fn letters_checked(world: &World) -> Vec<(i32, i64)> {
    let Some(r) = state(world) else {
        return Vec::new();
    };
    let Some(word) = current_word(world) else {
        return Vec::new();
    };
    let mut needed: Vec<(i32, i64)> = Vec::new();
    for &(item, count) in word.letters {
        match needed.iter_mut().find(|(i, _)| *i == item) {
            Some(entry) => entry.1 += count,
            None => needed.push((item, count)),
        }
    }
    if r.generated == TRITON {
        needed.push((LETTER_O, 1));
    }
    needed
}

/// The item a spelled word earns: the first six words mostly give Nectar,
/// the last two mostly the other three.
pub(crate) fn word_reward(world: &World) -> i32 {
    let generated = state(world).map_or(-1, |r| r.generated);
    let roll = world.roll(100);
    if (0..=5).contains(&generated) {
        match roll {
            0..70 => RAINBOW_NECTAR,
            70..80 => RAINBOW_MINERAL_WATER,
            80..90 => RAINBOW_WATER,
            _ => RAINBOW_SULFUR,
        }
    } else {
        match roll {
            0..10 => RAINBOW_NECTAR,
            10..40 => RAINBOW_MINERAL_WATER,
            40..70 => RAINBOW_WATER,
            _ => RAINBOW_SULFUR,
        }
    }
}

/// `portToArena`: the leader's party loses its effects and servitors and
/// goes into the clan's arena, listed as playing.
pub(crate) fn port_to_arena(world: &mut World, leader: i32, arena: usize) {
    let Some(&(x, y, z)) = ARENAS.get(arena) else {
        tracing::warn!("RainbowSpringsChateau: Wrong arena id passed: {arena}");
        return;
    };
    let members = crate::game_loop::party::party_members(world, leader).unwrap_or_default();
    for member in members {
        crate::game_loop::skills::effects::dispel_all(world, member);
        crate::game_loop::servitor::unsummon_servitor(world, member);
        if let Some(r) = state_mut(world) {
            r.players_on_arena.push(member);
        }
        crate::game_loop::death::teleport_player_scattered(world, member, x, y, z);
    }
}

/// The Rainbow Springs `onKill`, for a killer in the game: a broken box drops
/// a letter, and the clan that breaks its own gourd wins.
pub(crate) fn on_kill(world: &mut World, killer: i32, npc_oid: i32, npc_id: i32) {
    let clan_id = crate::game_loop::clans::clan_of_or_zero(world, killer);
    let Some(arena) = arena_of(world, clan_id) else {
        return;
    };
    if matches!(npc_id, CHEST | CHEST_MIMIC_B | TREASURE_BOX) {
        if let Some(r) = state_mut(world) {
            r.chests.retain(|c| c.oid != npc_oid);
        }
        let chance = world.roll(100);
        let letter = CHEST_LETTERS[((chance - 1).max(0) / 5) as usize];
        if let Some(p) = crate::game_loop::space::position::maybe_position(world, npc_oid) {
            crate::game_loop::items::ground_items::spawn_ground_item(
                world,
                letter,
                1,
                0,
                p.x,
                p.y,
                p.z,
                npc_oid,
                crate::game_loop::items::ground_items::DropSource::Npc,
            );
        }
    }
    if npc_id == GOURDS[arena] {
        if let Some(siege) = world.hall_sieges.get_mut(&RAINBOW_SPRINGS) {
            siege.mission_accomplished = true;
            siege.rainbow.winner = clan_id;
        }
        super::cancel_siege_task(world, RAINBOW_SPRINGS);
        finish_game(world);
    }
}

/// CT_0 `rndEx`: a random arena other than `except`, if 127 tries find one.
fn random_other_arena(world: &World, clans: usize, except: usize) -> usize {
    let mut pick = except;
    for _ in 0..i8::MAX {
        pick = world.roll(clans as i32) as usize;
        if pick != except {
            break;
        }
    }
    pick
}

/// The Rainbow Springs `onSkillSee`: a Hot Spring item used on a yeti by a
/// player in the game standing within 60 of it.
pub(crate) fn on_item_used(world: &mut World, caster: i32, yeti_oid: i32, skill_id: i32) {
    let clan_id = crate::game_loop::clans::clan_of_or_zero(world, caster);
    let Some(arena) = arena_of(world, clan_id) else {
        return;
    };
    if !crate::geo::distance::within_2d(world, yeti_oid, caster, ITEM_RANGE) {
        return;
    }
    let clans = accepted(world).len();
    match skill_id {
        // Hot Spring Nectar.
        2240 => {
            if world.roll(100) < 10
                && let Some(p) = crate::game_loop::space::position::maybe_position(world, caster)
            {
                spawn(world, ENRAGED_YETI, p.x + 10, p.y + 10, p.z, 0);
            }
            reduce_gourd_hp(world, arena, caster);
        }
        // Hot Spring Mineral Water.
        2241 => {
            let other = random_other_arena(world, clans, arena);
            increase_gourd_hp(world, other);
        }
        // Hot Spring Water.
        2242 => {
            let other = random_other_arena(world, clans, arena);
            move_gourds(world, other);
        }
        // Hot Spring Sulfur.
        2243 => {
            let other = random_other_arena(world, clans, arena);
            cast_debuffs_on_enemies(world, caster, other);
        }
        _ => {}
    }
}

fn gourd(world: &World, arena: usize) -> Option<i32> {
    state(world)?.gourds.get(arena).copied().flatten()
}

/// `reduceGourdHp`: 1000 damage from the user, which may break it.
fn reduce_gourd_hp(world: &mut World, arena: usize, attacker: i32) {
    if let Some(oid) = gourd(world, arena) {
        crate::game_loop::combat::npc_receive_damage(world, oid, attacker, GOURD_HP_STEP, false);
    }
}

/// `increaseGourdHp`: 1000 HP back, up to the gourd's maximum.
fn increase_gourd_hp(world: &mut World, arena: usize) {
    if let Some(oid) = gourd(world, arena) {
        crate::game_loop::skills::instant::heal_npc(world, oid, GOURD_HP_STEP);
    }
}

/// `moveGourds(index)`: meant to swap the first `index` gourds around, but
/// CT_0 walks the array it rewrites. For example with `index` 2 the first
/// gourd moves onto the second's spot and the array then names it twice; the
/// second gourd stays where it is, forgotten (it is not removed at the end).
/// With `index` 0 or 1 nothing moves, so with two clans Water does nothing.
fn move_gourds(world: &mut World, index: usize) {
    for i in 0..index {
        let (Some(old), Some(cur)) = (gourd(world, index - 1 - i), gourd(world, i)) else {
            // CT_0 throws on a missing gourd.
            return;
        };
        if let Some(r) = state_mut(world) {
            r.gourds[index - 1 - i] = Some(cur);
        }
        let Some(p) = crate::game_loop::space::position::maybe_position(world, old) else {
            return;
        };
        teleport_npc_scattered(world, cur, p.x, p.y, p.z);
    }
}

/// `npc.teleToLocation(x, y, z, 0, true)`.
fn teleport_npc_scattered(world: &mut World, npc_oid: i32, x: i32, y: i32, z: i32) {
    let offset = world.cfg.character.teleport_offset();
    let (x, y) = if offset > 0 {
        let span = offset * 2 + 1;
        (x - offset + world.roll(span), y - offset + world.roll(span))
    } else {
        (x, y)
    };
    crate::game_loop::net::broadcast::broadcast_from(
        world,
        npc_oid,
        &server_packets::teleport_to_location(npc_oid, x, y, z, 0),
    );
    world
        .objects
        .remove_component::<crate::model::components::space::Movement>(&npc_oid);
    crate::game_loop::space::position::set_position(world, npc_oid, (x, y, z));
    crate::game_loop::space::visibility::update_npc_region(world, npc_oid);
}

/// `castDebuffsOnEnemies(player, myArena)`: CT_0 curses the user's own party,
/// and only when the arena picked is the user's own, which `rndEx` avoids:
/// in practice Sulfur does nothing.
fn cast_debuffs_on_enemies(world: &mut World, caster: i32, my_arena: usize) {
    let clan_id = crate::game_loop::clans::clan_of_or_zero(world, caster);
    let Some(arena) = arena_of(world, clan_id) else {
        return;
    };
    if !state(world).is_some_and(|r| r.players_on_arena.contains(&caster)) {
        return;
    }
    // CT_0 throws for a player without a party.
    let members = crate::game_loop::party::party_members(world, caster).unwrap_or_default();
    if arena != my_arena {
        return;
    }
    let Some(skill) = crate::game_loop::skills::skill_by_id(world, DEBUFF_SKILL, 1) else {
        return;
    };
    for member in members {
        crate::game_loop::skills::effects::apply_skill_effects(world, member, member, &skill);
    }
}
