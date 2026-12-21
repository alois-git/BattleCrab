//! Clan war: declaring it, making it mutual, the kills that drive its state
//! and reputation, and surrender or timeout.

use super::*;

/// The literal texts of every `S1_2` `SystemMessage` in `pkts` — the shape
/// CT_0 uses for clan-war lines the Interlude client has no id for.
fn sm_texts(pkts: &[Vec<u8>]) -> Vec<String> {
    pkts.iter().filter_map(|p| sysmsg_text(p)).collect()
}

/// War declaration: the guard chain, the BLOOD_DECLARATION creation with both
/// sides' SMs + persistence, the counter-declaration turning it MUTUAL, and
/// the PvP consequences (lawful kills, war relation bits, free attackability).
#[test]
fn clan_war_declare_and_mutual() {
    let (mut world, mut db_rx, _link_rx) = quest_test_world();
    let mut a_rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    let mut b_rx = ingame_player(&mut world, 2, 3003, 0, 0, 0);
    install_clan(&mut world, 5000, &[3001]);
    install_clan(&mut world, 5001, &[3003]);
    drain_db(&mut db_rx);

    // Below level 3 / 15 members.
    clans::handle_request_start_pledge_war(&mut world, 1, &name_body("Clan5001"));
    assert!(
        ids_after_opcode(&drain(&mut a_rx), server_packets::opcodes::SYSTEM_MESSAGE)
            .contains(&server_packets::sm_ids::A_CLAN_WAR_CAN_BE_DECLARED_ONLY_IF_THE_CLAN_IS_LEVEL_THREE_OR_ABOVE_AND_THE_NUMBER_OF_CLAN_MEMBERS_IS_FIFTEEN_OR_GREATER)
    );

    for id in [5000, 5001] {
        world.clans.get_mut(&id).unwrap().level = 3;
        pad_clan(&mut world, id, 15);
    }

    // Unknown target clan.
    clans::handle_request_start_pledge_war(&mut world, 1, &name_body("Ghosts"));
    assert!(
        ids_after_opcode(&drain(&mut a_rx), server_packets::opcodes::SYSTEM_MESSAGE)
            .contains(&server_packets::sm_ids::A_CLAN_WAR_CANNOT_BE_DECLARED_AGAINST_A_CLAN_THAT_DOES_NOT_EXIST)
    );

    // Own clan.
    clans::handle_request_start_pledge_war(&mut world, 1, &name_body("Clan5000"));
    assert!(
        ids_after_opcode(&drain(&mut a_rx), server_packets::opcodes::SYSTEM_MESSAGE)
            .contains(&server_packets::sm_ids::FOOL_YOU_CANNOT_DECLARE_WAR_AGAINST_YOUR_OWN_CLAN)
    );

    // Dissolving target.
    world.clans.get_mut(&5001).unwrap().dissolving_expiry_time = i64::MAX;
    clans::handle_request_start_pledge_war(&mut world, 1, &name_body("Clan5001"));
    assert!(
        ids_after_opcode(&drain(&mut a_rx), server_packets::opcodes::SYSTEM_MESSAGE)
            .contains(&server_packets::sm_ids::A_CLAN_WAR_CAN_NOT_BE_DECLARED_AGAINST_A_CLAN_THAT_IS_BEING_DISSOLVED)
    );
    world.clans.get_mut(&5001).unwrap().dissolving_expiry_time = 0;

    // Declare: a BLOOD_DECLARATION war with both sides' messages.
    clans::handle_request_start_pledge_war(&mut world, 1, &name_body("Clan5001"));
    let war = clans::war_between(&world, 5000, 5001).expect("war created");
    assert_eq!(war.state, model::clan::ClanWarState::BloodDeclaration);
    assert_eq!(war.attacker_id, 5000);
    let a_pkts = drain(&mut a_rx);
    assert!(
        ids_after_opcode(&a_pkts, server_packets::opcodes::SYSTEM_MESSAGE)
            .contains(&server_packets::sm_ids::A_CLAN_WAR_HAS_BEEN_DECLARED_AGAINST_THE_CLAN_S1_IF_YOU_ARE_KILLED_DURING_THE_CLAN_WAR_BY_MEMBERS_OF_THE_OPPOSING_CLAN_YOU_WILL_ONLY_LOSE_A_QUARTER_OF_THE_NORMAL_EXPERIENCE_FROM_DEATH)
    );
    assert!(
        a_pkts
            .iter()
            .any(|p| is_ex(p, server_packets::opcodes::PLEDGE_RECEIVE_WAR_LIST)),
        "war list sent"
    );
    assert!(
        ids_after_opcode(&drain(&mut b_rx), server_packets::opcodes::SYSTEM_MESSAGE)
            .contains(&server_packets::sm_ids::THE_CLAN_S1_HAS_DECLARED_A_CLAN_WAR)
    );
    assert!(drain_db(&mut db_rx).iter().any(|c| matches!(
        c,
        db::DbCommand::SaveClanWar {
            attacker: 5000,
            attacked: 5001,
            state: 1,
            ..
        }
    )));

    // One-sided war: not yet lawful PvP, single sword only for the attacker.
    assert!(!clans::mutual_war_between(&world, 5000, 5001));
    // CT_0 `Player.getRelation(target)`: RELATION_1SIDED_WAR (0x10000) when
    // the *viewer's* clan is at war with the subject's; +MUTUAL (0x8000) when
    // the subject's clan is at war back.
    assert_eq!(
        clans::war_relation_bits(&world, 3003, 3001),
        0x10000,
        "the attacker sees the single sword on the attacked side"
    );
    assert_eq!(
        clans::war_relation_bits(&world, 3001, 3003),
        0,
        "the attacked side sees nothing yet"
    );

    // The attacked side declares back → MUTUAL.
    clans::handle_request_start_pledge_war(&mut world, 2, &name_body("Clan5000"));
    let war = clans::war_between(&world, 5000, 5001).expect("war kept");
    assert_eq!(war.state, model::clan::ClanWarState::Mutual);
    assert!(
        ids_after_opcode(&drain(&mut b_rx), server_packets::opcodes::SYSTEM_MESSAGE)
            .contains(&server_packets::sm_ids::WAR_WITH_THE_S1_CLAN_HAS_BEGUN)
    );
    assert!(
        ids_after_opcode(&drain(&mut a_rx), server_packets::opcodes::SYSTEM_MESSAGE)
            .contains(&server_packets::sm_ids::WAR_WITH_THE_S1_CLAN_HAS_BEGUN)
    );

    // Mutual: lawful PvP, both swords, freely attackable, dissolve blocked.
    assert!(clans::mutual_war_between(&world, 5000, 5001));
    assert!(pvp::check_if_pvp(&world, 3001, 3003));
    assert!(pvp::is_player_auto_attackable(&world, 3001, 3003));
    assert_eq!(clans::war_relation_bits(&world, 3001, 3003), 0x18000);
    assert_eq!(clans::war_relation_bits(&world, 3003, 3001), 0x18000);

    // Redeclaring against a mutual war is refused (plain-text SM 1983).
    clans::handle_request_start_pledge_war(&mut world, 1, &name_body("Clan5001"));
    assert!(
        ids_after_opcode(&drain(&mut a_rx), server_packets::opcodes::SYSTEM_MESSAGE)
            .contains(&server_packets::sm_ids::S1_2)
    );
}

