//! Party matching rooms — port of CT_0's `RequestPartyMatchConfig`,
//! `RequestPartyMatchList`, `RequestPartyMatchDetail`,
//! `RequestOustFromPartyRoom`, `RequestDismissPartyRoom`,
//! `RequestWithdrawPartyRoom`, `RequestExitPartyMatchingWaitingRoom`,
//! `RequestAskJoinPartyRoom`, `AnswerJoinPartyRoom` and
//! `RequestListPartyMatchingWaitingRoom`, against `PartyMatchRoom` /
//! `PartyMatchRoomList` / `PartyMatchWaitingList`.
//!
//! State lives in [`crate::model::matching_room`] on `World`; a player's
//! membership is derived from the room registry rather than mirrored on the
//! player (Java's `Player._partyroom`), so the two can never disagree. The
//! registry's `leader` is CT_0's `getOwner()` (`_members.get(0)`).
//!
//! Deliberate guard kept over CT_0: editing (`RequestPartyMatchList` with a
//! room id) and disbanding (`RequestDismissPartyRoom`) are refused unless the
//! sender owns the room — CT_0 acts on any room id it is sent.

use crate::game_loop::helpers::{
    send_sm_to_player as send_sm, send_to_client, send_to_player as send,
};
use crate::model::components;
// Called on every room membership change, because UserInfo carries the
// party-room flag.
use crate::game_loop::character::player_info::broadcast_user_info;
use crate::game_loop::helpers::player_name_or_empty;
use crate::model::Player;

use crate::model::matching_room::{MatchingMemberType, RoomKind, RoomLevelFilter};
use crate::network::client_packets as cp;
use crate::network::server_packets::{
    self, RoomListView, RoomMemberView, SmParam, WaitingPlayerView, sm_ids,
};
use crate::world::World;

// ---------------------------------------------------------------------------
// Small lookups
// ---------------------------------------------------------------------------

/// `MapRegionData.getBBs(player)` — the community-board region a player is
/// standing in, which is the "location" rooms are filtered by.
pub(crate) fn location_of(world: &World, object_id: i32) -> i32 {
    world
        .objects
        .get_component::<components::space::Position>(&object_id)
        .map_or(0, |p| world.data.map_region.bbs_at(p.x, p.y))
}

fn level_of(world: &World, object_id: i32) -> i32 {
    world
        .objects
        .get_component::<Player>(&object_id)
        .map_or(0, |p| p.level)
}

fn party_of(world: &World, object_id: i32) -> Option<u32> {
    world
        .objects
        .get_component::<components::social::PartyRef>(&object_id)
        .map(|components::social::PartyRef(id)| *id)
}

/// Whether both players are in the same party.
fn same_party(world: &World, a: i32, b: i32) -> bool {
    matches!((party_of(world, a), party_of(world, b)), (Some(x), Some(y)) if x == y)
}

/// CT_0's per-member marker: 1 for the owner, 2 for a member of the owner's
/// party, 0 otherwise.
fn member_type(world: &World, room_id: i32, object_id: i32) -> MatchingMemberType {
    let Some(room) = world.matching_rooms.get(room_id) else {
        return MatchingMemberType::WaitingPlayer;
    };
    if room.is_leader(object_id) {
        MatchingMemberType::PartyLeader
    } else if same_party(world, room.leader, object_id) {
        MatchingMemberType::PartyMember
    } else {
        MatchingMemberType::WaitingPlayer
    }
}

fn member_view(world: &World, room_id: i32, object_id: i32) -> Option<RoomMemberView> {
    let p = world.objects.get_component::<Player>(&object_id)?;
    Some(RoomMemberView {
        object_id,
        name: p.name.clone(),
        class_id: p.class_id,
        level: p.level,
        member_type: member_type(world, room_id, object_id).id(),
    })
}

/// `PartyMatchRoom.getLocation()` — the owner's region.
fn room_location(world: &World, room_id: i32) -> i32 {
    world
        .matching_rooms
        .get(room_id)
        .map_or(0, |r| location_of(world, r.leader))
}

fn room_members(world: &World, room_id: i32) -> Vec<i32> {
    world
        .matching_rooms
        .get(room_id)
        .map(|r| r.all_members())
        .unwrap_or_default()
}

