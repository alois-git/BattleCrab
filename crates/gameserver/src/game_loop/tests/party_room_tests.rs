//! Party matching: the waiting list, creating and editing rooms, and joining them.

use super::*;

use crate::model::components::social::InMatchingRoom;
use crate::model::matching_room::MatchingMemberType;
use crate::network::server_packets::opcodes;
use crate::network::server_packets::sm_ids;

/// `RequestPartyMatchConfig` body: page, location, level-filter.
fn match_config_body(page: i32, location: i32, level_filter: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_i32(page);
    w.write_i32(location);
    w.write_i32(level_filter);
    w.into_bytes()
}

/// `RequestPartyMatchList` body: room id, max members, min/max level, loot, title.
fn match_list_body(
    room_id: i32,
    max_members: i32,
    min_level: i32,
    max_level: i32,
    loot: i32,
    title: &str,
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_i32(room_id);
    w.write_i32(max_members);
    w.write_i32(min_level);
    w.write_i32(max_level);
    w.write_i32(loot);
    w.write_string(title);
    w.into_bytes()
}

/// The body of `RequestListPartyMatchingWaitingRoom`: page, minimum and maximum level, and
/// mode. Mode 1 lists the waiting players and 0 gives an empty list.
fn waiting_list_body(page: i32, min_level: i32, max_level: i32, mode: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_i32(page);
    w.write_i32(min_level);
    w.write_i32(max_level);
    w.write_i32(mode);
    w.into_bytes()
}

fn open_board(world: &mut World, client_id: u32) {
    on_packet(
        world,
        client_id,
        [
            vec![cop::REQUEST_PARTY_MATCH_CONFIG],
            match_config_body(1, -1, 1),
        ]
        .concat(),
    );
}

fn create_room(world: &mut World, client_id: u32, min: i32, max: i32, cap: i32, title: &str) {
    on_packet(
        world,
        client_id,
        [
            vec![cop::REQUEST_PARTY_MATCH_LIST],
            match_list_body(0, cap, min, max, 0, title),
        ]
        .concat(),
    );
}

/// Reads `ListPartyWating` as `(room count, [(room id, title, leader)])`. Each room has its
/// id, title, location, minimum and maximum level, member limit, member count and leader.
fn parse_room_list(p: &[u8]) -> (i32, Vec<(i32, String, String)>) {
    assert_eq!(p[0], opcodes::PARTY_MATCH_LIST);
    let mut r = commons::network::PacketReader::new(&p[1..]);
    let any = r.read_i32().unwrap();
    let count = r.read_i32().unwrap();
    assert_eq!(any, i32::from(count > 0), "the leading any-rooms flag");
    let mut rooms = Vec::new();
    for _ in 0..count {
        let id = r.read_i32().unwrap();
        let title = r.read_string().unwrap();
        let _location = r.read_i32().unwrap();
        let _min = r.read_i32().unwrap();
        let _max = r.read_i32().unwrap();
        let _cap = r.read_i32().unwrap();
        let _members = r.read_i32().unwrap();
        let leader = r.read_string().unwrap();
        rooms.push((id, title, leader));
    }
    (count, rooms)
}

/// Reads `ExListPartyMatchingWaitingRoom` as `(count, names)`. The body has a page number,
/// the count, and the name, class and level of each player.
fn parse_waiting_list(p: &[u8]) -> (i32, Vec<String>) {
    assert_eq!(p[0], opcodes::EX);
    assert_eq!(
        i16::from_le_bytes([p[1], p[2]]),
        opcodes::EX_LIST_PARTY_MATCHING_WAITING_ROOM
    );
    let mut r = commons::network::PacketReader::new(&p[3..]);
    let _page = r.read_i32().unwrap();
    let count = r.read_i32().unwrap();
    let mut names = Vec::new();
    for _ in 0..count {
        names.push(r.read_string().unwrap());
        r.read_i32().unwrap(); // class
        r.read_i32().unwrap(); // level
    }
    (count, names)
}

/// Reads `ExPartyRoomMember` as `(mode, [(object id, type)])`. The mode is 1 for a new
/// room, 0 for joining and 2 for opening the window again.
fn parse_room_members(p: &[u8]) -> (i32, Vec<(i32, i32)>) {
    assert_eq!(p[0], opcodes::EX);
    assert_eq!(
        i16::from_le_bytes([p[1], p[2]]),
        opcodes::EX_PARTY_ROOM_MEMBER
    );
    let mut r = commons::network::PacketReader::new(&p[3..]);
    let recipient_type = r.read_i32().unwrap();
    let count = r.read_i32().unwrap();
    let mut members = Vec::new();
    for _ in 0..count {
        let oid = r.read_i32().unwrap();
        r.read_string().unwrap(); // name
        r.read_i32().unwrap(); // class
        r.read_i32().unwrap(); // level
        r.read_i32().unwrap(); // location
        let mtype = r.read_i32().unwrap();
        r.read_i32().unwrap(); // instance data
        members.push((oid, mtype));
    }
    (recipient_type, members)
}

