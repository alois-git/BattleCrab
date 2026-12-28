//! CT_0 `conquerablehalls/BanditStronghold` and `WildBeastReserve`: the two
//! clan halls won in a flag war. The two scripts are the same but for their
//! NPCs, pages and registration window.
//!
//! In the hour before the battle up to five challenger clans register at the
//! hall's messenger (with Q504's or Q655's trophy, or 200 000 adena), each
//! leader picks a warrior and lists up to 18 members; the owner is put on the
//! list too. At the start the outer doors open for five minutes. Then every
//! challenger gets its flag and warrior at its own post; a clan whose warrior
//! dies is out. The clan with the last warrior standing takes a free hall; with
//! an owner, it meets the owner in a final round, and the side whose warrior
//! survives wins. A final round that nobody wins within 40 minutes leaves the
//! hall without an owner.
//!
//! A clan without a warrior does not count, as in C4. C4 only looks for the
//! last warrior standing when a warrior dies, so a warrior without an opponent
//! can never win there. The port also looks when a round begins.
//!
//! CT_0 never sets its `_firstPhase` flag, so literally every challenger
//! would share one post and the first warrior killed would end the siege. On
//! the user's decision the port runs the rounds as the script means them.

use commons::system_messages::SmParam;
use models::entity::{siegable_hall_flagwar_attackers, siegable_hall_flagwar_attackers_members};

use crate::db::DbCommand;
use crate::model::hall_siege::{
    BANDIT_STRONGHOLD, BEAST_FARM, FlagWarClan, HallSiegeStatus, HallSiegeStep,
};
use crate::network::server_packets::{self, sm_ids};
use crate::scheduler::ScheduledTask;
use crate::world::World;

/// The doors stay open five minutes before the battle and before the final
/// round.
const DOORS_OPEN_MS: i64 = 300_000;
/// C4 ends a final round without a winner after 0x960 seconds (`0x7ee860`).
const FINAL_ROUND_MS: i64 = 40 * 60_000;
/// Flags and warriors come back ten seconds after they fall.
const RESPAWN_MS: i64 = 10_000;
/// A hall teleporter moves the players in its zone after thirty seconds.
const TELEPORT_DELAY_MS: i64 = 30_000;
/// At most five challengers, and 18 members each.
const MAX_CHALLENGERS: usize = 5;
const MAX_MEMBERS: usize = 18;
const MIN_CLAN_LEVEL: i32 = 4;
/// The registration fee without a trophy.
const REGISTRATION_FEE: i64 = 200_000;
const ADENA: i32 = 57;

/// What tells the two halls apart.
pub(crate) struct FlagWarHall {
    pub script: &'static str,
    pub messenger: i32,
    pub royal_flag: i32,
    /// The first challenger flag; the next four follow.
    pub flag_red: i32,
    pub allies: [i32; 5],
    /// The first of the six teleporters, one per teleport zone.
    pub teleport_1: i32,
    outer_doors: [i32; 2],
    inner_doors: [i32; 2],
    /// The five challenger posts, then the owner's and the challenger's post
    /// in the final round.
    flag_coords: [(i32, i32, i32, i32); 7],
    /// Where the warriors march.
    pub center: (i32, i32, i32),
    /// The trophy that registers a clan for free.
    trophy: i32,
    /// The quest item CheckQuest counts, and how many it wants.
    quest_item: (i32, i64),
    /// The messenger's page prefix.
    prefix: &'static str,
    /// The teleporters' page prefix.
    teleport_prefix: &'static str,
    /// Page numbers that differ between the two scripts.
    pages: Pages,
}

struct Pages {
    attackers: u8,
    date: u8,
    /// The first challenger flag's page; the next four follow, the owner's
    /// flag shows `<date>a`.
    first_flag: u8,
    member_registered: &'static str,
    check_quest: [&'static str; 6],
    empty_slots_up_to: usize,
    empty_slot: &'static str,
}

pub(crate) const BANDIT: FlagWarHall = FlagWarHall {
    script: "BanditStronghold",
    messenger: 35437,
    royal_flag: 35422,
    flag_red: 35423,
    allies: [35428, 35429, 35430, 35431, 35432],
    teleport_1: 35560,
    outer_doors: [22170001, 22170002],
    inner_doors: [22170003, 22170004],
    flag_coords: [
        (83699, -17468, -1774, 19048),
        (82053, -17060, -1784, 5432),
        (82142, -15528, -1799, 58792),
        (83544, -15266, -1770, 44976),
        (84609, -16041, -1769, 35816),
        (81981, -15708, -1858, 60392),
        (84375, -17060, -1860, 27712),
    ],
    center: (82882, -16280, -1894),
    trophy: 5009,
    quest_item: (4332, 30),
    prefix: "35437",
    teleport_prefix: "35560",
    pages: Pages {
        attackers: 13,
        date: 14,
        first_flag: 15,
        member_registered: "05",
        check_quest: ["22", "23", "24", "25", "21a", "21"],
        empty_slots_up_to: 4,
        empty_slot: "Empty pos.",
    },
};

pub(crate) const WILD_BEAST: FlagWarHall = FlagWarHall {
    script: "WildBeastReserve",
    messenger: 35627,
    royal_flag: 35606,
    flag_red: 35607,
    allies: [35618, 35619, 35620, 35621, 35622],
    teleport_1: 35612,
    outer_doors: [21150003, 21150004],
    inner_doors: [21150001, 21150002],
    flag_coords: [
        (56963, -92211, -1303, 60611),
        (58090, -91641, -1303, 47274),
        (58908, -92556, -1303, 34450),
        (58336, -93600, -1303, 21100),
        (57152, -93360, -1303, 8400),
        (59116, -93251, -1302, 31000),
        (56432, -92864, -1303, 64000),
    ],
    center: (57762, -92696, -1359),
    trophy: 8293,
    quest_item: (8084, 10),
    prefix: "35627",
    teleport_prefix: "35612",
    pages: Pages {
        attackers: 14,
        date: 15,
        first_flag: 16,
        member_registered: "13",
        check_quest: ["23", "24", "25", "26", "22a", "22"],
        empty_slots_up_to: 5,
        empty_slot: "Empty pos. ",
    },
};

pub(crate) fn hall(hall_id: i32) -> Option<&'static FlagWarHall> {
    match hall_id {
        BANDIT_STRONGHOLD => Some(&BANDIT),
        BEAST_FARM => Some(&WILD_BEAST),
        _ => None,
    }
}

