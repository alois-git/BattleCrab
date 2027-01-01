//! Clan wars: declaring, surrendering and what a war changes for a kill. A declaration goes
//! one way, and both clans have to declare before they fight each other freely.

use super::clans_tests::{install_clan, pad_clan};
use super::*;
use crate::game_loop::clans;
use crate::game_loop::clans::wars;
use crate::game_loop::combat::pvp;
use crate::model::clan::{ClanWarDeclaration, StoredClanWar};
use crate::model::components::combat::AttackState;
use server_packets::sm_ids;

const A_LEADER: i32 = 3001;
const B_LEADER: i32 = 3003;
const A_CLAN: i32 = 5000;
const B_CLAN: i32 = 5001;

fn name_body(name: &str) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_string(name);
    w.into_bytes()
}

fn sm_ids_of(pkts: &[Vec<u8>]) -> Vec<i16> {
    ids_after_opcode(pkts, server_packets::opcodes::SYSTEM_MESSAGE)
}

fn sm_texts(pkts: &[Vec<u8>]) -> Vec<String> {
    pkts.iter().filter_map(|p| sysmsg_text(p)).collect()
}

fn declare(declarer: i32, target: i32) -> ClanWarDeclaration {
    ClanWarDeclaration {
        declarer_id: declarer,
        target_id: target,
    }
}

/// Two leaders, each in their own clan; both clans level 3 with 15 members
/// when `able` is set.
fn two_clans(
    able: bool,
) -> (
    World,
    db::CmdRx,
    UnboundedReceiver<bytes::Bytes>,
    UnboundedReceiver<bytes::Bytes>,
) {
    let (mut world, mut db_rx, _link_rx) = quest_test_world();
    let a_rx = ingame_player(&mut world, 1, A_LEADER, 0, 0, 0);
    let b_rx = ingame_player(&mut world, 2, B_LEADER, 0, 0, 0);
    install_clan(&mut world, A_CLAN, &[A_LEADER]);
    install_clan(&mut world, B_CLAN, &[B_LEADER]);
    if able {
        for id in [A_CLAN, B_CLAN] {
            world.clans.get_mut(&id).unwrap().level = 3;
            pad_clan(&mut world, id, 15);
        }
    }
    drain_db(&mut db_rx);
    (world, db_rx, a_rx, b_rx)
}

