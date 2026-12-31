//! The `/` commands of the client. `/loc` and `/unstuck` are tested in
//! `teleport_cmds_tests`.

use super::*;
use crate::game_loop::client::user_commands;

use crate::model::Player;
use crate::model::clan::Clan;
use crate::model::party::LootRule;

fn cmd(world: &mut World, client_id: u32, id: i32) {
    user_commands::handle_bypass_user_cmd(world, client_id, &user_cmd_body(id));
}

fn mk_clan(id: i32, name: &str, ally_id: i32, ally_name: &str) -> Clan {
    Clan {
        id,
        name: name.into(),
        leader_id: 0,
        level: 5,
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
        ally_id,
        ally_name: ally_name.into(),
        ally_penalty_expiry_time: 0,
        ally_penalty_type: 0,
        crest_id: 0,
        crest_large_id: 0,
        ally_crest_id: 0,
    }
}

/// At night the message is a different one.
#[test]
fn time_reports_the_game_clock() {
    let (mut world, ..) = test_world();
    let mut rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    drain(&mut rx);

    cmd(&mut world, 1, 77);

    let ids = ids_after_opcode(&drain(&mut rx), server_packets::opcodes::SYSTEM_MESSAGE);
    assert_eq!(ids.len(), 1, "one message");
    assert!(
        ids[0] == server_packets::sm_ids::THE_CURRENT_TIME_IS_S1_S2_IN_THE_DAY
            || ids[0] == server_packets::sm_ids::THE_CURRENT_TIME_IS_S1_S2_IN_THE_NIGHT,
        "…and it is one of the two clock strings"
    );

    // The day/night split and the clock math, on fixed instants: an in-game day
    // is 4 real hours from the epoch, and night is in-game 00:00–06:00.
    const IG_DAY_MS: i64 = 14_400_000;
    let (day_id, hour, minute) = user_commands::time_message(IG_DAY_MS / 2 + 610_000);
    assert_eq!(
        day_id,
        server_packets::sm_ids::THE_CURRENT_TIME_IS_S1_S2_IN_THE_DAY
    );
    assert_eq!((hour.as_str(), minute.as_str()), ("13", "01"));
    let (night_id, hour, _) = user_commands::time_message(60_000);
    assert_eq!(
        night_id,
        server_packets::sm_ids::THE_CURRENT_TIME_IS_S1_S2_IN_THE_NIGHT,
        "just after in-game midnight it is night"
    );
    assert_eq!(hour, "0");
}

#[test]
fn party_info_reports_the_loot_rule() {
    let (mut world, ..) = test_world();
    let mut rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    drain(&mut rx);

    cmd(&mut world, 1, 81);
    assert_eq!(
        ids_after_opcode(&drain(&mut rx), server_packets::opcodes::SYSTEM_MESSAGE),
        Vec::<i16>::new(),
        "a player without a party sees nothing"
    );

    let party_id = 7;
    world.parties.insert(
        party_id,
        model::party::Party::new(3001, LootRule::Random, 0),
    );
    world.objects.add_components(&3001, PartyRef(party_id));
    cmd(&mut world, 1, 81);
    assert_eq!(
        ids_after_opcode(&drain(&mut rx), server_packets::opcodes::SYSTEM_MESSAGE),
        vec![
            server_packets::sm_ids::PARTY_INFORMATION,
            server_packets::sm_ids::LOOTING_METHOD_RANDOM,
            server_packets::sm_ids::PARTY_LEADER_S1,
            server_packets::sm_ids::S1_2,
            server_packets::sm_ids::EMPTY_3
        ],
    );
}

