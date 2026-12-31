//! Rank and standing: the pledge class table, the clan level ladder, rank
//! privileges and power grades, the advent aura and the profession-change
//! gate.

use super::*;

/// The pure `calculatePledgeClass` table for a main-clan member (`Clan::
/// pledge_class_of`): a clan below level 4 yields 0 for everyone (no crown);
/// the leader outranks the members from level 4 up.
#[test]
fn pledge_class_table_matches_calculate_pledge_class() {
    use crate::model::clan::Clan;
    let mut clan = Clan {
        id: 1,
        name: "Probe".into(),
        leader_id: 10,
        level: 0,
        reputation_score: 0,
        castle_id: 0,
        members: Vec::new(),
        skills: Default::default(),
        warehouse: Default::default(),
        char_penalty_expiry_time: 0,
        dissolving_expiry_time: 0,
        rank_privs: Default::default(),
        new_leader_id: 0,
        sub_pledges: Default::default(),
        ally_id: 0,
        ally_name: String::new(),
        ally_penalty_expiry_time: 0,
        ally_penalty_type: 0,
        crest_id: 0,
        crest_large_id: 0,
        ally_crest_id: 0,
    };
    // (leader, member) expected pledge class per clan level.
    for (level, leader, member) in [
        (0, 0, 0),
        (3, 0, 0),
        (4, 3, 0),
        (5, 4, 2),
        (6, 5, 3),
        (7, 7, 4),
        (8, 8, 5),
        (9, 9, 6),
        (10, 10, 7),
        (11, 11, 8),
    ] {
        clan.level = level;
        assert_eq!(
            clan.pledge_class_of(10),
            leader,
            "leader at clan level {level}"
        );
        assert_eq!(
            clan.pledge_class_of(20),
            member,
            "member at clan level {level}"
        );
    }
}

/// Levelling a clan recomputes each online member's `pledge_class` (the on-head
/// crown) and re-broadcasts UserInfo + CharInfo so the crown appears live.
#[test]
fn set_clan_level_updates_leader_pledge_class_and_rebroadcasts() {
    let (mut world, _db_rx, _link_rx) = quest_test_world();
    add_test_npc(&mut world, NPC_OID, 30026, "VillageMaster", 5, 100, 0, 0);
    let mut a_rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    handle_action(&mut world, 1, &action_body(NPC_OID, 0));
    world
        .objects
        .get_component_mut::<Player>(&3001)
        .unwrap()
        .level = 10;
    world.id_pool = 0x3000_0000..0x3000_0100;
    bypass_from_open_page(
        &mut world,
        1,
        &format!("npc_{NPC_OID}_Script ClanMaster create_clan Myclan"),
    );
    let clan_id = world
        .objects
        .get_component::<Player>(&3001)
        .unwrap()
        .clan_id;
    // A fresh (level 0) clan gives the leader no crown.
    assert_eq!(
        world
            .objects
            .get_component::<Player>(&3001)
            .unwrap()
            .pledge_class,
        0
    );
    drain(&mut a_rx);

    clans::set_clan_level(&mut world, clan_id, 5);
    assert_eq!(
        world
            .objects
            .get_component::<Player>(&3001)
            .unwrap()
            .pledge_class,
        4,
        "level-5 clan leader is pledge class 4"
    );
    let pkts = drain(&mut a_rx);
    assert!(
        pkts.iter()
            .any(|p| p[0] == server_packets::opcodes::USER_INFO),
        "fresh UserInfo on the level change"
    );
}