/// The refusals, in the order in which they are checked.
#[test]
fn a_declaration_needs_able_clans_and_a_valid_target() {
    let (mut world, _db_rx, mut a_rx, _b_rx) = two_clans(false);
    let start = |world: &mut World| {
        clans::handle_request_start_pledge_war(world, 1, &name_body("Clan5001"))
    };
    let level_or_members = sm_ids::A_CLAN_WAR_CAN_BE_DECLARED_ONLY_IF_THE_CLAN_IS_LEVEL_THREE_OR_ABOVE_AND_THE_NUMBER_OF_CLAN_MEMBERS_IS_FIFTEEN_OR_GREATER;

    // Our clan below level 3 / 15 members; the refusal comes with ActionFailed.
    start(&mut world);
    let pkts = drain(&mut a_rx);
    assert!(sm_ids_of(&pkts).contains(&level_or_members));
    assert!(
        pkts.iter()
            .any(|p| p[0] == server_packets::opcodes::ACTION_FAIL)
    );

    world.clans.get_mut(&A_CLAN).unwrap().level = 3;
    pad_clan(&mut world, A_CLAN, 15);

    // No war privilege.
    world
        .objects
        .get_component_mut::<Player>(&A_LEADER)
        .unwrap()
        .clan_privs = 0;
    world.clans.get_mut(&A_CLAN).unwrap().leader_id = 1;
    start(&mut world);
    assert!(sm_ids_of(&drain(&mut a_rx)).contains(&sm_ids::YOU_ARE_NOT_AUTHORIZED_TO_DO_THAT));
    world.clans.get_mut(&A_CLAN).unwrap().leader_id = A_LEADER;

    // Unknown clan.
    clans::handle_request_start_pledge_war(&mut world, 1, &name_body("Ghosts"));
    assert!(
        sm_ids_of(&drain(&mut a_rx))
            .contains(&sm_ids::A_CLAN_WAR_CANNOT_BE_DECLARED_AGAINST_A_CLAN_THAT_DOES_NOT_EXIST)
    );

    // Our own clan.
    clans::handle_request_start_pledge_war(&mut world, 1, &name_body("Clan5000"));
    assert!(
        sm_ids_of(&drain(&mut a_rx))
            .contains(&sm_ids::FOOL_YOU_CANNOT_DECLARE_WAR_AGAINST_YOUR_OWN_CLAN)
    );

    // The target clan is too small. The message names it.
    start(&mut world);
    let pkts = drain(&mut a_rx);
    assert!(sm_ids_of(&pkts).contains(&sm_ids::THE_CLAN_S1_CANNOT_DECLARE_A_CLAN_WAR_BECAUSE_THEIR_CLAN_IS_LESS_THAN_LEVEL_THREE_AND_OR_THEY_DO_NOT_HAVE_ENOUGH_MEMBERS));
    assert!(sm_texts(&pkts).iter().any(|t| t == "Clan5001"));
    assert!(world.clan_wars.is_empty());

    // A small clan that declared first can be answered.
    world.clan_wars.push(declare(B_CLAN, A_CLAN));

    // One of the two clans is being dissolved.
    for clan_id in [A_CLAN, B_CLAN] {
        world
            .clans
            .get_mut(&clan_id)
            .unwrap()
            .dissolving_expiry_time = i64::MAX;
        start(&mut world);
        assert!(sm_ids_of(&drain(&mut a_rx)).contains(
            &sm_ids::A_CLAN_WAR_CAN_NOT_BE_DECLARED_AGAINST_A_CLAN_THAT_IS_BEING_DISSOLVED
        ));
        world
            .clans
            .get_mut(&clan_id)
            .unwrap()
            .dissolving_expiry_time = 0;
    }

    // Same alliance.
    world.clans.get_mut(&A_CLAN).unwrap().ally_id = 77;
    world.clans.get_mut(&B_CLAN).unwrap().ally_id = 77;
    start(&mut world);
    assert!(
        sm_ids_of(&drain(&mut a_rx))
            .contains(&sm_ids::A_DECLARATION_OF_CLAN_WAR_AGAINST_AN_ALLIED_CLAN_CAN_T_BE_MADE)
    );
    world.clans.get_mut(&A_CLAN).unwrap().ally_id = 0;
    world.clans.get_mut(&B_CLAN).unwrap().ally_id = 0;

    start(&mut world);
    assert!(wars::mutual_war_between(&world, A_CLAN, B_CLAN));
    drain(&mut a_rx);

    // Already declared.
    start(&mut world);
    assert!(sm_ids_of(&drain(&mut a_rx)).contains(
        &sm_ids::WAR_HAS_ALREADY_BEEN_DECLARED_AGAINST_THAT_CLAN_BUT_I_LL_MAKE_NOTE_THAT_YOU_REALLY_DON_T_LIKE_THEM
    ));
    assert_eq!(world.clan_wars.len(), 2, "no second row");

    // At most 30 declarations at once; being declared on does not count.
    world.clan_wars.clear();
    for i in 0..30 {
        world.clan_wars.push(declare(A_CLAN, 9000 + i));
        world.clan_wars.push(declare(9100 + i, A_CLAN));
    }
    world.clans.get_mut(&B_CLAN).unwrap().level = 3;
    pad_clan(&mut world, B_CLAN, 15);
    start(&mut world);
    assert!(sm_ids_of(&drain(&mut a_rx)).contains(
        &sm_ids::A_DECLARATION_OF_WAR_AGAINST_MORE_THAN_30_CLANS_CAN_T_BE_MADE_AT_THE_SAME_TIME
    ));
    world.clan_wars.pop();
    world.clan_wars.retain(|w| w.target_id != 9029);
    start(&mut world);
    assert!(wars::has_declared_war_on(&world, A_CLAN, B_CLAN));
}

