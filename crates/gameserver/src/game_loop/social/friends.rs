//! Port of the CT_0 friend system: `RequestFriendInvite`,
//! `RequestAnswerFriendInvite`, `RequestFriendDel`, `RequestFriendList`,
//! `RequestSendFriendMsg` + the enter/leave-world notifications.

use crate::db::FriendInfo;
use crate::game_loop::helpers::{
    client_for_player, player_name_or_empty, send_message, send_sm_to_player, send_to_player,
};
use crate::game_loop::social::chat::block_list;
use crate::model::Player;
use crate::model::components::social::{Friends, PendingRequest, RequestKind};
use crate::network::client_packets as cp;
use crate::network::server_packets::{self, FriendEntry, SmParam, l2_friend_action, sm_ids};
use crate::world::World;

use crate::game_loop::party::{
    REQUEST_TIMEOUT_TICKS, clear_linked_request, find_player_by_name, install_request,
};

/// CT_0's friend-list cap (`getFriends().getIds().size() >= 64`).
const MAX_FRIENDS: usize = 64;

fn friend_count(world: &World, object_id: i32) -> usize {
    world
        .objects
        .get_component::<Friends>(&object_id)
        .map_or(0, |fl| fl.0.len())
}

fn is_online(world: &World, object_id: i32) -> bool {
    client_for_player(world, object_id).is_some()
}

/// A friend snapshot → the packet entry (live online flag).
fn entry_of(world: &World, info: &FriendInfo) -> FriendEntry {
    FriendEntry {
        char_id: info.char_id,
        name: info.name.clone(),
        online: is_online(world, info.char_id),
    }
}

/// The live `FriendInfo` snapshot of an in-world player.
fn info_of(world: &World, object_id: i32) -> Option<FriendInfo> {
    world
        .objects
        .get_component::<Player>(&object_id)
        .map(|p| FriendInfo {
            char_id: object_id,
            name: p.name.clone(),
            level: p.level,
            class_id: p.class_id,
        })
}

/// The `FriendList` packet for a player's current snapshot.
pub(crate) fn friend_list_packet(world: &World, friends: &Friends) -> Vec<u8> {
    let entries: Vec<FriendEntry> = friends.0.iter().map(|f| entry_of(world, f)).collect();
    server_packets::friend_list(&entries)
}

// ---------------------------------------------------------------------------
// Enter / leave world notifications
// ---------------------------------------------------------------------------

/// EnterWorld's friend block, run *after* the player spawned: SM 503 "your
/// friend just logged in" + `FriendStatus(ONLINE)` to each online friend.
pub(crate) fn on_enter_world(world: &World, object_id: i32) {
    let Some(friends) = world.objects.get_component::<Friends>(&object_id) else {
        return;
    };
    let name = player_name_or_empty(world, object_id);
    let sm = server_packets::system_message_with(
        sm_ids::S1_FRIEND_HAS_LOGGED_IN,
        &[SmParam::Text(name.clone())],
    );
    let status = server_packets::friend_status(true, &name, object_id);
    for f in &friends.0 {
        if is_online(world, f.char_id) {
            send_to_player(world, f.char_id, sm.clone());
            send_to_player(world, f.char_id, status.clone());
        }
    }
}

/// `Player.deleteMe` → `notifyFriends(MODE_OFFLINE)`. Runs before despawn
/// (needs the leaver's components).
pub(crate) fn on_leave_world(world: &World, object_id: i32) {
    let Some(friends) = world.objects.get_component::<Friends>(&object_id) else {
        return;
    };
    let name = player_name_or_empty(world, object_id);
    let status = server_packets::friend_status(false, &name, object_id);
    for f in &friends.0 {
        if f.char_id != object_id && is_online(world, f.char_id) {
            send_to_player(world, f.char_id, status.clone());
        }
    }
}

// ---------------------------------------------------------------------------
// Invite / answer
// ---------------------------------------------------------------------------