/// `PartyMatchDetail` for a room.
fn detail_packet(world: &World, room_id: i32) -> Option<Vec<u8>> {
    let room = world.matching_rooms.get(room_id)?;
    Some(server_packets::party_match_detail(
        room.id,
        room.max_members,
        room.min_level,
        room.max_level,
        room.loot,
        location_of(world, room.leader),
        &room.title,
    ))
}

/// `new ExPartyRoomMember(room, mode)`.
fn member_list_packet(world: &World, room_id: i32, mode: i32) -> Vec<u8> {
    let views: Vec<RoomMemberView> = room_members(world, room_id)
        .into_iter()
        .filter_map(|oid| member_view(world, room_id, oid))
        .collect();
    server_packets::ex_party_room_member(mode, room_location(world, room_id), &views)
}

/// `new ExManagePartyRoomMember(player, room, mode)`.
fn manage_packet(world: &World, room_id: i32, player: i32, mode: i32) -> Option<Vec<u8>> {
    let view = member_view(world, room_id, player)?;
    Some(server_packets::ex_manage_party_room_member(
        mode,
        room_location(world, room_id),
        &view,
    ))
}

/// Maintain the [`InMatchingRoom`] display mirror (Java `setPartyRoom`). The
/// registry stays the authority; this is the only writer.
pub(crate) fn set_in_room_flag(world: &mut World, object_id: i32, in_room: bool) {
    if in_room {
        world
            .objects
            .add_components(&object_id, components::social::InMatchingRoom);
    } else {
        world
            .objects
            .remove_component::<components::social::InMatchingRoom>(&object_id);
    }
}

/// `ListPartyWating(player, auto, location, limit)`: rooms at `location`
/// (any when `<= 0`), and — when `limit == 0` — only rooms whose level band
/// holds the player.
fn send_room_list(world: &World, player: i32, location: i32, limit: i32) {
    let filter = if limit == 0 {
        RoomLevelFilter::MyLevelRange
    } else {
        RoomLevelFilter::All
    };
    let location = if location > 0 { location } else { -1 };
    let ids =
        world
            .matching_rooms
            .find_rooms(location, filter, level_of(world, player), |leader| {
                location_of(world, leader)
            });
    let rows: Vec<RoomListView> = ids
        .into_iter()
        .filter_map(|id| {
            let room = world.matching_rooms.get(id)?;
            Some(RoomListView {
                id: room.id,
                title: room.title.clone(),
                location: location_of(world, room.leader),
                min_level: room.min_level,
                max_level: room.max_level,
                max_members: room.max_members,
                member_count: room.member_count(),
                owner_name: player_name_or_empty(world, room.leader),
            })
        })
        .collect();
    send(world, player, server_packets::list_party_waiting(&rows));
}

fn is_cursed_weapon_equipped(world: &World, player: i32) -> bool {
    world
        .objects
        .get_component::<Player>(&player)
        .is_some_and(|p| p.cursed_weapon_equipped_id != 0)
}

// ---------------------------------------------------------------------------
// Room membership core — `PartyMatchRoom.deleteMember` / `changeLeader` and
// `PartyMatchRoomList.deleteRoom`
// ---------------------------------------------------------------------------

/// `PartyMatchRoomList.deleteRoom`: close the window on every member, tell
/// them, clear their room flag and refresh their UserInfo, then drop the room.
fn delete_room(world: &mut World, room_id: i32) {
    let Some(room) = world.matching_rooms.remove_room(room_id) else {
        return;
    };
    for oid in room.all_members() {
        send(world, oid, server_packets::ex_close_party_room());
        send_sm(world, oid, sm_ids::THE_PARTY_ROOM_HAS_BEEN_DISBANDED, &[]);
        set_in_room_flag(world, oid, false);
        broadcast_user_info(world, oid);
    }
}