/// A declaration is one-way: the declarer's members see one fist on the
/// target's members, the target sees nothing, and nobody is freely
/// attackable. Declaring back makes the war fought both ways.
#[test]
fn a_war_is_fought_both_ways_only_once_both_clans_declare() {
    let (mut world, mut db_rx, mut a_rx, mut b_rx) = two_clans(true);

    clans::handle_request_start_pledge_war(&mut world, 1, &name_body("Clan5001"));
    assert_eq!(world.clan_wars, vec![declare(A_CLAN, B_CLAN)]);
    let a_pkts = drain(&mut a_rx);
    assert!(sm_ids_of(&a_pkts).contains(
        &sm_ids::A_CLAN_WAR_HAS_BEEN_DECLARED_AGAINST_THE_CLAN_S1_IF_YOU_ARE_KILLED_DURING_THE_CLAN_WAR_BY_MEMBERS_OF_THE_OPPOSING_CLAN_YOU_WILL_ONLY_LOSE_A_QUARTER_OF_THE_NORMAL_EXPERIENCE_FROM_DEATH
    ));
    assert!(
        !a_pkts
            .iter()
            .any(|p| is_ex(p, server_packets::opcodes::PLEDGE_RECEIVE_WAR_LIST)),
        "sends no war list after a declaration"
    );
    let b_pkts = drain(&mut b_rx);
    assert!(sm_ids_of(&b_pkts).contains(&sm_ids::THE_CLAN_S1_HAS_DECLARED_A_CLAN_WAR));
    assert!(sm_texts(&b_pkts).iter().any(|t| t == "Clan5000"));
    assert!(drain_db(&mut db_rx).iter().any(|c| matches!(
        c,
        db::DbCommand::SaveClanWar {
            declarer: A_CLAN,
            target: B_CLAN
        }
    )));

    // One way.
    assert!(wars::has_declared_war_on(&world, A_CLAN, B_CLAN));
    assert!(!wars::has_declared_war_on(&world, B_CLAN, A_CLAN));
    assert!(!wars::mutual_war_between(&world, A_CLAN, B_CLAN));
    assert_eq!(wars::declared_war_targets(&world, A_CLAN), vec![B_CLAN]);
    assert_eq!(wars::war_attackers(&world, B_CLAN), vec![A_CLAN]);
    assert!(wars::clan_has_declared_war(&world, A_CLAN));
    assert!(!wars::clan_has_declared_war(&world, B_CLAN));
    assert_eq!(
        clans::war_relation_bits(&world, B_LEADER, A_LEADER),
        0x10000,
        "the declarer sees one fist on the target"
    );
    assert_eq!(clans::war_relation_bits(&world, A_LEADER, B_LEADER), 0);
    assert!(!pvp::is_player_auto_attackable(&world, A_LEADER, B_LEADER));
    assert!(!pvp::is_player_auto_attackable(&world, B_LEADER, A_LEADER));

    // Both ways.
    clans::handle_request_start_pledge_war(&mut world, 2, &name_body("Clan5000"));
    assert!(wars::mutual_war_between(&world, A_CLAN, B_CLAN));
    assert_eq!(
        clans::war_relation_bits(&world, A_LEADER, B_LEADER),
        0x18000
    );
    assert_eq!(
        clans::war_relation_bits(&world, B_LEADER, A_LEADER),
        0x18000
    );
    // As on C4 an enemy of the war is attacked with Ctrl.
    assert!(!pvp::is_player_auto_attackable(&world, A_LEADER, B_LEADER));
    assert!(!pvp::is_player_auto_attackable(&world, B_LEADER, A_LEADER));
    // A war alone does not make a fight count as PvP.
    assert!(!pvp::check_if_pvp(&world, A_LEADER, B_LEADER));

    // The war list: tab 0 our declarations, tab 1 the clans declared on us.
    world.clan_wars.retain(|w| w.declarer_id != B_CLAN);
    drain(&mut b_rx);
    let mut list = PacketWriter::new();
    list.write_i32(0);
    list.write_i32(1);
    clans::handle_request_pledge_war_list(&world, 2, &list.into_bytes());
    assert!(
        drain(&mut b_rx)
            .iter()
            .any(|p| p == &server_packets::pledge_receive_war_list(1, &["Clan5000".to_string()]))
    );
}

