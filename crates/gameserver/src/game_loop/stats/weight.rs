//! The weight a player carries and the free slots in the bag. Too much weight gives the
//! skill Weight Penalty (4270), whose four levels make the player slower and recover less.

use crate::model::Player;
use crate::model::components;

use crate::model::inventory::Inventory;
use crate::model::skill::active_buff::ActiveBuff;
use crate::model::skill::effects::StatModifierEffect;
use crate::world::World;

const WEIGHT_PENALTY_SKILL: i32 = 4270;

/// The weight penalty level of a character who carries more than his limit.
const ABOVE_WEIGHT_LIMIT_LEVEL: i32 = 4;

/// The weight that a character can carry with a CON bonus of 1.
const BASE_LOAD_PER_CON_BONUS: f64 = 69_000.0;
const PET_BASE_LOAD_PER_CON_BONUS: f64 = 34_500.0;

/// The weight of everything the character has, including worn items.
pub(crate) fn total_load(inventory: &Inventory, data: &crate::data::GameData) -> i64 {
    inventory
        .items()
        .iter()
        .map(|item| {
            data.item_data
                .get(item.item_id)
                .map_or(0, |t| t.weight as i64 * item.count)
        })
        .sum()
}

/// The most a character or a pet can carry. It depends on CON, `AltWeightLimit` and skills.
pub(crate) fn max_load(world: &World, object_id: i32) -> i32 {
    let character_con = world
        .objects
        .get_component::<components::stats::BaseStats>(&object_id)
        .map(|base| base.con);
    let (con, load_per_con_bonus) = if let Some(con) = character_con {
        (con, BASE_LOAD_PER_CON_BONUS)
    } else if let Some(template) = crate::game_loop::npc::npc_template(world, object_id) {
        (template.base_con, PET_BASE_LOAD_PER_CON_BONUS)
    } else {
        return 0;
    };
    let bonus = world.data.stat_bonus.con_bonus(con);
    // Skills change the result of the formula, which is rounded down first.
    let base_load = (bonus * load_per_con_bonus * world.cfg.character.alt_weight_limit).floor();
    stat_value(
        world,
        object_id,
        crate::model::stats::Stat::WeightLimit,
        base_load,
    ) as i32
}

fn stat_value(world: &World, object_id: i32, stat: crate::model::stats::Stat, base: f64) -> f64 {
    let Some(mods) = world
        .objects
        .get_component::<components::stats::StatModifiers>(&object_id)
    else {
        return base;
    };
    (base + mods.add.get(&stat).copied().unwrap_or(0.0))
        * mods.mul.get(&stat).copied().unwrap_or(1.0)
}

/// The weight that does not count, thanks to skills such as Decrease Weight (1257). Without
/// such a skill it is 1.
pub(crate) fn bonus_weight_penalty(world: &World, object_id: i32) -> i64 {
    stat_value(
        world,
        object_id,
        crate::model::stats::Stat::WeightPenalty,
        1.0,
    ) as i64
}

/// The level of the penalty from 0 to 4. With `diet` (`//diet` for game masters) there is
/// none.
pub(crate) fn penalty_level(load: i64, max_load: i32, diet: bool) -> i32 {
    if max_load <= 0 {
        return 0;
    }
    let permille = load.saturating_mul(1000) / max_load as i64;
    if diet || permille < 500 {
        0
    } else if permille < 666 {
        1
    } else if permille < 800 {
        2
    } else if permille < 1000 {
        3
    } else {
        4
    }
}

/// How much of its speed and of its recovery a loaded pet keeps (aCis).
pub(crate) fn pet_load_factors(world: &World, pet_oid: i32) -> (f64, f64) {
    let load = crate::game_loop::servitor::owner_of(world, pet_oid)
        .and_then(|owner| {
            world
                .objects
                .get_component::<crate::model::inventory::PetInventory>(&owner)
        })
        .map_or(0, |bag| total_load(&bag.0, &world.data));
    match penalty_level(load, max_load(world, pet_oid), false) {
        0 => (1.0, 1.0),
        1 => (1.0, 0.5),
        2 | 3 => (0.5, 0.5),
        _ => (0.0, 0.1),
    }
}

