//! Clan-hall sieges: the schedule, registration, the three timed steps, and
//! the boss halls Devastated Castle, Fortress of Resistance and Fortress of the
//! Dead.

use super::*;
use std::collections::HashMap;

use crate::game_loop::hall_siege;
use crate::game_loop::hall_siege::fortress_of_resistance::{ATTACKING_NURKA, DEFENDING_NURKA};
use crate::model::clan::Clan;
use crate::model::hall_siege::{
    DEVASTATED_CASTLE, FORTRESS_OF_RESISTANCE, FORTRESS_OF_THE_DEAD, HallSiegeStatus,
    HallSiegeStep, RAINBOW_SPRINGS,
};
use crate::model::siege::Siege;
use crate::network::server_packets::sm_ids;
use crate::scheduler::ScheduledTask;
use models::entity::{clanhall_siege_guards, siegable_clanhall};

const ATTACKER_LEADER: i32 = 100;
const ATTACKER_CLAN: i32 = 10;
const OWNER_LEADER: i32 = 200;
const OWNER_CLAN: i32 = 20;
const BYSTANDER: i32 = 300;

const GUSTAV: i32 = 35410;
const LIDIA: i32 = 35629;

/// Inside Devastated Castle's residence zone, which lies in its battlefield.
const IN_DEVASTATED_CASTLE: (i32, i32, i32) = (177408, -17904, -2200);
/// Devastated Castle's headquarters patch.
const DEVASTATED_CASTLE_HQ: (i32, i32, i32) = (178000, -13500, -2200);
/// Far from every hall.
const ELSEWHERE: (i32, i32, i32) = (83000, 148000, -3400);

fn hall_row(id: i32, owner: i32, next_siege: i64) -> siegable_clanhall::Model {
    siegable_clanhall::Model {
        clan_hall_id: id,
        name: None,
        owner_id: Some(owner),
        desc: None,
        location: None,
        next_siege: Some(next_siege),
        siege_length: Some(3_600_000),
        schedule_config: Some("14;0;0;12;00".into()),
    }
}

fn guard_row(
    hall: i32,
    npc: i32,
    (x, y, z): (i32, i32, i32),
    respawn: i32,
) -> clanhall_siege_guards::Model {
    clanhall_siege_guards::Model {
        clan_hall_id: hall,
        npc_id: npc,
        x,
        y,
        z,
        heading: 0,
        respawn_delay: respawn,
        is_siege_boss: "false".into(),
    }
}

fn clan(id: i32, leader: i32, level: i32) -> Clan {
    Clan {
        members: vec![clan_leader(leader)],
        level,
        ..test_clan(id, leader)
    }
}

struct Halls {
    world: World,
    db: db::CmdRx,
    rxs: HashMap<i32, UnboundedReceiver<bytes::Bytes>>,
}

impl Halls {
    /// The three boss halls a week before their siege, Devastated Castle
    /// owned by [`OWNER_CLAN`] and guarded by Gustav.
    fn new() -> Self {
        let (mut world, db, _link) = quest_test_world();
        world.data.npc_data = dist::npcs_owned();
        world.data.zone_data = crate::data::zone_data::ZoneData::load_from(crate::data::DIST_GAME);
        world.clan_halls = crate::data::clan_hall_data::load_clan_halls(crate::data::DIST_GAME);
        world
            .clans
            .insert(ATTACKER_CLAN, clan(ATTACKER_CLAN, ATTACKER_LEADER, 5));
        world
            .clans
            .insert(OWNER_CLAN, clan(OWNER_CLAN, OWNER_LEADER, 5));
        let week = commons::util::now_millis() + 7 * 86_400_000;
        let halls = vec![
            hall_row(FORTRESS_OF_RESISTANCE, 0, week),
            hall_row(DEVASTATED_CASTLE, OWNER_CLAN, week),
            hall_row(FORTRESS_OF_THE_DEAD, 0, week),
        ];
        let guards = vec![
            guard_row(DEVASTATED_CASTLE, GUSTAV, (178298, -17624, -2194), 7200),
            guard_row(FORTRESS_OF_THE_DEAD, LIDIA, (58105, -26105, -1800), 7200),
            guard_row(
                FORTRESS_OF_RESISTANCE,
                DEFENDING_NURKA,
                (44525, 108867, -2020),
                10_800,
            ),
        ];
        hall_siege::apply_loaded(&mut world, halls, Vec::new(), guards);
        let mut halls = Halls {
            world,
            db,
            rxs: HashMap::new(),
        };
        halls.spawn(ATTACKER_LEADER, ATTACKER_CLAN, ELSEWHERE);
        halls.spawn(OWNER_LEADER, OWNER_CLAN, ELSEWHERE);
        drain_db(&mut halls.db);
        halls
    }

    fn spawn(&mut self, oid: i32, clan_id: i32, (x, y, z): (i32, i32, i32)) {
        let rx = ingame_player(&mut self.world, oid as u32, oid, x, y, z);
        if let Some(p) = self.world.objects.get_component_mut::<Player>(&oid) {
            p.clan_id = clan_id;
            p.clan_leader = clan_id != 0;
            p.clan_privs = crate::model::clan::ALL_CLAN_PRIVILEGES;
        }
        self.rxs.insert(oid, rx);
    }

    fn out(&mut self, oid: i32) -> Vec<Vec<u8>> {
        drain(self.rxs.get_mut(&oid).unwrap())
    }

    fn siege(&self, hall_id: i32) -> &crate::model::hall_siege::HallSiege {
        &self.world.hall_sieges[&hall_id]
    }

    fn join(&mut self, oid: i32, hall_id: i32, joining: bool) {
        let mut w = PacketWriter::new();
        w.write_i32(hall_id);
        w.write_i32(1);
        w.write_i32(joining as i32);
        crate::game_loop::siege::handle_request_join_siege(
            &mut self.world,
            oid as u32,
            &w.into_bytes(),
        );
    }