#[test]
fn opening_the_board_registers_the_player_as_looking_for_party() {
    let (mut world, ..) = test_world();
    let mut rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    drain(&mut rx);

    assert!(!world.matching_rooms.is_waiting(3001));
    open_board(&mut world, 1);

    assert!(
        world.matching_rooms.is_waiting(3001),
        "RequestPartyMatchConfig is Java's only LFP-registration entry point"
    );
    let pkts = drain(&mut rx);
    let list = pkts
        .iter()
        .find(|p| p[0] == opcodes::PARTY_MATCH_LIST)
        .expect("the board answers with the room list");
    assert_eq!(parse_room_list(list).0, 0, "no rooms exist yet");
}

#[test]
fn a_party_member_who_is_not_the_leader_cannot_browse() {
    let (mut world, ..) = test_world();
    let mut leader_rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    let mut member_rx = ingame_player(&mut world, 2, 3002, 0, 0, 0);
    make_party(&mut world, &[3001, 3002], LootRule::FindersKeepers);
    drain(&mut leader_rx);
    drain(&mut member_rx);

    open_board(&mut world, 2);
    assert_eq!(
        ids_after_opcode(&drain(&mut member_rx), opcodes::SYSTEM_MESSAGE),
        vec![sm_ids::THE_LIST_OF_PARTY_ROOMS_CAN_ONLY_BE_VIEWED_BY_A_PERSON_WHO_HAS_NOT_JOINED_A_PARTY_OR_WHO_IS_CURRENTLY_THE_LEADER_OF_A_PARTY]
    );
    assert!(!world.matching_rooms.is_waiting(3002));

    // The leader may browse.
    open_board(&mut world, 1);
    assert!(world.matching_rooms.is_waiting(3001));
}

#[test]
fn exit_waiting_room_deregisters() {
    let (mut world, ..) = test_world();
    let mut rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    drain(&mut rx);
    open_board(&mut world, 1);
    assert!(world.matching_rooms.is_waiting(3001));

    on_packet(
        &mut world,
        1,
        ex_packet(
            cp::ex_opcodes::REQUEST_EXIT_PARTY_MATCHING_WAITING_ROOM,
            &[],
        ),
    );
    assert!(!world.matching_rooms.is_waiting(3001));
}

#[test]
fn creating_a_room_leaves_the_waiting_list_and_sends_the_room_windows() {
    let (mut world, ..) = test_world();
    let mut rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    set_level(&mut world, 3001, 40);
    drain(&mut rx);
    open_board(&mut world, 1);
    drain(&mut rx);

    create_room(&mut world, 1, 20, 60, 9, "hunting");

    let room_id = world
        .matching_rooms
        .room_id_of(3001)
        .expect("the creator leads the new room");
    let room = world.matching_rooms.get(room_id).unwrap();
    assert_eq!(room.title, "hunting");
    assert_eq!((room.min_level, room.max_level), (20, 60));
    assert_eq!(room.max_members, 9);
    assert_eq!(room.all_members(), vec![3001]);
    assert!(
        !world.matching_rooms.is_waiting(3001),
        "a room leader is no longer looking for a party"
    );

    let pkts = drain(&mut rx);
    assert!(has_opcode(&pkts, opcodes::PARTY_MATCH_DETAIL));
    assert!(
        !has_opcode(&pkts, opcodes::PARTY_MATCH_LIST),
        "sends no room list on creation"
    );
    assert!(ids_after_opcode(&pkts, opcodes::EX).contains(&opcodes::EX_PARTY_ROOM_MEMBER));
    assert_eq!(
        ids_after_opcode(&pkts, opcodes::SYSTEM_MESSAGE),
        vec![sm_ids::A_PARTY_ROOM_HAS_BEEN_CREATED]
    );

    // The creator is the room's owner (type 1) in its own member list, sent
    // in creation mode (1).
    let members = pkts
        .iter()
        .find(|p| is_ex(p, opcodes::EX_PARTY_ROOM_MEMBER))
        .map(|p| parse_room_members(p))
        .unwrap();
    assert_eq!(members.0, 1, "creation mode");
    assert_eq!(
        members.1,
        vec![(3001, MatchingMemberType::PartyLeader.id())]
    );
}

#[test]
fn a_second_player_sees_the_room_in_the_list() {
    let (mut world, ..) = test_world();
    let mut a_rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    let mut b_rx = ingame_player(&mut world, 2, 3002, 0, 0, 0);
    set_level(&mut world, 3001, 40);
    set_level(&mut world, 3002, 40);
    drain(&mut a_rx);
    drain(&mut b_rx);

    create_room(&mut world, 1, 20, 60, 9, "hunting");
    drain(&mut b_rx);

    open_board(&mut world, 2);
    let pkts = drain(&mut b_rx);
    let (total, rooms) = parse_room_list(
        pkts.iter()
            .find(|p| p[0] == opcodes::PARTY_MATCH_LIST)
            .unwrap(),
    );
    assert_eq!(total, 1);
    assert_eq!(rooms.len(), 1);
    assert_eq!(rooms[0].1, "hunting");
    assert_eq!(rooms[0].2, "P3001", "the leader's name is carried");
}

