//! The formulas for damage, chances and times. They get all values as parameters and do not
//! know the world. The callers add the factors for elements and traits.

pub mod heal;
pub mod land_rate;
pub mod magic;
pub mod physical;
pub mod physical_skill;
pub mod progression;
pub mod timing;