pub(crate) fn handle_request_friend_invite(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(player) = world.player_oid(client_id) else {
        return;
    };
    let Some(name) = cp::social::read_name(body) else {
        return;
    };

    let Some((_, friend)) = find_player_by_name(world, &name) else {
        send_sm_to_player(
            world,
            player,
            sm_ids::THE_USER_WHO_REQUESTED_TO_BECOME_FRIENDS_IS_NOT_FOUND_IN_THE_GAME,
            &[],
        );
        return;
    };
    if friend == player {
        send_sm_to_player(
            world,
            player,
            sm_ids::YOU_CANNOT_ADD_YOURSELF_TO_YOUR_OWN_FRIEND_LIST,
            &[],
        );
        return;
    }
    if crate::game_loop::olympiad::in_match(world, player)
        || crate::game_loop::olympiad::in_match(world, friend)
    {
        send_message(
            world,
            client_id,
            "A user currently participating in the Olympiad cannot send party and friend invitations.",
        );
        return;
    }
    // CT_0 `RequestFriendInvite` checks **both** lists, in this order and
    // *before* the already-a-friend test, with different answers.
    if block_list::is_blocked(world, friend, player) {
        send_message(
            world,
            client_id,
            &format!("You are in {name}'s block list."),
        );
        return;
    }
    if block_list::is_blocked(world, player, friend) {
        send_sm_to_player(
            world,
            player,
            sm_ids::YOU_HAVE_BLOCKED_S1,
            &[SmParam::Text(name.clone())],
        );
        return;
    }
    if world
        .objects
        .get_component::<Friends>(&player)
        .is_some_and(|fl| fl.0.iter().any(|f| f.char_id == friend))
    {
        send_sm_to_player(
            world,
            player,
            sm_ids::THIS_PLAYER_IS_ALREADY_REGISTERED_IN_YOUR_FRIENDS_LIST,
            &[],
        );
        return;
    }
    if friend_count(world, player) >= MAX_FRIENDS {
        send_sm_to_player(
            world,
            player,
            sm_ids::YOU_MAY_REGISTER_UP_TO_64_PEOPLE_ON_YOUR_LIST,
            &[],
        );
        return;
    }
    if world.objects.has_component::<PendingRequest>(&friend) {
        send_sm_to_player(
            world,
            player,
            sm_ids::S1_IS_BUSY_PLEASE_TRY_AGAIN_LATER,
            &[SmParam::Text(name.clone())],
        );
        return;
    }

    install_request(
        world,
        player,
        friend,
        RequestKind::FriendInvite,
        REQUEST_TIMEOUT_TICKS,
    );
    let requestor_name = player_name_or_empty(world, player);
    send_to_player(
        world,
        friend,
        server_packets::friend_add_request(&requestor_name),
    );
    crate::game_loop::helpers::send_message_to_player(
        world,
        player,
        &format!("You've requested {name} to be on your Friends List."),
    );
    send_sm_to_player(
        world,
        friend,
        sm_ids::S1_HAS_REQUESTED_TO_BECOME_FRIENDS,
        &[SmParam::Text(requestor_name)],
    );
}

pub(crate) fn handle_request_answer_friend_invite(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(player) = world.player_oid(client_id) else {
        return;
    };
    let response = cp::social::read_friend_answer(body).unwrap_or(0);

    let Some(req) = world
        .objects
        .get_component::<PendingRequest>(&player)
        .copied()
    else {
        return;
    };
    let (RequestKind::FriendInvite, true) = (req.kind, req.answerer) else {
        return;
    };
    clear_linked_request(world, player);
    let requestor = req.other;

    if !is_online(world, requestor) {
        return;
    }
    let already = world
        .objects
        .get_component::<Friends>(&player)
        .is_some_and(|fl| fl.0.iter().any(|f| f.char_id == requestor))
        || world
            .objects
            .get_component::<Friends>(&requestor)
            .is_some_and(|fl| fl.0.iter().any(|f| f.char_id == player));
    if already {
        send_sm_to_player(
            world,
            requestor,
            sm_ids::THIS_PLAYER_IS_ALREADY_REGISTERED_IN_YOUR_FRIENDS_LIST,
            &[],
        );
        return;
    }

    if response != 1 {
        send_sm_to_player(
            world,
            requestor,
            sm_ids::YOU_HAVE_FAILED_TO_ADD_A_FRIEND_TO_YOUR_FRIENDS_LIST,
            &[],
        );
        return;
    }
    for (who, list_owner) in [(requestor, requestor), (player, player)] {
        if friend_count(world, list_owner) >= MAX_FRIENDS {
            send_sm_to_player(
                world,
                who,
                sm_ids::YOU_MAY_REGISTER_UP_TO_64_PEOPLE_ON_YOUR_LIST,
                &[],
            );
            return;
        }
    }

    let (Some(player_info), Some(requestor_info)) =
        (info_of(world, player), info_of(world, requestor))
    else {
        return;
    };
    let _ = world.db.send(crate::db::DbCommand::InsertFriendPair {
        a: requestor,
        b: player,
    });
    if let Some(fl) = world.objects.get_component_mut::<Friends>(&requestor) {
        fl.0.push(player_info.clone());
    }
    if let Some(fl) = world.objects.get_component_mut::<Friends>(&player) {
        fl.0.push(requestor_info.clone());
    }

    send_sm_to_player(
        world,
        requestor,
        sm_ids::YOU_HAVE_SUCCEEDED_IN_INVITING_A_FRIEND_TO_YOUR_FRIENDS_LIST,
        &[],
    );
    send_sm_to_player(
        world,
        requestor,
        sm_ids::S1_HAS_BEEN_ADDED_TO_YOUR_FRIENDS_LIST,
        &[SmParam::Text(player_info.name.clone())],
    );
    send_sm_to_player(
        world,
        player,
        sm_ids::S1_HAS_JOINED_AS_A_FRIEND,
        &[SmParam::Text(requestor_info.name.clone())],
    );
    // Both sides' client lists learn the new (online) friend.
    send_to_player(
        world,
        player,
        server_packets::l2_friend(
            l2_friend_action::ADD,
            &requestor_info.name,
            is_online(world, requestor),
            requestor,
        ),
    );
    send_to_player(
        world,
        requestor,
        server_packets::l2_friend(
            l2_friend_action::ADD,
            &player_info.name,
            is_online(world, player),
            player,
        ),
    );
}