/// `PartyMatchRoom.deleteMember`: an owner alone in the room deletes it; an
/// owner with company first hands the room to the next member
/// (`changeLeader`), then leaves as a plain member, whose exit every
/// remaining member is told about. The leaver's own flag/window are the
/// caller's business, as in Java.
fn delete_member(world: &mut World, room_id: i32, player: i32) {
    let Some(room) = world.matching_rooms.get(room_id) else {
        return;
    };
    if room.is_leader(player) {
        if room.members.is_empty() {
            delete_room(world, room_id);
            return;
        }
        // `changeLeader(_members.get(1))`: the new owner moves to the front,
        // the old one to the back.
        let old_leader = room.leader;
        let room = world
            .matching_rooms
            .get_mut(room_id)
            .expect("checked above");
        let new_leader = room.members.remove(0);
        room.leader = new_leader;
        room.members.push(old_leader);
        let new_pkt = manage_packet(world, room_id, new_leader, 1);
        let old_pkt = manage_packet(world, room_id, old_leader, 1);
        for oid in room_members(world, room_id) {
            if let Some(p) = new_pkt.clone() {
                send(world, oid, p);
            }
            if let Some(p) = old_pkt.clone() {
                send(world, oid, p);
            }
            send_sm(
                world,
                oid,
                sm_ids::THE_LEADER_OF_THE_PARTY_ROOM_HAS_CHANGED,
                &[],
            );
        }
    }
    if let Some(room) = world.matching_rooms.get_mut(room_id) {
        room.members.retain(|&m| m != player);
    }
    // `notifyMembersAboutExit`.
    let name = player_name_or_empty(world, player);
    let left = manage_packet(world, room_id, player, 2);
    for oid in room_members(world, room_id) {
        send_sm(
            world,
            oid,
            sm_ids::S1_HAS_LEFT_THE_PARTY_ROOM,
            &[SmParam::Text(name.clone())],
        );
        if let Some(p) = left.clone() {
            send(world, oid, p);
        }
    }
}

/// The join tail shared by `RequestPartyMatchDetail` and `AnswerJoinPartyRoom`:
/// level-band check, then the room window for the joiner and the new row for
/// everyone already inside. CT_0 does not check the member cap.
fn join_room(world: &mut World, room_id: i32, player: i32) {
    let level = level_of(world, player);
    let Some(room) = world.matching_rooms.get(room_id) else {
        return;
    };
    if level < room.min_level || level > room.max_level {
        send_sm(
            world,
            player,
            sm_ids::YOU_DO_NOT_MEET_THE_REQUIREMENTS_TO_ENTER_THAT_PARTY_ROOM,
            &[],
        );
        return;
    }
    let existing = room.all_members();
    world.matching_rooms.remove_from_waiting_list(player);
    world
        .matching_rooms
        .get_mut(room_id)
        .expect("checked above")
        .members
        .push(player);
    set_in_room_flag(world, player, true);
    if let Some(detail) = detail_packet(world, room_id) {
        send(world, player, detail);
    }
    send(world, player, member_list_packet(world, room_id, 0));
    let name = player_name_or_empty(world, player);
    let joined = manage_packet(world, room_id, player, 0);
    for oid in existing {
        if let Some(p) = joined.clone() {
            send(world, oid, p);
        }
        send_sm(
            world,
            oid,
            sm_ids::S1_HAS_ENTERED_THE_PARTY_ROOM,
            &[SmParam::Text(name.clone())],
        );
    }
    broadcast_user_info(world, player);
}

// ---------------------------------------------------------------------------
// RequestPartyMatchConfig — open the board / re-open your room
// ---------------------------------------------------------------------------

pub(crate) fn handle_request_party_match_config(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(player) = world.player_oid(client_id) else {
        return;
    };
    let Some(pkt) = cp::party::RequestPartyMatchConfig::read(body) else {
        return;
    };
    if is_cursed_weapon_equipped(world, player) {
        return;
    }
    let room_id = world.matching_rooms.room_id_of(player);
    let in_party_but_not_leader = party_of(world, player)
        .and_then(|id| world.parties.get(&id))
        .is_some_and(|p| !p.is_leader(player));
    if room_id.is_none() && in_party_but_not_leader {
        crate::game_loop::helpers::send_sm_and_action_failed(
            world,
            client_id,
            sm_ids::THE_LIST_OF_PARTY_ROOMS_CAN_ONLY_BE_VIEWED_BY_A_PERSON_WHO_HAS_NOT_JOINED_A_PARTY_OR_WHO_IS_CURRENTLY_THE_LEADER_OF_A_PARTY,
            &[],
        );
        return;
    }
    match room_id {
        Some(room_id) => {
            if let Some(detail) = detail_packet(world, room_id) {
                send_to_client(world, client_id, detail);
            }
            send_to_client(world, client_id, member_list_packet(world, room_id, 2));
            set_in_room_flag(world, player, true);
            broadcast_user_info(world, player);
        }
        None => {
            world.matching_rooms.add_to_waiting_list(player);
            send_room_list(world, player, pkt.location, pkt.level_limit);
        }
    }
}

