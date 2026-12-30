//! Where things are in the world: movement, boats, falling, water, zones, instances, and
//! who can see whom.

pub(crate) mod boats;
pub(crate) mod effect_zones;
pub(crate) mod falling;
pub(crate) mod instances;
pub(crate) mod no_restart;
pub(crate) mod observation;
pub(crate) mod position;
pub(crate) mod sight;
pub(in crate::game_loop) mod visibility;
pub(crate) use visibility::visible_creatures;
pub(crate) mod static_objects;
pub(crate) mod water;
pub(crate) mod zones;