    fn move_to(&mut self, oid: i32, (x, y, z): (i32, i32, i32)) {
        if let Some(p) = self.world.objects.get_component_mut::<Position>(&oid) {
            p.x = x;
            p.y = y;
            p.z = z;
        }
        crate::game_loop::space::zones::revalidate_zone(&mut self.world, oid, true);
    }

    /// The pending step of a hall's siege timer.
    fn pending_step(&self, hall_id: i32) -> Option<HallSiegeStep> {
        let generation = self.siege(hall_id).timer_generation;
        self.world
            .scheduler
            .pending_tasks_for_test()
            .into_iter()
            .find_map(|task| match task {
                ScheduledTask::HallSiege {
                    hall_id: id,
                    step,
                    generation: g,
                } if id == hall_id && g == generation => Some(step),
                _ => None,
            })
    }
}

/// The timer for the owner's preparation runs at the siege date minus the registration
/// time. A hall without a date gets one. Rainbow Springs does not use
/// `clanhall_siege_attackers`.
#[test]
fn boot_loads_owners_and_schedules_the_ported_halls() {
    let (mut world, mut db, _link) = quest_test_world();
    world.clan_halls = crate::data::clan_hall_data::load_clan_halls(crate::data::DIST_GAME);
    let now = commons::util::now_millis();
    let halls = vec![
        hall_row(DEVASTATED_CASTLE, OWNER_CLAN, now + 1000),
        hall_row(FORTRESS_OF_THE_DEAD, OWNER_CLAN, 0),
        hall_row(RAINBOW_SPRINGS, 0, now + 7 * 86_400_000),
    ];
    let attackers = vec![models::entity::clanhall_siege_attackers::Model {
        clanhall_id: RAINBOW_SPRINGS,
        attacker_id: ATTACKER_CLAN,
    }];
    hall_siege::apply_loaded(&mut world, halls, attackers, Vec::new());

    assert_eq!(world.clan_halls[&DEVASTATED_CASTLE].owner_id, OWNER_CLAN);
    assert_eq!(
        world.hall_sieges[&DEVASTATED_CASTLE].next_siege_ms,
        now + 1000,
        "a siege about to start keeps its date"
    );
    assert!(
        world.hall_sieges[&FORTRESS_OF_THE_DEAD].next_siege_ms > now + 13 * 86_400_000,
        "the configured 14 days"
    );
    assert!(drain_db(&mut db).iter().any(|c| matches!(
        c,
        db::DbCommand::SaveSiegableHall {
            id: FORTRESS_OF_THE_DEAD,
            owner_id: OWNER_CLAN,
            ..
        }
    )));
    let pending = world.scheduler.pending_tasks_for_test();
    assert!(pending.iter().any(|t| matches!(
        t,
        ScheduledTask::HallSiege {
            hall_id: DEVASTATED_CASTLE,
            step: HallSiegeStep::PrepareOwner,
            ..
        }
    )));
    assert!(pending.iter().any(|t| matches!(
        t,
        ScheduledTask::HallSiege {
            hall_id: RAINBOW_SPRINGS,
            step: HallSiegeStep::PrepareOwner,
            ..
        }
    )));
    let rainbow = &world.hall_sieges[&RAINBOW_SPRINGS];
    assert!(rainbow.has_engine);
    assert!(rainbow.attackers.is_empty());
}

/// The owner, a clan below level 4 and a clan that attacks another hall are refused.
#[test]
fn clans_register_through_request_join_siege() {
    let mut halls = Halls::new();
    halls.join(ATTACKER_LEADER, DEVASTATED_CASTLE, true);
    assert!(halls.siege(DEVASTATED_CASTLE).is_attacker(ATTACKER_CLAN));
    assert!(drain_db(&mut halls.db).iter().any(|c| matches!(
        c,
        db::DbCommand::SaveHallSiegeAttackers { hall_id: DEVASTATED_CASTLE, clan_ids } if clan_ids == &vec![ATTACKER_CLAN]
    )));
    assert!(
        halls.out(ATTACKER_LEADER).iter().any(|p| p[0] == 0xc9),
        "the hall's SiegeInfo window"
    );

    halls.join(ATTACKER_LEADER, FORTRESS_OF_THE_DEAD, true);
    assert!(has_sm(
        &halls.out(ATTACKER_LEADER),
        sm_ids::YOUR_APPLICATION_HAS_BEEN_DENIED_BECAUSE_YOU_HAVE_ALREADY_SUBMITTED_A_REQUEST_FOR_ANOTHER_SIEGE_BATTLE
    ));

    halls.join(OWNER_LEADER, DEVASTATED_CASTLE, true);
    assert!(has_sm(
        &halls.out(OWNER_LEADER),
        sm_ids::THE_CLAN_THAT_OWNS_THE_CASTLE_IS_AUTOMATICALLY_REGISTERED_ON_THE_DEFENDING_SIDE
    ));
    halls.join(OWNER_LEADER, FORTRESS_OF_THE_DEAD, true);
    assert!(has_sm(
        &halls.out(OWNER_LEADER),
        sm_ids::A_CLAN_THAT_OWNS_A_CASTLE_CANNOT_PARTICIPATE_IN_ANOTHER_SIEGE
    ));

    halls.world.clans.get_mut(&ATTACKER_CLAN).unwrap().level = 3;
    halls.join(ATTACKER_LEADER, DEVASTATED_CASTLE, false);
    assert!(!halls.siege(DEVASTATED_CASTLE).is_attacker(ATTACKER_CLAN));
    halls.join(ATTACKER_LEADER, DEVASTATED_CASTLE, true);
    assert!(!halls.siege(DEVASTATED_CASTLE).is_attacker(ATTACKER_CLAN));
}

