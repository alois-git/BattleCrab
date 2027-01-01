//! What a player keeps from a festival until the score is registered. It is
//! stored with the player's variables, so it survives a relog.

use crate::game_loop::helpers::{player_var, set_player_var, unset_player_var};
use crate::model::festival::RoomKey;
use crate::model::seven_signs::Cabal;
use crate::world::World;

const MEMO: &str = "FestivalMemo";
const RIFT_OFFER: &str = "FestivalRiftOffer";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Memo {
    pub entered_at_ms: i64,
    /// Only the leader who paid knows the room, so only he can register.
    pub room: Option<RoomKey>,
}

pub(crate) fn read(world: &World, player: i32) -> Option<Memo> {
    let mut parts = player_var(world, player, MEMO)?.split(':');
    let entered_at_ms = parts.next()?.parse().ok()?;
    let room = match (parts.next(), parts.next()) {
        (Some(side), Some(festival_id)) => Some(RoomKey {
            side: Cabal::from_short_name(side),
            festival_id: festival_id.parse().ok()?,
        }),
        _ => None,
    };
    Some(Memo {
        entered_at_ms,
        room,
    })
}

pub(super) fn write(world: &mut World, player: i32, memo: Memo) {
    let mut value = memo.entered_at_ms.to_string();
    if let Some(room) = memo.room {
        value.push_str(&format!(":{}:{}", room.side.short_name(), room.festival_id));
    }
    set_player_var(world, player, MEMO, value);
}

pub(super) fn remove(world: &mut World, player: i32) {
    unset_player_var(world, player, MEMO);
}

/// The members a strong party can take to the Dimensional Rift, or give
/// fragments to. Kept by the leader until he chooses.
pub(super) fn read_rift_offer(world: &World, leader: i32) -> Option<Vec<i32>> {
    Some(super::parse_ids(player_var(world, leader, RIFT_OFFER)?))
}

pub(super) fn write_rift_offer(world: &mut World, leader: i32, members: &[i32]) {
    set_player_var(world, leader, RIFT_OFFER, super::join_ids(members));
}

pub(super) fn remove_rift_offer(world: &mut World, leader: i32) {
    unset_player_var(world, leader, RIFT_OFFER);
}