pub(crate) fn is_flag_war(hall_id: i32) -> bool {
    hall(hall_id).is_some()
}

/// `loadAttackers` + `loadAttackerMembers`. CT_0 reads a clan's members by
/// clan id alone, whatever the hall.
pub(crate) fn apply_loaded(
    world: &mut World,
    clans: Vec<siegable_hall_flagwar_attackers::Model>,
    members: Vec<siegable_hall_flagwar_attackers_members::Model>,
) {
    for hall_id in [BANDIT_STRONGHOLD, BEAST_FARM] {
        let owner = super::owner_of(world, hall_id);
        let Some(siege) = world.hall_sieges.get_mut(&hall_id) else {
            continue;
        };
        siege.flag_war.winner = owner;
        for row in clans.iter().filter(|r| r.hall_id == hall_id) {
            if !world.clans.contains_key(&row.clan_id) {
                tracing::warn!(
                    "{}: Loaded an unexistent clan as attacker! Clan Id: {}",
                    hall(hall_id).map_or("", |h| h.script),
                    row.clan_id
                );
                continue;
            }
            // The owner only joins the attackers when registration closes.
            let holds_owner_flag = hall(hall_id).is_some_and(|h| row.flag == h.royal_flag);
            if !holds_owner_flag {
                siege.attackers.insert(row.clan_id);
            }
            let players = members
                .iter()
                .filter(|m| m.clan_id == row.clan_id)
                .map(|m| m.object_id)
                .collect();
            siege.flag_war.clans.insert(
                row.clan_id,
                FlagWarClan {
                    flag: row.flag,
                    npc: row.npc,
                    players,
                    ..FlagWarClan::default()
                },
            );
        }
        drop_former_owner(world, hall_id);
    }
}

/// CT_0 `getChallengerCount`: the clans on the list other than the owner.
pub(crate) fn challengers(world: &World, hall_id: i32) -> usize {
    let owner = super::owner_of(world, hall_id);
    world.hall_sieges.get(&hall_id).map_or(0, |s| {
        s.flag_war.clans.keys().filter(|&&id| id != owner).count()
    })
}

/// The owner's entry outlives the siege. When the hall changes hands outside a
/// siege, the entry of the former owner has to go.
fn drop_former_owner(world: &mut World, hall_id: i32) {
    let Some(h) = hall(hall_id) else {
        return;
    };
    let owner = super::owner_of(world, hall_id);
    let Some(siege) = world.hall_sieges.get_mut(&hall_id) else {
        return;
    };
    let listed_before = siege.flag_war.clans.len();
    siege
        .flag_war
        .clans
        .retain(|&clan_id, c| c.flag != h.royal_flag || clan_id == owner);
    if siege.flag_war.clans.len() < listed_before {
        save_roster(world, hall_id);
    }
}

/// `registerClan`: the clan joins the attackers with the next colour flag
/// (the owner with the winner's flag) and its leader as first member.
fn register_clan(world: &mut World, hall_id: i32, clan_id: i32) {
    let Some(h) = hall(hall_id) else {
        return;
    };
    let flag = if clan_id == super::owner_of(world, hall_id) {
        h.royal_flag
    } else {
        h.flag_red + challengers(world, hall_id) as i32
    };
    let leader = world.clans.get(&clan_id).map_or(0, |c| c.leader_id);
    let Some(siege) = world.hall_sieges.get_mut(&hall_id) else {
        return;
    };
    siege.attackers.insert(clan_id);
    siege.flag_war.clans.insert(
        clan_id,
        FlagWarClan {
            flag,
            players: vec![leader],
            ..FlagWarClan::default()
        },
    );
    let _ = world.db.send(DbCommand::SaveFlagWarClan {
        hall_id,
        flag,
        clan_id,
    });
    save_member(world, hall_id, clan_id, leader);
}

/// Replaces the hall's saved clans, warriors and members with the current ones.
fn save_roster(world: &World, hall_id: i32) {
    let _ = world.db.send(DbCommand::ClearFlagWar { hall_id });
    let Some(siege) = world.hall_sieges.get(&hall_id) else {
        return;
    };
    for (&clan_id, clan) in &siege.flag_war.clans {
        let _ = world.db.send(DbCommand::SaveFlagWarClan {
            hall_id,
            flag: clan.flag,
            clan_id,
        });
        let _ = world.db.send(DbCommand::SaveFlagWarNpc {
            clan_id,
            npc: clan.npc,
        });
        for &member in &clan.players {
            save_member(world, hall_id, clan_id, member);
        }
    }
}

fn save_member(world: &World, hall_id: i32, clan_id: i32, object_id: i32) {
    let _ = world.db.send(DbCommand::SaveFlagWarMember {
        hall_id,
        clan_id,
        object_id,
    });
}

/// Wild Beast Reserve's `isRegistrationOpen` (Q655 asks the same):
/// registering, and within the hour before registration closes.
pub(crate) fn wild_beast_registration_open(world: &World) -> bool {
    world.hall_sieges.get(&BEAST_FARM).is_some_and(|s| {
        s.is_registering()
            && s.next_siege_ms - commons::util::now_millis()
                <= super::halls::registration_lead_time_ms(BEAST_FARM) + 3_600_000
    })
}

/// Whether the hall takes registrations now: Bandit Stronghold while
/// registering or in the hour before the battle, Wild Beast Reserve in its
/// registration window. Nobody joins once the siege date has passed, not even
/// when a restart makes the siege start later than its date.
fn registration_open(world: &World, hall_id: i32) -> bool {
    let is_date_past = world
        .hall_sieges
        .get(&hall_id)
        .is_some_and(|s| s.next_siege_ms <= commons::util::now_millis());
    if is_date_past {
        return false;
    }
    if hall_id == BEAST_FARM {
        return wild_beast_registration_open(world);
    }
    world
        .hall_sieges
        .get(&hall_id)
        .is_some_and(|s| s.is_registering() || s.is_waiting_battle())
}

