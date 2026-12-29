//! The castle treasury — port of `Castle.addToTreasury` /
//! `Castle.addToTreasuryNoTax` / `Castle.getTaxPercent` (Java
//! `model/siege/Castle`).
//!
//! Merchants and seeds earn money for the castle ([`earn_tax`],
//! [`earn_seed_income`]). The system and the parent castle take their shares, and
//! the rest waits for midnight ([`close_tax_day`]). Only then is it in the
//! treasury, where the lord can take it out. A castle that nobody owns earns
//! nothing.

use crate::db::DbCommand;
use crate::game_loop::character::inventory;
use crate::game_loop::npc::npc_id_of;
use crate::game_loop::space::position::maybe_position;
use crate::game_loop::upkeep::{daily_tasks, global_vars};
use crate::world::World;

/// `Castle.getTaxPercent()`; 0 for an unknown castle.
pub(crate) fn tax_percent(world: &World, castle_id: i32) -> i32 {
    world.castle(castle_id).map_or(0, |c| c.tax_percent)
}

/// `Castle.getTaxRate()`: [`tax_percent`] as a fraction.
pub(crate) fn tax_rate(world: &World, castle_id: i32) -> f64 {
    f64::from(tax_percent(world, castle_id)) / 100.0
}

fn next_tax_key(castle_id: i32) -> String {
    format!("CastleNextTax{castle_id}")
}

/// What merchants earned for the castle since the last midnight.
fn tax_revenue_key(castle_id: i32) -> String {
    format!("CastleTaxRevenue{castle_id}")
}

/// What the seeds earned for the castle since the last midnight.
fn seed_income_key(castle_id: i32) -> String {
    format!("CastleSeedIncome{castle_id}")
}

fn next_tax_time_key(castle_id: i32) -> String {
    format!("CastleNextTaxTime{castle_id}")
}

/// `Castle.getNextTaxPercent()`: the rate from midnight on.
pub(crate) fn next_tax_percent(world: &World, castle_id: i32) -> i32 {
    let current = i64::from(tax_percent(world, castle_id));
    global_vars::get_i64(world, &next_tax_key(castle_id), current) as i32
}

/// `Castle.setNextTaxPercent(taxPercent)`: takes effect at the next midnight.
pub(crate) fn set_next_tax_percent(world: &mut World, castle_id: i32, tax_percent: i32) {
    let midnight = daily_tasks::next_midnight_millis(commons::util::now_millis());
    global_vars::set(world, &next_tax_key(castle_id), tax_percent);
    global_vars::set(world, &next_tax_time_key(castle_id), midnight);
}

/// `Castle.applyNextTaxPercent()` for every castle whose midnight has passed.
pub(crate) fn apply_next_tax_percents(world: &mut World) {
    let now = commons::util::now_millis();
    let castle_ids: Vec<i32> = world.castles.iter().map(|c| c.id).collect();
    for castle_id in castle_ids {
        let is_pending = world.global_vars.contains_key(&next_tax_key(castle_id));
        let applies_at = global_vars::get_i64(world, &next_tax_time_key(castle_id), 0);
        if !is_pending || now < applies_at {
            continue;
        }
        let tax_percent = next_tax_percent(world, castle_id);
        if let Some(castle) = world.castle_mut(castle_id) {
            castle.tax_percent = tax_percent;
        }
        let _ = world.db.send(DbCommand::UpdateCastleTaxPercent {
            castle_id,
            tax_percent,
        });
        global_vars::remove(world, &next_tax_key(castle_id));
        global_vars::remove(world, &next_tax_time_key(castle_id));
    }
}

/// The tax rate of a castle that nobody owns.
const DEFAULT_TAX_PERCENT: i32 = 15;

/// At midnight the income of the day reaches the treasury. A castle that nobody
/// owns keeps nothing.
pub(crate) fn close_tax_day(world: &mut World) {
    let castle_ids: Vec<i32> = world.castles.iter().map(|c| c.id).collect();
    for castle_id in castle_ids {
        if !is_owned(world, castle_id) {
            reset_finances(world, castle_id);
            continue;
        }
        let income = tax_revenue(world, castle_id) + seed_income(world, castle_id);
        if income > 0 {
            add_to_treasury_no_tax(world, castle_id, income);
            forget_income_of_day(world, castle_id);
        }
    }
    apply_next_tax_percents(world);
}