/// A clan cannot be in a castle siege and in a hall siege at the same time.
#[test]
fn a_castle_siege_at_the_same_time_blocks_registration() {
    let mut halls = Halls::new();
    let siege_date = halls.siege(DEVASTATED_CASTLE).next_siege_ms;
    let castle_at_the_same_time = |id, name| crate::model::castle::Castle {
        siege_date,
        ..castle_row(id, name)
    };
    halls.world.castles = vec![castle_at_the_same_time(1, "Gludio")];
    let mut siege = Siege::new(1);
    siege.add_clan(ATTACKER_CLAN, crate::model::siege::SiegeClanType::Attacker);
    halls.world.sieges.insert(1, siege);
    halls.join(ATTACKER_LEADER, DEVASTATED_CASTLE, true);
    assert!(!halls.siege(DEVASTATED_CASTLE).is_attacker(ATTACKER_CLAN));

    // The other way round: an attacker of the hall cannot join the castle siege.
    halls.world.sieges.insert(1, Siege::new(1));
    halls.world.castles.push(castle_at_the_same_time(2, "Dion"));
    halls.world.sieges.insert(2, Siege::new(2));
    halls.join(ATTACKER_LEADER, DEVASTATED_CASTLE, true);
    assert!(halls.siege(DEVASTATED_CASTLE).is_attacker(ATTACKER_CLAN));
    halls.out(ATTACKER_LEADER);
    halls.join(ATTACKER_LEADER, 1, true);
    assert!(halls.world.sieges[&1].clans.is_empty());
    assert!(has_sm(
        &halls.out(ATTACKER_LEADER),
        sm_ids::YOUR_APPLICATION_HAS_BEEN_DENIED_BECAUSE_YOU_HAVE_ALREADY_SUBMITTED_A_REQUEST_FOR_ANOTHER_SIEGE_BATTLE
    ));
}

/// `PrepareOwner` closes registration and empties the hall. As in C4, the owner
/// only loses the hall when the siege starts two hours later.
#[test]
fn a_boss_hall_owner_loses_the_hall_when_the_siege_starts() {
    let mut halls = Halls::new();
    halls.join(ATTACKER_LEADER, DEVASTATED_CASTLE, true);
    halls.spawn(BYSTANDER, 0, IN_DEVASTATED_CASTLE);
    let (step, _) = run_next_hall_step(&mut halls.world, DEVASTATED_CASTLE);
    assert_eq!(step, HallSiegeStep::PrepareOwner);

    assert!(!halls.siege(DEVASTATED_CASTLE).is_attacker(OWNER_CLAN));
    assert_eq!(
        halls.world.clan_halls[&DEVASTATED_CASTLE].owner_id,
        OWNER_CLAN
    );
    assert_eq!(
        halls.siege(DEVASTATED_CASTLE).status,
        HallSiegeStatus::WaitingBattle
    );
    assert_eq!(
        halls.pending_step(DEVASTATED_CASTLE),
        Some(HallSiegeStep::Start)
    );
    let pos = *halls
        .world
        .objects
        .get_component::<Position>(&BYSTANDER)
        .unwrap();
    assert_ne!(
        halls
            .world
            .data
            .zone_data
            .siegable_hall_zone(DEVASTATED_CASTLE)
            .map(|z| z.contains(pos.x, pos.y, pos.z)),
        Some(true),
        "banished"
    );

    halls.join(ATTACKER_LEADER, DEVASTATED_CASTLE, true);
    assert!(has_sm(
        &halls.out(ATTACKER_LEADER),
        sm_ids::THE_DEADLINE_TO_REGISTER_FOR_THE_SIEGE_OF_S1_HAS_PASSED
    ));

    let (step, waited_ms) = run_next_hall_step(&mut halls.world, DEVASTATED_CASTLE);
    assert_eq!((step, waited_ms), (HallSiegeStep::Start, 7_200_000));
    assert!(halls.siege(DEVASTATED_CASTLE).is_in_siege());
    assert!(halls.siege(DEVASTATED_CASTLE).is_attacker(OWNER_CLAN));
    assert_eq!(halls.world.clan_halls[&DEVASTATED_CASTLE].owner_id, 0);
}

/// Without attackers the siege is cancelled and, as in C4, the owner keeps the
/// hall. Registration opens again and the next siege is held without a restart.
#[test]
fn a_siege_without_attackers_leaves_the_owner_and_plans_the_next_one() {
    let mut halls = Halls::new();
    // Devastated Castle has no night check, so the game clock plays no part.
    run_next_hall_step(&mut halls.world, DEVASTATED_CASTLE);
    let (step, _) = run_next_hall_step(&mut halls.world, DEVASTATED_CASTLE);
    assert_eq!(step, HallSiegeStep::Start);

    assert_eq!(
        halls.siege(DEVASTATED_CASTLE).status,
        HallSiegeStatus::Registering
    );
    assert!(halls.siege(DEVASTATED_CASTLE).spawned_guards.is_empty());
    assert_eq!(
        halls.world.clan_halls[&DEVASTATED_CASTLE].owner_id,
        OWNER_CLAN
    );
    assert!(has_sm(
        &halls.out(ATTACKER_LEADER),
        sm_ids::THE_SIEGE_OF_S1_HAS_BEEN_CANCELED_DUE_TO_LACK_OF_INTEREST
    ));

    halls.join(ATTACKER_LEADER, DEVASTATED_CASTLE, true);
    assert!(halls.siege(DEVASTATED_CASTLE).is_attacker(ATTACKER_CLAN));
    let (step, waited_ms) = run_next_hall_step(&mut halls.world, DEVASTATED_CASTLE);
    assert_eq!(step, HallSiegeStep::PrepareOwner);
    let days_waited = waited_ms / 86_400_000;
    assert!((13..=14).contains(&days_waited), "{days_waited} days");
    run_next_hall_step(&mut halls.world, DEVASTATED_CASTLE);
    assert!(halls.siege(DEVASTATED_CASTLE).is_in_siege());
}