/// Stop withdraws only our own declaration, for free, and not while a member
/// is in combat. Surrender is the same deletion with another message and none
/// of the checks.
#[test]
fn stop_and_surrender_withdraw_only_our_declaration() {
    let (mut world, mut db_rx, mut a_rx, mut b_rx) = two_clans(true);
    let mut member_rx = ingame_player(&mut world, 3, 3005, 0, 0, 0);
    world
        .clans
        .get_mut(&A_CLAN)
        .unwrap()
        .members
        .push(clan_member_p(3005));
    world
        .objects
        .get_component_mut::<Player>(&3005)
        .unwrap()
        .clan_id = A_CLAN;
    world.clan_wars.push(declare(A_CLAN, B_CLAN));
    world.clan_wars.push(declare(B_CLAN, A_CLAN));
    world.clans.get_mut(&A_CLAN).unwrap().reputation_score = 100;
    let stop =
        |world: &mut World| clans::handle_request_stop_pledge_war(world, 1, &name_body("Clan5001"));

    // An unknown clan, or one we have not declared on.
    clans::handle_request_stop_pledge_war(&mut world, 1, &name_body("Ghosts"));
    assert!(sm_ids_of(&drain(&mut a_rx)).is_empty());
    world.clans.insert(5002, world.clans[&B_CLAN].clone());
    world.clans.get_mut(&5002).unwrap().id = 5002;
    world.clans.get_mut(&5002).unwrap().name = "Clan5002".into();
    clans::handle_request_stop_pledge_war(&mut world, 1, &name_body("Clan5002"));
    assert!(sm_ids_of(&drain(&mut a_rx)).contains(&sm_ids::YOU_ARE_NOT_INVOLVED_IN_A_CLAN_WAR_2));

    // Without the privilege.
    clans::handle_request_stop_pledge_war(&mut world, 3, &name_body("Clan5001"));
    assert!(sm_ids_of(&drain(&mut member_rx)).contains(&sm_ids::YOU_ARE_NOT_AUTHORIZED_TO_DO_THAT));

    // A member in combat blocks it.
    let tick = world.tick;
    world.objects.add_components(
        &3005,
        AttackState {
            stance_until_tick: tick + 100,
            ..Default::default()
        },
    );
    stop(&mut world);
    assert!(sm_ids_of(&drain(&mut a_rx)).contains(
        &sm_ids::A_CEASE_FIRE_DURING_A_CLAN_WAR_CAN_NOT_BE_CALLED_WHILE_MEMBERS_OF_YOUR_CLAN_ARE_ENGAGED_IN_BATTLE
    ));
    world.objects.remove_component::<AttackState>(&3005);
    drain_db(&mut db_rx);

    // Stopped: our declaration goes, theirs stays; no reputation is paid.
    stop(&mut world);
    assert_eq!(world.clan_wars, vec![declare(B_CLAN, A_CLAN)]);
    assert_eq!(world.clans[&A_CLAN].reputation_score, 100);
    let a_pkts = drain(&mut a_rx);
    assert!(sm_ids_of(&a_pkts).contains(&sm_ids::THE_WAR_AGAINST_S1_CLAN_HAS_BEEN_STOPPED));
    assert!(
        sm_ids_of(&drain(&mut b_rx)).contains(&sm_ids::THE_CLAN_S1_HAS_DECIDED_TO_STOP_THE_WAR)
    );
    assert!(drain_db(&mut db_rx).iter().any(|c| matches!(
        c,
        db::DbCommand::StopClanWar {
            declarer: A_CLAN,
            target: B_CLAN,
            ..
        }
    )));
    assert_eq!(
        clans::war_relation_bits(&world, A_LEADER, B_LEADER),
        0x10000
    );

    // Any member may surrender, even in combat.
    world.clan_wars.push(declare(A_CLAN, B_CLAN));
    world.objects.add_components(
        &3005,
        AttackState {
            stance_until_tick: tick + 100,
            ..Default::default()
        },
    );
    drain(&mut member_rx);
    clans::handle_request_surrender_pledge_war(&mut world, 3, &name_body("clan5001"));
    assert_eq!(world.clan_wars, vec![declare(B_CLAN, A_CLAN)]);
    let pkts = drain(&mut member_rx);
    assert!(sm_ids_of(&pkts).contains(&sm_ids::YOU_HAVE_SURRENDERED_TO_THE_S1_CLAN));
    assert!(
        sm_texts(&pkts).iter().any(|t| t == "clan5001"),
        "the clan name as typed"
    );
    assert!(sm_ids_of(&pkts).contains(&sm_ids::THE_WAR_AGAINST_S1_CLAN_HAS_BEEN_STOPPED));
    clans::handle_request_surrender_pledge_war(&mut world, 3, &name_body("Clan5001"));
    assert!(
        sm_texts(&drain(&mut member_rx))
            .iter()
            .any(|t| t == "You aren't at war with this clan.")
    );
}

