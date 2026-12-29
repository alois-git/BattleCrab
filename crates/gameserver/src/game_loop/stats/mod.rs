//! Everything that changes the stats of a creature apart from ordinary buffs: passive
//! skills that need certain armor, augmentations, the night, the weight carried, and the
//! recovery of HP, MP and CP.

pub(crate) mod context;
pub(crate) mod night_stats;
pub(in crate::game_loop) mod options;
pub(in crate::game_loop) mod passive_skills;
pub(crate) mod regen;
pub(crate) mod weight;