/// Fortress of the Dead only starts at night: by day the start waits for
/// in-game midnight.
#[test]
fn fortress_of_the_dead_waits_for_the_night() {
    use crate::game_loop::hall_siege::halls::start_delay_ms;
    assert_eq!(start_delay_ms(FORTRESS_OF_THE_DEAD, 3 * 60), None);
    assert_eq!(start_delay_ms(FORTRESS_OF_THE_DEAD, 6 * 60 + 59), None);
    assert_eq!(
        start_delay_ms(FORTRESS_OF_THE_DEAD, 20 * 60),
        Some(4 * 600_000)
    );
    assert_eq!(start_delay_ms(DEVASTATED_CASTLE, 20 * 60), None);
}

/// The battle: guards spawn, attackers get the attacker's siege state, the
/// battlefield turns into a combat zone and the hall's doors only open to
/// attackers.
#[test]
fn the_siege_spawns_guards_and_turns_the_battlefield_into_a_combat_zone() {
    let mut halls = Halls::new();
    halls.join(ATTACKER_LEADER, DEVASTATED_CASTLE, true);
    hall_siege::prepare_owner(&mut halls.world, DEVASTATED_CASTLE);
    hall_siege::start_siege(&mut halls.world, DEVASTATED_CASTLE);

    let siege = halls.siege(DEVASTATED_CASTLE);
    assert_eq!(siege.status, HallSiegeStatus::Running);
    assert_eq!(siege.spawned_guards.len(), 1, "Gustav");
    assert_eq!(
        halls.pending_step(DEVASTATED_CASTLE),
        Some(HallSiegeStep::End)
    );
    let state = |halls: &Halls, oid| {
        halls
            .world
            .objects
            .get_component::<Player>(&oid)
            .unwrap()
            .siege_state
    };
    assert_eq!(state(&halls, ATTACKER_LEADER), 1);
    assert_eq!(
        state(&halls, OWNER_LEADER),
        1,
        "the former owner attacks too"
    );

    halls.move_to(ATTACKER_LEADER, DEVASTATED_CASTLE_HQ);
    halls.spawn(BYSTANDER, 0, ELSEWHERE);
    halls.move_to(BYSTANDER, DEVASTATED_CASTLE_HQ);
    assert_eq!(
        crate::game_loop::combat::pvp::active_siege_field(&halls.world, ATTACKER_LEADER),
        Some(DEVASTATED_CASTLE)
    );
    assert!(crate::game_loop::space::zones::has_zone_flag(
        &halls.world,
        ATTACKER_LEADER,
        crate::data::zone_data::ZoneKind::Siege
    ));
    assert!(crate::game_loop::combat::target::is_auto_attackable(
        &halls.world,
        ATTACKER_LEADER,
        BYSTANDER
    ));

    if let Some(&door) = hall_siege::hall_door_oids(&halls.world, DEVASTATED_CASTLE).first() {
        assert!(crate::game_loop::siege::attackable_door(
            &halls.world,
            ATTACKER_LEADER,
            door
        ));
        assert!(!crate::game_loop::siege::attackable_door(
            &halls.world,
            BYSTANDER,
            door
        ));
    }
}

/// The guards of the halls won on a boss attack everybody they see, as in aCis.
#[test]
fn hall_guards_are_aggressive_monsters() {
    let npcs = crate::data::npc_data::NpcData::load_from(crate::data::DIST_GAME);
    let partisans = [35370, 35371, 35373, 35374];
    for npc_id in partisans
        .into_iter()
        .chain(35411..=35416)
        .chain(35632..=35637)
    {
        let template = npcs.get(npc_id).unwrap();
        assert_eq!(template.type_name, "Monster", "{npc_id}");
        assert!(template.is_aggressive, "{npc_id}");
    }
}

/// Devastated Castle: the attackers' damage to Gustav is counted, and killing
/// him gives the hall to the clan that dealt the most. The siege ends at once.
#[test]
fn killing_gustav_gives_devastated_castle_to_the_top_damage_dealer() {
    let mut halls = Halls::new();
    halls.join(ATTACKER_LEADER, DEVASTATED_CASTLE, true);
    hall_siege::prepare_owner(&mut halls.world, DEVASTATED_CASTLE);
    hall_siege::start_siege(&mut halls.world, DEVASTATED_CASTLE);
    let (gustav, _) = halls.siege(DEVASTATED_CASTLE).spawned_guards[0];
    for (oid, damage) in [
        (ATTACKER_LEADER, 500.0),
        (OWNER_LEADER, 200.0),
        (ATTACKER_LEADER, 100.0),
    ] {
        crate::game_loop::quests::notify_attack_with_damage(
            &mut halls.world,
            oid,
            gustav,
            GUSTAV,
            None,
            false,
            damage,
        );
    }
    assert_eq!(
        halls.siege(DEVASTATED_CASTLE).boss_damage[&ATTACKER_CLAN],
        600
    );
    halls.out(ATTACKER_LEADER);

    crate::game_loop::quests::notify_kill(&mut halls.world, ATTACKER_LEADER, gustav, GUSTAV, false);

    assert_eq!(
        halls.world.clan_halls[&DEVASTATED_CASTLE].owner_id,
        ATTACKER_CLAN
    );
    let siege = halls.siege(DEVASTATED_CASTLE);
    assert_eq!(siege.status, HallSiegeStatus::Registering);
    assert!(siege.attackers.is_empty());
    assert!(siege.spawned_guards.is_empty());
    assert_eq!(
        halls.pending_step(DEVASTATED_CASTLE),
        Some(HallSiegeStep::PrepareOwner)
    );
    let out = halls.out(ATTACKER_LEADER);
    assert!(has_sm(
        &out,
        sm_ids::CLAN_S1_IS_VICTORIOUS_OVER_S2_S_CASTLE_SIEGE
    ));
    assert_eq!(
        halls
            .world
            .objects
            .get_component::<Player>(&ATTACKER_LEADER)
            .unwrap()
            .siege_state,
        0
    );
}