fn forget_income_of_day(world: &mut World, castle_id: i32) {
    global_vars::remove(world, &tax_revenue_key(castle_id));
    global_vars::remove(world, &seed_income_key(castle_id));
}

/// The castle has no owner any more: its money is gone and its taxes are the
/// usual ones.
pub(crate) fn reset_finances(world: &mut World, castle_id: i32) {
    forget_income_of_day(world, castle_id);
    global_vars::remove(world, &next_tax_key(castle_id));
    global_vars::remove(world, &next_tax_time_key(castle_id));
    let Some(castle) = world.castle_mut(castle_id) else {
        return;
    };
    let had_treasury = std::mem::take(&mut castle.treasury) != 0;
    let had_other_tax =
        std::mem::replace(&mut castle.tax_percent, DEFAULT_TAX_PERCENT) != DEFAULT_TAX_PERCENT;
    if had_treasury {
        let _ = world.db.send(DbCommand::UpdateCastleTreasury {
            castle_id,
            treasury: 0,
        });
    }
    if had_other_tax {
        let _ = world.db.send(DbCommand::UpdateCastleTaxPercent {
            castle_id,
            tax_percent: DEFAULT_TAX_PERCENT,
        });
    }
}

/// Java `Npc.getTaxCastle()` — the castle whose `TaxZone` this NPC stands in,
/// or `None` when it stands in none (most of the map). Java latches the zone
/// onto the NPC when it spawns/enters (`setTaxZone`) and never recomputes it;
/// NPCs don't wander between tax zones, so resolving it by geometry at sale
/// time gives the same answer. An NPC inside an instance has no tax castle in
/// Java (`setTaxZone` ignores the zone) — the same gate applies here.
pub(crate) fn npc_tax_castle(world: &World, npc_oid: i32) -> Option<i32> {
    if crate::game_loop::helpers::instance_of(world, npc_oid) != 0 {
        return None;
    }
    let pos = world
        .objects
        .get_component::<crate::model::components::space::Position>(&npc_oid)?;
    world
        .data
        .zone_data
        .tax_castle_at(pos.x, pos.y, pos.z)
        .filter(|&id| id > 0)
}

/// `Npc.getCastle()`: the castle that taxes the NPC's town, else the nearest.
pub(crate) fn castle_of_npc(world: &World, npc_oid: i32) -> Option<i32> {
    let pos = maybe_position(world, npc_oid)?;
    let zones = &world.data.zone_data;
    taxed_town_castle(world, npc_oid).or_else(|| zones.nearest_castle_at(pos.x, pos.y, pos.z))
}

/// The castle that taxes the town the NPC stands in.
fn taxed_town_castle(world: &World, npc_oid: i32) -> Option<i32> {
    let pos = maybe_position(world, npc_oid)?;
    let town = world.data.zone_data.town_at(pos.x, pos.y, pos.z)?;
    (town.castle_id > 0).then_some(town.castle_id)
}

/// The castle's rate at a town NPC, `None` outside a town or while nobody owns
/// the castle.
pub(crate) fn town_tax_rate(world: &World, npc_oid: i32) -> Option<f64> {
    taxed_town_castle(world, npc_oid)
        .filter(|&castle_id| is_owned(world, castle_id))
        .map(|castle_id| tax_rate(world, castle_id))
}

/// `Merchant.getMpc()`: what a merchant adds to its prices.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct MerchantTax {
    pub base_percent: i32,
    pub castle_percent: i32,
}

impl MerchantTax {
    pub(crate) fn castle_rate(self) -> f64 {
        f64::from(self.castle_percent) / 100.0
    }

    pub(crate) fn base_rate(self) -> f64 {
        f64::from(self.base_percent) / 100.0
    }

    pub(crate) fn total_rate(self) -> f64 {
        f64::from(self.base_percent + self.castle_percent) / 100.0
    }
}

pub(crate) fn merchant_tax(world: &World, npc_oid: i32) -> MerchantTax {
    let prices = &world.data.merchant_prices;
    let npc_id = npc_id_of(world, npc_oid).unwrap_or(0);
    maybe_position(world, npc_oid)
        .and_then(|pos| prices.of_merchant(npc_id, &world.data.zone_data, pos.x, pos.y))
        .map(|config| MerchantTax {
            base_percent: config.base_tax_percent,
            castle_percent: config.castle_id.map_or(0, |id| tax_percent(world, id)),
        })
        .unwrap_or_default()
}