/// The owner's automatic registration also follows the window, except that
/// Bandit Stronghold only takes it while registering.
fn owner_registration_open(world: &World, hall_id: i32) -> bool {
    if hall_id == BEAST_FARM {
        return wild_beast_registration_open(world);
    }
    world
        .hall_sieges
        .get(&hall_id)
        .is_some_and(|s| s.is_registering())
}

fn list_owner(world: &mut World, hall_id: i32) {
    drop_former_owner(world, hall_id);
    let owner = super::owner_of(world, hall_id);
    if owner == 0 || !world.clans.contains_key(&owner) {
        return;
    }
    let is_listed = world
        .hall_sieges
        .get(&hall_id)
        .is_some_and(|s| s.flag_war.clans.contains_key(&owner));
    if !is_listed {
        register_clan(world, hall_id, owner);
    }
    if let Some(siege) = world.hall_sieges.get_mut(&hall_id) {
        siege.attackers.insert(owner);
    }
}

/// The flag-war `prepareOwner`: the owner joins the list (and keeps the hall
/// until it loses it), the hall is emptied, registration closes.
pub(crate) fn prepare_owner(world: &mut World, hall_id: i32) {
    list_owner(world, hall_id);
    super::banish_foreigners(world, hall_id);
    let pkt = server_packets::system_message_with(
        sm_ids::THE_REGISTRATION_TERM_FOR_S1_HAS_ENDED,
        &[SmParam::Text(super::hall_name(world, hall_id))],
    );
    world.broadcast_to_all_online(&pkt);
    super::set_status(world, hall_id, HallSiegeStatus::WaitingBattle);
    super::schedule_start(world, hall_id);
}

/// The flag-war `startSiege`: without a challenger the battle is cancelled, as
/// in C4 (`0x7ef150`). Otherwise the outer doors open, the owner's members are
/// brought inside, and the battle starts five minutes later.
pub(crate) fn start_siege(world: &mut World, hall_id: i32) {
    let Some(h) = hall(hall_id) else {
        return;
    };
    list_owner(world, hall_id);
    if challengers(world, hall_id) == 0 {
        super::cancel_for_lack_of_interest(world, hall_id);
        return;
    }
    for door in h.outer_doors {
        crate::game_loop::npc::doors::set_door_by_id(world, door, true);
    }
    let owner = super::owner_of(world, hall_id);
    if owner > 0
        && let Some((x, y, z)) = world.clan_halls.get(&hall_id).map(|c| c.owner_restart)
    {
        for member in crate::game_loop::clans::online_members(world, owner) {
            crate::game_loop::combat::death::restart::teleport_player(world, member, x, y, z);
        }
    }
    super::schedule_step(world, hall_id, HallSiegeStep::Engage, DOORS_OPEN_MS);
}

/// Five minutes after the start: the outer doors close, the battle begins
/// and whoever is not taking part leaves the hall.
pub(crate) fn engage(world: &mut World, hall_id: i32) {
    let Some(h) = hall(hall_id) else {
        return;
    };
    for door in h.outer_doors {
        crate::game_loop::npc::doors::set_door_by_id(world, door, false);
    }
    super::begin_battle(world, hall_id);
    banish_non_participants(world, hall_id);
    settle_round(world, hall_id);
}

/// The flag-war `onSiegeStarts`: the first round begins, each challenger's
/// flag and warrior take their post (the owner waits for the final round),
/// and members the leader did not list are out of the battle.
pub(crate) fn on_siege_starts(world: &mut World, hall_id: i32) {
    let owner = super::owner_of(world, hall_id);
    let clans: Vec<(i32, Vec<i32>)> = match world.hall_sieges.get_mut(&hall_id) {
        Some(siege) => {
            siege.flag_war.first_phase = true;
            siege
                .flag_war
                .clans
                .iter()
                .map(|(&id, c)| (id, c.players.clone()))
                .collect()
        }
        None => return,
    };
    for (clan_id, players) in clans {
        if clan_id != owner {
            do_spawns(world, hall_id, clan_id);
        }
        for member in crate::game_loop::clans::online_members(world, clan_id) {
            if players.contains(&member) {
                continue;
            }
            if let Some(p) = world
                .objects
                .get_component_mut::<crate::model::Player>(&member)
            {
                p.siege_state = 0;
            }
            crate::game_loop::character::player_info::broadcast_user_info(world, member);
        }
    }
}

/// `SiegableHallZone.banishNonSiegeParticipants`: everyone in the hall who is
/// not a listed member of a clan still in the battle goes to the banish point.
fn banish_non_participants(world: &mut World, hall_id: i32) {
    let Some(banish) = world.clan_halls.get(&hall_id).map(|h| h.banish) else {
        return;
    };
    let Some(zone) = world.data.zone_data.siegable_hall_zone(hall_id) else {
        return;
    };
    let outsiders: Vec<i32> = world
        .in_game_player_oids()
        .filter(|&oid| crate::game_loop::helpers::in_zone(world, oid, zone))
        .filter(|&oid| !is_participant(world, hall_id, oid))
        .collect();
    for oid in outsiders {
        crate::game_loop::death::teleport_player_scattered(
            world, oid, banish.0, banish.1, banish.2,
        );
    }
}

/// CT_0 `isInHideoutSiege`: a listed member of a clan in the battle.
fn is_participant(world: &World, hall_id: i32, oid: i32) -> bool {
    let clan_id = crate::game_loop::clans::clan_of_or_zero(world, oid);
    world
        .hall_sieges
        .get(&hall_id)
        .and_then(|s| s.flag_war.clans.get(&clan_id))
        .is_some_and(|c| c.players.contains(&oid))
}