/// When time runs out the siege is a draw and the hall stays free.
#[test]
fn a_siege_that_runs_out_is_a_draw() {
    let mut halls = Halls::new();
    halls.join(ATTACKER_LEADER, DEVASTATED_CASTLE, true);
    hall_siege::prepare_owner(&mut halls.world, DEVASTATED_CASTLE);
    hall_siege::start_siege(&mut halls.world, DEVASTATED_CASTLE);
    halls.out(ATTACKER_LEADER);
    hall_siege::end_siege(&mut halls.world, DEVASTATED_CASTLE);
    assert_eq!(halls.world.clan_halls[&DEVASTATED_CASTLE].owner_id, 0);
    assert!(has_sm(
        &halls.out(ATTACKER_LEADER),
        sm_ids::THE_SIEGE_OF_S1_HAS_ENDED_IN_A_DRAW
    ));
}

/// The one Nurka in the world.
fn nurka(world: &mut World, npc_id: i32) -> i32 {
    let found = npcs_of(world, npc_id);
    assert_eq!(found.len(), 1, "{npc_id}");
    found[0]
}

fn hurt(world: &mut World, player: i32, (npc, npc_id): (i32, i32), damage: f64) {
    crate::game_loop::quests::notify_attack_with_damage(
        world, player, npc, npc_id, None, false, damage,
    );
}

fn kill(world: &mut World, player: i32, (npc, npc_id): (i32, i32)) {
    crate::game_loop::quests::notify_kill(world, player, npc, npc_id, false);
}

fn reputation(halls: &Halls, clan_id: i32) -> i32 {
    halls.world.clans[&clan_id].reputation_score
}

/// The whole life of the hall: Nurka defends the free hall with his guards, then
/// attacks its owner, who loses the hall if nobody kills him.
#[test]
fn nurka_defends_the_free_fortress_and_attacks_its_owner() {
    let mut halls = Halls::new();
    hall_siege::start_siege(&mut halls.world, FORTRESS_OF_RESISTANCE);
    let boss = (nurka(&mut halls.world, DEFENDING_NURKA), DEFENDING_NURKA);
    assert_eq!(npc_count(&mut halls.world, 35372), 15, "the patrol");
    assert_eq!(npc_count(&mut halls.world, ATTACKING_NURKA), 0);

    hurt(&mut halls.world, ATTACKER_LEADER, boss, 300.0);
    hurt(&mut halls.world, OWNER_LEADER, boss, 200.0);
    kill(&mut halls.world, OWNER_LEADER, boss);
    let owner = |halls: &Halls| halls.world.clan_halls[&FORTRESS_OF_RESISTANCE].owner_id;
    assert_eq!(
        owner(&halls),
        ATTACKER_CLAN,
        "most damage, not the last blow"
    );
    assert_eq!(reputation(&halls, ATTACKER_CLAN), 300);
    for npc_id in [DEFENDING_NURKA, 35372] {
        assert_eq!(npc_count(&mut halls.world, npc_id), 0);
    }

    hall_siege::start_siege(&mut halls.world, FORTRESS_OF_RESISTANCE);
    assert_eq!(
        owner(&halls),
        ATTACKER_CLAN,
        "the owner keeps the hall in the battle"
    );
    nurka(&mut halls.world, ATTACKING_NURKA);
    assert_eq!(npc_count(&mut halls.world, DEFENDING_NURKA), 0);
    assert_eq!(npc_count(&mut halls.world, 35372), 0);

    hall_siege::end_siege(&mut halls.world, FORTRESS_OF_RESISTANCE);
    assert_eq!(owner(&halls), 0);
    assert_eq!(reputation(&halls, ATTACKER_CLAN), 0, "300 points lost");
    assert_eq!(npc_count(&mut halls.world, ATTACKING_NURKA), 0);
}

/// The attacking Nurka waits half an hour, marches to the fortress, and goes into the hall
/// one hour after the start. A court guard goes along and keeps its place beside him.
#[test]
fn the_attacking_nurka_marches_into_the_fortress() {
    const MINUTE_MS: i64 = 60_000;
    let mut halls = Halls::new();
    halls.world.data.npc_data = dist::npcs_owned();
    hall_siege::start_siege(&mut halls.world, FORTRESS_OF_RESISTANCE);
    let boss = (nurka(&mut halls.world, DEFENDING_NURKA), DEFENDING_NURKA);
    hurt(&mut halls.world, ATTACKER_LEADER, boss, 300.0);
    kill(&mut halls.world, ATTACKER_LEADER, boss);
    hall_siege::start_siege(&mut halls.world, FORTRESS_OF_RESISTANCE);
    let boss = nurka(&mut halls.world, ATTACKING_NURKA);
    let pack = crate::game_loop::npc::minions::live_pack(&halls.world, boss);
    let first_of = |npc_id: i32| {
        let is_wanted =
            |oid: &&i32| crate::game_loop::npc::npc_id_of(&halls.world, **oid) == Some(npc_id);
        *pack.iter().find(is_wanted).expect("a follower")
    };
    let (guard, archer) = (first_of(35377), first_of(35381));
    let generation = halls.world.hall_sieges[&FORTRESS_OF_RESISTANCE].timer_generation;

    let mut march_at = |minutes: i64, generation: u64| {
        for oid in [boss, guard, archer] {
            halls.world.objects.remove_component::<Movement>(&oid);
        }
        halls
            .world
            .hall_sieges
            .get_mut(&FORTRESS_OF_RESISTANCE)
            .unwrap()
            .next_siege_ms = commons::util::now_millis() - minutes * MINUTE_MS;
        hall_siege::nurka_march::check(&mut halls.world, generation);
        [boss, guard, archer].map(|oid| {
            let walk = halls.world.objects.get_component::<Movement>(&oid)?;
            Some((walk.0.dest_x, walk.0.dest_y))
        })
    };
    assert_eq!(march_at(31, generation + 1), [None; 3], "an old battle");
    assert_eq!(march_at(1, generation)[0], None, "he waits");
    assert_eq!(
        march_at(31, generation),
        [Some((45802, 109981)), Some((45842, 109981)), None]
    );
    assert_eq!(
        march_at(61, generation),
        [Some((44525, 108867)), Some((44565, 108867)), None]
    );
}

