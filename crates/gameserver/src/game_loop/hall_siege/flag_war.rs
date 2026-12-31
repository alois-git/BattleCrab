//! Bandit Stronghold and the Wild Beast Reserve: the two clan halls that are won in a flag
//! war.
//!
//! In the last hour before the battle up to five clans register with the hall's messenger,
//! with the trophy of a quest or, at Bandit Stronghold, with 200 000 adena. Each leader
//! picks a warrior, which is an NPC, and up to 18 members. The owner takes part too.
//!
//! At the start the doors open for five minutes. Then every clan gets its flag and its
//! warrior at its own post, and a clan whose warrior dies is out. The last clan left takes
//! the hall if it is free. If it has an owner, the two meet in a final round. If nobody
//! wins that within 40 minutes, the hall has no owner afterwards.
//!
//! A clan without a warrior does not count, as in C4. C4 only looks for the last warrior
//! when one dies, so a warrior without any opponent can never win there. Here this is also
//! checked when a round begins.

use commons::system_messages::SmParam;
use models::entity::{siegable_hall_flagwar_attackers, siegable_hall_flagwar_attackers_members};

use crate::db::DbCommand;
use crate::model::components::space::Position;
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
const TELEPORTER_REST_MS: i64 = 60_000;
const TELEPORTER_RANGE: f64 = 250.0;
const TELEPORTER_HEIGHT: i32 = 100;
/// How long before the battle its start is announced.
const COUNTDOWN_SECONDS: [i32; 12] = [60, 20, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1];
const ANNOUNCEMENT_RADIUS: f64 = 8000.0;
/// The warriors spread this far in x and y.
const MARCH_SPREAD: i32 = 401;
/// The posts of the final round in `flag_coords`.
const OWNER_POST: i32 = 5;
const CHALLENGER_POST: i32 = 6;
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
    center: (83311, -16331, -1840),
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
    center: (57760, -92608, -1312),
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

/// Takes clans that no longer exist off the lists. The clans are loaded after the lists.
pub(crate) fn drop_missing_clans(world: &mut World) {
    for hall_id in [BANDIT_STRONGHOLD, BEAST_FARM] {
        for clan_id in listed_clans(world, hall_id) {
            if !world.clans.contains_key(&clan_id) {
                tracing::warn!("Clan {clan_id} is gone, but was registered for hall {hall_id}.");
                remove_participant(world, hall_id, clan_id);
                if let Some(siege) = world.hall_sieges.get_mut(&hall_id) {
                    siege.attackers.remove(&clan_id);
                }
            }
        }
    }
}

/// Restores the clans and their members from the database.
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

/// How many clans are registered, without the owner.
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