/// The lists contain only the wars that one side has declared. A player without a clan gets
/// a message instead.
#[test]
fn clan_war_lists_exclude_mutual_wars() {
    use crate::model::clan::ClanWarDeclaration;

    let (mut world, ..) = test_world();
    let mut rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    drain(&mut rx);

    // No clan → "not joined in any clan".
    cmd(&mut world, 1, 88);
    assert_eq!(
        ids_after_opcode(&drain(&mut rx), server_packets::opcodes::SYSTEM_MESSAGE),
        vec![server_packets::sm_ids::NOT_JOINED_IN_ANY_CLAN]
    );

    world.clans.insert(10, mk_clan(10, "Mine", 0, ""));
    world.clans.insert(11, mk_clan(11, "Victim", 0, ""));
    world.clans.insert(12, mk_clan(12, "Mutual", 3, "TheAlly"));
    world
        .objects
        .get_component_mut::<Player>(&3001)
        .unwrap()
        .clan_id = 10;
    let war = |a: i32, b: i32| ClanWarDeclaration {
        declarer_id: a,
        target_id: b,
    };
    world.clan_wars.push(war(10, 11)); // one-directional
    world.clan_wars.push(war(10, 12)); // …and declared back below
    world.clan_wars.push(war(12, 10));

    cmd(&mut world, 1, 88);
    let ids = ids_after_opcode(&drain(&mut rx), server_packets::opcodes::SYSTEM_MESSAGE);
    assert_eq!(
        ids,
        vec![
            server_packets::sm_ids::CLANS_YOU_VE_DECLARED_WAR_ON,
            server_packets::sm_ids::S1_NO_ALLIANCE_EXISTS,
            server_packets::sm_ids::EMPTY_3
        ],
        "only the clan that hasn't declared back is listed"
    );
}

#[test]
fn clan_penalty_lists_active_penalties() {
    let (mut world, ..) = test_world();
    let mut rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    drain(&mut rx);

    cmd(&mut world, 1, 100);
    let page = drain(&mut rx)
        .iter()
        .find_map(|p| decode_npc_html(p))
        .expect("the penalty page");
    assert!(page.contains("No penalty is imposed."), "{page}");

    // A live re-join penalty shows with its expiry date.
    let expiry = commons::util::now_millis() + 86_400_000;
    world
        .objects
        .get_component_mut::<Player>(&3001)
        .unwrap()
        .clan_join_expiry_time = expiry;
    cmd(&mut world, 1, 100);
    let page = drain(&mut rx)
        .iter()
        .find_map(|p| decode_npc_html(p))
        .expect("the penalty page");
    assert!(page.contains("Unable to join a clan."), "{page}");
    assert!(
        page.contains(&commons::util::format_date(expiry)),
        "the expiry date is shown: {page}"
    );
}

/// `/olympiadstat` works only for nobles.
#[test]
fn olympiad_stat_shows_a_nobles_own_record() {
    let (mut world, ..) = test_world();
    let mut rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    drain(&mut rx);

    cmd(&mut world, 1, 109);
    assert_eq!(
        ids_after_opcode(&drain(&mut rx), server_packets::opcodes::SYSTEM_MESSAGE),
        vec![server_packets::sm_ids::THIS_COMMAND_CAN_ONLY_BE_USED_BY_A_NOBLESSE]
    );

    world
        .objects
        .get_component_mut::<Player>(&3001)
        .unwrap()
        .is_noble = true;
    cmd(&mut world, 1, 109);
    assert_eq!(
        ids_after_opcode(&drain(&mut rx), server_packets::opcodes::SYSTEM_MESSAGE),
        vec![
            server_packets::sm_ids::YOUR_CURRENT_RECORD_FOR_THIS_GRAND_OLYMPIAD_IS_S1_MATCH_ES_S2_WIN_S_AND_S3_DEFEAT_S_YOU_HAVE_EARNED_S4_OLYMPIAD_POINT_S,
        ],
    );
}