/// `doSpawns`: the clan's flag and warrior at its post. A clan whose leader
/// picked no warrior gets neither (CT_0 fails on the missing template).
fn do_spawns(world: &mut World, hall_id: i32, clan_id: i32) {
    let Some(h) = hall(hall_id) else {
        return;
    };
    let owner = super::owner_of(world, hall_id);
    let Some((flag, npc, first_phase)) = world.hall_sieges.get(&hall_id).and_then(|s| {
        let c = s.flag_war.clans.get(&clan_id)?;
        Some((c.flag, c.npc, s.flag_war.first_phase))
    }) else {
        return;
    };
    if world.data.npc_data.get(npc).is_none() || world.data.npc_data.get(flag).is_none() {
        tracing::warn!(
            "{}: Could not make clan spawns for clan {clan_id}: flag {flag}, warrior {npc}",
            h.script
        );
        return;
    }
    let index = if first_phase {
        flag - h.flag_red
    } else if clan_id == owner {
        5
    } else {
        6
    };
    let Some(&(x, y, z, heading)) = usize::try_from(index)
        .ok()
        .and_then(|i| h.flag_coords.get(i))
    else {
        return;
    };
    let flag_oid = spawn(world, flag, (x, y, z, heading));
    let warrior_oid = spawn(world, npc, (x, y, z, heading));
    if let Some(c) = world
        .hall_sieges
        .get_mut(&hall_id)
        .and_then(|s| s.flag_war.clans.get_mut(&clan_id))
    {
        c.flag_oid = flag_oid;
        c.warrior_oid = warrior_oid;
    }
}

fn spawn(world: &mut World, npc_id: i32, (x, y, z, heading): (i32, i32, i32, i32)) -> Option<i32> {
    let oid = crate::game_loop::npc::spawn_npc_at(world, npc_id, x, y, z, heading)?;
    crate::game_loop::npc::introduce_npc(world, oid);
    Some(oid)
}

/// `doUnSpawns`: the clan's flag and warrior go, without respawn.
fn do_unspawns(world: &mut World, hall_id: i32, clan_id: i32) {
    let spawned = world
        .hall_sieges
        .get_mut(&hall_id)
        .and_then(|s| s.flag_war.clans.get_mut(&clan_id))
        .map(|c| (c.flag_oid.take(), c.warrior_oid.take()));
    if let Some((flag, warrior)) = spawned {
        for oid in [flag, warrior].into_iter().flatten() {
            crate::game_loop::npc::despawn_npc_by_oid(world, oid);
        }
    }
}

/// `removeParticipant`: the clan leaves the list, its flag and warrior go,
/// and with `teleport` its listed members who are online go to town.
fn remove_participant(world: &mut World, hall_id: i32, clan_id: i32, teleport: bool) {
    do_unspawns(world, hall_id, clan_id);
    let Some(data) = world
        .hall_sieges
        .get_mut(&hall_id)
        .and_then(|s| s.flag_war.clans.remove(&clan_id))
    else {
        return;
    };
    if teleport {
        for oid in data.players {
            if crate::game_loop::helpers::client_for_player(world, oid).is_some() {
                crate::game_loop::combat::death::restart::teleport_to_town(world, oid, 0);
            }
        }
    }
}

/// The flag-war `onKill`: the clan whose warrior fell is out.
pub(crate) fn on_warrior_killed(world: &mut World, hall_id: i32, npc_oid: i32) {
    if !world
        .hall_sieges
        .get(&hall_id)
        .is_some_and(|s| s.is_in_siege())
    {
        return;
    }
    let fallen = world.hall_sieges.get(&hall_id).and_then(|s| {
        s.flag_war
            .clans
            .iter()
            .find(|(_, c)| c.warrior_oid == Some(npc_oid))
            .map(|(&id, _)| id)
    });
    let Some(clan_id) = fallen else {
        return;
    };
    // The warrior is dead already: forget it so only the flag goes.
    if let Some(c) = world
        .hall_sieges
        .get_mut(&hall_id)
        .and_then(|s| s.flag_war.clans.get_mut(&clan_id))
    {
        c.warrior_oid = None;
    }
    remove_participant(world, hall_id, clan_id, true);
    settle_round(world, hall_id);
}

/// Ends the round if exactly one warrior stands. The winner of the first round
/// meets the owner in the final round, or takes a free hall. The winner of the
/// final round takes the hall.
fn settle_round(world: &mut World, hall_id: i32) {
    let Some((standing, first_phase)) = world.hall_sieges.get(&hall_id).map(|s| {
        let standing: Vec<i32> = s
            .flag_war
            .clans
            .iter()
            .filter(|(_, c)| c.warrior_oid.is_some())
            .map(|(&clan_id, _)| clan_id)
            .collect();
        (standing, s.flag_war.first_phase)
    }) else {
        return;
    };
    let &[winner] = standing.as_slice() else {
        return;
    };
    if first_phase && super::owner_of(world, hall_id) > 0 {
        start_final_round(world, hall_id, winner);
    } else {
        win(world, hall_id, winner);
        super::cancel_siege_task(world, hall_id);
        super::end_siege(world, hall_id);
    }
}

fn win(world: &mut World, hall_id: i32, clan_id: i32) {
    if let Some(siege) = world.hall_sieges.get_mut(&hall_id) {
        siege.mission_accomplished = true;
        siege.flag_war.winner = clan_id;
    }
}

/// The first round is over: the clans that did not win it leave, the
/// battlefield calms down, the inner doors open and the posts empty; five
/// minutes later the final round begins.
///
/// Only the finalists stay in the database, as in C4 (`0x7ed0e0`). After a
/// restart the winner of the first round therefore has no opponent left in it
/// and goes straight to the final round again.
fn start_final_round(world: &mut World, hall_id: i32, first_round_winner: i32) {
    let Some(h) = hall(hall_id) else {
        return;
    };
    super::cancel_siege_task(world, hall_id);
    if let Some(siege) = world.hall_sieges.get_mut(&hall_id) {
        siege.flag_war.first_phase = false;
        siege.zone_active = false;
    }
    for door in h.inner_doors {
        crate::game_loop::npc::doors::set_door_by_id(world, door, true);
    }
    let owner = super::owner_of(world, hall_id);
    let clan_ids: Vec<i32> = world
        .hall_sieges
        .get(&hall_id)
        .map(|s| s.flag_war.clans.keys().copied().collect())
        .unwrap_or_default();
    for clan_id in clan_ids {
        if clan_id == owner || clan_id == first_round_winner {
            do_unspawns(world, hall_id, clan_id);
        } else {
            remove_participant(world, hall_id, clan_id, true);
        }
    }
    save_roster(world, hall_id);
    super::schedule_step(world, hall_id, HallSiegeStep::FinalRound, DOORS_OPEN_MS);
}

