//! Inbound (client → server) packets. Ported 1:1 from CT_0's
//! `gameserver/network/clientpackets` `readImpl`s. `ProtocolVersion` is read
//! by the connection task; everything else is parsed and dispatched on the
//! game thread (`game_loop::client::dispatch`).
//!
//! # Opcodes that are read and dropped
//!
//! CT_0's `ClientPackets` wires a handful of base opcodes whose `runImpl`
//! changes nothing; `dispatch::on_packet` accepts them in an empty arm
//! rather than reporting them as unknown:
//!
//! - `MOVE_WITH_DELTA` (0x41) — empty `runImpl`.
//! - `REQUEST_PLEDGE_EXTENDED_INFO` (0x67) — empty `runImpl`.
//! - `GAME_GUARD_REPLY` (0xCA) — validates a SHA and stores the result in a
//!   flag nothing reads; `GameGuardQuery` is never sent anyway.
//! - `REQUEST_SURRENDER_PERSONALLY` (0x69), `REQUEST_BUY_PROCURE` (0xC3) —
//!   `null` handlers in `ClientPackets`.
//! - `REQUEST_REPLY_START_PLEDGE_WAR` (0x4E), `REQUEST_REPLY_STOP_PLEDGE_WAR`
//!   (0x50), `REQUEST_REPLY_SURRENDER_PLEDGE_WAR` (0x52) — ignored on
//!   purpose, unlike CT_0, where they act on any pending request (a party or
//!   trade invite too) without checks. The server never asks the question
//!   they answer: war declarations act at once (see
//!   [`crate::game_loop::clans::wars`] and the comment in the dispatcher).

pub mod combat;
pub mod commerce;
pub mod ex_opcodes;
pub mod items;
pub mod movement;
pub mod opcodes;
pub mod party;
pub mod quests;
pub mod session;
pub mod shortcuts;
pub mod social;