/// The castle of the merchant earns the tax of a purchase.
pub(crate) fn pay_castle_of_npc(world: &mut World, npc_oid: i32, amount: i64) {
    if amount <= 0 {
        return;
    }
    if let Some(castle_id) = castle_of_npc(world, npc_oid) {
        earn_tax(world, castle_id, amount);
    }
}

/// Java `Castle.getTreasury()`; 0 for an unknown castle.
pub(crate) fn treasury(world: &World, castle_id: i32) -> i64 {
    world
        .castles
        .iter()
        .find(|c| c.id == castle_id)
        .map_or(0, |c| c.treasury)
}

pub(crate) fn tax_revenue(world: &World, castle_id: i32) -> i64 {
    global_vars::get_i64(world, &tax_revenue_key(castle_id), 0)
}

pub(crate) fn seed_income(world: &World, castle_id: i32) -> i64 {
    global_vars::get_i64(world, &seed_income_key(castle_id), 0)
}

/// The castle earns the tax of a sale. It reaches the treasury at midnight.
pub(crate) fn earn_tax(world: &mut World, castle_id: i32, amount: i64) {
    let income = income_after_shares(world, castle_id, amount);
    add_tax_revenue(world, castle_id, income);
}

/// The castle earns the price of seeds. It reaches the treasury at midnight.
pub(crate) fn earn_seed_income(world: &mut World, castle_id: i32, amount: i64) {
    let income = seed_income(world, castle_id) + income_after_shares(world, castle_id, amount);
    if income > 0 {
        global_vars::set(world, &seed_income_key(castle_id), income);
    }
}

fn add_tax_revenue(world: &mut World, castle_id: i32, amount: i64) {
    if amount > 0 && is_owned(world, castle_id) {
        let revenue = tax_revenue(world, castle_id) + amount;
        global_vars::set(world, &tax_revenue_key(castle_id), revenue);
    }
}

/// What the castle keeps of its income. The system takes its share first. Then the
/// parent castle takes a share of the rest; it is lost when nobody owns the parent.
fn income_after_shares(world: &mut World, castle_id: i32, amount: i64) -> i64 {
    if amount <= 0 || !is_owned(world, castle_id) {
        return 0;
    }
    let shares = income_shares(castle_id);
    let after_system = amount * (100 - shares.system_percent) / 100;
    let parent_income = after_system * shares.parent_percent / 100;
    if let Some(parent_castle_id) = shares.parent_castle_id {
        add_tax_revenue(world, parent_castle_id, parent_income);
    }
    after_system - parent_income
}

struct IncomeShares {
    system_percent: i64,
    parent_castle_id: Option<i32>,
    parent_percent: i64,
}

/// `castles.xml` of aCis. C4 has the same values, but there Rune also pays a
/// parent castle.
fn income_shares(castle_id: i32) -> IncomeShares {
    const GLUDIO: i32 = 1;
    const DION: i32 = 2;
    const GIRAN: i32 = 3;
    const OREN: i32 = 4;
    const ADEN: i32 = 5;
    const INNADRIL: i32 = 6;
    const GODDARD: i32 = 7;
    const RUNE: i32 = 8;
    const SCHUTTGART: i32 = 9;

    let (system_percent, parent_castle_id, parent_percent) = match castle_id {
        GLUDIO | DION | OREN => (40, Some(ADEN), 25),
        GIRAN => (75, Some(ADEN), 50),
        INNADRIL => (0, Some(ADEN), 25),
        GODDARD | SCHUTTGART => (40, Some(RUNE), 25),
        ADEN | RUNE => (40, None, 0),
        _ => (0, None, 0),
    };
    IncomeShares {
        system_percent,
        parent_castle_id,
        parent_percent,
    }
}

