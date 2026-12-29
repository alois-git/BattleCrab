//! Jobs that follow the clock: the game time, the daily reset, the scheduled restart,
//! custom mail, and the variables of the server.

pub(crate) mod custom_mail;
pub(in crate::game_loop) mod daily_tasks;
pub(crate) mod game_time;
pub(crate) mod global_vars;
pub(crate) mod restart;