#[test]
fn my_level_range_filter_hides_rooms_that_do_not_span_the_browser() {
    // With limit 0, only the rooms for the player's own level are listed.
    let (mut world, ..) = test_world();
    let mut a_rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    let mut b_rx = ingame_player(&mut world, 2, 3002, 0, 0, 0);
    let mut c_rx = ingame_player(&mut world, 3, 3003, 0, 0, 0);
    set_level(&mut world, 3001, 40);
    set_level(&mut world, 3002, 70);
    set_level(&mut world, 3003, 40);
    drain(&mut a_rx);
    drain(&mut b_rx);
    drain(&mut c_rx);

    create_room(&mut world, 1, 20, 60, 9, "low"); // spans 40
    create_room(&mut world, 2, 65, 80, 9, "high"); // does not
    drain(&mut c_rx);

    // level_filter 0 = MY_LEVEL_RANGE
    on_packet(
        &mut world,
        3,
        [
            vec![cop::REQUEST_PARTY_MATCH_CONFIG],
            match_config_body(1, -1, 0),
        ]
        .concat(),
    );
    let pkts = drain(&mut c_rx);
    let (total, rooms) = parse_room_list(
        pkts.iter()
            .find(|p| p[0] == opcodes::PARTY_MATCH_LIST)
            .unwrap(),
    );
    assert_eq!(total, 1, "only the room whose band contains level 40");
    assert_eq!(rooms[0].1, "low");

    // ALL shows both.
    open_board(&mut world, 3);
    let pkts = drain(&mut c_rx);
    let (total, _) = parse_room_list(
        pkts.iter()
            .find(|p| p[0] == opcodes::PARTY_MATCH_LIST)
            .unwrap(),
    );
    assert_eq!(total, 2);
}

#[test]
fn the_leader_can_edit_the_room_and_everyone_gets_the_new_info() {
    let (mut world, ..) = test_world();
    let mut rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    set_level(&mut world, 3001, 40);
    drain(&mut rx);
    create_room(&mut world, 1, 20, 60, 9, "hunting");
    let room_id = world.matching_rooms.room_id_of(3001).unwrap();
    drain(&mut rx);

    on_packet(
        &mut world,
        1,
        [
            vec![cop::REQUEST_PARTY_MATCH_LIST],
            match_list_body(room_id, 5, 30, 45, 2, "renamed"),
        ]
        .concat(),
    );

    let room = world.matching_rooms.get(room_id).unwrap();
    assert_eq!(room.title, "renamed");
    assert_eq!((room.min_level, room.max_level), (30, 45));
    assert_eq!(room.max_members, 5);
    assert_eq!(room.loot, 2);
    assert!(has_opcode(&drain(&mut rx), opcodes::PARTY_MATCH_DETAIL));
    assert_eq!(
        world.matching_rooms.rooms.len(),
        1,
        "editing must not create a second room"
    );
}

#[test]
fn a_non_leader_cannot_edit_the_room() {
    let (mut world, ..) = test_world();
    let mut a_rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    let mut b_rx = ingame_player(&mut world, 2, 3002, 0, 0, 0);
    set_level(&mut world, 3001, 40);
    set_level(&mut world, 3002, 40);
    drain(&mut a_rx);
    drain(&mut b_rx);
    create_room(&mut world, 1, 20, 60, 9, "hunting");
    let room_id = world.matching_rooms.room_id_of(3001).unwrap();
    world
        .matching_rooms
        .get_mut(room_id)
        .unwrap()
        .members
        .push(3002);

    on_packet(
        &mut world,
        2,
        [
            vec![cop::REQUEST_PARTY_MATCH_LIST],
            match_list_body(room_id, 5, 30, 45, 2, "hijacked"),
        ]
        .concat(),
    );
    assert_eq!(world.matching_rooms.get(room_id).unwrap().title, "hunting");
}

#[test]
fn browsing_the_waiting_list_filters_by_level() {
    // The list is filtered by level only and never contains the player who asks.
    let (mut world, ..) = test_world();
    let mut a_rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    let mut b_rx = ingame_player(&mut world, 2, 3002, 0, 0, 0);
    let mut c_rx = ingame_player(&mut world, 3, 3003, 0, 0, 0);
    set_level(&mut world, 3001, 40);
    set_level(&mut world, 3002, 70);
    set_level(&mut world, 3003, 40);
    drain(&mut a_rx);
    drain(&mut b_rx);
    drain(&mut c_rx);
    for cid in [1, 2, 3] {
        open_board(&mut world, cid);
    }
    drain(&mut a_rx);

    // Level band 1..=50 keeps 3003 (3001 is the requester).
    on_packet(
        &mut world,
        1,
        ex_packet(
            cp::ex_opcodes::REQUEST_LIST_PARTY_MATCHING_WAITING_ROOM,
            &waiting_list_body(1, 1, 50, 1),
        ),
    );
    let (total, names) = parse_waiting_list(&drain(&mut a_rx)[0]);
    assert_eq!(total, 1);
    assert_eq!(names, vec!["P3003"]);

    // A wider band takes in 3002 too.
    on_packet(
        &mut world,
        1,
        ex_packet(
            cp::ex_opcodes::REQUEST_LIST_PARTY_MATCHING_WAITING_ROOM,
            &waiting_list_body(1, 1, 80, 1),
        ),
    );
    let (_, mut names) = parse_waiting_list(&drain(&mut a_rx)[0]);
    names.sort();
    assert_eq!(names, vec!["P3002", "P3003"]);

    // Mode 0 is the empty form.
    on_packet(
        &mut world,
        1,
        ex_packet(
            cp::ex_opcodes::REQUEST_LIST_PARTY_MATCHING_WAITING_ROOM,
            &waiting_list_body(1, 1, 80, 0),
        ),
    );
    assert_eq!(parse_waiting_list(&drain(&mut a_rx)[0]), (0, vec![]));
}