/// The final round: the inner doors close, the owner's and the challenger's
/// flags and warriors take the final posts, the battlefield is live again for
/// at most 40 minutes.
pub(crate) fn final_round(world: &mut World, hall_id: i32) {
    let Some(h) = hall(hall_id) else {
        return;
    };
    for door in h.inner_doors {
        crate::game_loop::npc::doors::set_door_by_id(world, door, false);
    }
    let clan_ids: Vec<i32> = world
        .hall_sieges
        .get(&hall_id)
        .map(|s| s.flag_war.clans.keys().copied().collect())
        .unwrap_or_default();
    for clan_id in clan_ids {
        do_spawns(world, hall_id, clan_id);
    }
    if let Some(siege) = world.hall_sieges.get_mut(&hall_id) {
        siege.zone_active = true;
    }
    super::schedule_step(world, hall_id, HallSiegeStep::End, FINAL_ROUND_MS);
    settle_round(world, hall_id);
}

pub(crate) fn is_final_round(world: &World, hall_id: i32) -> bool {
    is_flag_war(hall_id)
        && world
            .hall_sieges
            .get(&hall_id)
            .is_some_and(|s| s.is_in_siege() && !s.flag_war.first_phase)
}

/// The final round ran out of time: C4 then takes the hall away from its owner
/// and gives it to nobody (`0x7ee860`).
pub(crate) fn lose_undecided_final(world: &mut World, hall_id: i32) {
    super::free_hall(world, hall_id);
}

/// The flag-war `endSiege` prelude: an owner that lost the battle loses the
/// hall before the winner gets it; a draw leaves it with the owner.
pub(crate) fn before_end(world: &mut World, hall_id: i32) {
    let owner = super::owner_of(world, hall_id);
    let accomplished = world
        .hall_sieges
        .get(&hall_id)
        .is_some_and(|s| s.mission_accomplished);
    if owner > 0 && accomplished {
        super::free_hall(world, hall_id);
    }
}

/// The flag-war `getWinner`.
pub(crate) fn winner(world: &World, hall_id: i32) -> Option<i32> {
    world
        .hall_sieges
        .get(&hall_id)
        .map(|s| s.flag_war.winner)
        .filter(|&id| id > 0)
}

/// The flag-war `onSiegeEnds`: every clan leaves, all but the owner sent to
/// town. As in C4 (`0x7e9680`), the owner stays on the list with its warrior,
/// so an owner that picks none for the next siege fights with the last one.
pub(crate) fn on_siege_ends(world: &mut World, hall_id: i32) {
    let owner = super::owner_of(world, hall_id);
    let clan_ids: Vec<i32> = world
        .hall_sieges
        .get(&hall_id)
        .map(|s| s.flag_war.clans.keys().copied().collect())
        .unwrap_or_default();
    let owner_warrior = world
        .hall_sieges
        .get(&hall_id)
        .and_then(|s| s.flag_war.clans.get(&owner))
        .map(|c| c.npc)
        .filter(|&npc| npc > 0);
    for clan_id in clan_ids {
        remove_participant(world, hall_id, clan_id, clan_id != owner);
    }
    if let Some(siege) = world.hall_sieges.get_mut(&hall_id) {
        siege.flag_war.first_phase = false;
    }
    if let (Some(npc), Some(h)) = (owner_warrior, hall(hall_id)) {
        let leader = world.clans.get(&owner).map_or(0, |c| c.leader_id);
        if let Some(siege) = world.hall_sieges.get_mut(&hall_id) {
            siege.flag_war.clans.insert(
                owner,
                FlagWarClan {
                    flag: h.royal_flag,
                    npc,
                    players: vec![leader],
                    ..FlagWarClan::default()
                },
            );
        }
    }
    save_roster(world, hall_id);
}

/// A flag fell: it comes back ten seconds after it decays while its clan is
/// still in the battle. Returns whether the NPC was a flag-war flag.
pub(crate) fn on_npc_decayed(world: &mut World, npc_oid: i32) -> bool {
    let found = world.hall_sieges.iter_mut().find_map(|(&hall_id, siege)| {
        let generation = siege.timer_generation;
        siege.flag_war.clans.iter_mut().find_map(|(&clan_id, c)| {
            (c.flag_oid == Some(npc_oid)).then(|| {
                c.flag_oid = None;
                (hall_id, clan_id, generation)
            })
        })
    });
    let Some((hall_id, clan_id, generation)) = found else {
        return false;
    };
    crate::game_loop::time::schedule_in_ms(
        world,
        RESPAWN_MS,
        ScheduledTask::FlagWarFlagRespawn {
            hall_id,
            clan_id,
            generation,
        },
    );
    true
}

/// A flag's respawn timer fired.
pub(crate) fn handle_flag_respawn(world: &mut World, hall_id: i32, clan_id: i32, generation: u64) {
    let Some(h) = hall(hall_id) else {
        return;
    };
    let Some((flag, first_phase)) = world.hall_sieges.get(&hall_id).and_then(|s| {
        let c = s.flag_war.clans.get(&clan_id)?;
        (s.is_in_siege() && s.timer_generation == generation && c.flag_oid.is_none())
            .then_some((c.flag, s.flag_war.first_phase))
    }) else {
        return;
    };
    let index = if first_phase {
        flag - h.flag_red
    } else if clan_id == super::owner_of(world, hall_id) {
        5
    } else {
        6
    };
    let Some(&at) = usize::try_from(index)
        .ok()
        .and_then(|i| h.flag_coords.get(i))
    else {
        return;
    };
    let oid = spawn(world, flag, at);
    if let Some(c) = world
        .hall_sieges
        .get_mut(&hall_id)
        .and_then(|s| s.flag_war.clans.get_mut(&clan_id))
    {
        c.flag_oid = oid;
    }
}