/// Each clan level has its own price: adena, items, or reputation and a number of members.
#[test]
fn clan_level_up_ladder() {
    let (mut world, mut db_rx, _link_rx) = quest_test_world();
    add_test_npc(&mut world, NPC_OID, 30026, "VillageMaster", 5, 100, 0, 0);
    add_quest_items(
        &mut world,
        &[
            (57, "Adena", false),
            (1419, "Blood Mark", false),
            (3874, "Alliance Manifesto", false),
            (3870, "Seal of Aspiration", false),
        ],
    );
    let mut a_rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    let mut b_rx = ingame_player(&mut world, 2, 3002, 0, 0, 0);
    install_clan(&mut world, 5000, &[3001, 3002]);
    world.clans.get_mut(&5000).unwrap().level = 0;
    drain_db(&mut db_rx);

    let bypass = |world: &mut World, client: u32| {
        bypass_from_open_page(
            world,
            client,
            &format!("npc_{NPC_OID}_Script ClanMaster increase_clan_level"),
        );
    };

    let give = |world: &mut World, sp: i64, oid: i32, item_id: i32, count: i64| {
        world.objects.get_component_mut::<Player>(&3001).unwrap().sp = sp;
        world
            .objects
            .get_component_mut::<Inventory>(&3001)
            .unwrap()
            .add_item(&world.data.item_data, oid, item_id, count);
    };

    // Non-leader.
    bypass(&mut world, 2);
    assert!(
        ids_after_opcode(&drain(&mut b_rx), server_packets::opcodes::SYSTEM_MESSAGE)
            .contains(&server_packets::sm_ids::YOU_ARE_NOT_AUTHORIZED_TO_DO_THAT)
    );

    // Pending dissolution.
    world.clans.get_mut(&5000).unwrap().dissolving_expiry_time = i64::MAX;
    bypass(&mut world, 1);
    assert!(ids_after_opcode(&drain(&mut a_rx), server_packets::opcodes::SYSTEM_MESSAGE).contains(
        &server_packets::sm_ids::YOU_CANNOT_RAISE_YOUR_CLAN_LEVEL_DURING_THE_TERM_OF_DISPERSION_POSTPONEMENT
    ));
    world.clans.get_mut(&5000).unwrap().dissolving_expiry_time = 0;

    // No SP / no adena.
    bypass(&mut world, 1);
    assert!(
        ids_after_opcode(&drain(&mut a_rx), server_packets::opcodes::SYSTEM_MESSAGE).contains(
            &server_packets::sm_ids::THE_CONDITIONS_NECESSARY_TO_INCREASE_THE_CLAN_S_LEVEL_HAVE_NOT_BEEN_MET
        )
    );

    // Enough SP but only part of the 650k adena: refused, and nothing taken.
    {
        let p = world.objects.get_component_mut::<Player>(&3001).unwrap();
        p.sp = 24_000;
    }
    world
        .objects
        .get_component_mut::<Inventory>(&3001)
        .unwrap()
        .add_item(&world.data.item_data, 900_001, 57, 1_000);
    bypass(&mut world, 1);
    assert_eq!(
        world.clans[&5000].level, 0,
        "a partial payment buys nothing"
    );
    assert_eq!(adena_of(&world, 3001), 1_000, "and keeps the adena");
    assert_eq!(
        world.objects.get_component::<Player>(&3001).unwrap().sp,
        24_000
    );
    drain(&mut a_rx);

    // 0 → 1: 20k SP + 650k adena.
    world
        .objects
        .get_component_mut::<Inventory>(&3001)
        .unwrap()
        .add_item(&world.data.item_data, 900_001, 57, 699_000);
    bypass(&mut world, 1);
    assert_eq!(world.clans[&5000].level, 1);
    let p = world.objects.get_component::<Player>(&3001).unwrap();
    assert_eq!(p.sp, 4_000, "20k SP consumed");
    assert_eq!(adena_of(&world, 3001), 50_000, "650k adena consumed");
    let a_pkts = drain(&mut a_rx);
    let a_sms = ids_after_opcode(&a_pkts, server_packets::opcodes::SYSTEM_MESSAGE);
    assert!(a_sms.contains(&server_packets::sm_ids::S1_ADENA_DISAPPEARED));
    assert!(a_sms.contains(&server_packets::sm_ids::YOUR_SP_HAS_DECREASED_BY_S1));
    assert!(a_sms.contains(&server_packets::sm_ids::YOUR_CLAN_S_SKILL_LEVEL_HAS_INCREASED));
    assert!(
        a_pkts
            .iter()
            .any(|p| p[0] == server_packets::opcodes::MAGIC_SKILL_USE),
        "level-up FX"
    );
    assert!(
        ids_after_opcode(&drain(&mut b_rx), server_packets::opcodes::SYSTEM_MESSAGE)
            .contains(&server_packets::sm_ids::YOUR_CLAN_S_SKILL_LEVEL_HAS_INCREASED)
    );
    assert!(drain_db(&mut db_rx).iter().any(|c| matches!(
        c,
        db::DbCommand::UpdateClanLevel {
            clan_id: 5000,
            level: 1
        }
    )));

    // 1 → 2: 100k SP + 2.5M adena.
    give(&mut world, 100_000, 900_002, 57, 2_500_000);
    bypass(&mut world, 1);
    assert_eq!(world.clans[&5000].level, 2);
    assert_eq!(adena_of(&world, 3001), 50_000);

    // 2 → 5: SP and one proof item each.
    for (level, sp, proof) in [
        (3, 350_000, 1419),
        (4, 1_000_000, 3874),
        (5, 2_500_000, 3870),
    ] {
        give(&mut world, sp, 900_010 + level, proof, 1);
        drain(&mut a_rx);
        bypass(&mut world, 1);
        assert_eq!(world.clans[&5000].level, level);
        assert_eq!(count_of_item(&world, 3001, proof), 0, "proof {proof} taken");
        assert_eq!(world.objects.get_component::<Player>(&3001).unwrap().sp, 0);
        assert!(
            ids_after_opcode(&drain(&mut a_rx), server_packets::opcodes::SYSTEM_MESSAGE)
                .contains(&server_packets::sm_ids::S1_HAS_DISAPPEARED)
        );
    }

    // 5 → 8: reputation, and enough members.
    for (level, reputation, members) in [(6, 10_000, 30), (7, 20_000, 80), (8, 40_000, 120)] {
        world.clans.get_mut(&5000).unwrap().reputation_score = reputation + 7;
        bypass(&mut world, 1);
        assert_eq!(world.clans[&5000].level, level - 1, "too few members");
        pad_clan(&mut world, 5000, members);
        bypass(&mut world, 1);
        assert_eq!(world.clans[&5000].level, level);
        assert_eq!(world.clans[&5000].reputation_score, 7);
    }

    // Level 8 is the last one.
    drain(&mut a_rx);
    bypass(&mut world, 1);
    assert_eq!(world.clans[&5000].level, 8);
}

