//! Handles the requests of clients: it reads the packets and calls the right part of the
//! game. The connection itself is in [`crate::game_loop::net`].

pub(in crate::game_loop) mod actions;
pub(in crate::game_loop) mod bypass;
pub(in crate::game_loop) mod dispatch;
pub(crate) mod flood;
pub(in crate::game_loop) mod lobby;
pub(crate) mod probes;
pub(in crate::game_loop) mod shortcuts;
pub(in crate::game_loop) mod user_commands;