/// `getInnerSpawnLoc`: where a hall's owner or a registered challenger
/// restarts "to the headquarters" when it has no flag.
pub(crate) fn inner_spawn(world: &World, hall_id: i32, player_oid: i32) -> Option<(i32, i32, i32)> {
    let h = hall(hall_id)?;
    let clan_id = crate::game_loop::clans::clan_of_or_zero(world, player_oid);
    let hall_data = world.clan_halls.get(&hall_id)?;
    if clan_id == hall_data.owner_id {
        return Some(hall_data.owner_restart);
    }
    let data = world
        .hall_sieges
        .get(&hall_id)?
        .flag_war
        .clans
        .get(&clan_id)?;
    let index = usize::try_from(data.flag - h.flag_red)
        .ok()
        .filter(|&i| i <= 4)?;
    hall_data.challenger_restarts.get(index).copied()
}

/// A teleporter was talked to: its zone's players are moved in thirty
/// seconds, unless that is already pending.
pub(crate) fn check_teleport_task(world: &mut World, hall_id: i32, index: i32) {
    let pending = world
        .hall_sieges
        .get_mut(&hall_id)
        .is_some_and(|s| !s.flag_war.pending_teleports.insert(index));
    if !pending {
        crate::game_loop::time::schedule_in_ms(
            world,
            TELEPORT_DELAY_MS,
            ScheduledTask::HallTeleportZone { hall_id, index },
        );
    }
}

/// `ResidenceHallTeleportZone.TeleportTask`: everyone in the zone goes to one
/// of its points.
pub(crate) fn handle_teleport_zone(world: &mut World, hall_id: i32, index: i32) {
    if let Some(siege) = world.hall_sieges.get_mut(&hall_id) {
        siege.flag_war.pending_teleports.remove(&index);
    }
    let Some((zone, spawns)) = world.data.zone_data.hall_teleport_zone(hall_id, index) else {
        return;
    };
    if spawns.is_empty() {
        tracing::warn!(
            "ResidenceHallTeleportZone: No teleport spawn configured for zone {}.",
            zone.id
        );
        return;
    }
    let spawns = spawns.to_vec();
    let zone = zone.clone();
    let pick = if spawns.len() > 1 {
        world.roll(spawns.len() as i32) as usize
    } else {
        0
    };
    let (x, y, z) = spawns[pick];
    let inside: Vec<i32> = world
        .in_game_player_oids()
        .filter(|&oid| crate::game_loop::helpers::in_zone(world, oid, &zone))
        .collect();
    for oid in inside {
        crate::game_loop::combat::death::restart::teleport_player(world, oid, x, y, z);
    }
}

// ---------------------------------------------------------------------------
// The messenger
// ---------------------------------------------------------------------------

/// The messenger's answer: a page of the script, a page already filled in,
/// or nothing more to show.
pub(crate) enum Reply {
    Page(String),
    Html(String),
    Sent,
}

/// `Java Date.toString()` of an epoch-millisecond date, in UTC:
/// `Tue Dec 22 12:00:00 UTC 2026`.
pub(crate) fn java_date(ms: i64) -> String {
    const DAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let (y, mo, d, h, mi, s) = commons::util::civil_from_millis(ms);
    let weekday = super::weekday_of(ms) as usize;
    format!(
        "{} {} {d:02} {h:02}:{mi:02}:{s:02} UTC {y}",
        DAYS[weekday % 7],
        MONTHS[(mo as usize).saturating_sub(1) % 12]
    )
}

impl Asker<'_> {
    fn htm(&self, name: &str) -> String {
        self.pages
            .iter()
            .find(|(n, _)| n == name)
            .map_or_else(String::new, |(_, html)| html.clone())
    }
}

/// The pages a messenger event may fill in, for the script to read first.
pub(crate) fn filled_pages(hall_id: i32) -> Vec<String> {
    hall(hall_id).map_or_else(Vec::new, |h| {
        vec![
            page(h, "00"),
            page(h, &h.pages.attackers.to_string()),
            page(h, &h.pages.date.to_string()),
        ]
    })
}

fn page(h: &FlagWarHall, suffix: &str) -> String {
    format!("{}-{suffix}.htm", h.prefix)
}

/// `sendRegistrationPageDate`: the page that tells when the battle is.
fn date_page(world: &World, hall_id: i32, htm: &str) -> Reply {
    let next = world
        .hall_sieges
        .get(&hall_id)
        .map_or(0, |s| s.next_siege_ms);
    Reply::Html(htm.replace("%nextSiege%", &java_date(next)))
}

/// The input the messenger's event needs from the quest context.
pub(crate) struct Asker<'a> {
    pub client_id: u32,
    pub player: i32,
    /// Whether the quest trophy may be handed in: Bandit Stronghold wants
    /// Q504 at its last step, taken for this battle.
    pub trophy_allowed: bool,
    pub clan_id: i32,
    pub is_leader: bool,
    /// The messenger's pages that get filled in, read by the script:
    /// `(file name, content)`.
    pub pages: &'a [(String, String)],
}

/// `getFlagHtml`.
fn flag_page(h: &FlagWarHall, flag: i32) -> String {
    let offset = flag - h.flag_red;
    if (0..5).contains(&offset) {
        page(h, &(h.pages.first_flag as i32 + offset).to_string())
    } else {
        page(h, &format!("{}a", h.pages.date))
    }
}

/// `getAllyHtml`.
fn ally_page(h: &FlagWarHall, ally: i32) -> Option<String> {
    let offset = h.allies.iter().position(|&a| a == ally)? as i32;
    Some(page(h, &format!("{}a", h.pages.first_flag as i32 + offset)))
}

