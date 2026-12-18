//! Port of `model/BlockList` + `clientpackets/RequestBlock` — the per-player
//! ignore list, and the `isBlocked` filter every broadcast channel applies.
//!
//! **`isBlocked` is two things ORed together**, and reading either alone is a
//! bug:
//!
//! ```text
//! isBlocked(owner, target) = owner.isBlockAll() || owner.isInBlockList(target)
//! ```
//!
//! `isBlockAll()` is `Player.getMessageRefusal()` — message-refusal / silence
//! mode, which this port already had as [`AdminFlags::silence`] and which the
//! whisper handler was already honouring. `isInBlockList` is the persisted list
//! this module adds ([`World::block_lists`]). A player in refusal mode has an
//! *empty* block list and still blocks everyone, which is exactly why
//! [`is_blocked`] exists rather than callers reading either source directly.
//!
//! **The list is the receiver's, never the speaker's.** Every call site passes
//! the person who would *hear* the line as `owner`. The single exception is
//! `ChatShout`'s in-region branch, which checks both directions — see
//! `game_loop::chat`.
//!
//! Blocking is **not** mutual: one row, one direction. Java's
//! `character_friends` stores friends at `relation = 0` and blocks at
//! `relation = 1`.

use crate::game_loop::helpers::{
    is_friend, is_gm, send_message, send_sm_bare_to_client as send_sm, send_to_client,
};
use crate::game_loop::social::char_names;
use crate::model::components::player::AdminFlags;
use crate::network::server_packets::{self, sm_ids};
use crate::world::World;

/// `RequestBlock`'s five sub-commands (the leading int of the packet).
const BLOCK: i32 = 0;
const UNBLOCK: i32 = 1;
const BLOCKLIST: i32 = 2;
const ALLBLOCK: i32 = 3;
const ALLUNBLOCK: i32 = 4;

/// Java `BlockList.isBlocked(listOwner, target)` — whether `owner` refuses to
/// hear from `target`.
///
/// Both halves, in Java's order: message-refusal mode first (it blocks
/// everyone regardless of the list), then the list itself.
pub(crate) fn is_blocked(world: &World, owner_oid: i32, target_oid: i32) -> bool {
    let block_all = world
        .objects
        .get_component::<AdminFlags>(&owner_oid)
        .is_some_and(|f| f.silence);
    block_all || is_in_block_list(world, owner_oid, target_oid)
}

/// The persisted half — Java `BlockList.isInBlockList`. Works for an offline
/// owner, which `RequestSendPost` depends on.
pub(crate) fn is_in_block_list(world: &World, owner_oid: i32, target_oid: i32) -> bool {
    world
        .block_lists
        .get(&owner_oid)
        .is_some_and(|set| set.contains(&target_oid))
}

/// Port of `clientpackets/RequestBlock` (0xA9).
pub(crate) fn handle_request_block(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(player_oid) = world.player_oid(client_id) else {
        return;
    };
    let mut r = commons::network::PacketReader::new(body);
    let Some(kind) = r.read_i32() else {
        return;
    };

    match kind {
        BLOCK | UNBLOCK => {
            // Only these two carry a name.
            let Some(name) = r.read_string() else {
                return;
            };
            // CT_0 `RequestBlock`: both arms share the unknown-name, GM and
            // self guards before branching.
            let Some(target_oid) = resolve(world, &name) else {
                send_sm(
                    world,
                    client_id,
                    sm_ids::YOU_HAVE_FAILED_TO_REGISTER_THE_USER_TO_YOUR_IGNORE_LIST,
                );
                return;
            };
            if is_gm(world, target_oid) {
                send_sm(world, client_id, sm_ids::YOU_MAY_NOT_IMPOSE_A_BLOCK_ON_A_GM);
                return;
            }
            if target_oid == player_oid {
                return;
            }
            if kind == BLOCK {
                add_to_block_list(world, client_id, player_oid, target_oid);
            } else {
                remove_from_block_list(world, client_id, player_oid, target_oid);
            }
        }
        BLOCKLIST => send_list_to_owner(world, client_id, player_oid),
        ALLBLOCK => set_block_all(world, client_id, player_oid, true),
        ALLUNBLOCK => set_block_all(world, client_id, player_oid, false),
        other => {
            tracing::info!("Unknown 0xA9 block type: {other}");
        }
    }
}