/// Java `Castle.addToTreasuryNoTax(amount)`. Returns `false` (changing nothing)
/// when the castle is unowned, or when a withdrawal (negative `amount`) is
/// larger than the balance. A credit that would overflow is **clamped to
/// `MaxAdena`**, not rejected. Persists on every change, like Java.
pub(crate) fn add_to_treasury_no_tax(world: &mut World, castle_id: i32, amount: i64) -> bool {
    if !is_owned(world, castle_id) {
        return false;
    }
    let max_adena = world.cfg.character.max_adena;
    let Some(castle) = world.castle_mut(castle_id) else {
        return false;
    };
    if amount < 0 {
        let debit = -amount;
        if castle.treasury < debit {
            return false;
        }
        castle.treasury -= debit;
    } else if castle.treasury.saturating_add(amount) > max_adena {
        castle.treasury = max_adena;
    } else {
        castle.treasury += amount;
    }
    let treasury = castle.treasury;
    let _ = world.db.send(DbCommand::UpdateCastleTreasury {
        castle_id,
        treasury,
    });
    true
}

/// Java `_ownerId > 0` — a clan holds this castle.
fn is_owned(world: &World, castle_id: i32) -> bool {
    crate::game_loop::siege::owner_clan_id_opt(world, castle_id).is_some()
}

/// Java `CastleManager._castleCirclets` — castle id → its circlet item id.
/// Index 0 is unused (castle ids are 1..=9), exactly as Java's array is.
const CASTLE_CIRCLETS: [i32; 10] = [0, 6838, 6835, 6839, 6837, 6840, 6834, 6836, 8182, 8183];

/// Java `CastleManager.getCircletByCastleId` — `0` for anything outside 1..=9.
pub(crate) fn circlet_of(castle_id: i32) -> i32 {
    if (1..10).contains(&castle_id) {
        CASTLE_CIRCLETS[castle_id as usize]
    } else {
        0
    }
}

/// Takes the castle's circlet from a clan member, who may be offline.
pub(crate) fn remove_circlet(world: &mut World, member_oid: i32, castle_id: i32) {
    let circlet_id = circlet_of(castle_id);
    if circlet_id != 0 {
        take_item_from_member(world, member_oid, circlet_id);
    }
}

pub(crate) const LORDS_CROWN: i32 = 6841;

/// Only the lord of a castle may keep the crown.
pub(super) fn take_lords_crown(world: &mut World, clan_id: i32) {
    if let Some(leader_id) = world.clans.get(&clan_id).map(|c| c.leader_id) {
        take_item_from_member(world, leader_id, LORDS_CROWN);
    }
}

fn take_item_from_member(world: &mut World, member_oid: i32, item_id: i32) {
    use crate::model::inventory::Inventory;

    let Some(inventory) = world.objects.get_component::<Inventory>(&member_oid) else {
        let _ = world.db.send(DbCommand::DeleteItemOfCharacter {
            char_id: member_oid,
            item_id,
        });
        return;
    };
    let worn_oid = inventory
        .equipped_items()
        .into_iter()
        .find(|item| item.item_id == item_id)
        .map(|item| item.object_id);
    if let Some(worn_oid) = worn_oid
        && let Some(inventory) = world.objects.get_component_mut::<Inventory>(&member_oid)
    {
        inventory.unequip_item(worn_oid);
    }
    let changes = crate::game_loop::items::destroy_item_by_id(world, member_oid, item_id, 1);
    if !changes.is_empty() {
        inventory::send_inventory_update(world, member_oid, changes);
        crate::game_loop::character::player_info::broadcast_user_info(world, member_oid);
    }
}

/// Java `CastleManager.removeCirclet(Clan, castleId)` — every member of the
/// clan, gated by the caller on `RemoveCastleCirclets`.
pub(crate) fn remove_circlets_from_clan(world: &mut World, clan_id: i32, castle_id: i32) {
    if !world.cfg.character.remove_castle_circlets {
        return;
    }
    let members: Vec<i32> = world
        .clans
        .get(&clan_id)
        .map(|c| c.members.iter().map(|m| m.char_id).collect())
        .unwrap_or_default();
    for oid in members {
        remove_circlet(world, oid, castle_id);
    }
}

// ---------------------------------------------------------------------------
// Castle functions (Java `Castle.CastleFunction` + `updateFunctions`) — the
// rentable teleport / support / regen services the chamberlain console sells.
// ---------------------------------------------------------------------------

use crate::model::castle::CastleFunc;
use crate::scheduler::ScheduledTask;

/// The active function of `func_type` on a castle, if rented.
pub(crate) fn castle_function(world: &World, castle_id: i32, func_type: i32) -> Option<CastleFunc> {
    world.castle_functions.get(&(castle_id, func_type)).copied()
}