/// `/siegestatus` works only for noble clan leaders during their siege.
#[test]
fn siege_status_needs_a_noble_leader_in_a_siege() {
    let (mut world, ..) = test_world();
    let mut rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    drain(&mut rx);

    cmd(&mut world, 1, 99);
    assert_eq!(
        ids_after_opcode(&drain(&mut rx), server_packets::opcodes::SYSTEM_MESSAGE),
        vec![server_packets::sm_ids::ONLY_THE_CLAN_LEADER_MAY_ISSUE_COMMANDS],
        "a plain player is refused"
    );

    // Give the clan a running siege it is attacking.
    world.clans.insert(10, mk_clan(10, "Mine", 0, ""));
    world.data.root = crate::data::DIST_GAME.to_string();
    let mut siege = model::siege::Siege::new(1);
    siege.in_progress = true;
    siege.clans.push(model::siege::SiegeClan {
        clan_id: 10,
        kind: model::siege::SiegeClanType::Attacker,
    });
    world.sieges.insert(1, siege);
    {
        let p = world.objects.get_component_mut::<Player>(&3001).unwrap();
        p.clan_id = 10;
        p.clan_leader = true;
    }

    // The leader of a clan in the siege, but not a noble: still refused.
    cmd(&mut world, 1, 99);
    assert_eq!(
        ids_after_opcode(&drain(&mut rx), server_packets::opcodes::SYSTEM_MESSAGE),
        vec![server_packets::sm_ids::ONLY_A_CLAN_LEADER_THAT_IS_A_NOBLESSE_CAN_VIEW_THE_SIEGE_WAR_STATUS_WINDOW_DURING_A_SIEGE_WAR],
        "the noble + leader gate still refuses"
    );

    // As a noble leader the report page comes back, listing the member.
    {
        let p = world.objects.get_component_mut::<Player>(&3001).unwrap();
        p.is_noble = true;
    }
    let counts = &mut world.sieges.get_mut(&1).unwrap().kills_and_deaths;
    counts.insert(10, (7, 4));
    cmd(&mut world, 1, 99);
    let page = drain(&mut rx)
        .iter()
        .find_map(|p| decode_npc_html(p))
        .expect("the siege status page");
    assert!(page.contains("Siege Status Report"), "{page}");
    assert!(
        page.contains("Kills: 7") && page.contains("Deaths: 4"),
        "{page}"
    );
    assert!(
        page.contains("Not in the siege zone"),
        "the online member is listed, outside the zone: {page}"
    );

    world.sieges.get_mut(&1).unwrap().in_progress = false;
    cmd(&mut world, 1, 99);
    assert_eq!(
        ids_after_opcode(&drain(&mut rx), server_packets::opcodes::SYSTEM_MESSAGE),
        vec![server_packets::sm_ids::YOU_CAN_ONLY_USE_THAT_DURING_A_SIEGE_WAR]
    );
}

#[test]
fn a_clan_without_wars_is_told_so() {
    let (mut world, ..) = test_world();
    let mut rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    world.clans.insert(10, mk_clan(10, "Mine", 0, ""));
    let player = world.objects.get_component_mut::<Player>(&3001);
    player.unwrap().clan_id = 10;
    for (command, message_id) in [
        (88, server_packets::sm_ids::THERE_ARE_NO_CLANS_THAT_YOUR_CLAN_HAS_DECLARED_WAR_AGAINST),
        (89, server_packets::sm_ids::ALL_IS_WELL_THERE_ARE_NO_CLANS_THAT_HAVE_DECLARED_WAR_AGAINST_YOUR_CLAN),
        (90, server_packets::sm_ids::YOU_ARE_NOT_INVOLVED_IN_A_CLAN_WAR_2),
    ] {
        drain(&mut rx);
        cmd(&mut world, 1, command);
        assert_eq!(
            ids_after_opcode(&drain(&mut rx), server_packets::opcodes::SYSTEM_MESSAGE),
            vec![message_id]
        );
    }
}

#[test]
fn clan_penalty_lists_the_penalties_of_the_clan() {
    let (mut world, ..) = test_world();
    let mut rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    let tomorrow = commons::util::now_millis() + 86_400_000;
    let mut clan = mk_clan(10, "Mine", 0, "");
    clan.ally_penalty_type = model::clan::ALLY_PENALTY_TYPE_DISMISS_CLAN;
    clan.ally_penalty_expiry_time = tomorrow;
    clan.dissolving_expiry_time = tomorrow;
    clan.castle_id = 1;
    world.clans.insert(10, clan);
    let player = world.objects.get_component_mut::<Player>(&3001);
    player.unwrap().clan_id = 10;
    drain(&mut rx);
    cmd(&mut world, 1, 100);
    let page = drain(&mut rx).iter().find_map(|p| decode_npc_html(p));
    let page = page.expect("the penalty page");
    for penalty in [
        "Unable to invite a new alliance member.",
        "The request to dissolve the clan",
        "Unable to dissolve a clan.",
    ] {
        assert!(page.contains(penalty), "{penalty}: {page}");
    }
    assert!(!page.contains("No penalty"), "{page}");
}

#[test]
fn a_prisoner_cannot_escape_with_unstuck() {
    let (mut world, ..) = test_world();
    let mut rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    world
        .objects
        .get_component_mut::<Player>(&3001)
        .unwrap()
        .jailed = true;
    drain(&mut rx);
    cmd(&mut world, 1, 52);
    assert_eq!(
        ids_after_opcode(&drain(&mut rx), server_packets::opcodes::SYSTEM_MESSAGE),
        vec![server_packets::sm_ids::AT_THE_CURRENT_TIME_THE_UNSTUCK_COMMAND_CANNOT_BE_USED_PLEASE_SEND_IN_A_PETITION]
    );
}
