//! `data/ClanHallDeco.xml`: what each level of a clan hall function costs.

use std::collections::HashMap;

use quick_xml::events::Event;

use crate::data::xml::{self, attr_i32, attr_i64};
use crate::model::clan_hall::HallFunction;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct HallFunctionPrice {
    pub adena: i64,
    /// How many days one payment lasts.
    pub days: i64,
    /// The number the client gets to draw the furniture: 0 is nothing, 2 is the
    /// richest.
    pub decoration_depth: u8,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ClanHallDecoData {
    prices: HashMap<(i32, i32), HallFunctionPrice>,
}

impl ClanHallDecoData {
    pub fn price(&self, function: HallFunction, level: i32) -> Option<&HallFunctionPrice> {
        self.prices.get(&(function.id(), level))
    }

    pub fn load_from(root: &str) -> Self {
        let path = format!("{root}data/ClanHallDeco.xml");
        let content = std::fs::read_to_string(&path).unwrap_or_else(|error| {
            tracing::warn!("Clan hall functions: cannot read {path}: {error}");
            String::new()
        });
        let mut prices = HashMap::new();
        for event in xml::events(&content) {
            if let Event::Empty(e) | Event::Start(e) = event
                && e.name().as_ref() == "deco"
                && let (Some(function_id), Some(level)) =
                    (attr_i32(&e, "type"), attr_i32(&e, "level"))
            {
                let price = HallFunctionPrice {
                    adena: attr_i64(&e, "price").unwrap_or(0),
                    days: attr_i64(&e, "days").unwrap_or(1),
                    decoration_depth: attr_i32(&e, "depth").unwrap_or(0) as u8,
                };
                prices.insert((function_id, level), price);
            }
        }
        Self { prices }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::clan_hall_data::load_clan_halls;

    #[test]
    fn every_level_a_manager_offers_has_a_price() {
        let prices = ClanHallDecoData::load_from(crate::data::DIST_GAME);
        for hall in load_clan_halls(crate::data::DIST_GAME).values() {
            for function in HallFunction::ALL {
                for &level in function.offered_levels(hall) {
                    let price = prices.price(function, level);
                    assert!(
                        price.is_some_and(|p| p.adena > 0 && p.days > 0),
                        "{} {function:?} {level}",
                        hall.name
                    );
                }
            }
        }
    }
}
