//! What the Seal of Strife does to castles (CT_0 `CastleManager.validateTaxes`,
//! `CastleChamberlain`, `P/MDefenseFinalizer`, `MercTicket`,
//! `SevenSigns.checkSummonConditions`, `checkIs*PostingTicket` and
//! `isDateInSealValidPeriod`).

use crate::db::DbCommand;
use crate::game_loop::helpers::send_sm_and_action_failed;
use crate::game_loop::siege::treasury::{next_tax_percent, set_next_tax_percent};
use crate::model::seven_signs::{Cabal, Period, Seal};
use crate::network::server_packets::sm_ids;
use crate::world::World;

const MINOR_PERIOD_MS: i64 = 900_000;
const MAJOR_PERIOD_MS: i64 = 604_800_000 - MINOR_PERIOD_MS;
const CYCLE_MS: i64 = 2 * MAJOR_PERIOD_MS + 2 * MINOR_PERIOD_MS;

pub(crate) fn strife_owner(world: &World) -> Cabal {
    world.seven_signs.seal_owner(Seal::Strife)
}

/// The highest tax a castle lord may set: 25% under Dawn, 5% under Dusk,
/// 15% when nobody holds the Seal of Strife.
pub(crate) fn tax_limit_percent(strife_owner: Cabal) -> i32 {
    match strife_owner {
        Cabal::Dawn => 25,
        Cabal::Dusk => 5,
        Cabal::None => 15,
    }
}

/// `CastleManager.validateTaxes`: lower every castle's current and next tax
/// to the new limit.
pub(crate) fn validate_taxes(world: &mut World, strife_owner: Cabal) {
    let max_tax_percent = tax_limit_percent(strife_owner);
    let castle_ids: Vec<i32> = world.castles.iter().map(|c| c.id).collect();
    for castle_id in castle_ids {
        let lowered = world
            .castle_mut(castle_id)
            .filter(|c| c.tax_percent > max_tax_percent)
            .map(|c| c.tax_percent = max_tax_percent)
            .is_some();
        if lowered {
            let _ = world.db.send(DbCommand::UpdateCastleTaxPercent {
                castle_id,
                tax_percent: max_tax_percent,
            });
        }
        if next_tax_percent(world, castle_id) > max_tax_percent {
            set_next_tax_percent(world, castle_id, max_tax_percent);
        }
    }
}

/// The chamberlain's door and trap prices: three times dearer under Dusk,
/// 20% cheaper under Dawn.
pub(crate) fn upgrade_price(world: &World, price: i64) -> i64 {
    match strife_owner(world) {
        Cabal::Dusk => price * 3,
        Cabal::Dawn => (price as f64 * 0.8) as i64,
        Cabal::None => price,
    }
}

/// The chamberlain's name for a seal's owner.
pub(crate) fn owner_name(world: &World, seal: Seal) -> &'static str {
    match world.seven_signs.seal_owner(seal) {
        Cabal::Dawn => "Dawn",
        Cabal::Dusk => "Dusk",
        Cabal::None => "No Owner",
    }
}

/// The chamberlain's name for the current period.
pub(crate) fn period_name(world: &World) -> &'static str {
    match world.seven_signs.period {
        Period::Recruiting => "Preparation",
        Period::Competition => "Competition",
        Period::Results | Period::SealValidation => "Seal Validation",
    }
}

/// A castle gate's or wall's P.Def under the Seal of Strife.
pub(crate) fn gate_p_def(world: &World, base_p_def: f64) -> f64 {
    let feature = &world.cfg.feature;
    match strife_owner(world) {
        Cabal::Dawn => base_p_def * feature.seven_signs_dawn_gates_p_def_multiplier,
        Cabal::Dusk => base_p_def * feature.seven_signs_dusk_gates_p_def_multiplier,
        Cabal::None => base_p_def,
    }
}