/// Java `Castle.removeFunction`.
pub(crate) fn remove_castle_function(world: &mut World, castle_id: i32, func_type: i32) {
    if world
        .castle_functions
        .remove(&(castle_id, func_type))
        .is_some()
    {
        let _ = world.db.send(DbCommand::RemoveCastleFunction {
            castle_id,
            func_type,
        });
    }
}

fn save_castle_function(world: &World, castle_id: i32, func_type: i32) {
    if let Some(function) = castle_function(world, castle_id, func_type) {
        let _ = world.db.send(DbCommand::SaveCastleFunction {
            castle_id,
            func_type,
            function,
        });
    }
}

/// `Castle.loadFunctions`: each function's next fee falls due when its paid
/// period ends, or now when that passed while the server was down.
pub(crate) fn restore_castle_functions(world: &mut World, functions: Vec<(i32, i32, CastleFunc)>) {
    let now = commons::util::now_millis();
    for (castle_id, func_type, function) in functions {
        world
            .castle_functions
            .insert((castle_id, func_type), function);
        let wait_ms = (function.end_time - now).max(0);
        world.scheduler.schedule(
            world.tick + crate::scheduler::ms_to_ticks(wait_ms).max(1),
            ScheduledTask::CastleFunctionRenew {
                castle_id,
                func_type,
                charge_warehouse: true,
            },
        );
    }
}

/// Reinforced doors and traps last for one siege, and never go to the next owner.
pub(crate) fn remove_upgrades(world: &mut World, castle_id: i32) {
    let trap_prefix = trap_upgrade_key_prefix(castle_id);
    let trap_keys: Vec<String> = world
        .global_vars
        .keys()
        .filter(|k| k.starts_with(&trap_prefix))
        .cloned()
        .collect();
    for key in trap_keys {
        global_vars::remove(world, &key);
    }
    for (door_id, _) in upgraded_doors(world) {
        if castle_of_door(world, door_id) == Some(castle_id) {
            global_vars::remove(world, &door_upgrade_key(door_id));
            apply_door_upgrade(world, door_id, 1);
        }
    }
}

pub(crate) fn remove_functions(world: &mut World, castle_id: i32) {
    let func_types: Vec<i32> = world
        .castle_functions
        .keys()
        .filter(|(id, _)| *id == castle_id)
        .map(|&(_, func_type)| func_type)
        .collect();
    for func_type in func_types {
        remove_castle_function(world, castle_id, func_type);
    }
}

/// `Door.getCastle()`: the castle a door belongs to.
fn castle_of_door(world: &World, door_id: i32) -> Option<i32> {
    let door = world.data.door_data.get(door_id)?;
    world
        .data
        .zone_data
        .nearest_castle_at(door.x, door.y, door.z)
}

/// Java `Castle.updateFunctions`' bookkeeping half (the caller has already
/// taken the lease from the buyer — `QuestCtx::take_items` sends the
/// inventory packets). `lvl == 0` deactivates. A *fresh* purchase schedules
/// its first renewal immediately with `charge_warehouse = false` (Java's
/// `endDate = 0` task), which stamps the real end time without charging
/// twice; a cheaper/equal level change rides the already-paid period (Java's
/// `diffLease <= 0` arm), a costlier one restarts the cycle.
pub(crate) fn update_castle_function(
    world: &mut World,
    castle_id: i32,
    func_type: i32,
    level: i32,
    lease: i64,
    rate_ms: i64,
) {
    if level == 0 && lease == 0 {
        remove_castle_function(world, castle_id, func_type);
        return;
    }
    let existing = castle_function(world, castle_id, func_type);
    match existing {
        // Fresh purchase, or a raise to a costlier level: (re)start the cycle.
        None => {
            world.castle_functions.insert(
                (castle_id, func_type),
                CastleFunc {
                    level,
                    lease,
                    rate_ms,
                    end_time: 0,
                },
            );
            world.scheduler.schedule(
                world.tick + 1,
                ScheduledTask::CastleFunctionRenew {
                    castle_id,
                    func_type,
                    charge_warehouse: false,
                },
            );
        }
        Some(old) if lease > old.lease => {
            world.castle_functions.insert(
                (castle_id, func_type),
                CastleFunc {
                    level,
                    lease,
                    rate_ms,
                    end_time: -1,
                },
            );
            world.scheduler.schedule(
                world.tick + 1,
                ScheduledTask::CastleFunctionRenew {
                    castle_id,
                    func_type,
                    charge_warehouse: false,
                },
            );
        }
        // A cheaper/equal change rides the already-paid period.
        Some(old) => {
            world.castle_functions.insert(
                (castle_id, func_type),
                CastleFunc {
                    level,
                    lease,
                    rate_ms: old.rate_ms,
                    end_time: old.end_time,
                },
            );
            save_castle_function(world, castle_id, func_type);
        }
    }
}