/// Only a declaration of our own blocks dissolving; a destroyed clan's
/// declarations, made by it or on it, are forgotten.
#[test]
fn dissolving_and_destroying_a_clan_at_war() {
    let (mut world, _db_rx, mut a_rx, _b_rx) = two_clans(true);
    add_test_npc(&mut world, NPC_OID, 30026, "VillageMaster", 5, 100, 0, 0);
    let dissolve = |world: &mut World| {
        bypass_from_open_page(
            world,
            1,
            &format!("npc_{NPC_OID}_Script ClanMaster dissolve_clan"),
        )
    };
    world.clan_wars.push(declare(A_CLAN, B_CLAN));
    dissolve(&mut world);
    assert!(
        sm_ids_of(&drain(&mut a_rx))
            .contains(&sm_ids::YOU_CANNOT_DISSOLVE_A_CLAN_WHILE_ENGAGED_IN_A_WAR)
    );
    world.clan_wars = vec![declare(B_CLAN, A_CLAN)];
    dissolve(&mut world);
    assert!(
        !sm_ids_of(&drain(&mut a_rx))
            .contains(&sm_ids::YOU_CANNOT_DISSOLVE_A_CLAN_WHILE_ENGAGED_IN_A_WAR)
    );

    world.clan_wars = vec![
        declare(A_CLAN, B_CLAN),
        declare(B_CLAN, A_CLAN),
        declare(B_CLAN, 5009),
    ];
    clans::destroy_clan(&mut world, A_CLAN);
    assert_eq!(world.clan_wars, vec![declare(B_CLAN, 5009)]);
}

/// Killer `A_LEADER`, victim `B_LEADER`, both level 40 with experience to
/// lose and their clans holding reputation.
fn kill_world() -> World {
    let (mut world, _db_rx, _a_rx, _b_rx) = two_clans(true);
    for oid in [A_LEADER, B_LEADER] {
        let exp = world.data.experience.exp_for_level(40) + 1_000_000;
        let p = world.objects.get_component_mut::<Player>(&oid).unwrap();
        p.level = 40;
        p.exp = exp;
    }
    world.clans.get_mut(&A_CLAN).unwrap().reputation_score = 20;
    world.clans.get_mut(&B_CLAN).unwrap().reputation_score = 10;
    world
}

fn player(world: &World, oid: i32) -> &Player {
    world.objects.get_component::<Player>(&oid).unwrap()
}

fn exp_lost(world: &World) -> i64 {
    player(world, B_LEADER).lost_exp_on_death
}