/// Clans can register in the last hour before the battle. After that date they cannot, even
/// if a restart makes the battle start later.
pub(crate) fn registration_open(world: &World, hall_id: i32) -> bool {
    let siege = world.hall_sieges.get(&hall_id);
    siege.is_some_and(|s| s.is_waiting_battle() && s.next_siege_ms > commons::util::now_millis())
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

/// An hour before the battle: the owner joins the list, the hall is emptied and
/// the challengers can register.
pub(crate) fn prepare_owner(world: &mut World, hall_id: i32) {
    list_owner(world, hall_id);
    super::banish_foreigners(world, hall_id);
    super::set_status(world, hall_id, HallSiegeStatus::WaitingBattle);
    super::schedule_start(world, hall_id);
}

/// Starts the battle, or cancels it if no clan has registered, as in C4. The doors open,
/// the flags mark the posts of the clans and the owner's members are brought inside. The
/// fight begins five minutes later.
pub(crate) fn start_siege(world: &mut World, hall_id: i32) {
    list_owner(world, hall_id);
    if challengers(world, hall_id) == 0 {
        super::cancel_for_lack_of_interest(world, hall_id);
        return;
    }
    announce_near(
        world,
        hall_id,
        sm_ids::THE_SIEGE_OF_S1_HAS_STARTED,
        &[hall_name(world, hall_id)],
    );
    announce_near(
        world,
        hall_id,
        sm_ids::THE_TRYOUTS_ARE_ABOUT_TO_BEGIN_LINE_UP,
        &[],
    );
    for door in super::hall_door_oids(world, hall_id) {
        crate::game_loop::npc::doors::open_door(world, door);
    }
    if let Some(siege) = world.hall_sieges.get_mut(&hall_id) {
        siege.flag_war.first_phase = true;
    }
    let owner = super::owner_of(world, hall_id);
    for clan_id in listed_clans(world, hall_id) {
        if clan_id != owner {
            raise_flag(world, hall_id, clan_id);
        }
    }
    if owner > 0
        && let Some((x, y, z)) = world.clan_halls.get(&hall_id).map(|c| c.owner_restart)
    {
        for member in crate::game_loop::clans::online_members(world, owner) {
            crate::game_loop::combat::death::restart::teleport_player(world, member, x, y, z);
        }
    }
    super::schedule_step(world, hall_id, HallSiegeStep::Engage, DOORS_OPEN_MS);
    super::schedule_countdown(world, hall_id, DOORS_OPEN_MS, &COUNTDOWN_SECONDS);
}

pub(super) fn count_down(world: &World, hall_id: i32, message: i16, number: i32) {
    announce_near(world, hall_id, message, &[SmParam::Int(number)]);
}

/// Sends a message to everybody near the hall's messenger.
fn announce_near(world: &World, hall_id: i32, message: i16, params: &[SmParam]) {
    let messenger = hall(hall_id)
        .and_then(|h| world.npcs_by_id.get(&h.messenger))
        .and_then(|oids| world.objects.get_component::<Position>(oids.first()?));
    let Some(center) = messenger else {
        return;
    };
    let packet = server_packets::system_message_with(message, params);
    for player in world.in_game_player_oids() {
        let is_near = world
            .objects
            .get_component::<Position>(&player)
            .is_some_and(|p| p.distance_2d(center) <= ANNOUNCEMENT_RADIUS);
        if is_near {
            crate::game_loop::helpers::send_to_player(world, player, packet.clone());
        }
    }
}

fn hall_name(world: &World, hall_id: i32) -> SmParam {
    SmParam::Text(super::hall_name(world, hall_id))
}

fn listed_clans(world: &World, hall_id: i32) -> Vec<i32> {
    let siege = world.hall_sieges.get(&hall_id);
    siege.map_or_else(Vec::new, |s| s.flag_war.clans.keys().copied().collect())
}

/// Five minutes after the start: the doors close, the battle begins and whoever
/// is not taking part leaves the hall.
pub(crate) fn engage(world: &mut World, hall_id: i32) {
    announce_near(world, hall_id, sm_ids::THE_TRYOUTS_HAVE_BEGUN, &[]);
    super::begin_battle(world, hall_id);
    banish_non_participants(world, hall_id);
    settle_round(world, hall_id);
}

/// The first round begins: each challenger's warrior takes its post (the owner
/// waits for the final round), and members who are not listed are out of the
/// battle.
pub(crate) fn on_siege_starts(world: &mut World, hall_id: i32) {
    let owner = super::owner_of(world, hall_id);
    let clans: Vec<(i32, Vec<i32>)> = match world.hall_sieges.get_mut(&hall_id) {
        Some(siege) => siege
            .flag_war
            .clans
            .iter()
            .map(|(&id, c)| (id, c.players.clone()))
            .collect(),
        None => return,
    };
    for (clan_id, players) in clans {
        if clan_id != owner {
            post_warrior(world, hall_id, clan_id);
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

/// Teleports everyone out of the hall who is not on the list of a clan in the battle.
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

/// Whether the player is on the list of a clan in this battle.
fn is_participant(world: &World, hall_id: i32, oid: i32) -> bool {
    let clan_id = crate::game_loop::clans::clan_of_or_zero(world, oid);
    world
        .hall_sieges
        .get(&hall_id)
        .and_then(|s| s.flag_war.clans.get(&clan_id))
        .is_some_and(|c| c.players.contains(&oid))
}

/// Where the clan's flag and warrior stand in this round.
fn post_of(world: &World, hall_id: i32, clan_id: i32) -> Option<(i32, i32, i32, i32)> {
    let h = hall(hall_id)?;
    let war = &world.hall_sieges.get(&hall_id)?.flag_war;
    let index = if war.first_phase {
        war.clans.get(&clan_id)?.flag - h.flag_red
    } else if clan_id == super::owner_of(world, hall_id) {
        OWNER_POST
    } else {
        CHALLENGER_POST
    };
    h.flag_coords.get(usize::try_from(index).ok()?).copied()
}

fn listed_clan(world: &World, hall_id: i32, clan_id: i32) -> Option<&FlagWarClan> {
    world
        .hall_sieges
        .get(&hall_id)?
        .flag_war
        .clans
        .get(&clan_id)
}

fn listed_clan_mut(world: &mut World, hall_id: i32, clan_id: i32) -> Option<&mut FlagWarClan> {
    let siege = world.hall_sieges.get_mut(&hall_id)?;
    siege.flag_war.clans.get_mut(&clan_id)
}

fn raise_flag(world: &mut World, hall_id: i32, clan_id: i32) {
    let Some(flag) = listed_clan(world, hall_id, clan_id).map(|c| c.flag) else {
        return;
    };
    let Some(post) = post_of(world, hall_id, clan_id) else {
        return;
    };
    let flag_oid = spawn(world, flag, post);
    if let Some(clan) = listed_clan_mut(world, hall_id, clan_id) {
        clan.flag_oid = flag_oid;
    }
}

/// A clan whose leader picked no warrior has none in the battle.
fn post_warrior(world: &mut World, hall_id: i32, clan_id: i32) {
    let warrior = listed_clan(world, hall_id, clan_id).map(|c| c.npc);
    let Some(warrior) = warrior.filter(|&npc| world.data.npc_data.get(npc).is_some()) else {
        return;
    };
    let Some(post) = post_of(world, hall_id, clan_id) else {
        return;
    };
    let warrior_oid = spawn(world, warrior, post);
    if let Some(clan) = listed_clan_mut(world, hall_id, clan_id) {
        clan.warrior_oid = warrior_oid;
        clan.warrior_flees_until_tick = 0;
    }
    if let Some(warrior) = warrior_oid {
        if let Some(npc) = world
            .objects
            .get_component_mut::<crate::model::npc::Npc>(&warrior)
        {
            npc.can_return_to_spawn_point = false;
        }
        super::warriors::schedule_look_around(world, hall_id, warrior);
    }
}

/// A new warrior stands still for a few seconds before it marches.
pub(crate) fn schedule_march(world: &mut World, hall_id: i32, warrior_oid: i32) {
    let delay_ms = i64::from(5 + world.roll(6)) * 1000;
    crate::game_loop::time::schedule_in_ms(
        world,
        delay_ms,
        ScheduledTask::FlagWarMarch {
            hall_id,
            warrior_oid,
        },
    );
}

/// The warriors march to different places in the middle of the hall. One that already fights
/// stays where it is.
pub(crate) fn march(world: &mut World, hall_id: i32, warrior_oid: i32) {
    let Some(h) = hall(hall_id) else {
        return;
    };
    let is_warrior = world
        .objects
        .get_component::<crate::model::npc::Npc>(&warrior_oid)
        .is_some_and(|npc| h.allies.contains(&npc.npc_id));
    if !is_warrior
        || crate::game_loop::helpers::is_dead(world, warrior_oid)
        || super::warriors::is_busy(world, hall_id, warrior_oid)
    {
        return;
    }
    let (x, y, z) = h.center;
    let (x, y) = (x + world.roll(MARCH_SPREAD), y + world.roll(MARCH_SPREAD));
    crate::game_loop::npc::ai::set_move_to_intention(world, warrior_oid, x, y, z);
}

fn spawn(world: &mut World, npc_id: i32, (x, y, z, heading): (i32, i32, i32, i32)) -> Option<i32> {
    let oid = crate::game_loop::npc::spawn_unseen_npc_at(world, npc_id, x, y, z, heading)?;
    crate::game_loop::npc::introduce_npc(world, oid);
    Some(oid)
}

/// Removes the flag and the warrior of a clan for good.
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

/// The clan leaves the list, and its flag and warrior go.
fn remove_participant(world: &mut World, hall_id: i32, clan_id: i32) {
    do_unspawns(world, hall_id, clan_id);
    if let Some(siege) = world.hall_sieges.get_mut(&hall_id) {
        siege.flag_war.clans.remove(&clan_id);
    }
}

/// The clan is out: its members on the battlefield have to leave the hall, whether
/// they are listed or not.
fn eliminate(world: &mut World, hall_id: i32, clan_id: i32) {
    remove_participant(world, hall_id, clan_id);
    let Some((x, y, z)) = world.clan_halls.get(&hall_id).map(|h| h.banish) else {
        return;
    };
    for player in super::players_on_battlefield(world, hall_id) {
        if crate::game_loop::clans::clan_of_or_zero(world, player) == clan_id {
            crate::game_loop::death::teleport_player_scattered(world, player, x, y, z);
        }
    }
}

/// A clan whose warrior died is out.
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
    eliminate(world, hall_id, clan_id);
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

/// The first round is over: the other clans leave and the inner doors open. The final round
/// begins five minutes later.
///
/// Only the two finalists stay in the database, as in C4. If the server restarts now, the
/// winner of the first round therefore has no opponent left and goes straight to the final
/// round.
fn start_final_round(world: &mut World, hall_id: i32, first_round_winner: i32) {
    let Some(h) = hall(hall_id) else {
        return;
    };
    super::cancel_siege_task(world, hall_id);
    let winner_name = crate::game_loop::clans::clan_name_or_empty(world, first_round_winner);
    announce_near(
        world,
        hall_id,
        sm_ids::S1_CLAN_HAS_WON_IN_THE_PRELIMINARY_MATCH_OF_S2,
        &[SmParam::Text(winner_name), hall_name(world, hall_id)],
    );
    announce_near(
        world,
        hall_id,
        sm_ids::THE_FINAL_MATCH_IS_ABOUT_TO_BEGIN_LINE_UP,
        &[],
    );
    if let Some(siege) = world.hall_sieges.get_mut(&hall_id) {
        siege.flag_war.first_phase = false;
        siege.zone_active = false;
    }
    for door in h.inner_doors {
        crate::game_loop::npc::doors::set_door_by_id(world, door, true);
    }
    let owner = super::owner_of(world, hall_id);
    for clan_id in listed_clans(world, hall_id) {
        if clan_id == owner || clan_id == first_round_winner {
            do_unspawns(world, hall_id, clan_id);
            raise_flag(world, hall_id, clan_id);
        } else {
            eliminate(world, hall_id, clan_id);
        }
    }
    banish_non_participants(world, hall_id);
    save_roster(world, hall_id);
    super::schedule_step(world, hall_id, HallSiegeStep::FinalRound, DOORS_OPEN_MS);
}

/// The final round: the inner doors close, the owner's and the challenger's
/// warriors take the final posts, the battlefield is live again for at most 40
/// minutes.
pub(crate) fn final_round(world: &mut World, hall_id: i32) {
    let Some(h) = hall(hall_id) else {
        return;
    };
    announce_near(world, hall_id, sm_ids::THE_FINALS_HAVE_BEGUN, &[]);
    for door in h.inner_doors {
        crate::game_loop::npc::doors::set_door_by_id(world, door, false);
    }
    banish_non_participants(world, hall_id);
    for clan_id in listed_clans(world, hall_id) {
        post_warrior(world, hall_id, clan_id);
    }
    if let Some(siege) = world.hall_sieges.get_mut(&hall_id) {
        siege.zone_active = true;
    }
    super::schedule_step(world, hall_id, HallSiegeStep::End, FINAL_ROUND_MS);
    settle_round(world, hall_id);
}

/// A first round without a winner leaves the hall with its owner. A final round
/// without a winner takes it away and gives it to nobody, as in C4 (`0x7ee860`).
pub(super) fn is_first_round(world: &World, hall_id: i32) -> bool {
    let siege = world.hall_sieges.get(&hall_id);
    is_flag_war(hall_id) && siege.is_some_and(|s| s.flag_war.first_phase)
}

pub(crate) fn winner(world: &World, hall_id: i32) -> Option<i32> {
    world
        .hall_sieges
        .get(&hall_id)
        .map(|s| s.flag_war.winner)
        .filter(|&id| id > 0)
}

/// Every clan leaves the list. As in C4 (`0x7e9680`), the owner stays on the list with its warrior,
/// so an owner that picks none for the next siege fights with the last one.
pub(crate) fn on_siege_ends(world: &mut World, hall_id: i32) {
    let owner = super::owner_of(world, hall_id);
    let owner_warrior = world
        .hall_sieges
        .get(&hall_id)
        .and_then(|s| s.flag_war.clans.get(&owner))
        .map(|c| c.npc)
        .filter(|&npc| npc > 0);
    for clan_id in listed_clans(world, hall_id) {
        remove_participant(world, hall_id, clan_id);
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
    let siege = world.hall_sieges.get(&hall_id);
    let is_missing = listed_clan(world, hall_id, clan_id).is_some_and(|c| c.flag_oid.is_none());
    if is_missing && siege.is_some_and(|s| s.is_in_siege() && s.timer_generation == generation) {
        raise_flag(world, hall_id, clan_id);
    }
}

/// Where the owner or a registered clan restarts "to the headquarters" if it has no flag.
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

/// Moves everybody around the teleporter to the battlefield. Then it rests for a minute.
/// Returns whether it was ready.
fn use_teleporter(world: &mut World, hall_id: i32, index: i32, npc_id: i32) -> bool {
    let siege = world.hall_sieges.get_mut(&hall_id);
    if !siege.is_some_and(|s| s.flag_war.resting_teleporters.insert(index)) {
        return false;
    }
    crate::game_loop::time::schedule_in_ms(
        world,
        TELEPORTER_REST_MS,
        ScheduledTask::HallTeleporterReady { hall_id, index },
    );
    move_players_nearby(world, hall_id, index, npc_id);
    true
}

pub(crate) fn wake_teleporter(world: &mut World, hall_id: i32, index: i32) {
    if let Some(siege) = world.hall_sieges.get_mut(&hall_id) {
        siege.flag_war.resting_teleporters.remove(&index);
    }
}

/// As in aCis the distance to the teleporter counts. The heights of the zones at Bandit
/// Stronghold are wrong, so nobody would ever be inside.
fn move_players_nearby(world: &mut World, hall_id: i32, index: i32, npc_id: i32) {
    let teleporter = world
        .npcs_by_id
        .get(&npc_id)
        .and_then(|oids| world.objects.get_component::<Position>(oids.first()?))
        .copied();
    let Some(teleporter) = teleporter else {
        return;
    };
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
    let pick = if spawns.len() > 1 {
        world.roll(spawns.len() as i32) as usize
    } else {
        0
    };
    let (x, y, z) = spawns[pick];
    let inside: Vec<i32> = world
        .in_game_player_oids()
        .filter(|oid| {
            world
                .objects
                .get_component::<Position>(oid)
                .is_some_and(|p| {
                    p.distance_2d(&teleporter) <= TELEPORTER_RANGE
                        && (p.z - teleporter.z).abs() <= TELEPORTER_HEIGHT
                })
        })
        .collect();
    for oid in inside {
        crate::game_loop::combat::death::restart::teleport_player(world, oid, x, y, z);
    }
}

/// The messenger's answer: a page of the script, a page already filled in,
/// or nothing more to show.
pub(crate) enum Reply {
    Page(String),
    Html(String),
    Sent,
}

/// The date on the server's wall clock: `2026-12-22 12:00:00`.
pub(crate) fn siege_date_text(utc_millis: i64) -> String {
    let wall_millis = crate::game_loop::time::wall_clock(utc_millis);
    let (year, month, day, hour, minute, second) = commons::util::civil_from_millis(wall_millis);
    format!("{year}-{month:02}-{day:02} {hour:02}:{minute:02}:{second:02}")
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
    Reply::Html(htm.replace("%nextSiege%", &siege_date_text(next)))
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

fn flag_page(h: &FlagWarHall, flag: i32) -> String {
    let offset = flag - h.flag_red;
    if (0..5).contains(&offset) {
        page(h, &(h.pages.first_flag as i32 + offset).to_string())
    } else {
        page(h, &format!("{}a", h.pages.date))
    }
}

fn ally_page(h: &FlagWarHall, ally: i32) -> Option<String> {
    let offset = h.allies.iter().position(|&a| a == ally)? as i32;
    Some(page(h, &format!("{}a", h.pages.first_flag as i32 + offset)))
}

/// Handles a link on the messenger's pages. The second value says whether the clan
/// registered with the quest trophy. At Bandit Stronghold this ends the quest.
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
    // The owner stands on the roster for the whole registration; it lists its
    // members and picks its warrior like the challengers.
    let clan_id = asker.clan_id;
    if clan_id != 0
        && registration_open(world, hall_id)
        && clan_id == super::owner_of(world, hall_id)
        && listed_clan(world, hall_id, clan_id).is_none()
        && (event.starts_with("RegisterMember") || event.starts_with("Select_NPC"))
    {
        register_clan(world, hall_id, clan_id);
    }

    if event.starts_with("Register ") {
        register_challenger(world, hall_id, h, asker, event, trophy_taken)
    } else if event.starts_with("Select_NPC") {
        choose_warrior(world, hall_id, h, asker, event)
    } else if event.starts_with("View") {
        chosen_warrior_page(world, hall_id, h, clan_id)
    } else if event.starts_with("RegisterMember") {
        register_member(world, hall_id, h, asker)
    } else if event.starts_with("Attackers") {
        attackers_page(world, hall_id, h, asker)
    } else if event.starts_with("CheckQuest") {
        quest_check_page(world, hall_id, h, asker)
    } else {
        Reply::Page(event.to_string())
    }
}

/// `Register wQuest` pays with the quest trophy, `Register wFee` with adena.
fn register_challenger(
    world: &mut World,
    hall_id: i32,
    h: &FlagWarHall,
    asker: &Asker,
    event: &str,
    trophy_taken: &mut bool,
) -> Reply {
    if let Some(refusal) = challenger_refusal(world, hall_id, h, asker) {
        return refusal;
    }
    match event.split(' ').nth(1) {
        Some("wQuest") => {
            if !pay(world, asker, Payment::Trophy(h.trophy), trophy_taken) {
                return Reply::Page(page(h, "07"));
            }
        }
        Some("wFee") => {
            // The messenger of Wild Beast Reserve takes no adena.
            let fee = Payment::Adena(REGISTRATION_FEE);
            if hall_id != BANDIT_STRONGHOLD || !pay(world, asker, fee, trophy_taken) {
                return Reply::Page(page(h, "08"));
            }
        }
        _ => return Reply::Page(event.to_string()),
    }
    register_clan(world, hall_id, asker.clan_id);
    let flag = listed_clan(world, hall_id, asker.clan_id).map_or(0, |c| c.flag);
    Reply::Page(flag_page(h, flag))
}

/// Why the clan of the asker cannot register for the battle.
fn challenger_refusal(
    world: &World,
    hall_id: i32,
    h: &FlagWarHall,
    asker: &Asker,
) -> Option<Reply> {
    let clan_id = asker.clan_id;
    let siege = world.hall_sieges.get(&hall_id);
    if !registration_open(world, hall_id) {
        return Some(if siege.is_some_and(|s| s.is_in_siege()) {
            Reply::Page(page(h, "02"))
        } else {
            hall_date_page(world, hall_id, h, asker)
        });
    }
    if clan_id == 0 {
        return Some(Reply::Page(page(h, "03")));
    }
    if super::owner_of(world, hall_id) == clan_id {
        return Some(Reply::Page(page(h, "06")));
    }
    if !asker.is_leader {
        return Some(Reply::Page(page(h, "03")));
    }
    if challengers(world, hall_id) >= MAX_CHALLENGERS {
        return Some(Reply::Page(page(h, "04")));
    }
    if super::registration::is_clan_busy(world, clan_id, hall_id) {
        crate::game_loop::helpers::send_sm_to_player(
            world,
            asker.player,
            sm_ids::YOUR_APPLICATION_HAS_BEEN_DENIED_BECAUSE_YOU_HAVE_ALREADY_SUBMITTED_A_REQUEST_FOR_ANOTHER_SIEGE_BATTLE,
            &[],
        );
        return Some(Reply::Sent);
    }
    if siege.is_some_and(|s| s.is_attacker(clan_id)) {
        return Some(Reply::Page(page(h, "05")));
    }
    let [low_level, _, has_residence, ..] = h.pages.check_quest;
    if owns_castle_or_hall(world, clan_id) {
        return Some(Reply::Page(page(h, has_residence)));
    }
    if !has_required_level(world, clan_id) {
        return Some(Reply::Page(page(h, low_level)));
    }
    None
}

/// `Select_NPC <id>`: the leader picks the warrior of the clan.
fn choose_warrior(
    world: &mut World,
    hall_id: i32,
    h: &FlagWarHall,
    asker: &Asker,
    event: &str,
) -> Reply {
    let clan_id = asker.clan_id;
    if clan_id == 0 || !asker.is_leader {
        return Reply::Page(page(h, "09"));
    }
    let Some(clan) = listed_clan_mut(world, hall_id, clan_id) else {
        return Reply::Page(page(h, "10"));
    };
    let Some(raw) = event.split(' ').nth(1) else {
        tracing::warn!(
            "{} Siege: Not enough parameters to save clan npc for clan: {clan_id}",
            h.script
        );
        return Reply::Page(event.to_string());
    };
    let warrior: i32 = raw.parse().unwrap_or_else(|_| {
        tracing::warn!(
            "{}->select_clan_npc->Wrong mahum warrior id: {raw}",
            h.script
        );
        0
    });
    let Some(warrior_page) = ally_page(h, warrior).filter(|_| warrior > 0) else {
        // There is no page for this.
        return Reply::Sent;
    };
    clan.npc = warrior;
    let _ = world.db.send(DbCommand::SaveFlagWarNpc {
        clan_id,
        npc: warrior,
    });
    Reply::Page(warrior_page)
}

fn chosen_warrior_page(world: &World, hall_id: i32, h: &FlagWarHall, clan_id: i32) -> Reply {
    if clan_id == 0 {
        return Reply::Page(page(h, "10"));
    }
    match listed_clan(world, hall_id, clan_id).map(|c| c.npc) {
        None => Reply::Page(page(h, "03")),
        Some(0) => Reply::Page(page(h, "11")),
        Some(warrior) => ally_page(h, warrior).map_or(Reply::Sent, Reply::Page),
    }
}

fn register_member(world: &mut World, hall_id: i32, h: &FlagWarHall, asker: &Asker) -> Reply {
    if asker.clan_id == 0 {
        return Reply::Page(page(h, "10"));
    }
    if !registration_open(world, hall_id) {
        return Reply::Page(page(h, "02"));
    }
    let Some(clan) = listed_clan_mut(world, hall_id, asker.clan_id) else {
        return Reply::Page(page(h, "03"));
    };
    if clan.players.len() >= MAX_MEMBERS {
        return Reply::Page(page(h, "12"));
    }
    let has_warrior = clan.npc != 0;
    // The leader is listed at registration; nobody twice.
    if !clan.players.contains(&asker.player) {
        clan.players.push(asker.player);
        save_member(world, hall_id, asker.clan_id, asker.player);
    }
    Reply::Page(if has_warrior {
        page(h, h.pages.member_registered)
    } else {
        page(h, "11")
    })
}

/// The list of the registered clans with their number of members.
fn attackers_page(world: &World, hall_id: i32, h: &FlagWarHall, asker: &Asker) -> Reply {
    let siege = world.hall_sieges.get(&hall_id);
    if siege.is_some_and(|s| s.is_registering()) {
        return hall_date_page(world, hall_id, h, asker);
    }
    let mut html = asker.htm(&page(h, &h.pages.attackers.to_string()));
    let mut slot = 1;
    let mut listed_count = 0;
    if let Some(siege) = siege {
        listed_count = siege.flag_war.clans.len();
        for (clan_id, listed) in &siege.flag_war.clans {
            let Some(clan) = world.clans.get(clan_id) else {
                continue;
            };
            html = html.replace(&format!("%clan{slot}%"), &clan.name);
            html = html.replace(
                &format!("%clanMem{slot}%"),
                &listed.players.len().to_string(),
            );
            slot += 1;
        }
    }
    if listed_count < MAX_CHALLENGERS {
        for empty in slot..=h.pages.empty_slots_up_to {
            html = html.replace(&format!("%clan{empty}%"), h.pages.empty_slot);
            html = html.replace(&format!("%clanMem{empty}%"), "0");
        }
    }
    Reply::Html(html)
}

/// Whether the clan could register, and whether the asker has the items of the quest.
fn quest_check_page(world: &World, hall_id: i32, h: &FlagWarHall, asker: &Asker) -> Reply {
    let [
        low_level,
        not_leader,
        has_residence,
        has_trophy,
        enough,
        not_enough,
    ] = h.pages.check_quest;
    if !has_required_level(world, asker.clan_id) {
        return Reply::Page(page(h, low_level));
    }
    if !asker.is_leader {
        return Reply::Page(page(h, not_leader));
    }
    if owns_castle_or_hall(world, asker.clan_id) {
        return Reply::Page(page(h, has_residence));
    }
    let is_waiting = world
        .hall_sieges
        .get(&hall_id)
        .is_some_and(|s| s.is_waiting_battle());
    if !is_waiting {
        return hall_date_page(world, hall_id, h, asker);
    }
    let count = |item| crate::game_loop::character::inventory::count_of(world, asker.player, item);
    let (quest_item, needed) = h.quest_item;
    Reply::Page(page(
        h,
        if count(h.trophy) > 0 {
            has_trophy
        } else if count(quest_item) >= needed {
            enough
        } else {
            not_enough
        },
    ))
}

fn hall_date_page(world: &World, hall_id: i32, h: &FlagWarHall, asker: &Asker) -> Reply {
    date_page(
        world,
        hall_id,
        &asker.htm(&page(h, &h.pages.date.to_string())),
    )
}

fn has_required_level(world: &World, clan_id: i32) -> bool {
    world
        .clans
        .get(&clan_id)
        .is_some_and(|c| c.level >= MIN_CLAN_LEVEL)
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

/// A clan on the list sees the page of the battle. Everyone else sees the name of the owner, or
/// another page while the hall is free.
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
    match world.clans.get(&owner) {
        Some(clan) => Reply::Html(htm.replace("%clanName%", &clan.name)),
        None => Reply::Page(page(h, "00a")),
    }
}

/// The first teleporter is the owner's and refuses in the first round.
pub(crate) fn teleporter_first_talk(
    world: &mut World,
    hall_id: i32,
    npc_id: i32,
) -> Option<String> {
    let h = hall(hall_id)?;
    let index = npc_id - h.teleport_1;
    let is_too_early = index == 0 && is_first_round(world, hall_id);
    if !is_too_early && use_teleporter(world, hall_id, index, npc_id) {
        return None;
    }
    Some(format!("{}-00.htm", h.teleport_prefix))
}