/// CT_0 `BlockList.addToBlockList`: already-a-friend, already-blocked and
/// the 64-name cap, in that order.
fn add_to_block_list(world: &mut World, client_id: u32, owner_oid: i32, target_oid: i32) {
    if is_friend(world, owner_oid, target_oid) {
        send_sm(
            world,
            client_id,
            sm_ids::THIS_PLAYER_IS_ALREADY_REGISTERED_IN_YOUR_FRIENDS_LIST,
        );
        return;
    }
    let already = is_in_block_list(world, owner_oid, target_oid);
    if already {
        // Java sends this as a literal `sendMessage`, not a SystemMessage.
        send_message(world, client_id, "Already in ignore list.");
        return;
    }
    if world.block_lists.get(&owner_oid).map_or(0, |set| set.len()) >= 64 {
        send_sm(
            world,
            client_id,
            sm_ids::YOU_CAN_ONLY_REGISTER_UP_TO_64_NAMES_ON_YOUR_EXCLUDE_LIST,
        );
        return;
    }

    world
        .block_lists
        .entry(owner_oid)
        .or_default()
        .insert(target_oid);
    let _ = world.db.send(crate::db::DbCommand::InsertBlock {
        owner: owner_oid,
        target: target_oid,
    });

    let display = char_names::char_name_by_id(world, target_oid);
    send_sm_str(
        world,
        client_id,
        sm_ids::S1_HAS_BEEN_ADDED_TO_YOUR_IGNORE_LIST,
        &display,
    );

    // The blocked player is *told*, if online — so blocking is not silent.
    let owner_name = char_names::char_name_by_id(world, owner_oid);
    if let Some(cid) = client_of(world, target_oid) {
        send_sm_str(
            world,
            cid,
            sm_ids::S1_HAS_PLACED_YOU_ON_HIS_HER_IGNORE_LIST,
            &owner_name,
        );
    }
}

/// Java `BlockList.removeFromBlockList`.
fn remove_from_block_list(world: &mut World, client_id: u32, owner_oid: i32, target_oid: i32) {
    if !is_in_block_list(world, owner_oid, target_oid) {
        send_sm(world, client_id, sm_ids::THAT_IS_THE_INCORRECT_TARGET);
        return;
    }

    if let Some(set) = world.block_lists.get_mut(&owner_oid) {
        set.remove(&target_oid);
    }
    let _ = world.db.send(crate::db::DbCommand::DeleteBlock {
        owner: owner_oid,
        target: target_oid,
    });

    let display = char_names::char_name_by_id(world, target_oid);
    send_sm_str(
        world,
        client_id,
        sm_ids::S1_HAS_BEEN_REMOVED_FROM_YOUR_IGNORE_LIST,
        &display,
    );
}

/// Java `BlockList.sendListToOwner`.
fn send_list_to_owner(world: &World, client_id: u32, owner_oid: i32) {
    let ids: Vec<i32> = world
        .block_lists
        .get(&owner_oid)
        .map(|set| {
            let mut v: Vec<i32> = set.iter().copied().collect();
            // A `HashSet` has no order; sort so the window is stable between
            // openings rather than reshuffling on each request.
            v.sort_unstable();
            v
        })
        .unwrap_or_default();
    // Interlude has no block-list window: a header, one numbered line per
    // entry, and a footer rule, all as chat-box system messages.
    send_sm(world, client_id, sm_ids::IGNORE_LIST);
    for (i, id) in ids.into_iter().enumerate() {
        let name = char_names::char_name_by_id(world, id);
        crate::game_loop::helpers::send_message(world, client_id, &format!("{}. {name}", i + 1));
    }
    send_sm(world, client_id, sm_ids::EMPTY_3);
}

/// Java `BlockList.setBlockAll` — message-refusal mode, the `isBlockAll()`
/// half of `isBlocked`. Shares its flag with the GM `//silence` toggle, as
/// Java shares `getMessageRefusal()`.
fn set_block_all(world: &mut World, client_id: u32, owner_oid: i32, on: bool) {
    send_sm(
        world,
        client_id,
        if on {
            sm_ids::YOU_ARE_NOW_BLOCKING_EVERYTHING
        } else {
            sm_ids::YOU_ARE_NO_LONGER_BLOCKING_EVERYTHING
        },
    );
    let mut flags = world
        .objects
        .get_component::<AdminFlags>(&owner_oid)
        .copied()
        .unwrap_or_default();
    flags.silence = on;
    world.objects.add_components(&owner_oid, flags);
}

// ---------------------------------------------------------------------------

/// Java `CharInfoTable.getIdByName` — works for offline characters.
fn resolve(world: &World, name: &str) -> Option<i32> {
    char_names::char_id_by_name(world, name)
}

fn client_of(world: &World, object_id: i32) -> Option<u32> {
    world.clients.iter().find_map(|(&cid, cs)| match cs {
        crate::session::ClientSession::InGame(s) if s.player_object_id() == object_id => Some(cid),
        _ => None,
    })
}

fn send_sm_str(world: &World, client_id: u32, message_id: i16, text: &str) {
    send_to_client(
        world,
        client_id,
        server_packets::system_message_with(
            message_id,
            &[commons::system_messages::SmParam::Text(text.to_string())],
        ),
    );
}