/// A kill in a war fought both ways is a PvP kill (no karma) and moves
/// `ReputationScorePerKill` from the victim's clan to the killer's.
#[test]
fn a_kill_in_a_war_fought_both_ways_is_pvp_and_moves_reputation() {
    let mut world = kill_world();
    world.clan_wars = vec![declare(A_CLAN, B_CLAN), declare(B_CLAN, A_CLAN)];
    crate::game_loop::death::player_do_die(&mut world, B_LEADER, A_LEADER);
    let killer = player(&world, A_LEADER);
    assert_eq!((killer.pvp_kills, killer.pk_kills, killer.karma), (1, 0, 0));
    assert_eq!(world.clans[&A_CLAN].reputation_score, 21);
    assert_eq!(world.clans[&B_CLAN].reputation_score, 9);

    // A red victim counts for nothing, in a war too (C4).
    let mut world = kill_world();
    world.clan_wars = vec![declare(A_CLAN, B_CLAN), declare(B_CLAN, A_CLAN)];
    world
        .objects
        .get_component_mut::<Player>(&B_LEADER)
        .unwrap()
        .karma = 240;
    crate::game_loop::death::player_do_die(&mut world, B_LEADER, A_LEADER);
    let killer = player(&world, A_LEADER);
    assert_eq!((killer.pvp_kills, killer.pk_kills, killer.karma), (0, 0, 0));

    // The killer's clan gains nothing from a victim clan at 0; the victim's
    // clan still loses, since the killer's clan has a positive score.
    let mut world = kill_world();
    world.clan_wars = vec![declare(A_CLAN, B_CLAN), declare(B_CLAN, A_CLAN)];
    world.clans.get_mut(&B_CLAN).unwrap().reputation_score = 0;
    crate::game_loop::death::player_do_die(&mut world, B_LEADER, A_LEADER);
    assert_eq!(world.clans[&A_CLAN].reputation_score, 20);
    assert_eq!(world.clans[&B_CLAN].reputation_score, -1);

    // An academy member on either side: no reputation, and a PK.
    let mut world = kill_world();
    world.clan_wars = vec![declare(A_CLAN, B_CLAN), declare(B_CLAN, A_CLAN)];
    {
        let p = world
            .objects
            .get_component_mut::<Player>(&B_LEADER)
            .unwrap();
        p.lvl_joined_academy = 20;
        p.pledge_type = model::clan::SUBUNIT_ACADEMY;
    }
    crate::game_loop::death::player_do_die(&mut world, B_LEADER, A_LEADER);
    assert_eq!(world.clans[&A_CLAN].reputation_score, 20);
    assert_eq!(world.clans[&B_CLAN].reputation_score, 10);
    assert_eq!(player(&world, A_LEADER).pk_kills, 1);
}

/// A one-way war leaves the kill a PK with karma, and moves no reputation.
#[test]
fn a_kill_in_a_one_way_war_is_a_pk() {
    for declaration in [declare(A_CLAN, B_CLAN), declare(B_CLAN, A_CLAN)] {
        let mut world = kill_world();
        world.clan_wars = vec![declaration];
        crate::game_loop::death::player_do_die(&mut world, B_LEADER, A_LEADER);
        let killer = player(&world, A_LEADER);
        assert_eq!((killer.pvp_kills, killer.pk_kills), (0, 1));
        assert!(killer.karma > 0);
        assert_eq!(world.clans[&A_CLAN].reputation_score, 20);
        assert_eq!(world.clans[&B_CLAN].reputation_score, 10);
    }
}

/// The death penalty is quartered when the victim's clan has declared war on
/// the killer's, one-way or both; a declaration only by the killer's clan
/// does not.
#[test]
fn the_death_penalty_is_quartered_when_the_victim_declared() {
    let lost_with = |wars: Vec<ClanWarDeclaration>| {
        let mut world = kill_world();
        world.clan_wars = wars;
        crate::game_loop::death::player_do_die(&mut world, B_LEADER, A_LEADER);
        exp_lost(&world)
    };
    let full = lost_with(vec![]);
    assert!(full > 0);
    assert_eq!(lost_with(vec![declare(B_CLAN, A_CLAN)]), full / 4);
    assert_eq!(
        lost_with(vec![declare(A_CLAN, B_CLAN), declare(B_CLAN, A_CLAN)]),
        full / 4
    );
    assert_eq!(lost_with(vec![declare(A_CLAN, B_CLAN)]), full);
}

/// After a war was stopped, the same clan can only be attacked again after five days. The
/// other clan can still declare war at once.
#[test]
fn a_stopped_war_cannot_be_declared_again_for_five_days() {
    let (mut world, _db_rx, mut a_rx, _b_rx) = two_clans(true);
    let must_wait = sm_ids::YOU_HAVE_ALREADY_BEEN_AT_WAR_WITH_THE_S1_CLAN_5_DAYS_MUST_PASS_BEFORE_YOU_CAN_DECLARE_WAR_AGAIN;
    clans::handle_request_start_pledge_war(&mut world, 1, &name_body("Clan5001"));
    clans::handle_request_stop_pledge_war(&mut world, 1, &name_body("Clan5001"));
    drain(&mut a_rx);

    clans::handle_request_start_pledge_war(&mut world, 1, &name_body("Clan5001"));
    assert!(sm_ids_of(&drain(&mut a_rx)).contains(&must_wait));
    assert!(world.clan_wars.is_empty());

    clans::handle_request_start_pledge_war(&mut world, 2, &name_body("Clan5000"));
    assert_eq!(world.clan_wars, vec![declare(B_CLAN, A_CLAN)]);

    let five_days = 5 * 24 * 60 * 60 * 1000;
    *world
        .stopped_clan_wars
        .get_mut(&declare(A_CLAN, B_CLAN))
        .unwrap() -= five_days;
    clans::handle_request_start_pledge_war(&mut world, 1, &name_body("Clan5001"));
    assert!(wars::has_declared_war_on(&world, A_CLAN, B_CLAN));
}

