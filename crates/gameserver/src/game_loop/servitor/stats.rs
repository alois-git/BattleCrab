//! Pet stats: per-level template substitution and stat recalculation.

use super::npc_template_id;
use crate::model::components::stats::Vitals;
use crate::world::World;
/// A pet's NPC template with its **per-level pet stats substituted in**.
///
/// Java does this at the finalizer level: `MaxHpFinalizer`, `PDefenseFinalizer`,
/// `MDefenseFinalizer`, `MaxMpFinalizer` and
/// `IStatFunction.calcWeaponBaseValue` each check `isPet()` and read
/// `getPetLevelData()` **instead of** the template base, then run the *same*
/// bonus math. Substituting the bases up front reproduces that exactly while
/// reusing the whole existing NPC stat pipeline (STR/INT/CON/MEN bonuses,
/// levelMod, the m.atk 2.2072 power, passive skills, buffs).
///
/// The **level is substituted too** — a pet's `levelMod` follows its own level,
/// not the NPC template's, which is most of why a levelled pet gets stronger.
fn pet_template_at_level(
    t: &crate::data::npc_data::NpcTemplate,
    row: &crate::data::pet_data::PetLevel,
    level: i32,
    worn: &WornPetStats,
) -> crate::data::npc_data::NpcTemplate {
    let mut t = t.clone();
    t.level = level;
    // A row that does not carry a given stat keeps the NPC template's value
    // rather than substituting a zero. Java reads the pet row unconditionally
    // and every shipped species populates all of these, so this never fires on
    // real data — but a single missing `org_hp` would otherwise give the pet
    // **0 max HP**, and it is not worth losing a pet to a datapack typo.
    let or_template = |v: f64, fallback: f64| if v > 0.0 { v } else { fallback };
    // What the pet wears joins the base, so STR, MEN and the level raise it too
    // (official C4).
    t.base_p_atk = or_template(row.p_atk, t.base_p_atk) + worn.p_atk;
    t.base_m_atk = or_template(row.m_atk, t.base_m_atk);
    t.base_p_def = or_template(row.p_def, t.base_p_def) + worn.p_def;
    t.base_m_def = or_template(row.m_def, t.base_m_def) + worn.m_def;
    t.base_hp_max = or_template(row.max_hp, t.base_hp_max);
    t.base_mp_max = or_template(row.max_mp, t.base_mp_max);
    t
}

#[derive(Default)]
struct WornPetStats {
    p_atk: f64,
    p_def: f64,
    m_def: f64,
}

/// The stats of the weapon and armour a pet wears, held on its owner.
fn worn_pet_stats(world: &World, pet_oid: i32) -> WornPetStats {
    use crate::model::stats::Stat;
    let mut worn = WornPetStats::default();
    let Some(inventory) = super::owner_of(world, pet_oid).and_then(|owner| {
        world
            .objects
            .get_component::<crate::model::inventory::PetInventory>(&owner)
    }) else {
        return worn;
    };
    for item in inventory.0.equipped_items() {
        let Some(stats) = world.data.item_data.item_stats(item.item_id) else {
            continue;
        };
        for &(stat, value) in &stats.bonuses {
            match stat {
                Stat::PhysicalAttack => worn.p_atk += value,
                Stat::PhysicalDefence => worn.p_def += value,
                Stat::MagicalDefence => worn.m_def += value,
                _ => {}
            }
        }
    }
    worn
}

/// A pet with less than half its food attacks and moves at half speed (official
/// C4).
fn hunger_speed_factor(world: &World, pet_oid: i32) -> f64 {
    let is_hungry = world
        .objects
        .get_component::<crate::model::components::summons::PetOf>(&pet_oid)
        .is_some_and(|pet| pet.fed < pet.max_fed / 2);
    if is_hungry { 0.5 } else { 1.0 }
}

/// Recompute a live pet's stats for its current level, preserving the HP/MP
/// *fraction* across a max-HP change so levelling neither heals nor wounds it.
pub(crate) fn recalculate_pet_stats(world: &mut World, pet_oid: i32) {
    let Some(level) = world
        .objects
        .get_component::<crate::model::components::summons::PetOf>(&pet_oid)
        .map(|p| p.level)
    else {
        return;
    };
    let Some(npc_id) = npc_template_id(world, pet_oid) else {
        return;
    };
    let Some(row) = world
        .data
        .pet_data
        .get(npc_id)
        .and_then(|t| t.levels.get(&level).cloned())
    else {
        return;
    };
    let Some(template) = world.data.npc_data.get(npc_id).cloned() else {
        return;
    };
    let petted = pet_template_at_level(&template, &row, level, &worn_pet_stats(world, pet_oid));

    let buffs = world
        .objects
        .get_component::<crate::model::components::skills::Buffs>(&pet_oid)
        .cloned()
        .unwrap_or_default();
    let (mut combat, mut speeds, max_hp, max_mp) =
        // A pet is a `Summon`, not an `Attackable`, so it can never be a
        // champion — neutral mods.
        crate::model::npc_stats::npc_finalized_stats(
            &world.data,
            &petted,
            &buffs,
            crate::model::npc_stats::NpcStatMods::default(),
        );

    if let Some(v) = world.objects.get_component_mut::<Vitals>(&pet_oid) {
        // Keep the bar where it was proportionally — Java's stat recompute does
        // not refill a pet on level-up.
        let hp_frac = if v.max_hp > 0 {
            v.cur_hp / v.max_hp as f64
        } else {
            1.0
        };
        let mp_frac = if v.max_mp > 0 {
            v.cur_mp / v.max_mp as f64
        } else {
            1.0
        };
        v.max_hp = max_hp.round() as i32;
        v.max_mp = max_mp.round() as i32;
        v.cur_hp = (v.max_hp as f64 * hp_frac).min(v.max_hp as f64);
        v.cur_mp = (v.max_mp as f64 * mp_frac).min(v.max_mp as f64);
    }
    let hunger_factor = hunger_speed_factor(world, pet_oid);
    combat.p_atk_spd = (f64::from(combat.p_atk_spd) * hunger_factor).max(1.0) as i32;
    world.objects.add_components(&pet_oid, combat);
    // `SummonStat.getRunSpeed`/`getWalkSpeed`: a summon clamps to
    // `MaxRunSpeedSummon` (350), not the player's `MaxRunSpeed` (300) — Java's
    // comment at the site is *"In retail maximum run speed is 350 for summons
    // and 300 for players"*. The shared NPC finalizer applies no cap at all,
    // because a plain NPC has none.
    let summon_cap = world.data.combat_caps.max_run_speed_summon;
    speeds.run_spd = speeds.run_spd.min(summon_cap) * hunger_factor;
    speeds.walk_spd = speeds.walk_spd.min(summon_cap) * hunger_factor;
    // A running pet keeps running.
    if let Some(current) = world
        .objects
        .get_component::<crate::model::components::stats::Speeds>(&pet_oid)
    {
        speeds.running = current.running;
        speeds.swimming = current.swimming;
    }
    world.objects.add_components(&pet_oid, speeds);
}
