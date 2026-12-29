//! A short way to stop a command with a message. A command often needs a target, a clan or
//! a number, and must say so if it is missing:
//!
//! ```ignore
//! let target  = target::current_player(world, object_id).or_sm(sm_ids::INVALID_TARGET)?;
//! let clan_id = helpers::clan_of(world, target).or_sm(sm_ids::THE_TARGET_MUST_BE_A_CLAN_MEMBER)?;
//! ```
//!
//! The message is chosen here and not in the function that searches, because different
//! commands use different messages for the same problem. The command returns a
//! [`Guard<()>`], and [`finish`] sends the message.

use crate::game_loop::helpers;
use crate::network::server_packets::{SmParam, sm_ids};
use crate::world::World;

/// Why a command stopped before it did anything, and what the player is told.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Reject {
    /// A system message without a value.
    Sm(i16),
    /// A system message with values, such as `S1_IS_NOT_A_CLAN_LEADER` with the name.
    SmWith(i16, Vec<SmParam>),
    /// Free text.
    Msg(String),
    /// Like [`Reject::Msg`], but the command also skips what it normally does at the end,
    /// such as showing its page again.
    Abort(String),
    /// The player is told nothing.
    Silent,
}

/// `Err` when the request was refused.
pub(crate) type Guard<T> = Result<T, Reject>;

/// Turns a missing value into a message. It also works for a condition with
/// `cond.then_some(())`.
pub(crate) trait OrReject<T> {
    fn or_sm(self, message_id: i16) -> Guard<T>;
    fn or_sm_with(self, message_id: i16, params: Vec<SmParam>) -> Guard<T>;
    /// Stops with a free text.
    fn or_msg(self, text: impl Into<String>) -> Guard<T>;
    /// Stops with a text and skips the end of the command, see [`Reject::Abort`].
    fn or_abort(self, text: impl Into<String>) -> Guard<T>;
    fn or_silent(self) -> Guard<T>;
}

impl<T> OrReject<T> for Option<T> {
    fn or_sm(self, message_id: i16) -> Guard<T> {
        self.ok_or(Reject::Sm(message_id))
    }

    fn or_sm_with(self, message_id: i16, params: Vec<SmParam>) -> Guard<T> {
        self.ok_or(Reject::SmWith(message_id, params))
    }

    fn or_msg(self, text: impl Into<String>) -> Guard<T> {
        self.ok_or_else(|| Reject::Msg(text.into()))
    }

    fn or_abort(self, text: impl Into<String>) -> Guard<T> {
        self.ok_or_else(|| Reject::Abort(text.into()))
    }

    fn or_silent(self) -> Guard<T> {
        self.ok_or(Reject::Silent)
    }
}

/// Tells the player why the request was refused.
pub(crate) fn report(world: &World, client_id: u32, reject: Reject) {
    match reject {
        Reject::Sm(id) => helpers::send_sm_to_client(world, client_id, id, &[]),
        Reject::SmWith(id, params) => helpers::send_sm_to_client(world, client_id, id, &params),
        Reject::Msg(text) | Reject::Abort(text) => {
            helpers::send_sm_to_client(world, client_id, sm_ids::S1_2, &[SmParam::Text(text)])
        }
        Reject::Silent => {}
    }
}

pub(crate) fn finish(world: &World, client_id: u32, result: Guard<()>) {
    if let Err(reject) = result {
        report(world, client_id, reject);
    }
}