/// The messenger's `onEvent`. The second value tells whether the clan was
/// registered with the quest trophy (Bandit Stronghold then ends Q504).
pub(crate) fn on_event(
    world: &mut World,
    hall_id: i32,
    asker: &Asker,
    event: &str,
) -> (Reply, bool) {
    let mut trophy_taken = false;
    let reply = messenger_event(world, hall_id, asker, event, &mut trophy_taken);
    (reply, trophy_taken)
}

/// Takes the registration's price; a trophy handed in sets `trophy_taken`.
fn pay(world: &mut World, asker: &Asker, payment: Payment, trophy_taken: &mut bool) -> bool {
    if let Payment::Trophy(_) = payment
        && !asker.trophy_allowed
    {
        return false;
    }
    let (item, count) = payment.item();
    let taken = crate::game_loop::character::inventory::count_of(world, asker.player, item)
        >= count
        && crate::game_loop::character::inventory::take_items(
            world,
            asker.client_id,
            asker.player,
            item,
            count,
        );
    if taken && matches!(payment, Payment::Trophy(_)) {
        *trophy_taken = true;
    }
    taken
}

fn messenger_event(
    world: &mut World,
    hall_id: i32,
    asker: &Asker,
    event: &str,
    trophy_taken: &mut bool,
) -> Reply {
    let Some(h) = hall(hall_id) else {
        return Reply::Page(event.to_string());
    };
    drop_former_owner(world, hall_id);
    let clan_id = asker.clan_id;
    let owner = super::owner_of(world, hall_id);
    let listed = |world: &World, clan: i32| {
        world
            .hall_sieges
            .get(&hall_id)
            .is_some_and(|s| s.flag_war.clans.contains_key(&clan))
    };
    // The owner stands on the roster for the whole registration; it lists its
    // members and picks its warrior like the challengers.
    if clan_id != 0
        && owner_registration_open(world, hall_id)
        && clan_id == owner
        && !listed(world, clan_id)
        && (event.starts_with("RegisterMember") || event.starts_with("Select_NPC"))
    {
        register_clan(world, hall_id, clan_id);
    }
    let in_siege = world
        .hall_sieges
        .get(&hall_id)
        .is_some_and(|s| s.is_in_siege());
    if event.starts_with("Register ") {
        if !registration_open(world, hall_id) {
            if in_siege {
                return Reply::Page(page(h, "02"));
            }
            return date_page(
                world,
                hall_id,
                &asker.htm(&page(h, &h.pages.date.to_string())),
            );
        }
        if clan_id == 0 || !asker.is_leader {
            return Reply::Page(page(h, "03"));
        }
        if challengers(world, hall_id) >= MAX_CHALLENGERS {
            return Reply::Page(page(h, "04"));
        }
        if super::registration::is_clan_busy(world, clan_id, hall_id) {
            crate::game_loop::helpers::send_sm_to_player(
                world,
                asker.player,
                sm_ids::YOUR_APPLICATION_HAS_BEEN_DENIED_BECAUSE_YOU_HAVE_ALREADY_SUBMITTED_A_REQUEST_FOR_ANOTHER_SIEGE_BATTLE,
                &[],
            );
            return Reply::Sent;
        }
        if world
            .hall_sieges
            .get(&hall_id)
            .is_some_and(|s| s.is_attacker(clan_id))
        {
            return Reply::Page(page(h, "05"));
        }
        if owner == clan_id {
            return Reply::Page(page(h, "06"));
        }
        let [low_level, _, has_residence, ..] = h.pages.check_quest;
        if owns_castle_or_hall(world, clan_id) {
            return Reply::Page(page(h, has_residence));
        }
        if world
            .clans
            .get(&clan_id)
            .is_none_or(|c| c.level < MIN_CLAN_LEVEL)
        {
            return Reply::Page(page(h, low_level));
        }
        let paid = match event.split(' ').nth(1) {
            Some("wQuest") => Some(pay(world, asker, Payment::Trophy(h.trophy), trophy_taken)),
            Some("wFee") => Some(pay(
                world,
                asker,
                Payment::Adena(REGISTRATION_FEE),
                trophy_taken,
            )),
            _ => None,
        };
        return match (event.split(' ').nth(1), paid) {
            (_, Some(true)) => {
                register_clan(world, hall_id, clan_id);
                let flag = world
                    .hall_sieges
                    .get(&hall_id)
                    .and_then(|s| s.flag_war.clans.get(&clan_id))
                    .map_or(0, |c| c.flag);
                Reply::Page(flag_page(h, flag))
            }
            (Some("wQuest"), _) => Reply::Page(page(h, "07")),
            (Some("wFee"), _) => Reply::Page(page(h, "08")),
            _ => Reply::Page(event.to_string()),
        };
    }
    if event.starts_with("Select_NPC") {
        if clan_id == 0 || !asker.is_leader {
            return Reply::Page(page(h, "09"));
        }
        if !listed(world, clan_id) {
            return Reply::Page(page(h, "10"));
        }
        let Some(raw) = event.split(' ').nth(1) else {
            tracing::warn!(
                "{} Siege: Not enough parameters to save clan npc for clan: {clan_id}",
                h.script
            );
            return Reply::Page(event.to_string());
        };
        let id: i32 = raw.parse().unwrap_or_else(|_| {
            tracing::warn!(
                "{}->select_clan_npc->Wrong mahum warrior id: {raw}",
                h.script
            );
            0
        });
        if id > 0
            && let Some(page) = ally_page(h, id)
        {
            if let Some(c) = world
                .hall_sieges
                .get_mut(&hall_id)
                .and_then(|s| s.flag_war.clans.get_mut(&clan_id))
            {
                c.npc = id;
            }
            let _ = world
                .db
                .send(DbCommand::SaveFlagWarNpc { clan_id, npc: id });
            return Reply::Page(page);
        }
        // CT_0 keeps the result of the failed `getAllyHtml`: nothing to show.
        return Reply::Sent;
    }
    if event.starts_with("View") {
        if clan_id == 0 {
            return Reply::Page(page(h, "10"));
        }
        let Some(npc) = world
            .hall_sieges
            .get(&hall_id)
            .and_then(|s| s.flag_war.clans.get(&clan_id))
            .map(|c| c.npc)
        else {
            return Reply::Page(page(h, "03"));
        };
        if npc == 0 {
            return Reply::Page(page(h, "11"));
        }
        return ally_page(h, npc).map_or(Reply::Sent, Reply::Page);
    }
    if event.starts_with("RegisterMember") {
        if clan_id == 0 {
            return Reply::Page(page(h, "10"));
        }
        if !registration_open(world, hall_id) {
            return Reply::Page(page(h, "02"));
        }
        let Some((members, npc)) = world
            .hall_sieges
            .get(&hall_id)
            .and_then(|s| s.flag_war.clans.get(&clan_id))
            .map(|c| (c.players.len(), c.npc))
        else {
            return Reply::Page(page(h, "03"));
        };
        if members >= MAX_MEMBERS {
            return Reply::Page(page(h, "12"));
        }
        let added = world
            .hall_sieges
            .get_mut(&hall_id)
            .and_then(|s| s.flag_war.clans.get_mut(&clan_id))
            .is_some_and(|c| {
                // The leader is listed at registration; nobody twice.
                let new = !c.players.contains(&asker.player);
                if new {
                    c.players.push(asker.player);
                }
                new
            });
        if added {
            save_member(world, hall_id, clan_id, asker.player);
        }
        return Reply::Page(if npc == 0 {
            page(h, "11")
        } else {
            page(h, h.pages.member_registered)
        });
    }
    if event.starts_with("Attackers") {
        let registering = world
            .hall_sieges
            .get(&hall_id)
            .is_some_and(|s| s.is_registering());
        if registering {
            return date_page(
                world,
                hall_id,
                &asker.htm(&page(h, &h.pages.date.to_string())),
            );
        }
        let mut html = asker.htm(&page(h, &h.pages.attackers.to_string()));
        let rows: Vec<(String, usize)> = world
            .hall_sieges
            .get(&hall_id)
            .map(|s| {
                s.flag_war
                    .clans
                    .iter()
                    .filter_map(|(id, c)| {
                        Some((world.clans.get(id)?.name.clone(), c.players.len()))
                    })
                    .collect()
            })
            .unwrap_or_default();
        let mut i = 1;
        for (name, members) in &rows {
            html = html.replace(&format!("%clan{i}%"), name);
            html = html.replace(&format!("%clanMem{i}%"), &members.to_string());
            i += 1;
        }
        let listed = world
            .hall_sieges
            .get(&hall_id)
            .map_or(0, |s| s.flag_war.clans.len());
        if listed < MAX_CHALLENGERS {
            for c in i..=h.pages.empty_slots_up_to {
                html = html.replace(&format!("%clan{c}%"), h.pages.empty_slot);
                html = html.replace(&format!("%clanMem{c}%"), "0");
            }
        }
        return Reply::Html(html);
    }
    if event.starts_with("CheckQuest") {
        let [
            low_level,
            not_leader,
            has_residence,
            has_trophy,
            enough,
            not_enough,
        ] = h.pages.check_quest;
        let clan = world.clans.get(&clan_id);
        if clan.is_none_or(|c| c.level < MIN_CLAN_LEVEL) {
            return Reply::Page(page(h, low_level));
        }
        if !asker.is_leader {
            return Reply::Page(page(h, not_leader));
        }
        if owns_castle_or_hall(world, clan_id) {
            return Reply::Page(page(h, has_residence));
        }
        let waiting = world
            .hall_sieges
            .get(&hall_id)
            .is_some_and(|s| s.is_waiting_battle());
        if !waiting {
            return date_page(
                world,
                hall_id,
                &asker.htm(&page(h, &h.pages.date.to_string())),
            );
        }
        let count =
            |item| crate::game_loop::character::inventory::count_of(world, asker.player, item);
        if count(h.trophy) > 0 {
            return Reply::Page(page(h, has_trophy));
        }
        let (item, needed) = h.quest_item;
        return Reply::Page(page(
            h,
            if count(item) >= needed {
                enough
            } else {
                not_enough
            },
        ));
    }
    Reply::Page(event.to_string())
}