// ---------------------------------------------------------------------------
// Slice 2 — join, leave, kick, disband, invite
// ---------------------------------------------------------------------------

/// `RequestPartyMatchDetail`: the room id, then three numbers that the server ignores.
fn join_room(world: &mut World, client_id: u32, room_id: i32, location: i32, level: i32) {
    let mut w = PacketWriter::new();
    w.write_i32(room_id);
    w.write_i32(location);
    w.write_i32(level);
    w.write_i32(0);
    on_packet(
        world,
        client_id,
        [vec![cop::REQUEST_PARTY_MATCH_DETAIL], w.into_bytes()].concat(),
    );
}

fn two_player_room(world: &mut World) -> i32 {
    create_room(world, 1, 1, 80, 9, "hunting");
    let room_id = world.matching_rooms.room_id_of(3001).unwrap();
    join_room(world, 2, room_id, -1, 40);
    room_id
}

#[test]
fn joining_a_room_notifies_both_sides() {
    let (mut world, ..) = test_world();
    let mut a_rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    let mut b_rx = ingame_player(&mut world, 2, 3002, 0, 0, 0);
    set_level(&mut world, 3001, 40);
    set_level(&mut world, 3002, 40);
    drain(&mut a_rx);
    drain(&mut b_rx);

    create_room(&mut world, 1, 20, 60, 9, "hunting");
    let room_id = world.matching_rooms.room_id_of(3001).unwrap();
    open_board(&mut world, 2);
    drain(&mut a_rx);
    drain(&mut b_rx);

    join_room(&mut world, 2, room_id, -1, 40);

    let room = world.matching_rooms.get(room_id).unwrap();
    assert_eq!(room.all_members(), vec![3001, 3002]);
    assert!(
        !world.matching_rooms.is_waiting(3002),
        "joining leaves the looking-for-party list"
    );
    assert!(world.objects.has_component::<InMatchingRoom>(&3002));

    // The leader is told someone entered and gets a refreshed member list.
    let a_pkts = drain(&mut a_rx);
    assert!(
        ids_after_opcode(&a_pkts, opcodes::SYSTEM_MESSAGE)
            .contains(&sm_ids::S1_HAS_ENTERED_THE_PARTY_ROOM)
    );
    assert!(ids_after_opcode(&a_pkts, opcodes::EX).contains(&opcodes::EX_MANAGE_PARTY_ROOM_MEMBER));

    // The joiner gets the room window + the member list, listed as a plain
    // waiting player (they are not in the leader's party).
    let b_pkts = drain(&mut b_rx);
    assert!(has_opcode(&b_pkts, opcodes::PARTY_MATCH_DETAIL));
    let (recipient_type, members) = b_pkts
        .iter()
        .find(|p| is_ex(p, opcodes::EX_PARTY_ROOM_MEMBER))
        .map(|p| parse_room_members(p))
        .unwrap();
    assert_eq!(recipient_type, 0, "joining mode");
    assert_eq!(
        members,
        vec![
            (3001, MatchingMemberType::PartyLeader.id()),
            (3002, MatchingMemberType::WaitingPlayer.id()),
        ]
    );
}

#[test]
fn a_joiner_outside_the_level_band_is_refused() {
    let (mut world, ..) = test_world();
    let mut a_rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    let mut b_rx = ingame_player(&mut world, 2, 3002, 0, 0, 0);
    set_level(&mut world, 3001, 40);
    set_level(&mut world, 3002, 75);
    drain(&mut a_rx);
    drain(&mut b_rx);
    create_room(&mut world, 1, 20, 60, 9, "hunting");
    let room_id = world.matching_rooms.room_id_of(3001).unwrap();
    drain(&mut b_rx);

    join_room(&mut world, 2, room_id, -1, 75);

    assert_eq!(
        world.matching_rooms.get(room_id).unwrap().all_members(),
        vec![3001]
    );
    assert_eq!(
        ids_after_opcode(&drain(&mut b_rx), opcodes::SYSTEM_MESSAGE),
        vec![sm_ids::YOU_DO_NOT_MEET_THE_REQUIREMENTS_TO_ENTER_THAT_PARTY_ROOM]
    );
}

#[test]
fn a_full_room_takes_no_more_members() {
    let (mut world, ..) = test_world();
    let mut a_rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    let mut b_rx = ingame_player(&mut world, 2, 3002, 0, 0, 0);
    let mut c_rx = ingame_player(&mut world, 3, 3003, 0, 0, 0);
    for oid in [3001, 3002, 3003] {
        set_level(&mut world, oid, 40);
    }
    drain(&mut a_rx);
    drain(&mut b_rx);
    drain(&mut c_rx);

    create_room(&mut world, 1, 1, 80, 2, "duo"); // cap 2, leader included
    let room_id = world.matching_rooms.room_id_of(3001).unwrap();
    join_room(&mut world, 2, room_id, -1, 40);
    join_room(&mut world, 3, room_id, -1, 40);

    assert_eq!(
        world.matching_rooms.get(room_id).unwrap().all_members(),
        vec![3001, 3002]
    );
}