// ---------------------------------------------------------------------------
// RequestPartyMatchList — create a room, or edit one
// ---------------------------------------------------------------------------

pub(crate) fn handle_request_party_match_list(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(player) = world.player_oid(client_id) else {
        return;
    };
    let Some(pkt) = cp::party::RequestPartyMatchList::read(body) else {
        return;
    };
    if is_cursed_weapon_equipped(world, player) {
        return;
    }

    if pkt.room_id > 0 {
        let owns = world
            .matching_rooms
            .get(pkt.room_id)
            .is_some_and(|r| r.is_leader(player));
        if !owns {
            return;
        }
        if let Some(room) = world.matching_rooms.get_mut(pkt.room_id) {
            room.max_members = pkt.max_members;
            room.min_level = pkt.min_level;
            room.max_level = pkt.max_level;
            room.loot = pkt.loot_type;
            room.title = pkt.title;
        }
        let detail = detail_packet(world, pkt.room_id);
        for oid in room_members(world, pkt.room_id) {
            if let Some(d) = detail.clone() {
                send(world, oid, d);
            }
            send_sm(
                world,
                oid,
                sm_ids::THE_PARTY_ROOM_S_INFORMATION_HAS_BEEN_REVISED,
                &[],
            );
        }
        return;
    }

    if world.matching_rooms.room_id_of(player).is_some() {
        return;
    }
    let room_id = world.matching_rooms.create_room(
        RoomKind::Party,
        pkt.title,
        pkt.loot_type,
        pkt.min_level,
        pkt.max_level,
        pkt.max_members,
        player,
    );
    world.matching_rooms.remove_from_waiting_list(player);
    // The owner's party comes along.
    let party_members: Vec<i32> = party_of(world, player)
        .and_then(|id| world.parties.get(&id))
        .map(|p| p.members.clone())
        .unwrap_or_default();
    for m in party_members {
        if m == player || world.matching_rooms.room_id_of(m).is_some() {
            continue;
        }
        if let Some(room) = world.matching_rooms.get_mut(room_id) {
            room.members.push(m);
        }
        set_in_room_flag(world, m, true);
    }
    if let Some(detail) = detail_packet(world, room_id) {
        send(world, player, detail);
    }
    send(world, player, member_list_packet(world, room_id, 1));
    send_sm(world, player, sm_ids::A_PARTY_ROOM_HAS_BEEN_CREATED, &[]);
    set_in_room_flag(world, player, true);
    broadcast_user_info(world, player);
}

// ---------------------------------------------------------------------------
// RequestPartyMatchDetail — join a room
// ---------------------------------------------------------------------------

pub(crate) fn handle_request_party_match_detail(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(player) = world.player_oid(client_id) else {
        return;
    };
    let Some(pkt) = cp::party::RequestPartyMatchDetail::read(body) else {
        return;
    };
    if is_cursed_weapon_equipped(world, player) {
        return;
    }
    if world.matching_rooms.get(pkt.room_id).is_none()
        || world.matching_rooms.room_id_of(player).is_some()
    {
        return;
    }
    join_room(world, pkt.room_id, player);
}

// ---------------------------------------------------------------------------
// RequestExitPartyMatchingWaitingRoom / RequestListPartyMatchingWaitingRoom
// ---------------------------------------------------------------------------

pub(crate) fn handle_exit_waiting_room(world: &mut World, client_id: u32) {
    let Some(player) = world.player_oid(client_id) else {
        return;
    };
    world.matching_rooms.remove_from_waiting_list(player);
}

pub(crate) fn handle_list_waiting_room(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(player) = world.player_oid(client_id) else {
        return;
    };
    let Some(pkt) = cp::party::RequestListPartyMatchingWaitingRoom::read(body) else {
        return;
    };
    if pkt.mode == 0 {
        send(
            world,
            player,
            server_packets::ex_list_party_matching_waiting_room(None),
        );
        return;
    }
    let rows: Vec<WaitingPlayerView> = world
        .matching_rooms
        .waiting_list()
        .iter()
        .filter(|&&oid| oid != player)
        .filter_map(|oid| {
            let p = world.objects.get_component::<Player>(oid)?;
            (p.level >= pkt.min_level && p.level <= pkt.max_level).then(|| WaitingPlayerView {
                name: p.name.clone(),
                class_id: p.class_id,
                level: p.level,
            })
        })
        .collect();
    send(
        world,
        player,
        server_packets::ex_list_party_matching_waiting_room(Some(&rows)),
    );
}