fn owns_castle_or_hall(world: &World, clan_id: i32) -> bool {
    crate::game_loop::clans::clan_extras(world, clan_id).hideout_id > 0
        || world.clans.get(&clan_id).is_some_and(|c| c.castle_id > 0)
}

/// What a registration costs.
pub(crate) enum Payment {
    Trophy(i32),
    Adena(i64),
}

impl Payment {
    pub(crate) fn item(&self) -> (i32, i64) {
        match *self {
            Payment::Trophy(item) => (item, 1),
            Payment::Adena(amount) => (ADENA, amount),
        }
    }
}

/// The messenger's `onFirstTalk`: a clan on the list gets the battle page,
/// anyone else the owner's name.
pub(crate) fn messenger_first_talk(world: &World, hall_id: i32, clan_id: i32, htm: &str) -> Reply {
    let Some(h) = hall(hall_id) else {
        return Reply::Sent;
    };
    let is_attacker = world
        .hall_sieges
        .get(&hall_id)
        .is_some_and(|s| s.is_attacker(clan_id));
    if is_attacker {
        return Reply::Page(page(h, "01"));
    }
    let owner = super::owner_of(world, hall_id);
    let name = world
        .clans
        .get(&owner)
        .map_or_else(|| "no owner".to_string(), |c| c.name.clone());
    Reply::Html(htm.replace("%clanName%", &name))
}

/// A teleporter's `onFirstTalk`: the first one refuses in the first round;
/// otherwise its zone's players are moved in thirty seconds.
pub(crate) fn teleporter_first_talk(
    world: &mut World,
    hall_id: i32,
    npc_id: i32,
) -> Option<String> {
    let h = hall(hall_id)?;
    let index = npc_id - h.teleport_1;
    let first_phase = world
        .hall_sieges
        .get(&hall_id)
        .is_some_and(|s| s.flag_war.first_phase);
    if index == 0 && first_phase {
        return Some(format!("{}-00.htm", h.teleport_prefix));
    }
    check_teleport_task(world, hall_id, index);
    Some(format!("{}-01.htm", h.teleport_prefix))
}