/// Java `CastleFunction.FunctionTask.run`: at the end of a rental period,
/// charge the owning clan's warehouse the lease and extend; a warehouse that
/// can't pay loses the function. The immediate post-purchase run
/// (`charge_warehouse == false`) only stamps the end time and re-arms.
pub(crate) fn handle_function_renew(
    world: &mut World,
    castle_id: i32,
    func_type: i32,
    charge_warehouse: bool,
) {
    let Some(func) = castle_function(world, castle_id, func_type) else {
        return;
    };
    let Some(owner_id) = crate::game_loop::siege::owner_clan_id_opt(world, castle_id) else {
        return; // Java: `_ownerId <= 0` → the task dies silently
    };
    let can_pay = world
        .clans
        .get(&owner_id)
        .is_some_and(|c| c.warehouse.0.count_of(57) >= func.lease);
    if charge_warehouse && !can_pay {
        remove_castle_function(world, castle_id, func_type);
        return;
    }
    if charge_warehouse {
        if let Some(clan) = world.clans.get_mut(&owner_id) {
            clan.warehouse.0.remove_item(57, func.lease);
        }
        crate::game_loop::commerce::warehouse::persist_clan_warehouse(world, owner_id);
    }
    let rate = func.rate_ms;
    if let Some(f) = world.castle_functions.get_mut(&(castle_id, func_type)) {
        f.end_time = commons::util::now_millis() + rate;
    }
    save_castle_function(world, castle_id, func_type);
    world.scheduler.schedule(
        world.tick + crate::scheduler::ms_to_ticks(rate),
        ScheduledTask::CastleFunctionRenew {
            castle_id,
            func_type,
            charge_warehouse: true,
        },
    );
}

// ---------------------------------------------------------------------------
// Door + trap (flame-tower) upgrades — persisted through `global_vars` (the
// behaviourally-equivalent home for Java's `castle_doorupgrade` /
// `castle_trapupgrade` rows; the storage layout differs, the round trip
// doesn't).
// ---------------------------------------------------------------------------

fn door_upgrade_key(door_id: i32) -> String {
    format!("CastleDoorUpgrade_{door_id}")
}

fn trap_upgrade_key_prefix(castle_id: i32) -> String {
    format!("CastleTrapUpgrade_{castle_id}_")
}

fn trap_upgrade_key(castle_id: i32, tower_index: i32) -> String {
    format!("{}{tower_index}", trap_upgrade_key_prefix(castle_id))
}

/// The door's upgrade HP ratio (Java `DoorStat.getUpgradeHpRatio`, 1 = base).
pub(crate) fn door_upgrade_ratio(world: &World, door_id: i32) -> i32 {
    global_vars::get_i64(world, &door_upgrade_key(door_id), 1).max(1) as i32
}

/// The door object carrying `door_id`, for the HP-upgrade stamp.
///
/// Unlike [`crate::game_loop::npc::doors::find_shared_door`] this does **not** skip
/// instance door copies. That is preserved from the code this replaced rather
/// than chosen: whether a castle door id can ever appear in an instance
/// template's doorlist is untested, and quietly changing it here would be a
/// behaviour change hidden inside a deduplication.
fn find_upgradable_door(world: &World, door_id: i32) -> Option<i32> {
    world.door_regions.values().flatten().copied().find(|oid| {
        world
            .objects
            .get_component::<crate::model::door::Door>(oid)
            .is_some_and(|d| d.door_id == door_id)
    })
}