#[test]
fn withdrawing_closes_the_room_window_and_tells_the_rest() {
    let (mut world, ..) = test_world();
    let mut a_rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    let mut b_rx = ingame_player(&mut world, 2, 3002, 0, 0, 0);
    set_level(&mut world, 3001, 40);
    set_level(&mut world, 3002, 40);
    drain(&mut a_rx);
    drain(&mut b_rx);
    let room_id = two_player_room(&mut world);
    drain(&mut a_rx);
    drain(&mut b_rx);

    on_packet(
        &mut world,
        2,
        ex_packet(
            cp::ex_opcodes::REQUEST_WITHDRAW_PARTY_ROOM,
            &int_body(room_id),
        ),
    );

    assert_eq!(
        world.matching_rooms.get(room_id).unwrap().all_members(),
        vec![3001]
    );
    assert!(
        !world.matching_rooms.is_waiting(3002),
        "`RequestWithdrawPartyRoom` does not re-register the leaver"
    );
    assert!(!world.objects.has_component::<InMatchingRoom>(&3002));

    let b_pkts = drain(&mut b_rx);
    assert!(
        ids_after_opcode(&b_pkts, opcodes::SYSTEM_MESSAGE)
            .contains(&sm_ids::YOU_HAVE_EXITED_FROM_THE_PARTY_ROOM)
    );
    assert!(ids_after_opcode(&b_pkts, opcodes::EX).contains(&opcodes::EX_CLOSE_PARTY_ROOM));
    assert!(
        ids_after_opcode(&drain(&mut a_rx), opcodes::SYSTEM_MESSAGE)
            .contains(&sm_ids::S1_HAS_LEFT_THE_PARTY_ROOM)
    );
}

#[test]
fn the_leader_can_kick_a_member() {
    let (mut world, ..) = test_world();
    let mut a_rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    let mut b_rx = ingame_player(&mut world, 2, 3002, 0, 0, 0);
    set_level(&mut world, 3001, 40);
    set_level(&mut world, 3002, 40);
    drain(&mut a_rx);
    drain(&mut b_rx);
    let room_id = two_player_room(&mut world);
    drain(&mut a_rx);
    drain(&mut b_rx);

    on_packet(
        &mut world,
        1,
        ex_packet(
            cp::ex_opcodes::REQUEST_OUST_FROM_PARTY_ROOM,
            &int_body(3002),
        ),
    );

    assert_eq!(
        world.matching_rooms.get(room_id).unwrap().all_members(),
        vec![3001]
    );
    assert!(
        ids_after_opcode(&drain(&mut b_rx), opcodes::SYSTEM_MESSAGE)
            .contains(&sm_ids::YOU_HAVE_BEEN_OUSTED_FROM_THE_PARTY_ROOM)
    );
    assert!(
        ids_after_opcode(&drain(&mut a_rx), opcodes::SYSTEM_MESSAGE)
            .contains(&sm_ids::S1_HAS_LEFT_THE_PARTY_ROOM)
    );
    assert!(
        world.matching_rooms.is_waiting(3002),
        "an ousted member is put back on the waiting list"
    );
}

#[test]
fn a_member_cannot_kick_and_a_partymate_cannot_be_kicked() {
    let (mut world, ..) = test_world();
    let mut a_rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    let mut b_rx = ingame_player(&mut world, 2, 3002, 0, 0, 0);
    set_level(&mut world, 3001, 40);
    set_level(&mut world, 3002, 40);
    drain(&mut a_rx);
    drain(&mut b_rx);
    let room_id = two_player_room(&mut world);

    // A non-leader kicking is ignored outright.
    on_packet(
        &mut world,
        2,
        ex_packet(
            cp::ex_opcodes::REQUEST_OUST_FROM_PARTY_ROOM,
            &int_body(3001),
        ),
    );
    assert_eq!(
        world.matching_rooms.get(room_id).unwrap().all_members(),
        vec![3001, 3002]
    );

    // The leader cannot remove a member of their own party from the room.
    make_party(&mut world, &[3001, 3002], LootRule::FindersKeepers);
    drain(&mut a_rx);
    on_packet(
        &mut world,
        1,
        ex_packet(
            cp::ex_opcodes::REQUEST_OUST_FROM_PARTY_ROOM,
            &int_body(3002),
        ),
    );
    assert_eq!(
        world.matching_rooms.get(room_id).unwrap().all_members(),
        vec![3001, 3002],
        "a party-mate must be removed through the party UI"
    );
    assert!(
        ids_after_opcode(&drain(&mut a_rx), opcodes::SYSTEM_MESSAGE)
            .contains(&sm_ids::YOU_CANNOT_DISMISS_A_PARTY_MEMBER_BY_FORCE)
    );
}

