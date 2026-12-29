//! The manor of each castle: the seeds it sells and the crops it buys back, for the current
//! period and the next one. The seeds themselves are described in
//! [`crate::data::manor_data`], and [`crate::game_loop::manor`] changes the periods.

use std::collections::HashMap;

/// A seed that the manor sells.
#[derive(Debug, Clone)]
pub struct SeedProduction {
    pub seed_id: i32,
    /// How many are left.
    pub amount: i64,
    pub price: i64,
    /// How many there were at the start of the period.
    pub start_amount: i64,
}

impl SeedProduction {
    /// Returns `false` and changes nothing if less than `value` is left.
    pub fn decrease_amount(&mut self, value: i64) -> bool {
        decrease_amount(&mut self.amount, value)
    }
}

/// Returns `false` and changes nothing if less than `value` is left.
fn decrease_amount(amount: &mut i64, value: i64) -> bool {
    if *amount - value < 0 {
        return false;
    }
    *amount -= value;
    true
}

/// A crop that the manor buys back.
#[derive(Debug, Clone)]
pub struct CropProcure {
    pub crop_id: i32,
    /// Quantity left to buy (mutated as players sell crops).
    pub amount: i64,
    pub price: i64,
    pub start_amount: i64,
    /// Which of the rewards the crop is exchanged for (0, 1 or 2).
    pub reward_type: i32,
}

impl CropProcure {
    pub fn decrease_amount(&mut self, value: i64) -> bool {
        decrease_amount(&mut self.amount, value)
    }
}

/// What part of the manor's day it is (see [`crate::game_loop::manor`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ManorMode {
    Disabled,
    Modifiable,
    Maintenance,
    #[default]
    Approved,
}

impl ManorMode {
    /// The name under which the mode is saved.
    pub fn name(self) -> &'static str {
        match self {
            Self::Disabled => "Disabled",
            Self::Modifiable => "Modifiable",
            Self::Maintenance => "Maintenance",
            Self::Approved => "Approved",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        [Self::Modifiable, Self::Maintenance, Self::Approved]
            .into_iter()
            .find(|mode| mode.name() == name)
    }
}

/// The lists of every castle, by castle id, and the current [`ManorMode`].
#[derive(Debug, Default)]
pub struct ManorState {
    mode: ManorMode,
    production: HashMap<i32, Vec<SeedProduction>>,
    production_next: HashMap<i32, Vec<SeedProduction>>,
    procure: HashMap<i32, Vec<CropProcure>>,
    procure_next: HashMap<i32, Vec<CropProcure>>,
}

impl ManorState {
    pub fn mode(&self) -> ManorMode {
        self.mode
    }

    pub fn set_mode(&mut self, mode: ManorMode) {
        self.mode = mode;
    }

    /// The settings are fixed and cannot be changed.
    pub fn is_manor_approved(&self) -> bool {
        self.mode == ManorMode::Approved
    }

    /// The castle owner may change the settings for the next period.
    pub fn is_modifiable_period(&self) -> bool {
        self.mode == ManorMode::Modifiable
    }

    /// The lists are being moved to the next period.
    pub fn is_under_maintenance(&self) -> bool {
        self.mode == ManorMode::Maintenance
    }

    pub fn seed_production(&self, castle_id: i32, next_period: bool) -> &[SeedProduction] {
        let map = if next_period {
            &self.production_next
        } else {
            &self.production
        };
        map.get(&castle_id).map(Vec::as_slice).unwrap_or(&[])
    }

    pub fn seed_product(
        &self,
        castle_id: i32,
        seed_id: i32,
        next_period: bool,
    ) -> Option<&SeedProduction> {
        self.seed_production(castle_id, next_period)
            .iter()
            .find(|s| s.seed_id == seed_id)
    }

    pub fn crop_procure(&self, castle_id: i32, next_period: bool) -> &[CropProcure] {
        let map = if next_period {
            &self.procure_next
        } else {
            &self.procure
        };
        map.get(&castle_id).map(Vec::as_slice).unwrap_or(&[])
    }

    pub fn crop_procure_for(
        &self,
        castle_id: i32,
        crop_id: i32,
        next_period: bool,
    ) -> Option<&CropProcure> {
        self.crop_procure(castle_id, next_period)
            .iter()
            .find(|c| c.crop_id == crop_id)
    }

    /// Install a castle's seed-production list for a period (boot load / setup).
    pub fn set_seed_production(
        &mut self,
        castle_id: i32,
        next_period: bool,
        list: Vec<SeedProduction>,
    ) {
        let map = if next_period {
            &mut self.production_next
        } else {
            &mut self.production
        };
        map.insert(castle_id, list);
    }

    /// Install a castle's crop-procure list for a period (boot load / setup).
    pub fn set_crop_procure(&mut self, castle_id: i32, next_period: bool, list: Vec<CropProcure>) {
        let map = if next_period {
            &mut self.procure_next
        } else {
            &mut self.procure
        };
        map.insert(castle_id, list);
    }