// ---------------------------------------------------------------------------
// Delete / list / message
// ---------------------------------------------------------------------------

pub(crate) fn handle_request_friend_del(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(player) = world.player_oid(client_id) else {
        return;
    };
    let Some(name) = cp::social::read_name(body) else {
        return;
    };

    // Java resolves the name through `CharInfoTable` (works offline); our
    // loaded snapshot carries every friend's name — not on the list and
    // unknown names answer the same SM 171.
    let friend = world
        .objects
        .get_component::<Friends>(&player)
        .and_then(|fl| {
            fl.0.iter()
                .find(|f| f.name.eq_ignore_ascii_case(&name))
                .cloned()
        });
    let Some(friend) = friend else {
        send_sm_to_player(
            world,
            player,
            sm_ids::S1_IS_NOT_ON_YOUR_FRIEND_LIST,
            &[SmParam::Text(name)],
        );
        return;
    };

    let _ = world.db.send(crate::db::DbCommand::DeleteFriendPair {
        a: player,
        b: friend.char_id,
    });
    if let Some(fl) = world.objects.get_component_mut::<Friends>(&player) {
        fl.0.retain(|f| f.char_id != friend.char_id);
    }
    send_sm_to_player(
        world,
        player,
        sm_ids::S1_HAS_BEEN_DELETED_FROM_YOUR_FRIENDS_LIST,
        &[SmParam::Text(friend.name.clone())],
    );

    // CT_0 only refreshes the client rosters when the ex-friend is online:
    // `L2Friend(target, 3)` to the player and `L2Friend(player, 3)` back.
    if is_online(world, friend.char_id) {
        let player_name = player_name_or_empty(world, player);
        if let Some(fl) = world.objects.get_component_mut::<Friends>(&friend.char_id) {
            fl.0.retain(|f| f.char_id != player);
        }
        send_to_player(
            world,
            player,
            server_packets::l2_friend(l2_friend_action::REMOVE, &friend.name, true, friend.char_id),
        );
        send_to_player(
            world,
            friend.char_id,
            server_packets::l2_friend(l2_friend_action::REMOVE, &player_name, true, player),
        );
    }
}

pub(crate) fn handle_request_friend_list(world: &mut World, client_id: u32) {
    let Some(player) = world.player_oid(client_id) else {
        return;
    };
    let Some(friends) = world.objects.get_component::<Friends>(&player).cloned() else {
        return;
    };
    send_sm_to_player(world, player, sm_ids::FRIENDS_LIST, &[]);
    for f in &friends.0 {
        let id = if is_online(world, f.char_id) {
            sm_ids::S1_CURRENTLY_ONLINE
        } else {
            sm_ids::S1_CURRENTLY_OFFLINE
        };
        send_sm_to_player(world, player, id, &[SmParam::Text(f.name.clone())]);
    }
    send_sm_to_player(world, player, sm_ids::EMPTY_3, &[]);
}

pub(crate) fn handle_request_send_friend_msg(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(player) = world.player_oid(client_id) else {
        return;
    };
    let Some(pkt) = cp::social::RequestSendFriendMsg::read(body) else {
        return;
    };
    if pkt.message.is_empty() || pkt.message.chars().count() > 300 {
        return;
    }
    // The receiver must be online and have the *sender* on their list.
    let receiver = find_player_by_name(world, &pkt.receiver)
        .map(|(_, oid)| oid)
        .filter(|&oid| {
            world
                .objects
                .get_component::<Friends>(&oid)
                .is_some_and(|fl| fl.0.iter().any(|f| f.char_id == player))
        });
    let Some(receiver) = receiver else {
        send_sm_to_player(world, player, sm_ids::THAT_PLAYER_IS_NOT_ONLINE, &[]);
        return;
    };
    let sender_name = player_name_or_empty(world, player);
    send_to_player(
        world,
        receiver,
        server_packets::l2_friend_say(&sender_name, &pkt.receiver, &pkt.message),
    );
}