/// Declarations that name a deleted clan are not restored.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn declarations_are_stored_and_restored() {
    let test_db = migrated_db("clan_wars").await;
    let (db_tx, db_cmd_rx) = tokio::sync::mpsc::unbounded_channel();
    let (db_event_tx, _db_event_rx) = std::sync::mpsc::channel();
    let handle = db::spawn(
        test_db.url.clone(),
        1,
        7,
        false,
        db::GroundItemBootConfig {
            save_dropped_item: false,
            clear_dropped_item_table: false,
            empty_dropped_item_table_after_load: false,
        },
        db_cmd_rx,
        db::EventTx(db_event_tx),
    );
    for (declarer, target) in [
        (A_CLAN, B_CLAN),
        (B_CLAN, A_CLAN),
        (A_CLAN, 5002),
        (A_CLAN, 5009),
    ] {
        db_tx
            .send(db::DbCommand::SaveClanWar { declarer, target })
            .unwrap();
    }
    // Saving twice keeps one row. Stopping a war only changes its own direction, and the
    // row goes when the waiting time is over.
    db_tx
        .send(db::DbCommand::SaveClanWar {
            declarer: A_CLAN,
            target: B_CLAN,
        })
        .unwrap();
    db_tx
        .send(db::DbCommand::StopClanWar {
            declarer: A_CLAN,
            target: 5002,
            can_declare_again_at_millis: 1,
        })
        .unwrap();
    let in_an_hour = commons::util::now_millis() + 60 * 60 * 1000;
    db_tx
        .send(db::DbCommand::StopClanWar {
            declarer: B_CLAN,
            target: A_CLAN,
            can_declare_again_at_millis: in_an_hour,
        })
        .unwrap();
    drop(db_tx);
    tokio::task::spawn_blocking(move || handle.join().unwrap())
        .await
        .unwrap();

    let conn = commons::db::connect(&test_db.url, 1).await.unwrap();
    let mut rows = db::load_clan_wars(&conn).await;
    rows.sort_by_key(|w| (w.declaration.declarer_id, w.declaration.target_id));
    let stored = |declaration, can_declare_again_at_millis| StoredClanWar {
        declaration,
        can_declare_again_at_millis,
    };
    assert_eq!(
        rows,
        vec![
            stored(declare(A_CLAN, B_CLAN), None),
            stored(declare(A_CLAN, 5009), None),
            stored(declare(B_CLAN, A_CLAN), Some(in_an_hour)),
        ]
    );

    let (mut world, ..) = two_clans(false);
    wars::restore_clan_wars(&mut world, rows);
    assert_eq!(
        world.clan_wars,
        vec![declare(A_CLAN, B_CLAN)],
        "the row naming a missing clan is skipped"
    );
    assert_eq!(
        world.stopped_clan_wars[&declare(B_CLAN, A_CLAN)],
        in_an_hour
    );
}

fn set_zone(world: &mut World, oid: i32, kind: crate::data::zone_data::ZoneKind) {
    world.objects.add_components(
        &oid,
        crate::model::components::space::ZoneFlags {
            mask: kind.bit(),
            ..Default::default()
        },
    );
}