/// Computes the weight again and changes the penalty if needed. Must be called after
/// something that changes what the character carries.
pub(crate) fn refresh_weight_penalty(world: &mut World, object_id: i32) {
    let max = max_load(world, object_id);
    if max <= 0 {
        return;
    }
    let Some(inventory) = world.objects.get_component::<Inventory>(&object_id) else {
        return;
    };
    // The weight is only computed again if the bag has changed. Debug builds check that the
    // stored value is right.
    let load = match inventory.cached_load() {
        Some(cached) => {
            #[cfg(debug_assertions)]
            assert_eq!(
                cached,
                total_load(inventory, &world.data),
                "stale cached inventory load for {object_id} — a count-mutating \
                 Inventory method missed `load_settled = false`"
            );
            cached
        }
        None => {
            let computed = total_load(inventory, &world.data);
            if let Some(inv) = world.objects.get_component_mut::<Inventory>(&object_id) {
                inv.settle_load(computed);
            }
            computed
        }
    };
    let diet = world
        .objects
        .get_component::<crate::model::components::player::AdminFlags>(&object_id)
        .is_some_and(|f| f.diet);
    let effective_load = (load - bonus_weight_penalty(world, object_id)).max(0);
    let level = penalty_level(effective_load, max, diet);
    // With `//diet` a game master is never overloaded.
    let overloaded = level > 0 && !diet && effective_load > max as i64;

    let current = world
        .objects
        .get_component::<components::stats::WeightPenalty>(&object_id)
        .copied()
        .unwrap_or_default();
    if current.level == level && current.overloaded == overloaded {
        return;
    }

    let effects = penalty_effects(world, level);
    let edited = crate::game_loop::stats::context::with_stat_ctx(world, object_id, |ctx| {
        // The old level must go first, otherwise both would count.
        ctx.remove(WEIGHT_PENALTY_SKILL);
        if let Some((lvl, effects)) = effects {
            ctx.apply(passive_weight_buff(lvl, effects));
        }
    });
    if edited.is_none() {
        return;
    }

    world.objects.add_components(
        &object_id,
        components::stats::WeightPenalty { level, overloaded },
    );

    if let Some(client_id) = crate::game_loop::helpers::client_for_player(world, object_id) {
        crate::game_loop::helpers::send_etc_status_update(world, client_id, object_id);
        crate::game_loop::character::player_info::send_user_info(world, object_id);
    }
    // The client already gets the weight with every change of the bag.
}

/// Whether the player carries more than the limit. Always computed from the bag, so it is
/// never out of date.
pub(crate) fn is_overloaded(world: &World, object_id: i32) -> bool {
    let max = max_load(world, object_id);
    if max <= 0 {
        return false;
    }
    if world
        .objects
        .get_component::<crate::model::components::player::AdminFlags>(&object_id)
        .is_some_and(|f| f.diet)
    {
        return false; // `//diet` — the GM immunity
    }
    world
        .objects
        .get_component::<Inventory>(&object_id)
        .is_some_and(|inv| total_load(inv, &world.data) > max as i64)
}

/// Updates the weight penalty of all players. The bag can change in many places, so this
/// runs regularly instead of after every change. The penalty can therefore come a little
/// late, but [`is_overloaded`] and [`is_inventory_under_80`] are always exact.
pub(crate) fn sweep(world: &mut World) {
    let players: Vec<i32> = world.in_game_player_oids().collect();
    for oid in players {
        refresh_weight_penalty(world, oid);
    }
}

/// The current level of the penalty, always computed from the bag.
pub(crate) fn current_penalty(world: &World, object_id: i32) -> i32 {
    let max = max_load(world, object_id);
    let Some(inv) = world.objects.get_component::<Inventory>(&object_id) else {
        return 0;
    };
    let diet = world
        .objects
        .get_component::<crate::model::components::player::AdminFlags>(&object_id)
        .is_some_and(|f| f.diet);
    penalty_level(total_load(inv, &world.data), max, diet)
}