// ---------------------------------------------------------------------------
// RequestOustFromPartyRoom — the owner kicks a member
// ---------------------------------------------------------------------------

pub(crate) fn handle_oust_from_party_room(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(player) = world.player_oid(client_id) else {
        return;
    };
    let Some(target) = commons::network::PacketReader::new(body).read_i32() else {
        return;
    };
    if world.objects.get_component::<Player>(&target).is_none() {
        return;
    }
    let Some(room_id) = world.matching_rooms.room_id_of(target) else {
        return;
    };
    if !world
        .matching_rooms
        .get(room_id)
        .is_some_and(|r| r.is_leader(player))
    {
        return;
    }
    if same_party(world, player, target) {
        send_sm(
            world,
            player,
            sm_ids::YOU_CANNOT_DISMISS_A_PARTY_MEMBER_BY_FORCE,
            &[],
        );
        return;
    }
    delete_member(world, room_id, target);
    set_in_room_flag(world, target, false);
    send(world, target, server_packets::ex_close_party_room());
    world.matching_rooms.add_to_waiting_list(target);
    // CT_0: `new ListPartyWating(member, 0, 0, member.getLevel())`.
    send_room_list(world, target, 0, level_of(world, target));
    broadcast_user_info(world, target);
    send_sm(
        world,
        target,
        sm_ids::YOU_HAVE_BEEN_OUSTED_FROM_THE_PARTY_ROOM,
        &[],
    );
}

// ---------------------------------------------------------------------------
// RequestDismissPartyRoom — disband
// ---------------------------------------------------------------------------

pub(crate) fn handle_dismiss_party_room(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(player) = world.player_oid(client_id) else {
        return;
    };
    // Body is `(roomId, unused)`.
    let Some(room_id) = commons::network::PacketReader::new(body).read_i32() else {
        return;
    };
    if world
        .matching_rooms
        .get(room_id)
        .is_some_and(|r| r.is_leader(player))
    {
        delete_room(world, room_id);
    }
}

// ---------------------------------------------------------------------------
// RequestWithdrawPartyRoom — leave a room
// ---------------------------------------------------------------------------

pub(crate) fn handle_withdraw_party_room(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(player) = world.player_oid(client_id) else {
        return;
    };
    // Body is `(roomId, unused)`.
    let Some(room_id) = commons::network::PacketReader::new(body).read_i32() else {
        return;
    };
    let Some(owner) = world.matching_rooms.get(room_id).map(|r| r.leader) else {
        return;
    };
    if !world
        .matching_rooms
        .get(room_id)
        .is_some_and(|r| r.contains(player))
    {
        return;
    }
    // A member of the owner's party cannot walk out of the room on its own.
    if same_party(world, player, owner) {
        broadcast_user_info(world, player);
        return;
    }
    delete_member(world, room_id, player);
    set_in_room_flag(world, player, false);
    send(world, player, server_packets::ex_close_party_room());
    send_sm(
        world,
        player,
        sm_ids::YOU_HAVE_EXITED_FROM_THE_PARTY_ROOM,
        &[],
    );
}

// ---------------------------------------------------------------------------
// RequestAskJoinPartyRoom / AnswerJoinPartyRoom — invite to the room
// ---------------------------------------------------------------------------