fn pledge_power_body(rank: i32, action: i32, privs: Option<i32>) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_i32(rank);
    w.write_i32(action);
    if let Some(p) = privs {
        w.write_i32(p);
    }
    w.into_bytes()
}

/// The rank-privilege editor: non-leader edits are ignored (answer only), the
/// leader's edit stores + persists the mask, refreshes online holders of that
/// rank, and rank 9 is clamped to the academy-bestowable subset.
#[test]
fn rank_privs_edit_and_refresh() {
    let (mut world, mut db_rx, _link_rx) = quest_test_world();
    let mut a_rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    let mut b_rx = ingame_player(&mut world, 2, 3002, 0, 0, 0);
    install_clan(&mut world, 5000, &[3001, 3002]);
    world
        .objects
        .get_component_mut::<Player>(&3002)
        .unwrap()
        .power_grade = 5;
    drain_db(&mut db_rx);
    drain(&mut a_rx);
    drain(&mut b_rx);

    // A plain member cannot edit the rights. The request is ignored.
    clans::handle_request_pledge_power(&mut world, 2, &pledge_power_body(5, 2, Some(0xFF)));
    assert!(world.clans[&5000].rank_privs.is_empty());
    assert!(
        !drain(&mut b_rx)
            .iter()
            .any(|p| p[0] == server_packets::opcodes::MANAGE_PLEDGE_POWER)
    );

    // The leader stores rank 5 → the online grade-5 member gets the mask.
    let privs = model::clan::CL_JOIN_CLAN | model::clan::CL_VIEW_WAREHOUSE;
    clans::handle_request_pledge_power(&mut world, 1, &pledge_power_body(5, 2, Some(privs)));
    assert_eq!(world.clans[&5000].rank_privs_of(5), privs);
    assert_eq!(
        world
            .objects
            .get_component::<Player>(&3002)
            .unwrap()
            .clan_privs,
        privs
    );
    assert!(drain_db(&mut db_rx)
        .iter()
        .any(|c| matches!(c, db::DbCommand::SaveClanRankPrivs { clan_id: 5000, rank: 5, privs: p } if *p == privs)));
    // broadcastClanStatus resets the clan windows.
    assert!(
        drain(&mut b_rx)
            .iter()
            .any(|p| p[0] == server_packets::opcodes::PLEDGE_SHOW_MEMBER_LIST_ALL)
    );

    // Rank 9 is clamped to the bestowable subset.
    clans::handle_request_pledge_power(&mut world, 1, &pledge_power_body(9, 2, Some(-1)));
    assert_eq!(
        world.clans[&5000].rank_privs_of(9),
        model::clan::RANK9_PRIVS_MASK
    );

    // The grade list answers all 9 ranks.
    clans::handle_request_pledge_power_grade_list(&world, 1);
    let list = drain(&mut a_rx)
        .into_iter()
        .find(|p| is_ex(p, server_packets::opcodes::PLEDGE_POWER_GRADE_LIST))
        .expect("PledgePowerGradeList");
    assert_eq!(i32::from_le_bytes([list[3], list[4], list[5], list[6]]), 9);
}