/// Another hall's siege ends without touching Nurka. When his own siege ends, he leaves
/// together with his followers.
#[test]
fn nurka_leaves_only_with_his_own_siege_and_takes_his_followers_along() {
    const COURT_GUARD: i32 = 35377;
    let mut halls = Halls::new();
    halls.world.data.npc_data = dist::npcs_owned();
    hall_siege::start_siege(&mut halls.world, FORTRESS_OF_RESISTANCE);
    let boss = (nurka(&mut halls.world, DEFENDING_NURKA), DEFENDING_NURKA);
    hurt(&mut halls.world, ATTACKER_LEADER, boss, 300.0);
    kill(&mut halls.world, ATTACKER_LEADER, boss);
    hall_siege::start_siege(&mut halls.world, FORTRESS_OF_RESISTANCE);
    assert_eq!(npc_count(&mut halls.world, COURT_GUARD), 8);

    hall_siege::end_siege(&mut halls.world, DEVASTATED_CASTLE);
    nurka(&mut halls.world, ATTACKING_NURKA);

    hall_siege::end_siege(&mut halls.world, FORTRESS_OF_RESISTANCE);
    assert_eq!(npc_count(&mut halls.world, ATTACKING_NURKA), 0);
    assert_eq!(npc_count(&mut halls.world, COURT_GUARD), 0);
}

#[test]
fn the_damage_of_an_old_battle_does_not_count() {
    let mut halls = Halls::new();
    for _ in 0..2 {
        hall_siege::start_siege(&mut halls.world, FORTRESS_OF_RESISTANCE);
        let boss = (nurka(&mut halls.world, DEFENDING_NURKA), DEFENDING_NURKA);
        hurt(&mut halls.world, ATTACKER_LEADER, boss, 300.0);
        hall_siege::end_siege(&mut halls.world, FORTRESS_OF_RESISTANCE);
    }
    hall_siege::start_siege(&mut halls.world, FORTRESS_OF_RESISTANCE);
    let boss = (nurka(&mut halls.world, DEFENDING_NURKA), DEFENDING_NURKA);
    hurt(&mut halls.world, OWNER_LEADER, boss, 100.0);
    halls
        .world
        .clan_halls
        .get_mut(&DEVASTATED_CASTLE)
        .unwrap()
        .owner_id = 0;
    kill(&mut halls.world, OWNER_LEADER, boss);
    assert_eq!(
        halls.world.clan_halls[&FORTRESS_OF_RESISTANCE].owner_id,
        OWNER_CLAN
    );
}

#[test]
fn a_clan_that_is_too_small_or_has_a_hall_cannot_win_one() {
    let mut halls = Halls::new();
    halls.world.clans.get_mut(&ATTACKER_CLAN).unwrap().level = 3;
    hall_siege::start_siege(&mut halls.world, FORTRESS_OF_RESISTANCE);
    let boss = (nurka(&mut halls.world, DEFENDING_NURKA), DEFENDING_NURKA);
    hurt(&mut halls.world, ATTACKER_LEADER, boss, 300.0);
    // This clan already owns Devastated Castle.
    hurt(&mut halls.world, OWNER_LEADER, boss, 200.0);
    kill(&mut halls.world, OWNER_LEADER, boss);
    assert_eq!(halls.world.clan_halls[&FORTRESS_OF_RESISTANCE].owner_id, 0);
}

/// Fortress of the Dead: Lidia's death decides it.
#[test]
fn killing_lidia_gives_fortress_of_the_dead_away() {
    let mut halls = Halls::new();
    halls.join(ATTACKER_LEADER, FORTRESS_OF_THE_DEAD, true);
    // The battle as it stands once night has come, without the night check.
    let fod = halls
        .world
        .hall_sieges
        .get_mut(&FORTRESS_OF_THE_DEAD)
        .unwrap();
    fod.status = HallSiegeStatus::Running;
    fod.zone_active = true;
    let (x, y, z) = (58105, -26105, -1800);
    let lidia = crate::game_loop::npc::spawn_npc_at(&mut halls.world, LIDIA, x, y, z, 0).unwrap();
    crate::game_loop::quests::notify_attack_with_damage(
        &mut halls.world,
        ATTACKER_LEADER,
        lidia,
        LIDIA,
        None,
        false,
        50.0,
    );
    crate::game_loop::quests::notify_kill(&mut halls.world, ATTACKER_LEADER, lidia, LIDIA, false);
    assert_eq!(
        halls.world.clan_halls[&FORTRESS_OF_THE_DEAD].owner_id,
        ATTACKER_CLAN
    );
}

/// An attacker's leader plants a headquarters in the hall's patch; it is gone
/// when the siege ends.
#[test]
fn attackers_plant_headquarters_at_a_hall() {
    let mut halls = Halls::new();
    halls.join(ATTACKER_LEADER, DEVASTATED_CASTLE, true);
    hall_siege::start_siege(&mut halls.world, DEVASTATED_CASTLE);
    halls.move_to(ATTACKER_LEADER, DEVASTATED_CASTLE_HQ);
    assert!(crate::game_loop::siege::place_siege_flag(
        &mut halls.world,
        ATTACKER_LEADER,
        false
    ));
    assert!(
        !crate::game_loop::siege::place_siege_flag(&mut halls.world, ATTACKER_LEADER, false),
        "one flag"
    );
    let flag = halls.siege(DEVASTATED_CASTLE).flags[&ATTACKER_CLAN][0];
    assert!(crate::game_loop::siege::attackable_siege_flag(
        &halls.world,
        flag
    ));
    hall_siege::end_siege(&mut halls.world, DEVASTATED_CASTLE);
    assert!(
        halls
            .world
            .objects
            .get_component::<Position>(&flag)
            .is_none()
    );
}

