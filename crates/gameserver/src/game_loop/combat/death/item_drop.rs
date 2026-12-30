//! The items a dead player leaves on the ground, as in aCis.
//!
//! One roll decides whether anything falls at all, then every item is rolled on its own.
//! The chances are settings: `Karma*` for a red player with enough PKs, whoever the killer
//! is, and `Player*` for a kill by a monster.

use crate::config::rates::DeathDropRates;
use crate::data::item_data::{self, ADENA_ID};
use crate::game_loop::combat::is_npc_oid;
use crate::game_loop::combat::pvp;
use crate::game_loop::items::ground_items::{DropSource, spawn_ground_item};
use crate::game_loop::space::position::maybe_position;
use crate::game_loop::{helpers, items, seven_signs, stats};
use crate::model::Player;
use crate::model::inventory::{Inventory, ItemInstance};
use crate::world::World;

const HIGHEST_LEVEL_SAFE_FROM_MONSTER_KILLS: i32 = 4;

/// Which chances apply when `victim_oid` dies, `None` when nothing can fall. In
/// an arena nothing falls when a player kills. On a siege battlefield only a red
/// player loses items.
fn drop_rates_for(world: &World, victim_oid: i32, killer_oid: i32) -> Option<DeathDropRates> {
    let victim = world.objects.get_component::<Player>(&victim_oid)?;
    let killer_oid = pvp::acting_player(world, killer_oid);
    let is_killed_by_npc = is_npc_oid(killer_oid);
    let is_on_a_siege_field = pvp::active_siege_field(world, victim_oid).is_some();
    if killer_oid == victim_oid
        || (helpers::is_gm(world, victim_oid) && !world.cfg.pvp.karma_drop_gm)
        || seven_signs::festival::is_inside_a_hall(world, victim_oid)
        || (!is_killed_by_npc && !is_on_a_siege_field && pvp::in_pvp_zone(world, victim_oid))
    {
        return None;
    }
    let rates = &world.cfg.rates;
    if victim.karma > 0 && victim.pk_kills >= rates.karma_pk_limit {
        return Some(rates.red_player_death_drops);
    }
    let is_at_risk = is_killed_by_npc
        && !is_on_a_siege_field
        && victim.level > HIGHEST_LEVEL_SAFE_FROM_MONSTER_KILLS;
    is_at_risk.then_some(rates.monster_kill_death_drops)
}

/// Whether an item may fall at a death at all. A shadow item is told by the
/// instance, not by the template: two copies of one item id can differ.
fn may_fall(world: &World, item: &ItemInstance) -> bool {
    let rates = &world.cfg.rates;
    let is_listed = |list: &[i32]| list.binary_search(&item.item_id).is_ok();
    world.data.item_data.get(item.item_id).is_some_and(|t| {
        item.item_id != ADENA_ID
            && !t.is_quest_item
            && t.type2 != item_data::TYPE2_QUEST
            && t.is_dropable()
    }) && !items::item_mana::is_shadow_item(item.mana_left)
        && items::augment_trade_allowed(world, item)
        && !is_listed(&rates.karma_nondroppable_items)
        && !is_listed(&rates.karma_nondroppable_pet_items)
}

fn pick_falling_items(
    world: &mut World,
    bag: &Inventory,
    rates: DeathDropRates,
) -> Vec<ItemInstance> {
    let mut falling = Vec::new();
    if rates.any_item_percent <= 0 || world.roll(100) >= rates.any_item_percent {
        return falling;
    }
    for item in bag.items() {
        if falling.len() >= rates.max_items {
            break;
        }
        if !may_fall(world, item) {
            continue;
        }
        let is_worn = bag.paperdoll_slot_of(item.object_id).is_some();
        let is_weapon = world
            .data
            .item_data
            .get(item.item_id)
            .is_some_and(|t| t.type2 == item_data::TYPE2_WEAPON);
        let percent = match (is_worn, is_weapon) {
            (false, _) => rates.carried_item_percent,
            (true, false) => rates.worn_item_percent,
            (true, true) => rates.worn_weapon_percent,
        };
        if world.roll(100) < percent {
            falling.push(*item);
        }
    }
    falling
}

fn put_on_the_ground(world: &mut World, item: &ItemInstance, victim_oid: i32) {
    let Some(pos) = maybe_position(world, victim_oid) else {
        return;
    };
    spawn_ground_item(
        world,
        item.item_id,
        item.count,
        item.enchant_level,
        pos.x,
        pos.y,
        pos.z,
        victim_oid,
        DropSource::Player,
    );
}

pub(crate) fn drop_player_items(world: &mut World, victim_oid: i32, killer_oid: i32) {
    if super::is_lucky(world, victim_oid)
        || super::death_penalty::is_guarded_by_a_raid_charm(world, victim_oid, killer_oid)
    {
        return;
    }
    let in_seven_signs_zone = crate::game_loop::space::position::maybe_position(world, victim_oid)
        .is_some_and(|p| world.data.zone_data.in_seven_signs_zone(p.x, p.y, p.z));
    if in_seven_signs_zone {
        return;
    }
    let Some(rates) = drop_rates_for(world, victim_oid, killer_oid) else {
        return;
    };
    let Some(bag) = world
        .objects
        .get_component::<Inventory>(&victim_oid)
        .cloned()
    else {
        return;
    };
    let falling = pick_falling_items(world, &bag, rates);
    if falling.is_empty() {
        return;
    }
    let mut dropped_worn_item = false;
    for item in &falling {
        if bag.paperdoll_slot_of(item.object_id).is_some() {
            if let Some(inv) = world.objects.get_component_mut::<Inventory>(&victim_oid) {
                inv.unequip_item(item.object_id);
            }
            // Before the item leaves the inventory, because its augmentation is read from
            // it.
            stats::options::remove_item_options(world, victim_oid, item.object_id);
            dropped_worn_item = true;
        }
        // This very item, not another one with the same item id.
        let removed = world
            .objects
            .get_component_mut::<Inventory>(&victim_oid)
            .and_then(|inv| inv.remove_by_object_id(item.object_id, item.count));
        if removed.is_some() {
            put_on_the_ground(world, item, victim_oid);
        }
    }
    let Some(client_id) = helpers::client_for_player(world, victim_oid) else {
        return;
    };
    if let Some(v) = crate::model::PlayerView::of_world(world, victim_oid) {
        helpers::send_to_client(
            world,
            client_id,
            crate::network::enter_world::item_list(v.inventory, &world.data, false),
        );
    }
    if dropped_worn_item {
        // The client must draw the character again, and the grade and weight penalties can
        // change.
        items::refresh_equip_state(world, client_id, victim_oid);
        items::refresh_after_paperdoll_change(world, victim_oid);
    }
}