fn member_grade_body(name: &str, grade: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_string(name);
    w.write_i32(grade);
    w.into_bytes()
}

fn member_query_body(name: &str) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_i32(0);
    w.write_string(name);
    w.into_bytes()
}

/// Setting a member's power grade: CL_MANAGE_RANKS gate, leader untouchable,
/// grade + persistence + the SM 1761 broadcast; the member-detail and
/// power-info panes answer with the new rank.
#[test]
fn member_power_grade_and_info_panes() {
    let (mut world, mut db_rx, _link_rx) = quest_test_world();
    let mut a_rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    let mut b_rx = ingame_player(&mut world, 2, 3002, 0, 0, 0);
    install_clan(&mut world, 5000, &[3001, 3002]);
    world
        .objects
        .get_component_mut::<Player>(&3002)
        .unwrap()
        .power_grade = 5;
    drain_db(&mut db_rx);

    // A plain member without CL_MANAGE_RANKS cannot re-rank.
    clans::handle_request_pledge_set_member_power_grade(
        &mut world,
        2,
        &member_grade_body("P3001", 7),
    );
    assert_eq!(world.clans[&5000].member(3001).unwrap().power_grade, 1);

    // The leader cannot be re-ranked.
    clans::handle_request_pledge_set_member_power_grade(
        &mut world,
        1,
        &member_grade_body("P3001", 7),
    );
    assert_eq!(world.clans[&5000].member(3001).unwrap().power_grade, 1);

    // The leader re-ranks the member to grade 4.
    drain(&mut a_rx);
    drain(&mut b_rx);
    clans::handle_request_pledge_set_member_power_grade(
        &mut world,
        1,
        &member_grade_body("P3002", 4),
    );
    assert_eq!(world.clans[&5000].member(3002).unwrap().power_grade, 4);
    assert_eq!(
        world
            .objects
            .get_component::<Player>(&3002)
            .unwrap()
            .power_grade,
        4
    );
    assert!(
        ids_after_opcode(&drain(&mut b_rx), server_packets::opcodes::SYSTEM_MESSAGE).contains(
            &server_packets::sm_ids::CLAN_MEMBER_S1_S_PRIVILEGE_LEVEL_HAS_BEEN_CHANGED_TO_S2
        )
    );
    assert!(drain_db(&mut db_rx).iter().any(|c| matches!(
        c,
        db::DbCommand::UpdateCharPowerGrade {
            char_id: 3002,
            power_grade: 4
        }
    )));

    // The info panes reflect the new grade.
    world
        .clans
        .get_mut(&5000)
        .unwrap()
        .rank_privs
        .insert(4, 0x0A);
    clans::handle_request_pledge_member_power_info(&world, 1, &member_query_body("P3002"));
    let pkts = drain(&mut a_rx);
    let power = pkts
        .iter()
        .find(|p| is_ex(p, server_packets::opcodes::PLEDGE_RECEIVE_POWER_INFO))
        .expect("PledgeReceivePowerInfo");
    assert_eq!(
        i32::from_le_bytes([power[3], power[4], power[5], power[6]]),
        4,
        "grade in the pane"
    );
    clans::handle_request_pledge_member_info(&world, 1, &member_query_body("P3002"));
    assert!(
        drain(&mut a_rx)
            .iter()
            .any(|p| is_ex(p, server_packets::opcodes::PLEDGE_RECEIVE_MEMBER_INFO))
    );
}