/// How many slots the bag has. This depends on the race, and skills can add some. Game
/// masters have their own limit.
pub(crate) fn inventory_limit(world: &World, object_id: i32) -> i32 {
    let Some(player) = world.objects.get_component::<Player>(&object_id) else {
        return 0;
    };
    let cfg = &world.cfg.character;
    let base = cfg.inventory_limit_for(player.race, player.is_gm(&world.data));
    let Some(mods) = world
        .objects
        .get_component::<components::stats::StatModifiers>(&object_id)
    else {
        return base;
    };
    crate::model::stat_finalize::finalize(
        mods,
        crate::model::stats::Stat::InventoryNormal,
        base as f64,
    ) as i32
}

/// Whether less than 80 % of the slots are used. Quest items do not count.
pub(crate) fn is_inventory_under_80(world: &World, object_id: i32) -> bool {
    let Some(inventory) = world.objects.get_component::<Inventory>(&object_id) else {
        return true;
    };
    let used = inventory.non_quest_size(&world.data.item_data) as f64;
    used <= inventory_limit(world, object_id) as f64 * 0.8
}

/// Whether less than 90 % of the slots are used. Quest items count too.
pub(crate) fn is_inventory_under_90(world: &World, object_id: i32) -> bool {
    let Some(inventory) = world.objects.get_component::<Inventory>(&object_id) else {
        return true;
    };
    let used = (inventory.non_quest_size(&world.data.item_data)
        + inventory.quest_size(&world.data.item_data)) as f64;
    used <= inventory_limit(world, object_id) as f64 * 0.9
}

fn penalty_effects(world: &World, level: i32) -> Option<(i32, Vec<StatModifierEffect>)> {
    if level <= 0 {
        return None;
    }
    let skill = world.data.skill_data.get(WEIGHT_PENALTY_SKILL, level)?;
    let mut effects = skill.stat_modifier_effects();
    // The skill halves regeneration at every level. On the official C4 server
    // only a tenth of it is left above the full weight limit.
    if level == ABOVE_WEIGHT_LIMIT_LEVEL {
        for effect in &mut effects {
            if matches!(
                effect.stat,
                crate::model::stats::Stat::RegenerateHpRate
                    | crate::model::stats::Stat::RegenerateMpRate
            ) {
                effect.amount = -90.0;
            }
        }
    }
    Some((level, effects))
}

/// The 4270 passive, shaped like the grade-penalty buffs: hidden from
/// `AbnormalStatusUpdate` and never scheduled to expire.
fn passive_weight_buff(level: i32, effects: Vec<StatModifierEffect>) -> ActiveBuff {
    ActiveBuff::passive_pump(WEIGHT_PENALTY_SKILL, level, effects)
}

/// Whether the player could carry this much more weight. Game masters are only free of the
/// limit with `//diet`.
pub(crate) fn validate_weight(world: &World, object_id: i32, added: i64) -> bool {
    let Some(player) = world.objects.get_component::<Player>(&object_id) else {
        return false;
    };
    let diet = world
        .objects
        .get_component::<crate::model::components::player::AdminFlags>(&object_id)
        .is_some_and(|f| f.diet);
    if player.is_gm(&world.data) && diet {
        return true;
    }
    let Some(inventory) = world.objects.get_component::<Inventory>(&object_id) else {
        return false;
    };
    total_load(inventory, &world.data) + added <= i64::from(max_load(world, object_id))
}

/// Whether the bag has room for this many more slots. Quest items do not count. What needs no
/// new slot always fits, even if the bag holds more than it should (aCis).
pub(crate) fn validate_capacity(world: &World, object_id: i32, slots: i64) -> bool {
    if slots == 0 {
        return true;
    }
    let Some(inventory) = world.objects.get_component::<Inventory>(&object_id) else {
        return false;
    };
    let used = inventory.non_quest_size(&world.data.item_data) as i64;
    used + slots <= i64::from(inventory_limit(world, object_id))
}

/// How many slots the items need: one per piece, or for a stack one if the player has none
/// of it yet.
pub(crate) fn slots_needed(world: &World, object_id: i32, item_id: i32, count: i64) -> i64 {
    let stackable = world
        .data
        .item_data
        .get(item_id)
        .is_some_and(|t| t.is_stackable);
    if !stackable {
        return count;
    }
    let held = world
        .objects
        .get_component::<Inventory>(&object_id)
        .map_or(0, |i| i.count_of(item_id));
    i64::from(held == 0)
}
