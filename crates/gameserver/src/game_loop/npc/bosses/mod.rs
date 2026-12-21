//! Raid and grand bosses: the per-boss encounter scripts plus the shared
//! framework they sit on (persistent status in [`grand_boss`], DB-backed
//! respawns in [`boss_respawn`], the three most dangerous attackers in
//! [`threats`], the level-gap curse in [`raid_curse`], and small lair
//! helpers in [`common`]).
//!
//! Submodules are re-exported from [`crate::game_loop`] (`game_loop`), so callers keep
//! addressing them as `game_loop::sailren`, `game_loop::valakas`, etc.

pub(crate) mod boss_respawn;
pub(crate) mod combat;
pub(crate) mod common;
pub(crate) mod frintezza;
pub(crate) mod grand_boss;
pub(crate) mod raid_curse;
pub(crate) mod sailren;
pub(crate) mod threats;
pub(crate) mod valakas;