/// The kill pipeline: five attacked-side kills force a blood declaration
/// MUTUAL; mutual-war kills move one reputation point per kill.
#[test]
fn clan_war_kills_drive_state_and_reputation() {
    let (mut world, mut db_rx, _link_rx) = quest_test_world();
    let mut a_rx = ingame_player(&mut world, 1, 3001, 0, 0, 0); // attacker clan member
    let mut b_rx = ingame_player(&mut world, 2, 3003, 0, 0, 0); // attacked clan member
    install_clan(&mut world, 5000, &[3001]);
    install_clan(&mut world, 5001, &[3003]);
    world.clan_wars.push(model::clan::ClanWar::new(
        5000,
        5001,
        model::clan::ClanWarState::BloodDeclaration,
        1,
    ));
    drain_db(&mut db_rx);

    // Four kills of the declaring side: progress messages only.
    for _ in 0..4 {
        clans::clan_war_on_kill(&mut world, 3003, 3001);
    }
    let war = clans::war_between(&world, 5000, 5001).unwrap();
    assert_eq!(
        (war.state, war.attacked_kills),
        (model::clan::ClanWarState::BloodDeclaration, 4)
    );
    assert!(
        sm_texts(&drain(&mut b_rx))
            .iter()
            .any(|t| t
                == "A Clan5000 clan member was killed. 1 more kills are needed to start the war."),
        "kill progress line"
    );

    // The fifth kill forces MUTUAL.
    clans::clan_war_on_kill(&mut world, 3003, 3001);
    assert_eq!(
        clans::war_between(&world, 5000, 5001).unwrap().state,
        model::clan::ClanWarState::Mutual
    );
    assert!(
        ids_after_opcode(&drain(&mut b_rx), server_packets::opcodes::SYSTEM_MESSAGE)
            .contains(&server_packets::sm_ids::WAR_WITH_THE_S1_CLAN_HAS_BEGUN)
    );
    drain(&mut a_rx);

    // A mutual-war kill moves 1 reputation from the victim's clan (level > 4).
    world.clans.get_mut(&5000).unwrap().reputation_score = 10;
    world.clans.get_mut(&5001).unwrap().reputation_score = 20;
    world
        .objects
        .get_component_mut::<Player>(&3001)
        .unwrap()
        .level = 40;
    drain_db(&mut db_rx);
    clans::clan_war_on_kill(&mut world, 3003, 3001);
    assert_eq!(
        world.clans[&5000].reputation_score, 9,
        "victim clan loses 1"
    );
    assert_eq!(
        world.clans[&5001].reputation_score, 21,
        "killer clan gains 1"
    );
    assert!(
        drain_db(&mut db_rx)
            .iter()
            .any(|c| matches!(c, db::DbCommand::SaveClanWar { .. }))
    );

    // A victim clan at 0 reputation yields nothing.
    world.clans.get_mut(&5000).unwrap().reputation_score = 0;
    clans::clan_war_on_kill(&mut world, 3003, 3001);
    assert_eq!(world.clans[&5000].reputation_score, 0);
    assert_eq!(world.clans[&5001].reputation_score, 21);
}

