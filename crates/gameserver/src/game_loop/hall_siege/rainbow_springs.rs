//! Rainbow Springs Château, the clan hall won in a game instead of a battle.
//!
//! Clan leaders hand all their Clan Hall War Decrees to the messenger. An hour
//! before the game the owner and the clans that handed in the most decrees are
//! chosen, four clans at most, and the coordinator sends each clan's party into its
//! own arena. When the game starts the owner loses the hall. The players break
//! treasure boxes for letters and spell the word that the yetis called last. Every
//! word earns an item to use on the arena's yeti:
//!
//! - Nectar hurts the clan's own gourd, or wakes an angry yeti.
//! - Mineral Water heals the gourds of the three other arenas.
//! - Water exchanges the HP of the clan's gourd with that of another gourd.
//! - Sulfur slows down everybody in the three other arenas for a minute.
//!
//! The clan whose gourd breaks first takes the hall. After 58 minutes nobody does.
//! All four arenas are set up, even if fewer clans play.
//!
//! The pages are the script in `scripts/rainbow_springs_chateau.rs`.

use commons::system_messages::SmParam;
use models::entity::rainbowsprings_attacker_list;

use crate::db::DbCommand;
use crate::game_loop::clans::{clan_of_or_zero, online_members};
use crate::game_loop::items::ground_items::{DropSource, despawn_ground_item, spawn_ground_item};
use crate::game_loop::npc::say::npc_shout_text;
use crate::game_loop::npc::{despawn_npc_by_oid, introduce_npc, spawn_unseen_npc_at};
use crate::game_loop::space::position::{maybe_position, region_cell_of};
use crate::game_loop::time::schedule_in_ms;
use crate::model::components::commerce::GroundItem;
use crate::model::components::space::Position;
use crate::model::components::stats::Vitals;
use crate::model::hall_siege::{
    HallSiegeStatus, HallSiegeStep, RAINBOW_SPRINGS, RainbowChest, RainbowSprings,
};
use crate::network::server_packets::{self, sm_ids};
use crate::scheduler::{RainbowSpringsEvent, ScheduledTask};
use crate::world::World;

pub(crate) const WAR_DECREES: i32 = 8034;
const NECTAR: i32 = 8030;
const MINERAL_WATER: i32 = 8031;
const WATER: i32 = 8032;
const SULFUR: i32 = 8033;

const NECTAR_SKILL: i32 = 2240;
const MINERAL_WATER_SKILL: i32 = 2241;
const WATER_SKILL: i32 = 2242;
const SULFUR_SKILL: i32 = 2243;
const SLOWNESS_SKILL: i32 = 4991;

pub(crate) const MESSENGER: i32 = 35604;
pub(crate) const CARETAKER: i32 = 35603;
pub(crate) const PHYSICAL_MIMIC: i32 = 35593;
pub(crate) const MAGICAL_MIMIC: i32 = 35594;
pub(crate) const TREASURE_BOX: i32 = 35595;
pub(crate) const SWEEPER: i32 = 35600;
pub(crate) const ENRAGED_YETI: i32 = 35592;
pub(crate) const GOURDS: [i32; ARENA_COUNT] = [35588, 35589, 35590, 35591];
pub(crate) const YETIS: [i32; ARENA_COUNT] = [35596, 35597, 35598, 35599];
/// How many of each an arena holds.
const CHESTS_PER_ARENA: [(i32, usize); 3] =
    [(TREASURE_BOX, 10), (PHYSICAL_MIMIC, 1), (MAGICAL_MIMIC, 1)];

const ARENA_COUNT: usize = 4;
const ARENA_RADIUS: f64 = 660.0;
const ARENAS: [(i32, i32, i32); ARENA_COUNT] = [
    (151562, -127080, -2214),
    (153141, -125335, -2214),
    (153892, -127530, -2214),
    (155657, -125752, -2214),
];
const SWEEPERS_SPAWN: [(i32, i32, i32); ARENA_COUNT] = [
    (151556, -127202, -2208),
    (153136, -125219, -2208),
    (153887, -127654, -2208),
    (155658, -125638, -2208),
];
const SWEEPER_HEADING: i32 = 16384;
/// A gourd stands this far from the middle of its arena on each axis, so that the
/// yeti in the middle can be reached.
const GOURD_OFFSET: i32 = 150;
/// A treasure box lands up to this far from the middle of its arena on each axis.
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

