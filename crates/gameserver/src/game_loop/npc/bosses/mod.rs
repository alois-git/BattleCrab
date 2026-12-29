//! Raid bosses and grand bosses: their scripts, and what they share. That is their stored
//! state ([`grand_boss`]), the respawns ([`boss_respawn`]), the most dangerous attackers
//! ([`threats`]), the curse for high levels ([`raid_curse`]), the jump to players they
//! cannot reach ([`safe_spots`]) and small helpers ([`common`]).

pub(crate) mod boss_respawn;
pub(crate) mod combat;
pub(crate) mod common;
pub(crate) mod grand_boss;
pub(crate) mod raid_curse;
pub(crate) mod safe_spots;
pub(crate) mod threats;