/// A castle gate's or wall's M.Def under the Seal of Strife.
pub(crate) fn gate_m_def(world: &World, base_m_def: f64) -> f64 {
    let feature = &world.cfg.feature;
    match strife_owner(world) {
        Cabal::Dawn => base_m_def * feature.seven_signs_dawn_gates_m_def_multiplier,
        Cabal::Dusk => base_m_def * feature.seven_signs_dusk_gates_m_def_multiplier,
        Cabal::None => base_m_def,
    }
}

/// `SevenSigns.checkSummonConditions`: during the seal validation, while Dawn
/// holds the Seal of Strife, a member of Dusk cannot summon siege golems.
pub(crate) fn strife_forbids_siege_golem(world: &World, player: i32) -> bool {
    let state = &world.seven_signs;
    state.is_seal_validation()
        && state.seal_owner(Seal::Strife) == Cabal::Dawn
        && state.player_cabal(player) == Cabal::Dusk
}

/// `SevenSigns.checkIsDawnPostingTicket`: the tickets of the elite
/// mercenaries only Dawn's Seal of Strife allows.
pub(crate) fn is_dawn_posting_ticket(item_id: i32) -> bool {
    matches!(item_id,
        6115..=6174 | 6802..=6811 | 7998..=8007 | 7941..=7950 | 6295..=6306 | 6832..=6833
        | 8028..=8029 | 7971..=7972)
}

/// `SevenSigns.checkIsRookiePostingTicket`: the only tickets allowed while
/// Dusk holds the Seal of Strife.
pub(crate) fn is_rookie_posting_ticket(item_id: i32) -> bool {
    matches!(item_id, 6175..=6294 | 6812..=6831 | 7951..=7970 | 8008..=8027)
}

/// `MercTicket.onItemUse`'s Seven Signs checks: mercenaries are posted only
/// during the seal validation, and the Seal of Strife decides which.
pub(crate) fn refuses_mercenary_ticket(world: &World, client_id: u32, item_id: i32) -> bool {
    let state = &world.seven_signs;
    let refused = state.period != Period::SealValidation
        || match state.seal_owner(Seal::Strife) {
            Cabal::None => is_dawn_posting_ticket(item_id),
            Cabal::Dusk => !is_rookie_posting_ticket(item_id),
            Cabal::Dawn => false,
        };
    if refused {
        send_sm_and_action_failed(
            world,
            client_id,
            sm_ids::THIS_MERCENARY_CANNOT_BE_POSITIONED_ANYMORE,
            &[],
        );
    }
    refused
}

/// `SevenSigns.isDateInSealValidPeriod`: whether `date_ms` falls in a seal
/// validation (or the competition results just before it), measured from the
/// next period change.
pub(crate) fn is_in_seal_validation(world: &World, now_ms: i64, date_ms: i64) -> bool {
    let state = &world.seven_signs;
    let next_period_change = state.next_period_change_ms - now_ms;
    let mut till_date = date_ms - now_ms;
    while CYCLE_MS < till_date {
        till_date -= CYCLE_MS;
    }
    while till_date < 0 {
        till_date += CYCLE_MS;
    }
    let (next_quest_start, next_valid_start) = match state.period {
        Period::Recruiting => {
            let valid = next_period_change + MAJOR_PERIOD_MS;
            (valid + MAJOR_PERIOD_MS + MINOR_PERIOD_MS, valid)
        }
        Period::Competition => (
            next_period_change + MAJOR_PERIOD_MS + MINOR_PERIOD_MS,
            next_period_change,
        ),
        Period::Results => {
            let quest = next_period_change + MAJOR_PERIOD_MS;
            (quest, quest + MAJOR_PERIOD_MS + MINOR_PERIOD_MS)
        }
        Period::SealValidation => (
            next_period_change,
            next_period_change + MAJOR_PERIOD_MS + MINOR_PERIOD_MS,
        ),
    };
    let in_quest_time = (next_quest_start < till_date && till_date < next_valid_start)
        || (next_valid_start < next_quest_start
            && (till_date < next_valid_start || next_quest_start < till_date));
    !in_quest_time
}
