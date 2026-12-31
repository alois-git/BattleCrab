//! Party rooms, where players look for a party.
//!
//! The rooms are in [`crate::model::matching_room`]. Only the owner of a room may change or
//! close it.

use crate::game_loop::helpers::{
    send_sm_to_player as send_sm, send_to_client, send_to_player as send,
};
use crate::model::components;
// Called on every room membership change, because UserInfo carries the
// party-room flag.
use crate::game_loop::character::player_info::broadcast_user_info;
use crate::game_loop::helpers::player_name_or_empty;
use crate::model::Player;

use crate::model::matching_room::{MatchingMemberType, MatchingRoom, RoomKind, RoomLevelFilter};
use crate::network::client_packets as cp;
use crate::network::server_packets::{
    self, RoomListView, RoomMemberView, SmParam, WaitingPlayerView, sm_ids,
};
use crate::world::World;

/// The region of the map where the player is. Rooms can be searched by region.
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

/// How a member is marked in the list: as the owner, as a member of the owner's party or as
/// neither.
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

/// The region of the owner.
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

/// Marks the player as being in a room, only for display. The list of rooms is what counts.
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

/// Sends the list of rooms in a region, or in all if `location` is 0 or less. With a
/// `limit` of 0 only rooms for the player's level are shown.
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

/// Closes the room for all members.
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

/// Takes a member out of a room. If the owner leaves, the next member becomes the owner,
/// and an empty room is deleted. The caller must close the window of the member who leaves.
fn delete_member(world: &mut World, room_id: i32, player: i32) {
    let Some(room) = world.matching_rooms.get(room_id) else {
        return;
    };
    if room.is_leader(player) {
        if room.members.is_empty() {
            delete_room(world, room_id);
            return;
        }
        // The new owner comes first in the list, the old one last.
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

/// Whether the player has the right level for the room, and there is a free place.
fn may_enter(world: &World, room: &MatchingRoom, player_oid: i32) -> bool {
    let level = level_of(world, player_oid);
    (room.min_level..=room.max_level).contains(&level)
        && (room.all_members().len() as i32) < room.max_members
}

/// Lets a player into a room if the level fits, and shows this to everyone inside. Whether
/// the room is full is not checked here.
fn join_room(world: &mut World, room_id: i32, player: i32) {
    let Some(room) = world.matching_rooms.get(room_id) else {
        return;
    };
    let existing = room.all_members();
    if !may_enter(world, room, player) {
        send_sm(
            world,
            player,
            sm_ids::YOU_DO_NOT_MEET_THE_REQUIREMENTS_TO_ENTER_THAT_PARTY_ROOM,
            &[],
        );
        return;
    }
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
    send_room_list(world, target, 0, level_of(world, target));
    broadcast_user_info(world, target);
    send_sm(
        world,
        target,
        sm_ids::YOU_HAVE_BEEN_OUSTED_FROM_THE_PARTY_ROOM,
        &[],
    );
}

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
    if is_cursed_weapon_equipped(world, target) || is_cursed_weapon_equipped(world, player) {
        return;
    }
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
    if party_of(world, target).is_some() {
        send_sm(
            world,
            player,
            sm_ids::S1_IS_NOT_ALLOWED_TO_USE_THE_PARTY_ROOM_INVITE_COMMAND_PLEASE_UPDATE_THE_WAITING_LIST,
            &[SmParam::Text(player_name_or_empty(world, target))],
        );
        return;
    }
    let room = world
        .matching_rooms
        .room_id_of(player)
        .and_then(|id| Some((id, world.matching_rooms.get(id)?)));
    if room.is_some_and(|(_, room)| !may_enter(world, room, target)) {
        send_sm(
            world,
            player,
            sm_ids::S1_DOES_NOT_MEET_THE_CONDITIONS_OF_THE_PARTY_ROOM_PLEASE_UPDATE_THE_WAITING_LIST,
            &[SmParam::Text(player_name_or_empty(world, target))],
        );
        return;
    }
    // 0 means the inviting player has no room yet. The room is looked up again when the
    // answer comes.
    let room_id = room.map_or(0, |(id, _)| id);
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
    let request = world
        .objects
        .get_component::<components::social::PendingRequest>(&player)
        .copied()
        .filter(|request| {
            use components::social::RequestKind;
            request.answerer && matches!(request.kind, RequestKind::PartyRoomInvite { .. })
        });
    let Some(req) = request else {
        send_sm(world, player, sm_ids::THAT_PLAYER_IS_NOT_ONLINE, &[]);
        return;
    };
    crate::game_loop::party::clear_linked_request(world, player);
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
    if party_of(world, player).is_some() {
        send_sm(
            world,
            player,
            sm_ids::YOU_ARE_NOT_ALLOWED_TO_ENTER_THE_PARTY_ROOM,
            &[],
        );
        return;
    }
    join_room(world, room_id, player);
}

/// A player leaves the world, and also the room and the waiting list.
pub(crate) fn on_player_leave_world(world: &mut World, object_id: i32) {
    world.matching_rooms.remove_from_waiting_list(object_id);
    if let Some(room_id) = world.matching_rooms.room_id_of(object_id) {
        delete_member(world, room_id, object_id);
    }
}

/// Whoever leaves the party also leaves the party room.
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

/// Takes the player off the waiting list and out of their party room.
pub(crate) fn leave_party_matching(world: &mut World, player_oid: i32) {
    world.matching_rooms.remove_from_waiting_list(player_oid);
    let Some(room_id) = world.matching_rooms.room_id_of(player_oid) else {
        return;
    };
    delete_member(world, room_id, player_oid);
    set_in_room_flag(world, player_oid, false);
    send(world, player_oid, server_packets::ex_close_party_room());
    broadcast_user_info(world, player_oid);
}

/// The new party member leaves any other party room. If the player who invited is in one,
/// the member joins that.
pub(crate) fn on_party_invite_accepted(world: &mut World, requestor: i32, joiner: i32) {
    let requestor_room_id = world.matching_rooms.room_id_of(requestor);
    let was_in_room = requestor_room_id == world.matching_rooms.room_id_of(joiner);
    if !was_in_room {
        leave_party_matching(world, joiner);
    }
    let Some(room_id) = requestor_room_id else {
        return;
    };
    if !was_in_room {
        if let Some(room) = world.matching_rooms.get_mut(room_id) {
            room.members.push(joiner);
        }
        set_in_room_flag(world, joiner, true);
    }
    if let Some(pkt) = manage_packet(world, room_id, joiner, 1) {
        for oid in room_members(world, room_id) {
            send(world, oid, pkt.clone());
        }
    }
    if !was_in_room {
        broadcast_user_info(world, joiner);
    }
}