#[test]
fn the_leader_can_disband_the_room() {
    let (mut world, ..) = test_world();
    let mut a_rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    let mut b_rx = ingame_player(&mut world, 2, 3002, 0, 0, 0);
    set_level(&mut world, 3001, 40);
    set_level(&mut world, 3002, 40);
    drain(&mut a_rx);
    drain(&mut b_rx);
    let room_id = two_player_room(&mut world);
    drain(&mut a_rx);
    drain(&mut b_rx);

    let mut w = PacketWriter::new();
    w.write_i32(room_id);
    w.write_i32(0);
    on_packet(
        &mut world,
        1,
        ex_packet(cp::ex_opcodes::REQUEST_DISMISS_PARTY_ROOM, &w.into_bytes()),
    );

    assert!(world.matching_rooms.rooms.is_empty());
    for (rx, oid) in [(&mut a_rx, 3001), (&mut b_rx, 3002)] {
        let pkts = drain(rx);
        assert!(
            ids_after_opcode(&pkts, opcodes::SYSTEM_MESSAGE)
                .contains(&sm_ids::THE_PARTY_ROOM_HAS_BEEN_DISBANDED)
        );
        assert!(ids_after_opcode(&pkts, opcodes::EX).contains(&opcodes::EX_CLOSE_PARTY_ROOM));
        assert!(
            !world.matching_rooms.is_waiting(oid),
            "`deleteRoom` does not re-register anyone"
        );
        assert!(!world.objects.has_component::<InMatchingRoom>(&oid));
    }
}

#[test]
fn a_non_leader_cannot_disband() {
    let (mut world, ..) = test_world();
    let mut a_rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    let mut b_rx = ingame_player(&mut world, 2, 3002, 0, 0, 0);
    set_level(&mut world, 3001, 40);
    set_level(&mut world, 3002, 40);
    drain(&mut a_rx);
    drain(&mut b_rx);
    let room_id = two_player_room(&mut world);

    let mut w = PacketWriter::new();
    w.write_i32(room_id);
    w.write_i32(0);
    on_packet(
        &mut world,
        2,
        ex_packet(cp::ex_opcodes::REQUEST_DISMISS_PARTY_ROOM, &w.into_bytes()),
    );
    assert_eq!(world.matching_rooms.rooms.len(), 1);
}

#[test]
fn the_leader_leaving_promotes_the_next_member_and_announces_it() {
    let (mut world, ..) = test_world();
    let mut a_rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    let mut b_rx = ingame_player(&mut world, 2, 3002, 0, 0, 0);
    set_level(&mut world, 3001, 40);
    set_level(&mut world, 3002, 40);
    drain(&mut a_rx);
    drain(&mut b_rx);
    let room_id = two_player_room(&mut world);
    drain(&mut b_rx);

    on_packet(
        &mut world,
        1,
        ex_packet(
            cp::ex_opcodes::REQUEST_WITHDRAW_PARTY_ROOM,
            &int_body(room_id),
        ),
    );

    let room = world.matching_rooms.get(room_id).unwrap();
    assert_eq!(room.leader, 3002);
    assert_eq!(room.all_members(), vec![3002]);
    assert!(
        ids_after_opcode(&drain(&mut b_rx), opcodes::SYSTEM_MESSAGE)
            .contains(&sm_ids::THE_LEADER_OF_THE_PARTY_ROOM_HAS_CHANGED)
    );
}

#[test]
fn a_solo_leader_leaving_deletes_the_room_without_a_leader_change_message() {
    // A room is deleted when its owner leaves it as the last member.
    let (mut world, ..) = test_world();
    let mut rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    set_level(&mut world, 3001, 40);
    drain(&mut rx);
    create_room(&mut world, 1, 1, 80, 9, "solo");
    let room_id = world.matching_rooms.room_id_of(3001).unwrap();
    drain(&mut rx);

    on_packet(
        &mut world,
        1,
        ex_packet(
            cp::ex_opcodes::REQUEST_WITHDRAW_PARTY_ROOM,
            &int_body(room_id),
        ),
    );

    assert!(world.matching_rooms.rooms.is_empty());
    let sms = ids_after_opcode(&drain(&mut rx), opcodes::SYSTEM_MESSAGE);
    assert!(sms.contains(&sm_ids::YOU_HAVE_EXITED_FROM_THE_PARTY_ROOM));
    assert!(!sms.contains(&sm_ids::THE_LEADER_OF_THE_PARTY_ROOM_HAS_CHANGED));
}

#[test]
fn inviting_a_player_and_accepting_puts_them_in_the_room() {
    let (mut world, ..) = test_world();
    let mut a_rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    let mut b_rx = ingame_player(&mut world, 2, 3002, 0, 0, 0);
    set_level(&mut world, 3001, 40);
    set_level(&mut world, 3002, 40);
    drain(&mut a_rx);
    drain(&mut b_rx);
    create_room(&mut world, 1, 1, 80, 9, "hunting");
    let room_id = world.matching_rooms.room_id_of(3001).unwrap();
    drain(&mut a_rx);
    drain(&mut b_rx);

    on_packet(
        &mut world,
        1,
        ex_packet(
            cp::ex_opcodes::REQUEST_ASK_JOIN_PARTY_ROOM,
            &name_body("P3002"),
        ),
    );
    let b_pkts = drain(&mut b_rx);
    let ask = b_pkts
        .iter()
        .find(|p| is_ex(p, opcodes::EX_ASK_JOIN_PARTY_ROOM))
        .expect("the invitation dialog");
    let mut r = commons::network::PacketReader::new(&ask[3..]);
    assert_eq!(r.read_string().unwrap(), "P3001");
    assert_eq!(r.remaining(), 0, "carries only the inviter name");
    assert!(world.objects.has_component::<PendingRequest>(&3002));

    on_packet(
        &mut world,
        2,
        ex_packet(cp::ex_opcodes::ANSWER_JOIN_PARTY_ROOM, &int_body(1)),
    );
    assert_eq!(
        world.matching_rooms.get(room_id).unwrap().all_members(),
        vec![3001, 3002]
    );
    assert!(
        !world.objects.has_component::<PendingRequest>(&3002),
        "the request slot is released on both sides"
    );
    assert!(!world.objects.has_component::<PendingRequest>(&3001));
}