/// Cease-fire, surrender, and the 7-day timeout; a war also blocks dissolve.
#[test]
fn clan_war_stop_surrender_timeout() {
    let (mut world, mut db_rx, _link_rx) = quest_test_world();
    add_test_npc(&mut world, NPC_OID, 30026, "VillageMaster", 5, 100, 0, 0);
    let mut a_rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    let mut b_rx = ingame_player(&mut world, 2, 3003, 0, 0, 0);
    install_clan(&mut world, 5000, &[3001]);
    install_clan(&mut world, 5001, &[3003]);
    let mutual_war = || model::clan::ClanWar::new(5000, 5001, model::clan::ClanWarState::Mutual, 1);
    world.clan_wars.push(mutual_war());
    drain_db(&mut db_rx);

    // An active war blocks dissolution.
    handle_request_bypass_to_server(
        &mut world,
        1,
        &bypass_body(&format!("npc_{NPC_OID}_Script ClanMaster dissolve_clan")),
    );
    assert!(
        ids_after_opcode(&drain(&mut a_rx), server_packets::opcodes::SYSTEM_MESSAGE)
            .contains(&server_packets::sm_ids::YOU_CANNOT_DISSOLVE_A_CLAN_WHILE_ENGAGED_IN_A_WAR)
    );

    // Stop: too little reputation first, then a successful cease-fire.
    clans::handle_request_stop_pledge_war(&mut world, 1, &name_body("Clan5001"));
    assert!(
        ids_after_opcode(&drain(&mut a_rx), server_packets::opcodes::SYSTEM_MESSAGE)
            .contains(&server_packets::sm_ids::THE_CLAN_REPUTATION_SCORE_IS_TOO_LOW)
    );
    world.clans.get_mut(&5000).unwrap().reputation_score = 1_000;
    clans::handle_request_stop_pledge_war(&mut world, 1, &name_body("Clan5001"));
    assert!(
        clans::war_between(&world, 5000, 5001).is_none(),
        "war deleted"
    );
    assert_eq!(
        world.clans[&5000].reputation_score, 500,
        "500 reputation paid"
    );
    assert!(
        ids_after_opcode(&drain(&mut a_rx), server_packets::opcodes::SYSTEM_MESSAGE).contains(
            &server_packets::sm_ids::FAME_LEVEL_HAS_DECREASED_5_DAYS_HAVE_NOT_PASSED_SINCE_YOU_WERE_REFUSED_WAR
        )
    );
    assert!(
        drain_db(&mut db_rx)
            .iter()
            .any(|c| matches!(c, db::DbCommand::DeleteClanWar { .. }))
    );

    // Surrender: refused during BLOOD_DECLARATION, accepted in MUTUAL.
    let mut blood = mutual_war();
    blood.state = model::clan::ClanWarState::BloodDeclaration;
    world.clan_wars.push(blood);
    clans::handle_request_surrender_pledge_war(&mut world, 1, &name_body("Clan5001"));
    assert!(sm_texts(&drain(&mut a_rx)).iter().any(|t| t
        == "You cannot declare defeat in the war with the Clan5001 clan before 7 days have passed."));
    world.clan_wars.last_mut().unwrap().state = model::clan::ClanWarState::Mutual;
    world.clans.get_mut(&5000).unwrap().reputation_score = 1_000;
    clans::handle_request_surrender_pledge_war(&mut world, 1, &name_body("Clan5001"));
    let war = clans::war_between(&world, 5000, 5001).expect("kept until the delete task");
    assert_eq!(war.winner_id, 5001);
    assert!(war.end_time > 0);
    assert_eq!(world.clans[&5000].reputation_score, 500);
    let a_pkts = drain(&mut a_rx);
    // CT_0 never sends `SurrenderPledgeWar` (its construction is commented
    // out in `RequestSurrenderPledgeWar`).
    assert!(
        !a_pkts
            .iter()
            .any(|p| p[0] == server_packets::opcodes::SURRENDER_PLEDGE_WAR)
    );
    assert!(
        sm_texts(&a_pkts)
            .iter()
            .any(|t| t == "The war ended by your Defeat Declaration with the Clan5001 clan.")
    );
    assert!(
        sm_texts(&drain(&mut b_rx))
            .iter()
            .any(|t| t == "The war ended by the Clan5000 clan's defeat declaration.")
    );
    // The WIN state blocks a redeclaration by the loser… er, by the winner side
    // (Java: state_for == WIN → the 21-day message).
    world.clans.get_mut(&5001).unwrap().level = 3;
    world.clans.get_mut(&5000).unwrap().level = 3;
    pad_clan(&mut world, 5000, 15);
    pad_clan(&mut world, 5001, 15);
    clans::handle_request_start_pledge_war(&mut world, 2, &name_body("Clan5000"));
    assert!(sm_texts(&drain(&mut b_rx)).iter().any(
        |t| t == "You cannot declare war on the Clan5000 clan for 21 days after a defeat."
    ));
    // The delete task tears it down.
    clans::delete_clan_wars(&mut world, 5000, 5001);
    assert!(clans::war_between(&world, 5000, 5001).is_none());

    // Timeout: a blood declaration goes TIE; mutual is untouched.
    let mut blood = mutual_war();
    blood.state = model::clan::ClanWarState::BloodDeclaration;
    world.clan_wars.push(blood);
    clans::handle_clan_war_timeout(&mut world, 5000, 5001);
    let war = clans::war_between(&world, 5000, 5001).unwrap();
    assert_eq!(war.state, model::clan::ClanWarState::Tie);
    assert!(
        sm_texts(&drain(&mut a_rx))
            .iter()
            .any(|t| t == "Because the Clan5001 clan did not fight back, the war was cancelled.")
    );
    assert!(
        sm_texts(&drain(&mut b_rx))
            .iter()
            .any(|t| t == "A clan war declared by Clan Clan5000 was cancelled.")
    );
    world.clan_wars.clear();
    world.clan_wars.push(mutual_war());
    clans::handle_clan_war_timeout(&mut world, 5000, 5001);
    assert_eq!(
        clans::war_between(&world, 5000, 5001).unwrap().state,
        model::clan::ClanWarState::Mutual
    );
}

// --- G18 slice 5: alliances ---
