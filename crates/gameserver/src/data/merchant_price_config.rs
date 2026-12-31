//! What a merchant adds to an item's price, depending on the town
//! (`data/MerchantPriceConfig.xml`).
//!
//! The two percentages, the base tax and the castle's, are added to each other.

use super::xml::{self, attr_i32};
use super::zone_data::ZoneData;
use quick_xml::events::Event;

const PATH: &str = "data/MerchantPriceConfig.xml";

/// Calculated in whole numbers: with `f64` rates, 60,000 adena plus 35 % can become 80,999.
pub fn price_with_tax(price: i64, tax_percent: i32) -> i64 {
    price * i64::from(100 + tax_percent) / 100
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct MerchantPriceConfig {
    pub id: i32,
    pub base_tax_percent: i32,
    /// The castle whose rate is added.
    pub castle_id: Option<i32>,
    /// The town zone whose merchants use it.
    pub zone_id: Option<i32>,
    /// Merchants that use it wherever they stand.
    pub npc_ids: Vec<i32>,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MerchantPriceTable {
    pub configs: Vec<MerchantPriceConfig>,
    pub default_id: i32,
}

impl MerchantPriceTable {
    pub fn load_from(file_path: &str) -> Self {
        let mut table = Self::default();
        let Ok(content) = std::fs::read_to_string(format!("{file_path}{PATH}")) else {
            tracing::warn!("MerchantPriceTable: {PATH} is missing, shops add no tax.");
            return table;
        };
        for event in xml::events_trimmed(&content) {
            let (Event::Start(e) | Event::Empty(e)) = event else {
                continue;
            };
            match e.name().as_ref() {
                "merchantPriceConfig" => {
                    table.default_id = attr_i32(&e, "defaultPriceConfig").unwrap_or(0);
                }
                "priceConfig" => table.configs.push(MerchantPriceConfig {
                    id: attr_i32(&e, "id").unwrap_or(0),
                    base_tax_percent: attr_i32(&e, "baseTax").unwrap_or(0),
                    castle_id: attr_i32(&e, "castleId"),
                    zone_id: attr_i32(&e, "zoneId"),
                    npc_ids: xml::attr_str(&e, "npcIds")
                        .map(|ids| {
                            ids.split_whitespace()
                                .filter_map(|id| id.parse().ok())
                                .collect()
                        })
                        .unwrap_or_default(),
                }),
                _ => {}
            }
        }
        tracing::info!(
            "MerchantPriceTable: loaded {} price configs.",
            table.configs.len()
        );
        table
    }

    /// The config that names the merchant, or else the first whose town touches
    /// the merchant's map tile, even when the merchant stands outside the town.
    pub fn of_merchant(
        &self,
        npc_id: i32,
        zones: &ZoneData,
        x: i32,
        y: i32,
    ) -> Option<&MerchantPriceConfig> {
        let town_is_near = |config: &&MerchantPriceConfig| {
            config
                .zone_id
                .and_then(|id| zones.by_id(id))
                .is_some_and(|zone| zone.touches_tile_of(x, y))
        };
        self.configs
            .iter()
            .find(|config| config.npc_ids.contains(&npc_id))
            .or_else(|| self.configs.iter().find(town_is_near))
            .or_else(|| self.configs.iter().find(|c| c.id == self.default_id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merchants_get_the_config_of_the_town_on_their_tile() {
        let table = MerchantPriceTable::load_from(crate::data::DIST_GAME);
        let zones = ZoneData::load_from(crate::data::DIST_GAME);
        assert_eq!(table.configs.len(), 27);

        let config_of = |npc_id, x, y| {
            table
                .of_merchant(npc_id, &zones, x, y)
                .map(|c| (c.base_tax_percent, c.castle_id))
        };
        let config_at = |x, y| config_of(0, x, y);
        assert_eq!(config_at(83400, 147900), Some((10, Some(3))), "Giran");
        assert_eq!(config_at(-14000, 123000), Some((20, Some(1))), "Gludio");
        assert_eq!(config_at(17400, 170000), Some((50, Some(2))), "Floran");
        // Config 18, the default: no town near the Valakas lair.
        assert_eq!(config_at(212000, -115000), Some((10, Some(1))));
        assert_eq!(config_of(30420, -61717, 75401), Some((50, None)), "Tyra");
    }
}