#[test]
fn declining_an_invitation_tells_the_inviter_and_frees_both_slots() {
    let (mut world, ..) = test_world();
    let mut a_rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    let mut b_rx = ingame_player(&mut world, 2, 3002, 0, 0, 0);
    set_level(&mut world, 3001, 40);
    set_level(&mut world, 3002, 40);
    drain(&mut a_rx);
    drain(&mut b_rx);
    create_room(&mut world, 1, 1, 80, 9, "hunting");
    let room_id = world.matching_rooms.room_id_of(3001).unwrap();

    on_packet(
        &mut world,
        1,
        ex_packet(
            cp::ex_opcodes::REQUEST_ASK_JOIN_PARTY_ROOM,
            &name_body("P3002"),
        ),
    );
    drain(&mut a_rx);
    on_packet(
        &mut world,
        2,
        ex_packet(cp::ex_opcodes::ANSWER_JOIN_PARTY_ROOM, &int_body(0)),
    );

    assert_eq!(
        world.matching_rooms.get(room_id).unwrap().all_members(),
        vec![3001]
    );
    assert!(
        ids_after_opcode(&drain(&mut a_rx), opcodes::SYSTEM_MESSAGE).contains(
            &sm_ids::THE_RECIPIENT_OF_YOUR_INVITATION_DID_NOT_ACCEPT_THE_PARTY_MATCHING_INVITATION
        )
    );
    assert!(!world.objects.has_component::<PendingRequest>(&3001));
    assert!(!world.objects.has_component::<PendingRequest>(&3002));
}

#[test]
fn accepting_an_invitation_from_a_roomless_inviter_joins_nothing() {
    // The invitation is sent even if the inviter has no room. Accepting it then does
    // nothing.
    let (mut world, ..) = test_world();
    let mut a_rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    let mut b_rx = ingame_player(&mut world, 2, 3002, 0, 0, 0);
    drain(&mut a_rx);
    drain(&mut b_rx);

    on_packet(
        &mut world,
        1,
        ex_packet(
            cp::ex_opcodes::REQUEST_ASK_JOIN_PARTY_ROOM,
            &name_body("P3002"),
        ),
    );
    assert!(
        drain(&mut b_rx)
            .iter()
            .any(|p| is_ex(p, opcodes::EX_ASK_JOIN_PARTY_ROOM))
    );
    on_packet(
        &mut world,
        2,
        ex_packet(cp::ex_opcodes::ANSWER_JOIN_PARTY_ROOM, &int_body(1)),
    );
    assert!(world.matching_rooms.rooms.is_empty());
    assert!(world.matching_rooms.room_id_of(3002).is_none());
    assert!(!world.objects.has_component::<PendingRequest>(&3002));
    assert!(!world.objects.has_component::<PendingRequest>(&3001));
}

#[test]
fn logging_out_removes_the_player_from_the_room_and_the_waiting_list() {
    let (mut world, ..) = test_world();
    let mut a_rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    let mut b_rx = ingame_player(&mut world, 2, 3002, 0, 0, 0);
    set_level(&mut world, 3001, 40);
    set_level(&mut world, 3002, 40);
    drain(&mut a_rx);
    drain(&mut b_rx);
    let room_id = two_player_room(&mut world);
    drain(&mut a_rx);

    store_and_remove_player(&mut world, 3002);

    assert_eq!(
        world.matching_rooms.get(room_id).unwrap().all_members(),
        vec![3001]
    );
    assert!(
        !world.matching_rooms.is_waiting(3002),
        "the leaver must not be left advertising themselves"
    );
    assert!(
        ids_after_opcode(&drain(&mut a_rx), opcodes::SYSTEM_MESSAGE)
            .contains(&sm_ids::S1_HAS_LEFT_THE_PARTY_ROOM)
    );
}

#[test]
fn leaving_the_party_also_leaves_the_room() {
    let (mut world, ..) = test_world();
    let mut a_rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    let mut b_rx = ingame_player(&mut world, 2, 3002, 0, 0, 0);
    set_level(&mut world, 3001, 40);
    set_level(&mut world, 3002, 40);
    drain(&mut a_rx);
    drain(&mut b_rx);
    let room_id = two_player_room(&mut world);
    make_party(&mut world, &[3001, 3002], LootRule::FindersKeepers);
    drain(&mut a_rx);
    drain(&mut b_rx);

    on_packet(&mut world, 2, vec![cop::REQUEST_WITH_DRAWAL_PARTY]);

    assert_eq!(
        world.matching_rooms.get(room_id).unwrap().all_members(),
        vec![3001]
    );
}