/// Enter-world derives privileges from the rank table: the leader gets the
/// all-bits mask + grade 1; a member's stored `clan_privs` never wins over
/// their rank's current mask (grade defaulting to 5).
#[test]
fn enter_world_derives_privs_from_rank_table() {
    let (mut world, _db_rx, _link_rx) = quest_test_world();
    let _a = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    let _b = ingame_player(&mut world, 2, 3002, 0, 0, 0);
    install_clan(&mut world, 5000, &[3001, 3002]);
    world
        .clans
        .get_mut(&5000)
        .unwrap()
        .rank_privs
        .insert(5, 0x0C);

    // Stale stored values, as if loaded from an out-of-date characters row.
    {
        let p = world.objects.get_component_mut::<Player>(&3002).unwrap();
        p.clan_privs = 999;
        p.power_grade = 0;
        let l = world.objects.get_component_mut::<Player>(&3001).unwrap();
        l.clan_privs = 0;
        l.power_grade = 0;
    }
    clans::on_enter_world(&mut world, 1, 3001);
    clans::on_enter_world(&mut world, 2, 3002);
    let l = world.objects.get_component::<Player>(&3001).unwrap();
    assert_eq!(
        (l.clan_privs, l.power_grade),
        (model::clan::ALL_CLAN_PRIVILEGES, 1)
    );
    let p = world.objects.get_component::<Player>(&3002).unwrap();
    assert_eq!((p.clan_privs, p.power_grade), (0x0C, 5));
}

/// The leader at client 1 and a member at client 2, whose rank gives all privileges.
fn leader_and_trusted_member() -> (
    World,
    tokio::sync::mpsc::UnboundedReceiver<bytes::Bytes>,
    tokio::sync::mpsc::UnboundedReceiver<bytes::Bytes>,
) {
    let (mut world, _db_rx, _link_rx) = quest_test_world();
    let mut leader_rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    let mut member_rx = ingame_player(&mut world, 2, 3002, 0, 0, 0);
    install_clan(&mut world, 5000, &[3001, 3002]);
    world.clans.get_mut(&5000).unwrap().level = 3;
    world
        .objects
        .get_component_mut::<Player>(&3002)
        .unwrap()
        .clan_privs = model::clan::ALL_CLAN_PRIVILEGES;
    drain(&mut leader_rx);
    drain(&mut member_rx);
    (world, leader_rx, member_rx)
}

#[test]
fn a_title_has_at_most_16_plain_signs_and_the_giver_is_told() {
    let (mut world, mut leader_rx, _member_rx) = leader_and_trusted_member();
    let mut give = |title: &str| {
        let mut w = PacketWriter::new();
        w.write_string("P3002");
        w.write_string(title);
        clans::handle_request_give_nick_name(&mut world, 1, &w.into_bytes());
        let messages = ids_after_opcode(
            &drain(&mut leader_rx),
            server_packets::opcodes::SYSTEM_MESSAGE,
        );
        let member = world.objects.get_component::<Player>(&3002).unwrap();
        (member.title.clone(), messages)
    };
    let (title, messages) = give("Tower (+3) Guard");
    assert_eq!(title, "Tower (+3) Guard");
    assert!(
        messages.contains(&server_packets::sm_ids::CLAN_MEMBER_S1_S_TITLE_HAS_BEEN_CHANGED_TO_S2)
    );
    for refused in ["Seventeen letters", "Line\nbreak"] {
        let (title, messages) = give(refused);
        assert_eq!(title, "Tower (+3) Guard");
        assert!(messages.contains(&server_packets::sm_ids::NOT_WORKING_PLEASE_TRY_AGAIN_LATER));
    }
}

#[test]
fn a_rank_is_between_1_and_9() {
    let (mut world, _leader_rx, _member_rx) = leader_and_trusted_member();
    let before = world.clans[&5000].member(3002).unwrap().power_grade;
    for grade in [-1, 0, 10] {
        clans::handle_request_pledge_set_member_power_grade(
            &mut world,
            1,
            &member_grade_body("P3002", grade),
        );
        assert_eq!(world.clans[&5000].member(3002).unwrap().power_grade, before);
    }
}

#[test]
fn nobody_can_dismiss_the_clan_leader() {
    let (mut world, _leader_rx, mut member_rx) = leader_and_trusted_member();
    let mut w = PacketWriter::new();
    w.write_string("P3001");
    clans::handle_request_oust_pledge_member(&mut world, 2, &w.into_bytes());
    assert!(world.clans[&5000].member(3001).is_some());
    assert!(
        ids_after_opcode(
            &drain(&mut member_rx),
            server_packets::opcodes::SYSTEM_MESSAGE
        )
        .contains(&server_packets::sm_ids::YOU_ARE_NOT_AUTHORIZED_TO_DO_THAT)
    );
}