pub(crate) fn handle_ask_join_party_room(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(player) = world.player_oid(client_id) else {
        return;
    };
    let Some(name) = commons::network::PacketReader::new(body).read_string() else {
        return;
    };
    let Some((_, target)) = crate::game_loop::party::find_player_by_name(world, &name) else {
        send_sm(world, player, sm_ids::THAT_PLAYER_IS_NOT_ONLINE, &[]);
        return;
    };
    let busy = |oid: i32| {
        world
            .objects
            .has_component::<components::social::PendingRequest>(&oid)
    };
    if busy(player) {
        send_sm(world, player, sm_ids::WAITING_FOR_ANOTHER_REPLY, &[]);
        return;
    }
    if busy(target) {
        send_sm(
            world,
            player,
            sm_ids::S1_IS_BUSY_PLEASE_TRY_AGAIN_LATER,
            &[SmParam::Text(player_name_or_empty(world, target))],
        );
        return;
    }
    // The room is resolved from the inviter when the answer arrives (Java
    // `partner.getPartyRoom()`); 0 = none yet.
    let room_id = world.matching_rooms.room_id_of(player).unwrap_or(0);
    crate::game_loop::party::install_request(
        world,
        player,
        target,
        components::social::RequestKind::PartyRoomInvite { room_id },
        crate::game_loop::party::REQUEST_TIMEOUT_TICKS,
    );
    let inviter = player_name_or_empty(world, player);
    send(
        world,
        target,
        server_packets::ex_ask_join_party_room(&inviter),
    );
}

pub(crate) fn handle_answer_join_party_room(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(player) = world.player_oid(client_id) else {
        return;
    };
    let Some(answer) = commons::network::PacketReader::new(body).read_i32() else {
        return;
    };
    let Some(req) = crate::game_loop::party::clear_linked_request(world, player) else {
        send_sm(world, player, sm_ids::THAT_PLAYER_IS_NOT_ONLINE, &[]);
        return;
    };
    let components::social::RequestKind::PartyRoomInvite { .. } = req.kind else {
        return;
    };
    let partner = req.other;
    if world.objects.get_component::<Player>(&partner).is_none() {
        send_sm(world, player, sm_ids::THAT_PLAYER_IS_NOT_ONLINE, &[]);
        return;
    }
    if answer != 1 {
        send_sm(
            world,
            partner,
            sm_ids::THE_RECIPIENT_OF_YOUR_INVITATION_DID_NOT_ACCEPT_THE_PARTY_MATCHING_INVITATION,
            &[],
        );
        return;
    }
    let Some(room_id) = world.matching_rooms.room_id_of(partner) else {
        return;
    };
    if world.matching_rooms.room_id_of(player).is_some() {
        return;
    }
    join_room(world, room_id, player);
}

// ---------------------------------------------------------------------------
// Cross-system hooks
// ---------------------------------------------------------------------------

/// Logout / disconnect (`Player.deleteMe`): off the waiting list, out of the
/// room.
pub(crate) fn on_player_leave_world(world: &mut World, object_id: i32) {
    world.matching_rooms.remove_from_waiting_list(object_id);
    if let Some(room_id) = world.matching_rooms.room_id_of(object_id) {
        delete_member(world, room_id, object_id);
    }
}

/// CT_0 `RequestWithDrawalParty`: a party leaver who sits in a room gets the
/// room window refreshed and then closed, and leaves the room.
pub(crate) fn on_party_withdraw(world: &mut World, object_id: i32) {
    let Some(room_id) = world.matching_rooms.room_id_of(object_id) else {
        return;
    };
    if let Some(detail) = detail_packet(world, room_id) {
        send(world, object_id, detail);
    }
    send(world, object_id, member_list_packet(world, room_id, 0));
    send(world, object_id, server_packets::ex_close_party_room());
    delete_member(world, room_id, object_id);
    set_in_room_flag(world, object_id, false);
    broadcast_user_info(world, object_id);
}

/// CT_0 `RequestAnswerJoinParty`: when the inviter sits in a room, the new
/// party member is pulled into it (or, already there, re-marked), and every
/// room member gets `ExManagePartyRoomMember(player, room, 1)`.
pub(crate) fn on_party_invite_accepted(world: &mut World, requestor: i32, joiner: i32) {
    let Some(room_id) = world.matching_rooms.room_id_of(requestor) else {
        return;
    };
    let pulled_in = match world.matching_rooms.room_id_of(joiner) {
        Some(r) if r == room_id => false,
        Some(_) => return,
        None => {
            if let Some(room) = world.matching_rooms.get_mut(room_id) {
                room.members.push(joiner);
            }
            set_in_room_flag(world, joiner, true);
            true
        }
    };
    if let Some(pkt) = manage_packet(world, room_id, joiner, 1) {
        for oid in room_members(world, room_id) {
            send(world, oid, pkt.clone());
        }
    }
    if pulled_in {
        broadcast_user_info(world, joiner);
    }
}
