//! The state of a player character: inventory, subclasses, dyes, recommendations, PC-café
//! points and sitting. The numbers for combat are in [`crate::game_loop::stats`].

pub(crate) mod henna;
pub mod inventory;
pub(crate) mod pc_cafe;
pub(crate) mod player_info;
pub(in crate::game_loop) mod reco;
pub(in crate::game_loop) mod sit_stand;
pub(crate) mod subclass;