/// Java `Castle.setDoorUpgrade(doorId, ratio, save)`: record the ratio and
/// re-derive the door's max HP (healing it to full, as Java's
/// `setCurrentHp(getMaxHp())` does on upgrade).
pub(crate) fn set_door_upgrade(world: &mut World, door_id: i32, ratio: i32) {
    global_vars::set(world, &door_upgrade_key(door_id), ratio);
    apply_door_upgrade(world, door_id, ratio);
}

/// Stamp an upgrade ratio onto the live door: HP becomes `base × ratio`, full.
/// A ratio below 1 would *shrink* the door, so it clamps — Java's upgrade path
/// can only ever raise it.
fn apply_door_upgrade(world: &mut World, door_id: i32, ratio: i32) {
    let base = world
        .data
        .door_data
        .get(door_id)
        .map(|t| t.hp_max)
        .unwrap_or(0);
    let oid = find_upgradable_door(world, door_id);
    if let Some(oid) = oid
        && let Some(d) = world
            .objects
            .get_component_mut::<crate::model::door::Door>(&oid)
    {
        d.max_hp = base * ratio.max(1);
        d.current_hp = d.max_hp;
    }
}

/// Boot re-apply (Java `loadDoorUpgrade`): the doors spawned with base HP
/// before the `global_variables` table landed; stamp every upgraded door's
/// max back on. Runs once, from the boot load event.
pub(crate) fn apply_door_upgrades_at_boot(world: &mut World) {
    for (door_id, ratio) in upgraded_doors(world) {
        apply_door_upgrade(world, door_id, ratio);
    }
}

/// `(door id, HP ratio)` of every reinforced door.
fn upgraded_doors(world: &World) -> Vec<(i32, i32)> {
    world
        .global_vars
        .iter()
        .filter_map(|(k, v)| {
            let door_id = k.strip_prefix("CastleDoorUpgrade_")?.parse::<i32>().ok()?;
            let ratio = v.parse::<i32>().ok()?;
            (ratio > 1).then_some((door_id, ratio))
        })
        .collect()
}

/// The trap (flame-tower damage zone) upgrade level of one tower slot.
pub(crate) fn trap_upgrade_level(world: &World, castle_id: i32, tower_index: i32) -> i32 {
    global_vars::get_i64(world, &trap_upgrade_key(castle_id, tower_index), 0) as i32
}

/// Java `Castle.setTrapUpgrade`. The level is stored and reported by the
/// chamberlain console; the flame tower's per-level damage-zone activation is
/// part of the (unported) tower zone machinery, same as before this console.
pub(crate) fn set_trap_upgrade(world: &mut World, castle_id: i32, tower_index: i32, level: i32) {
    global_vars::set(world, &trap_upgrade_key(castle_id, tower_index), level);
}

/// Java `Castle.banishForeigners` → `CastleZone.banishForeigners(ownerId)`:
/// everyone inside the castle residence zone who is *not* in the owning clan
/// is ported out to the zone's banish spawns — the same eviction shape as
/// [`crate::game_loop::siege::oust_all_players`], filtered by clan.
pub(crate) fn banish_foreigners(world: &mut World, castle_id: i32) {
    let owner = crate::game_loop::siege::owner_clan_id_opt(world, castle_id).unwrap_or(0);
    let Some(zone) = world.data.zone_data.residence_teleport_zone(castle_id) else {
        return;
    };
    let spawns: Vec<(i32, i32, i32)> = world
        .data
        .zone_data
        .residence_teleport_spawns(castle_id)
        .to_vec();
    if spawns.is_empty() {
        return;
    }
    let (min_z, max_z) = (zone.territory.min_z, zone.territory.max_z);
    let inside: Vec<i32> = world
        .in_game_player_oids()
        .filter(|oid| {
            world
                .objects
                .get_component::<crate::model::Player>(oid)
                .is_some_and(|p| p.clan_id == 0 || p.clan_id != owner)
                && world
                    .objects
                    .get_component::<crate::model::components::space::Position>(oid)
                    .is_some_and(|p| {
                        p.z >= min_z
                            && p.z <= max_z
                            && world
                                .data
                                .zone_data
                                .residence_teleport_zone(castle_id)
                                .is_some_and(|zn| zn.territory.contains_2d(p.x, p.y))
                    })
        })
        .collect();
    for oid in inside {
        let idx = world.roll(spawns.len() as i32) as usize;
        let (x, y, z) = spawns[idx];
        crate::game_loop::death::teleport_player(world, oid, x, y, z);
    }
}
