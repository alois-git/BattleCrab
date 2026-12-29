//! The packets that the client sends. The connection task reads `ProtocolVersion`. The game
//! thread reads all others (`game_loop::client::dispatch`).
//!
//! These packets are accepted but do nothing:
//!
//! - `MOVE_WITH_DELTA` (0x41), `REQUEST_PLEDGE_EXTENDED_INFO` (0x67),
//!   `REQUEST_SURRENDER_PERSONALLY` (0x69) and `REQUEST_BUY_PROCURE` (0xC3).
//! - `GAME_GUARD_REPLY` (0xCA): the server never sends the question.
//! - `REQUEST_REPLY_START_PLEDGE_WAR` (0x4E), `REQUEST_REPLY_STOP_PLEDGE_WAR` (0x50) and
//!   `REQUEST_REPLY_SURRENDER_PLEDGE_WAR` (0x52): a declared war starts at once, so the
//!   server never asks. See [`crate::game_loop::clans::wars`].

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