#[test]
fn a_hall_attacker_restarts_at_the_headquarters_of_the_clan() {
    let mut halls = Halls::new();
    halls.join(ATTACKER_LEADER, DEVASTATED_CASTLE, true);
    hall_siege::start_siege(&mut halls.world, DEVASTATED_CASTLE);
    halls.move_to(ATTACKER_LEADER, DEVASTATED_CASTLE_HQ);
    assert!(crate::game_loop::siege::place_siege_flag(
        &mut halls.world,
        ATTACKER_LEADER,
        false
    ));
    let flag = halls.siege(DEVASTATED_CASTLE).flags[&ATTACKER_CLAN][0];
    let flag_pos = *halls
        .world
        .objects
        .get_component::<Position>(&flag)
        .unwrap();
    halls.move_to(ATTACKER_LEADER, IN_DEVASTATED_CASTLE);
    halls
        .world
        .objects
        .get_component_mut::<crate::model::components::stats::Vitals>(&ATTACKER_LEADER)
        .unwrap()
        .dead = true;
    let mut w = PacketWriter::new();
    w.write_i32(3);
    crate::game_loop::combat::death::restart::handle_request_restart_point(
        &mut halls.world,
        ATTACKER_LEADER as u32,
        &w.into_bytes(),
    );
    let pos = *halls
        .world
        .objects
        .get_component::<Position>(&ATTACKER_LEADER)
        .unwrap();
    assert_eq!((pos.x, pos.y), (flag_pos.x, flag_pos.y));
}

/// The death window offers the headquarters, but without a flag the choice does nothing.
#[test]
fn a_hall_attacker_without_a_flag_cannot_restart_at_headquarters() {
    let mut halls = Halls::new();
    halls.join(ATTACKER_LEADER, DEVASTATED_CASTLE, true);
    hall_siege::start_siege(&mut halls.world, DEVASTATED_CASTLE);
    halls.move_to(ATTACKER_LEADER, DEVASTATED_CASTLE_HQ);
    assert!(
        crate::game_loop::combat::death::restart::die_options(&halls.world, ATTACKER_LEADER)
            .to_outpost
    );
    halls
        .world
        .objects
        .get_component_mut::<crate::model::components::stats::Vitals>(&ATTACKER_LEADER)
        .unwrap()
        .dead = true;
    let mut w = PacketWriter::new();
    w.write_i32(3);
    crate::game_loop::combat::death::restart::handle_request_restart_point(
        &mut halls.world,
        ATTACKER_LEADER as u32,
        &w.into_bytes(),
    );
    let pos = *halls
        .world
        .objects
        .get_component::<Position>(&ATTACKER_LEADER)
        .unwrap();
    assert_eq!(
        (pos.x, pos.y),
        (DEVASTATED_CASTLE_HQ.0, DEVASTATED_CASTLE_HQ.1)
    );
}

/// Outside the battle the battlefield is no combat zone: no siege flag.
#[test]
fn the_battlefield_is_no_siege_zone_between_sieges() {
    let mut halls = Halls::new();
    halls.move_to(ATTACKER_LEADER, DEVASTATED_CASTLE_HQ);
    assert!(!crate::game_loop::space::zones::has_zone_flag(
        &halls.world,
        ATTACKER_LEADER,
        crate::data::zone_data::ZoneKind::Siege
    ));
}

/// A member of an attacker clan who logs in during the battle takes the
/// attacker's state for that hall.
#[test]
fn logging_in_during_the_battle_sets_the_siege_side() {
    let mut halls = Halls::new();
    halls.join(ATTACKER_LEADER, DEVASTATED_CASTLE, true);
    hall_siege::start_siege(&mut halls.world, DEVASTATED_CASTLE);
    let member = 101;
    halls.spawn(member, ATTACKER_CLAN, ELSEWHERE);
    hall_siege::on_enter_world(&mut halls.world, member);
    let p = halls
        .world
        .objects
        .get_component::<Player>(&member)
        .unwrap();
    assert_eq!((p.siege_state, p.siege_side), (1, DEVASTATED_CASTLE));
}

/// A disbanded clan leaves the attacker lists; a disbanded owner frees its
/// hall.
#[test]
fn a_disbanded_clan_leaves_the_sieges_and_frees_its_hall() {
    let mut halls = Halls::new();
    halls.join(ATTACKER_LEADER, DEVASTATED_CASTLE, true);
    hall_siege::on_clan_destroyed(&mut halls.world, ATTACKER_CLAN);
    assert!(
        !halls
            .siege(DEVASTATED_CASTLE)
            .attackers
            .contains(&ATTACKER_CLAN)
    );
    hall_siege::on_clan_destroyed(&mut halls.world, OWNER_CLAN);
    assert_eq!(halls.world.clan_halls[&DEVASTATED_CASTLE].owner_id, 0);
}

/// Fortress of Resistance's messenger tells when Nurka comes next.
#[test]
fn the_messenger_tells_the_next_siege_date() {
    let mut halls = Halls::new();
    if let Some(siege) = halls.world.hall_sieges.get_mut(&FORTRESS_OF_RESISTANCE) {
        // 2027-01-02 21:00:00 UTC.
        siege.next_siege_ms = 1_798_923_600_000;
    }
    let messenger = 9200;
    let (x, y, z) = ELSEWHERE;
    add_test_npc(&mut halls.world, messenger, 35382, "Folk", 70, x + 50, y, z);
    halls.out(ATTACKER_LEADER);
    assert!(crate::game_loop::quests::notify_first_talk(
        &mut halls.world,
        ATTACKER_LEADER as u32,
        ATTACKER_LEADER,
        messenger,
        35382
    ));
    let page = halls
        .out(ATTACKER_LEADER)
        .into_iter()
        .find(|p| p[0] == 0x0f)
        .map(|p| String::from_utf8_lossy(&p).replace('\0', ""))
        .expect("the messenger's page");
    assert!(page.contains("2027-01-02 21:00:00"), "{page}");
}

