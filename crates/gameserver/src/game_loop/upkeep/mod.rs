//! Wall-clock housekeeping — the chores that run off the calendar rather than
//! off anything a player did: the in-game clock, the daily reset, the
//! scheduled restart, the custom-mail poll and the server-wide variable store.
//!
//! Java scatters these across `taskmanager/GameTimeTaskManager`,
//! `instancemanager/DailyTaskManager`, `ServerRestartManager`,
//! `managers/CustomMailManager` and `GlobalVariablesManager`.

pub(crate) mod custom_mail;
pub(in crate::game_loop) mod daily_tasks;
pub(crate) mod game_time;
pub(crate) mod global_vars;
pub(crate) mod restart;