#[test]
fn accepting_a_party_invite_from_a_room_leader_joins_the_room() {
    let (mut world, ..) = test_world();
    let mut a_rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    let mut b_rx = ingame_player(&mut world, 2, 3002, 0, 0, 0);
    set_level(&mut world, 3001, 40);
    set_level(&mut world, 3002, 40);
    drain(&mut a_rx);
    drain(&mut b_rx);
    create_room(&mut world, 1, 1, 80, 9, "hunting");
    let room_id = world.matching_rooms.room_id_of(3001).unwrap();
    drain(&mut a_rx);
    drain(&mut b_rx);

    on_packet(
        &mut world,
        1,
        [vec![cop::REQUEST_JOIN_PARTY], join_party_body("P3002", 1)].concat(),
    );
    on_packet(
        &mut world,
        2,
        [vec![cop::REQUEST_ANSWER_JOIN_PARTY], int_body(1)].concat(),
    );

    assert_eq!(
        world.matching_rooms.get(room_id).unwrap().all_members(),
        vec![3001, 3002],
        "a party invite from the room leader also joins his room"
    );
    // ...and now they read as a real party member in the room.
    let party_id = world
        .objects
        .get_component::<PartyRef>(&3002)
        .map(|PartyRef(id)| *id);
    assert!(party_id.is_some());
}

#[test]
fn room_chat_reaches_every_member_and_nobody_else() {
    let (mut world, ..) = test_world();
    let mut a_rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    let mut b_rx = ingame_player(&mut world, 2, 3002, 0, 0, 0);
    let mut c_rx = ingame_player(&mut world, 3, 3003, 0, 0, 0);
    for oid in [3001, 3002, 3003] {
        set_level(&mut world, oid, 40);
    }
    drain(&mut a_rx);
    drain(&mut b_rx);
    drain(&mut c_rx);
    two_player_room(&mut world);
    drain(&mut a_rx);
    drain(&mut b_rx);
    drain(&mut c_rx);

    let mut w = PacketWriter::new();
    w.write_string("hello room");
    w.write_i32(crate::enums::ChatType::PartyMatchRoom.client_id());
    on_packet(&mut world, 1, [vec![cop::SAY2], w.into_bytes()].concat());

    // Both members hear it (the speaker included), the outsider does not.
    for rx in [&mut a_rx, &mut b_rx] {
        let pkts = drain(rx);
        assert!(
            has_opcode(&pkts, opcodes::CREATURE_SAY),
            "every room member hears room chat"
        );
    }
    assert!(!has_opcode(&drain(&mut c_rx), opcodes::CREATURE_SAY));
}

#[test]
fn an_answer_to_a_party_room_leaves_other_requests_alone() {
    let (mut world, ..) = test_world();
    let _a_rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    let _b_rx = ingame_player(&mut world, 2, 3002, 0, 0, 0);
    on_packet(
        &mut world,
        1,
        [vec![cop::REQUEST_JOIN_PARTY], join_party_body("P3002", 1)].concat(),
    );
    on_packet(
        &mut world,
        2,
        ex_packet(cp::ex_opcodes::ANSWER_JOIN_PARTY_ROOM, &int_body(1)),
    );
    assert!(world.objects.has_component::<PendingRequest>(&3002));
}

#[test]
fn a_party_member_leaves_the_former_party_room() {
    let (mut world, ..) = test_world();
    let _a_rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    let mut b_rx = ingame_player(&mut world, 2, 3002, 0, 0, 0);
    create_room(&mut world, 2, 1, 80, 9, "hunting");
    assert!(world.matching_rooms.room_id_of(3002).is_some());
    drain(&mut b_rx);
    on_packet(
        &mut world,
        1,
        [vec![cop::REQUEST_JOIN_PARTY], join_party_body("P3002", 1)].concat(),
    );
    on_packet(
        &mut world,
        2,
        [vec![cop::REQUEST_ANSWER_JOIN_PARTY], int_body(1)].concat(),
    );
    assert!(world.objects.has_component::<PartyRef>(&3002));
    assert!(world.matching_rooms.room_id_of(3002).is_none());
    assert!(
        drain(&mut b_rx)
            .iter()
            .any(|p| is_ex(p, opcodes::EX_CLOSE_PARTY_ROOM))
    );
}

#[test]
fn a_player_outside_the_level_range_cannot_be_invited_to_the_room() {
    let (mut world, ..) = test_world();
    let _a_rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    let _b_rx = ingame_player(&mut world, 2, 3002, 0, 0, 0);
    set_level(&mut world, 3001, 40);
    set_level(&mut world, 3002, 20);
    create_room(&mut world, 1, 30, 80, 9, "hunting");
    on_packet(
        &mut world,
        1,
        ex_packet(
            cp::ex_opcodes::REQUEST_ASK_JOIN_PARTY_ROOM,
            &name_body("P3002"),
        ),
    );
    assert!(!world.objects.has_component::<PendingRequest>(&3002));
}