/// A death in a siege zone costs a quarter of the exp. A death in an arena or a town costs
/// none, and neither does one by a player with a cursed weapon.
#[test]
fn the_death_penalty_by_zone_and_cursed_killer() {
    use crate::data::zone_data::ZoneKind;
    let lost_in = |zone: Option<ZoneKind>, cursed_killer: bool| {
        let mut world = kill_world();
        if let Some(kind) = zone {
            set_zone(&mut world, B_LEADER, kind);
        }
        if cursed_killer {
            world
                .objects
                .get_component_mut::<Player>(&A_LEADER)
                .unwrap()
                .cursed_weapon_equipped_id = 8190;
        }
        crate::game_loop::death::player_do_die(&mut world, B_LEADER, A_LEADER);
        exp_lost(&world)
    };
    let full = lost_in(None, false);
    assert!(full > 0);
    assert_eq!(lost_in(Some(ZoneKind::Siege), false), full / 4);
    assert_eq!(lost_in(Some(ZoneKind::Pvp), false), 0);
    assert_eq!(lost_in(Some(ZoneKind::Peace), false), 0);
    assert_eq!(lost_in(None, true), 0);
}

/// The loss is at most a tenth of the experience of the level.
#[test]
fn the_death_penalty_is_capped_at_a_tenth_of_the_level() {
    let mut world = kill_world();
    world.data.xp_lost = crate::data::PlayerXpPercentLostData::flat_for_test(50.0);
    crate::game_loop::death::player_do_die(&mut world, B_LEADER, A_LEADER);
    let level_exp =
        world.data.experience.exp_for_level(41) - world.data.experience.exp_for_level(40);
    assert_eq!(exp_lost(&world), level_exp / 10);
}

/// A harmful skill needs a target who is flagged or a PK. Ctrl also allows damage skills on
/// innocent players and clan members, and every skill on an enemy if both clans declared
/// war.
#[test]
fn check_pvp_skill_guards_bad_skills_on_players() {
    use crate::model::skill::effects::SkillEffect;
    let (mut world, _db_rx, _a_rx, _b_rx) = two_clans(false);
    let nuke = Skill {
        effect_point: -100,
        effect_range: 900,
        effects: vec![SkillEffect::MagicalAttack { power: 10.0 }],
        ..Default::default()
    };
    let debuff = Skill {
        effect_point: -100,
        effect_range: 900,
        is_debuff: true,
        ..Default::default()
    };
    combat::target::set_ref(&mut world, A_LEADER, Some(B_LEADER));
    let buff = Skill {
        effect_point: 100,
        ..Default::default()
    };
    assert!(!pvp::check_pvp_skill(
        &world, A_LEADER, B_LEADER, &nuke, false
    ));
    assert!(pvp::check_pvp_skill(
        &world, A_LEADER, B_LEADER, &buff, false
    ));
    assert!(!pvp::check_pvp_skill(
        &world, A_LEADER, A_LEADER, &nuke, false
    ));

    assert!(pvp::check_pvp_skill(
        &world, A_LEADER, B_LEADER, &nuke, true
    ));
    assert!(!pvp::check_pvp_skill(
        &world, A_LEADER, B_LEADER, &debuff, true
    ));

    world.clan_wars = vec![declare(A_CLAN, B_CLAN)];
    assert!(
        !pvp::check_pvp_skill(&world, A_LEADER, B_LEADER, &debuff, true),
        "a one-way war is no war here"
    );
    world.clan_wars = vec![declare(A_CLAN, B_CLAN), declare(B_CLAN, A_CLAN)];
    assert!(!pvp::check_pvp_skill(
        &world, A_LEADER, B_LEADER, &nuke, false
    ));
    assert!(pvp::check_pvp_skill(
        &world, A_LEADER, B_LEADER, &debuff, true
    ));
    world.clan_wars.clear();

    world
        .objects
        .get_component_mut::<Player>(&B_LEADER)
        .unwrap()
        .karma = 10;
    assert!(pvp::check_pvp_skill(
        &world, A_LEADER, B_LEADER, &nuke, false
    ));
    world
        .objects
        .get_component_mut::<Player>(&B_LEADER)
        .unwrap()
        .karma = 0;

    pvp_flag(&mut world, B_LEADER);
    assert!(pvp::check_pvp_skill(
        &world, A_LEADER, B_LEADER, &nuke, false
    ));

    // A flagged clanmate needs Ctrl.
    install_clan(&mut world, A_CLAN, &[A_LEADER, B_LEADER]);
    assert!(!pvp::check_pvp_skill(
        &world, A_LEADER, B_LEADER, &nuke, false
    ));
    assert!(pvp::check_pvp_skill(
        &world, A_LEADER, B_LEADER, &nuke, true
    ));
}