/// The letters in a treasure box.
pub(crate) const CHEST_LETTERS: [i32; 20] = [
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
            (LETTER_I, 2),
            (LETTER_N, 1),
            (LETTER_G, 1),
            (LETTER_F, 1),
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
    Word {
        name: "TRITON",
        letters: &[
            (LETTER_T, 2),
            (LETTER_R, 1),
            (LETTER_I, 1),
            (LETTER_O, 1),
            (LETTER_N, 1),
        ],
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

/// The game takes four clans at most.
const MAX_CLANS: usize = ARENA_COUNT;
const GAME_LENGTH_MS: i64 = 58 * 60_000;
/// The players leave the arenas this long after the game.
const ARENA_EXIT_DELAY_MS: i64 = 2 * 60_000;
/// How long before the game the clans in it are reminded.
const COUNTDOWN_SECONDS: [i32; 19] = [
    3000, 2400, 1800, 1200, 600, 300, 180, 120, 60, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1,
];
const FIRST_CHESTS_DELAY_MS: i64 = 5_000;
const CHESTS_PERIOD_MS: i64 = 60_000;
const WELCOME_DELAY_MS: i64 = 10_000;
const FIRST_WORD_AFTER_WELCOME_MS: i64 = 1_000;
const WORD_PERIOD_MS: i64 = 3 * 60_000;
const WORD_SHOWN_MS: i32 = 10_000;
const TOP_CENTER: i32 = 2;
const FIRST_STANDINGS_DELAY_MS: i64 = 60_000;
const STANDINGS_PERIOD_MS: i64 = 3 * 60_000;

const NECTAR_HIT_CHANCE_PERCENT: i32 = 90;
const NECTAR_DAMAGE: f64 = 100_000.0;
const MINERAL_WATER_HP: f64 = 40_000.0;
/// Sulfur works for a minute. Its slowness lasts five seconds, so it is cast again
/// and again on everybody in the arena.
const SULFUR_PULSES: u8 = 12;
const SULFUR_PULSE_MS: i64 = 5_000;

/// The sweepers clean up for five minutes.
const SWEEP_ROUNDS: u8 = 10;
const SWEEP_PERIOD_MS: i64 = 30_000;
const SWEEP_RADIUS: f64 = 450.0;
const SWEEP_ITEMS_PER_ROUND: usize = 20;
/// Zariche and Akamanah have rules of their own.
const CURSED_WEAPONS: [i32; 2] = [8190, 8689];

pub(crate) fn is_rainbow_springs(hall_id: i32) -> bool {
    hall_id == RAINBOW_SPRINGS
}

fn state(world: &World) -> Option<&RainbowSprings> {
    world.hall_sieges.get(&RAINBOW_SPRINGS).map(|s| &s.rainbow)
}

fn state_mut(world: &mut World) -> Option<&mut RainbowSprings> {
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

/// The decrees handed in before a restart.
pub(crate) fn apply_loaded(world: &mut World, rows: Vec<rainbowsprings_attacker_list::Model>) {
    let owner = super::owner_of(world, RAINBOW_SPRINGS);
    let Some(siege) = world.hall_sieges.get_mut(&RAINBOW_SPRINGS) else {
        return;
    };
    // The owner plays without handing in decrees.
    for row in rows.into_iter().filter(|row| row.clan_id != owner) {
        let count = row.war_decrees_count.unwrap_or(0.0) as i64;
        siege.rainbow.war_decrees.insert(row.clan_id, count);
    }
}

/// Whether the clan handed in decrees.
pub(crate) fn has_decrees(world: &World, clan_id: i32) -> bool {
    state(world).is_some_and(|r| r.war_decrees.contains_key(&clan_id))
}

pub(crate) fn register_with_decrees(world: &mut World, clan_id: i32, count: i64) {
    if let Some(siege) = world.hall_sieges.get_mut(&RAINBOW_SPRINGS) {
        siege.rainbow.war_decrees.insert(clan_id, count);
        siege.attackers.insert(clan_id);
    }
    save_decrees(world, clan_id, count);
}

fn save_decrees(world: &World, clan_id: i32, war_decrees: i64) {
    let _ = world.db.send(DbCommand::SaveRainbowSpringsAttacker {
        clan_id,
        war_decrees,
    });
}

/// Takes the clan off the list. Returns how many decrees it had handed in.
pub(crate) fn cancel_registration(world: &mut World, clan_id: i32) -> Option<i64> {
    let siege = world.hall_sieges.get_mut(&RAINBOW_SPRINGS)?;
    let count = siege.rainbow.war_decrees.remove(&clan_id)?;
    siege.attackers.remove(&clan_id);
    let _ = world
        .db
        .send(DbCommand::RemoveRainbowSpringsAttacker { clan_id });
    Some(count)
}

/// Chooses the owner, then the clans with the most decrees. Ties go to the lowest
/// clan id. The other clans are told that they are out.
fn select_clans(world: &mut World) {
    let owner = super::owner_of(world, RAINBOW_SPRINGS);
    let mut chosen = Vec::new();
    if world.clans.contains_key(&owner) {
        chosen.push(owner);
        // A restart during the game would forget a clan that is not on the list.
        save_decrees(world, owner, 0);
    }
    let mut candidates: Vec<(i32, i64)> = state(world)
        .map(|r| {
            r.war_decrees
                .iter()
                .map(|(&id, &count)| (id, count))
                .collect()
        })
        .unwrap_or_default();
    candidates.sort_by_key(|&(clan_id, count)| (std::cmp::Reverse(count), clan_id));
    for (clan_id, _) in candidates {
        if clan_id == owner {
            continue;
        }
        let clan = world.clans.get(&clan_id);
        let can_play = clan.is_some_and(|c| c.dissolving_expiry_time <= 0);
        if can_play && chosen.len() < MAX_CLANS {
            chosen.push(clan_id);
            continue;
        }
        if can_play {
            tell_rejected_leader(world, clan_id);
        }
        cancel_registration(world, clan_id);
    }
    if let Some(siege) = world.hall_sieges.get_mut(&RAINBOW_SPRINGS) {
        siege.attackers = chosen.iter().copied().collect();
        siege.rainbow.accepted = chosen;
    }
}

fn tell_rejected_leader(world: &World, clan_id: i32) {
    let Some(leader) = world.clans.get(&clan_id).map(|c| c.leader_id) else {
        return;
    };
    crate::game_loop::helpers::send_sm_to_player(
        world,
        leader,
        sm_ids::YOU_HAVE_FAILED_IN_YOUR_ATTEMPT_TO_REGISTER_FOR_THE_CLAN_HALL_WAR_PLEASE_TRY_AGAIN,
        &[],
    );
}

/// Sends a message to everybody online in the clans of the game.
fn tell_players(world: &World, message: i16, params: &[SmParam]) {
    let packet = server_packets::system_message_with(message, params);
    for clan_id in accepted(world) {
        for member in online_members(world, clan_id) {
            crate::game_loop::helpers::send_to_player(world, member, packet.clone());
        }
    }
}

fn hall_name(world: &World) -> SmParam {
    SmParam::Text(super::hall_name(world, RAINBOW_SPRINGS))
}

/// Registration closes: the clans are chosen, and the game starts in an hour.
pub(crate) fn prepare_owner(world: &mut World) {
    select_clans(world);
    super::banish_foreigners(world, RAINBOW_SPRINGS);
    super::announce(
        world,
        RAINBOW_SPRINGS,
        sm_ids::THE_REGISTRATION_TERM_FOR_S1_HAS_ENDED,
    );
    tell_players(
        world,
        sm_ids::THE_REGISTRATION_PERIOD_FOR_A_CLAN_HALL_WAR_HAS_ENDED,
        &[],
    );
    tell_players(
        world,
        sm_ids::YOU_HAVE_BEEN_REGISTERED_FOR_A_CLAN_HALL_WAR_PLEASE_MOVE_TO_THE_LEFT_SIDE_OF_THE_CLAN_HALL_S_ARENA_AND_GET_READY,
        &[],
    );
    super::set_status(world, RAINBOW_SPRINGS, HallSiegeStatus::WaitingBattle);
    let delay_ms = super::schedule_start(world, RAINBOW_SPRINGS);
    super::schedule_countdown(world, RAINBOW_SPRINGS, delay_ms, &COUNTDOWN_SECONDS);
}

pub(super) fn count_down(world: &World, message: i16, number: i32) {
    tell_players(world, message, &[SmParam::Int(number)]);
}

/// Fewer than two clans cancel the game. Otherwise the owner loses the hall and the
/// arenas are set up.
pub(crate) fn start_siege(world: &mut World) {
    if accepted(world).len() < 2 {
        super::cancel_for_lack_of_interest(world, RAINBOW_SPRINGS);
        return;
    }
    let owner = super::owner_of(world, RAINBOW_SPRINGS);
    if owner > 0 {
        super::free_hall(world, RAINBOW_SPRINGS);
        crate::game_loop::clans::hall_ownership::refresh_clan_window(world, owner);
    }
    if let Some(r) = state_mut(world) {
        r.former_owner = owner;
        r.winner = 0;
        r.word = None;
        r.game_generation += 1;
    }
    tell_players(
        world,
        sm_ids::THE_SIEGE_OF_S1_HAS_STARTED,
        &[hall_name(world)],
    );
    super::set_status(world, RAINBOW_SPRINGS, HallSiegeStatus::Running);
    for arena in 0..ARENA_COUNT {
        set_up_arena(world, arena);
    }
    use RainbowSpringsEvent::{RefillChests, TellStandings, Welcome};
    schedule(world, FIRST_CHESTS_DELAY_MS, RefillChests);
    schedule(world, WELCOME_DELAY_MS, Welcome);
    schedule(world, FIRST_STANDINGS_DELAY_MS, TellStandings);
    super::schedule_step(
        world,
        RAINBOW_SPRINGS,
        HallSiegeStep::FinishGame,
        GAME_LENGTH_MS,
    );
}

/// The game was cancelled: nobody plays. A clan that registered keeps its decrees
/// for the next game.
pub(crate) fn forget_selected_clans(world: &mut World) {
    tell_players(
        world,
        sm_ids::THIS_CLAN_HALL_WAR_HAS_BEEN_CANCELLED_NOT_ENOUGH_CLANS_HAVE_REGISTERED,
        &[],
    );
    if let Some(r) = state_mut(world) {
        r.accepted.clear();
    }
    // The owner was only on the list for this game.
    let clan_id = super::owner_of(world, RAINBOW_SPRINGS);
    if clan_id > 0 {
        let _ = world
            .db
            .send(DbCommand::RemoveRainbowSpringsAttacker { clan_id });
        if let Some(siege) = world.hall_sieges.get_mut(&RAINBOW_SPRINGS) {
            siege.attackers.remove(&clan_id);
        }
    }
}

/// The clan that owned the hall before the game.
pub(super) fn former_owner(world: &World) -> i32 {
    state(world).map_or(0, |r| r.former_owner)
}

pub(crate) fn winner(world: &World) -> Option<i32> {
    state(world).map(|r| r.winner).filter(|&id| id > 0)
}

/// The arenas are cleared, the sweepers come, and the players have to leave soon.
/// Every decree is used up.
pub(crate) fn on_siege_ends(world: &mut World) {
    let Some(r) = state_mut(world) else {
        return;
    };
    r.game_generation += 1;
    r.former_owner = 0;
    r.winner = 0;
    r.word = None;
    r.accepted.clear();
    r.war_decrees.clear();
    let gourds = std::mem::take(&mut r.gourds).into_iter().flatten();
    let yetis = std::mem::take(&mut r.yetis).into_iter().flatten();
    let chests = std::mem::take(&mut r.chests).into_iter().map(|c| c.oid);
    let enraged = std::mem::take(&mut r.enraged_yetis);
    let leaving: Vec<i32> = gourds.chain(yetis).chain(chests).chain(enraged).collect();
    for npc in leaving {
        despawn_npc_by_oid(world, npc);
    }
    let _ = world.db.send(DbCommand::ClearRainbowSpringsAttackers);
    call_sweepers(world);
    schedule_in_ms(
        world,
        ARENA_EXIT_DELAY_MS,
        ScheduledTask::RainbowSpringsArenaExit,
    );
}

pub(crate) fn send_players_home(world: &mut World) {
    for player in super::players_on_battlefield(world, RAINBOW_SPRINGS) {
        crate::game_loop::combat::death::restart::teleport_to_town(world, player, 0);
    }
}

fn spawn(world: &mut World, npc_id: i32, (x, y, z): (i32, i32, i32), heading: i32) -> Option<i32> {
    let oid = spawn_unseen_npc_at(world, npc_id, x, y, z, heading)?;
    introduce_npc(world, oid);
    Some(oid)
}

fn set_up_arena(world: &mut World, arena: usize) {
    let (x, y, z) = ARENAS[arena];
    let yeti = spawn(world, YETIS[arena], (x, y, z), 0);
    let gourd_place = (x + GOURD_OFFSET, y + GOURD_OFFSET, z);
    let gourd = spawn(world, GOURDS[arena], gourd_place, 0);
    if let Some(r) = state_mut(world) {
        r.yetis[arena] = yeti;
        r.gourds[arena] = gourd;
    }
}

fn schedule(world: &mut World, delay_ms: i64, event: RainbowSpringsEvent) {
    let generation = state(world).map_or(0, |r| r.game_generation);
    schedule_in_ms(
        world,
        delay_ms,
        ScheduledTask::RainbowSprings { event, generation },
    );
}

/// Something that happens again and again during a game. An old game's events do
/// nothing.
pub(crate) fn handle_event(world: &mut World, event: RainbowSpringsEvent, generation: u64) {
    if state(world).is_none_or(|r| r.game_generation != generation) {
        return;
    }
    match event {
        RainbowSpringsEvent::RefillChests => {
            refill_chests(world);
            schedule(world, CHESTS_PERIOD_MS, event);
        }
        RainbowSpringsEvent::Welcome => {
            shout_in_every_arena(
                world,
                "The game has begun. Participants, prepare to learn an important word.",
            );
            let first_word = RainbowSpringsEvent::CallWord;
            schedule(world, FIRST_WORD_AFTER_WELCOME_MS, first_word);
        }
        RainbowSpringsEvent::CallWord => {
            call_word(world);
            schedule(world, WORD_PERIOD_MS, event);
        }
        RainbowSpringsEvent::TellStandings => {
            tell_standings(world);
            schedule(world, STANDINGS_PERIOD_MS, event);
        }
        RainbowSpringsEvent::SulfurPulse { arena, pulses_left } => {
            slow_down_arena(world, arena, pulses_left);
        }
    }
}

fn refill_chests(world: &mut World) {
    for arena in 0..ARENA_COUNT {
        for (npc_id, wanted) in CHESTS_PER_ARENA {
            let standing = state(world).map_or(wanted, |r| {
                let is_wanted = |c: &&RainbowChest| c.arena == arena && c.npc_id == npc_id;
                r.chests.iter().filter(is_wanted).count()
            });
            for _ in standing..wanted {
                spawn_chest(world, npc_id, arena);
            }
        }
    }
}

fn spawn_chest(world: &mut World, npc_id: i32, arena: usize) {
    let (x, y, z) = ARENAS[arena];
    let x = x - CHEST_SCATTER + world.roll(CHEST_SCATTER * 2 + 1);
    let y = y - CHEST_SCATTER + world.roll(CHEST_SCATTER * 2 + 1);
    if let Some(oid) = spawn(world, npc_id, (x, y, z), 0)
        && let Some(r) = state_mut(world)
    {
        r.chests.push(RainbowChest { oid, npc_id, arena });
    }
}

fn shout_in_every_arena(world: &World, text: &str) {
    let yetis = state(world).map(|r| r.yetis).unwrap_or_default();
    for yeti in yetis.into_iter().flatten() {
        npc_shout_text(world, yeti, text);
    }
}

/// All arenas get the same word.
fn call_word(world: &mut World) {
    let index = world.roll(WORDS.len() as i32) as usize;
    if let Some(r) = state_mut(world) {
        r.word = Some(index);
    }
    let packet =
        server_packets::ex_show_screen_message(WORDS[index].name, TOP_CENTER, WORD_SHOWN_MS);
    for player in super::players_on_battlefield(world, RAINBOW_SPRINGS) {
        crate::game_loop::helpers::send_to_player(world, player, packet.clone());
    }
}

fn tell_standings(world: &World) {
    for arena in 0..accepted(world).len() {
        let Some(gourd) = gourd(world, arena) else {
            continue;
        };
        let vitals = world.objects.get_component::<Vitals>(&gourd);
        let percent = vitals.map_or(0, |v| (v.cur_hp * 100.0 / f64::from(v.max_hp)) as i32);
        let text = format!(
            "{} team's jackpot has {percent} percent of its HP remaining.",
            leader_name(world, arena)
        );
        shout_in(world, arena, &text);
    }
}

fn leader_name(world: &World, arena: usize) -> String {
    let clan_id = accepted(world).get(arena).copied().unwrap_or(0);
    let clan = world.clans.get(&clan_id);
    clan.and_then(|c| c.members.iter().find(|m| m.char_id == c.leader_id))
        .map_or_else(String::new, |leader| leader.name.clone())
}

fn shout_in(world: &World, arena: usize, text: &str) {
    if let Some(yeti) = state(world).and_then(|r| r.yetis[arena]) {
        npc_shout_text(world, yeti, text);
    }
}

/// The word the yetis want now, `None` before the first call.
pub(crate) fn current_word(world: &World) -> Option<&'static Word> {
    WORDS.get(state(world)?.word?)
}

/// The item a spelled word earns. The first word and the last one seldom give
/// Nectar, the others mostly do.
pub(crate) fn word_reward(world: &World) -> i32 {
    let word = state(world).and_then(|r| r.word).unwrap_or(0);
    let gives_nectar = (1..WORDS.len() - 1).contains(&word);
    match (gives_nectar, world.roll(100)) {
        (true, 0..70) | (false, 0..10) => NECTAR,
        (true, 70..80) | (false, 10..40) => MINERAL_WATER,
        (true, 80..90) | (false, 40..70) => WATER,
        _ => SULFUR,
    }
}

/// The leader's party goes into the clan's arena without effects and servitors.
pub(crate) fn port_to_arena(world: &mut World, leader: i32, arena: usize) {
    let Some(&(x, y, z)) = ARENAS.get(arena) else {
        return;
    };
    let members = crate::game_loop::party::party_members(world, leader).unwrap_or_default();
    for member in members {
        crate::game_loop::skills::effects::remove_all_effects(world, member);
        crate::game_loop::servitor::unsummon_servitor(world, member);
        crate::game_loop::death::teleport_player_scattered(world, member, x, y, z);
    }
}

/// A treasure box drops its letters, whoever broke it. The clan of a broken gourd
/// wins.
pub(crate) fn on_kill(world: &mut World, npc_oid: i32, npc_id: i32) {
    if let Some(r) = state_mut(world) {
        r.chests.retain(|c| c.oid != npc_oid);
    }
    if npc_id == TREASURE_BOX {
        for _ in 0..=world.roll(2) {
            drop_letter(world, npc_oid);
        }
        return;
    }
    let Some(arena) = GOURDS.iter().position(|&gourd| gourd == npc_id) else {
        return;
    };
    let is_playing = world
        .hall_sieges
        .get(&RAINBOW_SPRINGS)
        .is_some_and(|s| s.is_in_siege());
    let Some(&clan_id) = accepted(world).get(arena).filter(|_| is_playing) else {
        return;
    };
    if let Some(siege) = world.hall_sieges.get_mut(&RAINBOW_SPRINGS) {
        siege.mission_accomplished = true;
        siege.rainbow.winner = clan_id;
    }
    super::cancel_siege_task(world, RAINBOW_SPRINGS);
    super::end_siege(world, RAINBOW_SPRINGS);
}

/// The magical mimic disappears after its spell. It drops nothing.
pub(crate) fn on_mimic_gone(world: &mut World, mimic: i32) {
    if let Some(r) = state_mut(world) {
        r.chests.retain(|c| c.oid != mimic);
    }
    despawn_npc_by_oid(world, mimic);
}

fn drop_letter(world: &mut World, box_oid: i32) {
    let Some(&Position { x, y, z, .. }) = world.objects.get_component::<Position>(&box_oid) else {
        return;
    };
    let letter = CHEST_LETTERS[world.roll(CHEST_LETTERS.len() as i32) as usize];
    spawn_ground_item(world, letter, 1, 0, x, y, z, box_oid, DropSource::Npc);
}

/// A Hot Spring item was used on a yeti. It only works on the clan's own yeti.
pub(crate) fn on_item_used(world: &mut World, caster: i32, yeti_oid: i32, skill_id: i32) {
    let Some(arena) = arena_of(world, clan_of_or_zero(world, caster)) else {
        return;
    };
    if state(world).is_none_or(|r| r.yetis[arena] != Some(yeti_oid)) {
        return;
    }
    match skill_id {
        NECTAR_SKILL => pour_nectar(world, arena, caster),
        MINERAL_WATER_SKILL => {
            for other in other_arenas(arena) {
                if let Some(gourd) = gourd(world, other) {
                    crate::game_loop::skills::instant::heal_npc(world, gourd, MINERAL_WATER_HP);
                }
            }
        }
        WATER_SKILL => {
            let leader = leader_name(world, arena);
            let text = format!("Grarr! {leader} team is attempting to steal the jackpot.");
            shout_in(world, arena, &text);
            exchange_gourd_hp(world, arena);
        }
        SULFUR_SKILL => {
            let leader = leader_name(world, arena);
            let text = format!(
                "Grarr! {leader} team is using the hot springs sulfur on the opponent's camp."
            );
            shout_in(world, arena, &text);
            for other in other_arenas(arena) {
                slow_down_arena(world, other, SULFUR_PULSES);
            }
        }
        _ => {}
    }
}

fn other_arenas(arena: usize) -> impl Iterator<Item = usize> {
    (0..ARENA_COUNT).filter(move |&other| other != arena)
}

fn gourd(world: &World, arena: usize) -> Option<i32> {
    state(world)?.gourds.get(arena).copied().flatten()
}

fn pour_nectar(world: &mut World, arena: usize, caster: i32) {
    if world.roll(100) < NECTAR_HIT_CHANCE_PERCENT {
        if let Some(gourd) = gourd(world, arena) {
            crate::game_loop::combat::npc_receive_damage(
                world,
                gourd,
                caster,
                NECTAR_DAMAGE,
                false,
            );
        }
        return;
    }
    let (x, y, z) = ARENAS[arena];
    if let Some(enraged) = spawn(world, ENRAGED_YETI, (x + 10, y + 10, z), 0)
        && let Some(r) = state_mut(world)
    {
        r.enraged_yetis.push(enraged);
    }
}

fn exchange_gourd_hp(world: &mut World, arena: usize) {
    let picked = world.roll(ARENA_COUNT as i32 - 1) as usize;
    let other = other_arenas(arena).nth(picked);
    let own_gourd = gourd(world, arena);
    let other_gourd = other.and_then(|other| gourd(world, other));
    let (Some(own_gourd), Some(other_gourd)) = (own_gourd, other_gourd) else {
        return;
    };
    let hp_of = |world: &World, npc: i32| {
        let vitals = world.objects.get_component::<Vitals>(&npc);
        vitals.map_or(0.0, |v| v.cur_hp)
    };
    let (own_hp, other_hp) = (hp_of(world, own_gourd), hp_of(world, other_gourd));
    for (gourd, hp) in [(own_gourd, other_hp), (other_gourd, own_hp)] {
        if let Some(vitals) = world.objects.get_component_mut::<Vitals>(&gourd) {
            vitals.cur_hp = hp;
        }
        // Shows the new HP to the players.
        crate::game_loop::skills::instant::heal_npc(world, gourd, 0.0);
    }
}

fn slow_down_arena(world: &mut World, arena: usize, pulses_left: u8) {
    let Some(skill) = crate::game_loop::skills::skill_by_id(world, SLOWNESS_SKILL, 1) else {
        return;
    };
    let (x, y, _) = ARENAS[arena];
    for player in super::players_on_battlefield(world, RAINBOW_SPRINGS) {
        if crate::geo::distance::within_2d_xy(world, player, x, y, ARENA_RADIUS) {
            crate::game_loop::skills::effects::apply_skill_effects(world, player, player, &skill);
        }
    }
    let pulses_left = pulses_left - 1;
    if pulses_left > 0 {
        let next_pulse = RainbowSpringsEvent::SulfurPulse { arena, pulses_left };
        schedule(world, SULFUR_PULSE_MS, next_pulse);
    }
}

fn call_sweepers(world: &mut World) {
    let sweepers: Vec<i32> = SWEEPERS_SPAWN
        .into_iter()
        .filter_map(|place| spawn(world, SWEEPER, place, SWEEPER_HEADING))
        .collect();
    if let Some(r) = state_mut(world) {
        r.sweepers.extend(sweepers);
    }
    sweep(world, SWEEP_ROUNDS);
}

/// The sweepers pick up what lies around them, and leave after the last round.
pub(crate) fn sweep(world: &mut World, rounds_left: u8) {
    if rounds_left == 0 {
        let sweepers = state_mut(world).map(|r| std::mem::take(&mut r.sweepers));
        for sweeper in sweepers.unwrap_or_default() {
            despawn_npc_by_oid(world, sweeper);
        }
        return;
    }
    let sweepers = state(world).map(|r| r.sweepers.clone()).unwrap_or_default();
    for sweeper in sweepers {
        for item in items_around(world, sweeper) {
            if let Some(region) = region_cell_of(world, item) {
                despawn_ground_item(world, item, region);
            }
        }
    }
    schedule_in_ms(
        world,
        SWEEP_PERIOD_MS,
        ScheduledTask::RainbowSpringsSweep {
            rounds_left: rounds_left - 1,
        },
    );
}

fn items_around(world: &World, sweeper: i32) -> Vec<i32> {
    let Some(place) = maybe_position(world, sweeper) else {
        return Vec::new();
    };
    let is_litter = |oid: &i32| {
        let item = world.objects.get_component::<GroundItem>(oid);
        let position = world.objects.get_component::<Position>(oid);
        item.is_some_and(|i| !CURSED_WEAPONS.contains(&i.item_id))
            && position.is_some_and(|p| p.distance_2d(&place) <= SWEEP_RADIUS)
    };
    let on_the_ground = world.ground_item_regions.values().flatten().copied();
    on_the_ground
        .filter(is_litter)
        .take(SWEEP_ITEMS_PER_ROUND)
        .collect()
}