    /// Replaces the seeds for the next period (`RequestSetSeed`).
    pub fn set_next_seed_production(&mut self, castle_id: i32, list: Vec<SeedProduction>) {
        self.set_seed_production(castle_id, true, list);
    }

    /// Replaces the crops for the next period (`RequestSetCrop`).
    pub fn set_next_crop_procure(&mut self, castle_id: i32, list: Vec<CropProcure>) {
        self.set_crop_procure(castle_id, true, list);
    }

    /// Takes `value` seeds from the current period. Returns `false` and changes nothing if
    /// the seed is not sold or too few are left.
    pub fn decrease_seed_amount(&mut self, castle_id: i32, seed_id: i32, value: i64) -> bool {
        self.production
            .get_mut(&castle_id)
            .and_then(|list| list.iter_mut().find(|s| s.seed_id == seed_id))
            .is_some_and(|sp| sp.decrease_amount(value))
    }

    /// Decrease a current-period crop's remaining amount (a player sold `value`
    /// of it). Same semantics as [`Self::decrease_seed_amount`].
    pub fn decrease_crop_amount(&mut self, castle_id: i32, crop_id: i32, value: i64) -> bool {
        self.procure
            .get_mut(&castle_id)
            .and_then(|list| list.iter_mut().find(|c| c.crop_id == crop_id))
            .is_some_and(|cp| cp.decrease_amount(value))
    }

    /// Starts the next period. Its settings become the current ones, and the period after
    /// it starts as a copy with full amounts. The caller handles the payments.
    pub fn roll_period(&mut self, castle_id: i32) {
        let next_prod = self
            .production_next
            .get(&castle_id)
            .cloned()
            .unwrap_or_default();
        let next_proc = self
            .procure_next
            .get(&castle_id)
            .cloned()
            .unwrap_or_default();

        // Next → current (carrying whatever amounts the owner set up).
        self.production.insert(castle_id, next_prod.clone());
        self.procure.insert(castle_id, next_proc.clone());

        // Re-seed next period, amounts reset to their start (full).
        let fresh_prod = next_prod
            .into_iter()
            .map(|mut sp| {
                sp.amount = sp.start_amount;
                sp
            })
            .collect();
        let fresh_proc = next_proc
            .into_iter()
            .map(|mut cp| {
                cp.amount = cp.start_amount;
                cp
            })
            .collect();
        self.production_next.insert(castle_id, fresh_prod);
        self.procure_next.insert(castle_id, fresh_proc);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn period_and_lookup_getters() {
        let mut m = ManorState::default();
        m.set_seed_production(
            1,
            false,
            vec![SeedProduction {
                seed_id: 5016,
                amount: 100,
                price: 3,
                start_amount: 100,
            }],
        );
        m.set_crop_procure(
            1,
            true,
            vec![CropProcure {
                crop_id: 5073,
                amount: 50,
                price: 9,
                start_amount: 50,
                reward_type: 1,
            }],
        );

        // Current-period seed production is set; next-period is empty.
        assert_eq!(m.seed_production(1, false).len(), 1);
        assert!(m.seed_production(1, true).is_empty());
        assert_eq!(m.seed_product(1, 5016, false).unwrap().amount, 100);
        assert!(m.seed_product(1, 9999, false).is_none());

        // Crop procure was set for the next period only.
        assert!(m.crop_procure(1, false).is_empty());
        assert_eq!(m.crop_procure_for(1, 5073, true).unwrap().reward_type, 1);

        // An unknown castle is empty, not a panic.
        assert!(m.seed_production(9, false).is_empty());
    }

    #[test]
    fn roll_period_promotes_next_and_resets() {
        let mut m = ManorState::default();
        // Next-period setup with a mid-period amount (300) below its start (500).
        m.set_next_seed_production(
            1,
            vec![SeedProduction {
                seed_id: 5016,
                amount: 300,
                price: 3,
                start_amount: 500,
            }],
        );
        assert!(
            m.seed_production(1, false).is_empty(),
            "current empty before roll"
        );

        m.roll_period(1);

        // Next → current, carrying its amount.
        let cur = m.seed_production(1, false);
        assert_eq!(cur.len(), 1);
        assert_eq!(cur[0].seed_id, 5016);
        assert_eq!(cur[0].amount, 300, "current carries the next-period amount");
        // Next is re-seeded with amounts reset to start (a fresh full period).
        let next = m.seed_production(1, true);
        assert_eq!(next.len(), 1);
        assert_eq!(next[0].amount, 500, "next resets to its start amount");
        // Selling from the current period must not change the next one.
        assert_ne!(cur[0].amount, next[0].amount);
    }

    #[test]
    fn decrease_amount_refuses_negative() {
        let mut s = SeedProduction {
            seed_id: 1,
            amount: 10,
            price: 1,
            start_amount: 10,
        };
        assert!(s.decrease_amount(4));
        assert_eq!(s.amount, 6);
        assert!(!s.decrease_amount(7), "would go negative → refused");
        assert_eq!(s.amount, 6, "amount unchanged on refusal");
    }
}
