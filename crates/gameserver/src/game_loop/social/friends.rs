//! Friends: inviting, answering, removing, the list, messages, and telling friends when a
//! player comes or goes.

use crate::db::FriendInfo;
use crate::game_loop::helpers::{
    client_for_player, is_gm, player_name_or_empty, send_sm_to_player, send_to_player,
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

/// Tells the friends of a player who has entered the world.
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

/// Tells the friends of a player who leaves. Must be called while the character still
/// exists.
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

pub(crate) fn handle_request_friend_invite(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(player) = world.player_oid(client_id) else {
        return;
    };
    let Some(name) = cp::social::read_name(body) else {
        return;
    };
    match find_invitable_player(world, player, &name) {
        Ok(friend) => {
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
        }
        Err((message, params)) => {
            send_sm_to_player(world, player, message, &params);
            send_to_player(
                world,
                player,
                server_packets::friend_add_request_result(false),
            );
        }
    }
}

/// The player with this name, or the message that says why they cannot be invited. aCis and
/// the original C4 server have the same rules (`RequestFriendInvite`, `FriendAddRequest`).
fn find_invitable_player(
    world: &World,
    player: i32,
    name: &str,
) -> Result<i32, (i16, Vec<SmParam>)> {
    let with_name = |message: i16| Err((message, vec![SmParam::Text(name.to_string())]));
    let is_busy = |oid: i32| world.objects.has_component::<PendingRequest>(&oid);

    if is_busy(player) {
        return Err((sm_ids::WAITING_FOR_ANOTHER_REPLY, vec![]));
    }
    let Some((_, friend)) = find_player_by_name(world, name) else {
        return Err((sm_ids::THAT_PLAYER_IS_NOT_ONLINE, vec![]));
    };
    if friend == player {
        return Err((
            sm_ids::YOU_CANNOT_ADD_YOURSELF_TO_YOUR_OWN_FRIEND_LIST_2,
            vec![],
        ));
    }
    if is_gm(world, friend) && !is_gm(world, player) {
        return Err((
            sm_ids::THE_OTHER_PLAYER_IS_REJECTING_FRIEND_INVITATIONS,
            vec![],
        ));
    }
    if block_list::is_in_block_list(world, friend, player) {
        return with_name(sm_ids::S1_HAS_PLACED_YOU_ON_HIS_HER_IGNORE_LIST_2);
    }
    if block_list::is_blocked(world, friend, player) {
        return with_name(sm_ids::S1_IS_BLOCKING_EVERYTHING);
    }
    if has_friend(world, player, friend) {
        return with_name(sm_ids::THIS_PLAYER_IS_ALREADY_REGISTERED_IN_YOUR_FRIENDS_LIST);
    }
    if let Some(message) = full_list_message(world, player, friend) {
        return Err((message, vec![]));
    }
    if is_busy(friend) {
        return Err((sm_ids::WAITING_FOR_ANOTHER_REPLY, vec![]));
    }
    Ok(friend)
}

fn has_friend(world: &World, player: i32, friend: i32) -> bool {
    world
        .objects
        .get_component::<Friends>(&player)
        .is_some_and(|friends| friends.0.iter().any(|f| f.char_id == friend))
}

/// The message to the player who invites, if one of the two lists is full.
fn full_list_message(world: &World, requestor: i32, invited: i32) -> Option<i16> {
    if friend_count(world, requestor) >= MAX_FRIENDS {
        Some(sm_ids::YOU_MAY_REGISTER_UP_TO_64_PEOPLE_ON_YOUR_LIST)
    } else if friend_count(world, invited) >= MAX_FRIENDS {
        Some(sm_ids::YOU_CANNOT_BE_REGISTERED_BECAUSE_THE_OTHER_PERSON_HAS_ALREADY_REGISTERED_64_PEOPLE_ON_HIS_HER_LIST)
    } else {
        None
    }
}

pub(crate) fn handle_request_answer_friend_invite(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(player) = world.player_oid(client_id) else {
        return;
    };
    let has_accepted = cp::social::read_friend_answer(body) == Some(1);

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
    // Both lists may have been filled since the invitation.
    let full_list = full_list_message(world, requestor, player).filter(|_| has_accepted);
    if let Some(message) = full_list {
        send_sm_to_player(world, requestor, message, &[]);
    }
    if !has_accepted || full_list.is_some() || has_friend(world, requestor, player) {
        send_to_player(
            world,
            requestor,
            server_packets::friend_add_request_result(false),
        );
        return;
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

    for oid in [requestor, player] {
        send_to_player(world, oid, server_packets::friend_add_request_result(true));
    }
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

pub(crate) fn handle_request_friend_del(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(player) = world.player_oid(client_id) else {
        return;
    };
    let Some(name) = cp::social::read_name(body) else {
        return;
    };

    // The friend list has the names, so this also works for friends who are offline.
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

    // The friend's own list is only updated on the screen if the friend is online.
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