#[test]
fn a_siege_golem_attacks_a_clan_hall_flag() {
    use crate::game_loop::servitor;
    use crate::network::server_packets::sm_ids;
    const SIEGE_GOLEM: i32 = 14737;
    const HEADQUARTERS_ORDER_DISTANCE: i32 = 50;

    let mut halls = Halls::new();
    halls.join(ATTACKER_LEADER, DEVASTATED_CASTLE, true);
    hall_siege::start_siege(&mut halls.world, DEVASTATED_CASTLE);
    halls.move_to(ATTACKER_LEADER, DEVASTATED_CASTLE_HQ);
    assert!(crate::game_loop::siege::place_siege_flag(
        &mut halls.world,
        ATTACKER_LEADER,
        false
    ));
    let flag = halls.siege(DEVASTATED_CASTLE).flags[&ATTACKER_CLAN][0];
    let (x, y, z) = DEVASTATED_CASTLE_HQ;
    halls.move_to(OWNER_LEADER, (x + HEADQUARTERS_ORDER_DISTANCE, y, z));
    let golem =
        servitor::summon_servitor(&mut halls.world, OWNER_LEADER, SIEGE_GOLEM, 13, 1200, 0, 0)
            .unwrap();
    halls.out(OWNER_LEADER);

    servitor::summon_do_attack(&mut halls.world, OWNER_LEADER as u32, golem, flag);
    assert!(!has_sm(&halls.out(OWNER_LEADER), sm_ids::INVALID_TARGET));

    servitor::summon_do_attack(
        &mut halls.world,
        OWNER_LEADER as u32,
        golem,
        ATTACKER_LEADER,
    );
    assert!(
        has_sm(&halls.out(OWNER_LEADER), sm_ids::INVALID_TARGET),
        "anything else is still refused"
    );
}

/// The official C4 server moves whoever logs in on the battlefield of a hall:
/// attackers to their headquarters, others to a village.
#[test]
fn logging_in_on_a_hall_battlefield_moves_the_player() {
    let mut halls = Halls::new();
    halls.world.data.hall_restart_points =
        crate::data::castle_zone_data::load_hall_restart_points(crate::data::DIST_GAME);
    let restart_points = halls.world.data.hall_restart_points[&DEVASTATED_CASTLE].clone();
    let has_point = |points: &[(i32, i32, i32)], (x, y): (i32, i32)| {
        points.iter().any(|&point| (point.0, point.1) == (x, y))
    };
    let (field_x, field_y, _) = IN_DEVASTATED_CASTLE;
    halls.join(ATTACKER_LEADER, DEVASTATED_CASTLE, true);

    let before = login_position(&mut halls.world, 0, 0, IN_DEVASTATED_CASTLE);
    assert_eq!(before, (field_x, field_y), "no siege yet");

    hall_siege::start_siege(&mut halls.world, DEVASTATED_CASTLE);
    let bystander = login_position(&mut halls.world, 0, 0, IN_DEVASTATED_CASTLE);
    assert!(has_point(&restart_points.other, bystander));
    let outlaw = login_position(&mut halls.world, 0, 100, IN_DEVASTATED_CASTLE);
    assert!(has_point(&restart_points.chaotic, outlaw));
    let without_camp = login_position(&mut halls.world, ATTACKER_CLAN, 0, IN_DEVASTATED_CASTLE);
    assert!(has_point(&restart_points.other, without_camp));

    let headquarters = NPC_OID + 40;
    let (x, y, z) = DEVASTATED_CASTLE_HQ;
    add_test_npc(&mut halls.world, headquarters, 35062, "Npc", 5, x, y, z);
    halls
        .world
        .hall_sieges
        .get_mut(&DEVASTATED_CASTLE)
        .unwrap()
        .flags
        .insert(ATTACKER_CLAN, vec![headquarters]);
    let camped = login_position(&mut halls.world, ATTACKER_CLAN, 0, IN_DEVASTATED_CASTLE);
    assert!((camped.0 - x).abs() <= 140 && (camped.1 - y).abs() <= 110);
    let bystander = login_position(&mut halls.world, 0, 0, IN_DEVASTATED_CASTLE);
    assert!(has_point(&restart_points.other, bystander));
}

/// Fortress of Resistance has no login rule on the official C4 server. In a flag
/// war, even the clans that fight are moved to a village.
#[test]
fn the_hall_login_rule_depends_on_the_kind_of_siege() {
    use crate::model::hall_siege::{BANDIT_STRONGHOLD, BEAST_FARM, HallSiege};
    let mut halls = Halls::new();
    halls.world.data.hall_restart_points =
        crate::data::castle_zone_data::load_hall_restart_points(crate::data::DIST_GAME);
    for hall_id in [BANDIT_STRONGHOLD, BEAST_FARM] {
        let mut siege = HallSiege::new(hall_id);
        siege.attackers.insert(ATTACKER_CLAN);
        siege.flags.insert(ATTACKER_CLAN, vec![ATTACKER_LEADER]);
        halls.world.hall_sieges.insert(hall_id, siege);
        let villages = &halls.world.data.hall_restart_points[&hall_id].other;
        let point = hall_siege::login_point(&halls.world, hall_id, ATTACKER_CLAN, false);
        assert!(villages.contains(&point.unwrap()), "hall {hall_id}");
    }
    let point = hall_siege::login_point(&halls.world, FORTRESS_OF_RESISTANCE, 0, false);
    assert_eq!(point, None);
}
