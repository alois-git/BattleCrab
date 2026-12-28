//! The items a dead player leaves on the ground (C4).
//!
//! A monster kill puts each item at a small risk. A red player with enough PKs
//! risks more, whoever killed him, and the more karma he has.

use crate::data::item_data::{self, ADENA_ID};
use crate::game_loop::combat::is_npc_oid;
use crate::game_loop::combat::pvp;
use crate::game_loop::items::ground_items::{DropSource, spawn_ground_item};
use crate::game_loop::space::position::maybe_position;
use crate::game_loop::{helpers, items, seven_signs, stats};
use crate::model::Player;
use crate::model::inventory::{Inventory, ItemInstance};
use crate::world::World;

const MAX_ITEMS_DROPPED_AT_DEATH: usize = 5;

/// How likely each item is to fall, in percent.
#[derive(Debug, Clone, Copy, PartialEq)]
struct ItemDropPercents {
    carried_or_worn: f64,
    worn_weapon: f64,
}

/// What a monster kill risks: a worn weapon never falls.
const NORMAL_PERCENTS: ItemDropPercents = ItemDropPercents {
    carried_or_worn: 1.0,
    worn_weapon: 0.0,
};

fn red_player_percents(karma: i32) -> ItemDropPercents {
    let risk = f64::from(karma) * 30.0 / 2480.0 - 5.0;
    ItemDropPercents {
        carried_or_worn: risk.clamp(1.0, 30.0),
        worn_weapon: (risk.min(30.0) / 3.0).max(1.0),
    }
}

/// Which chances apply when `victim_oid` dies, `None` when nothing can fall. In
/// an arena or on a siege battlefield only a red player loses items, at a
/// quarter of the chance.
fn percents_for(world: &World, victim_oid: i32, killer_oid: i32) -> Option<ItemDropPercents> {
    let victim = world.objects.get_component::<Player>(&victim_oid)?;
    let killer_oid = pvp::acting_player(world, killer_oid);
    if killer_oid == victim_oid
        || (helpers::is_gm(world, victim_oid) && !world.cfg.pvp.karma_drop_gm)
    {
        return None;
    }
    let is_red = victim.karma > 0;
    let is_repeated_pk = is_red && victim.pk_kills >= world.cfg.rates.karma_pk_limit;
    let percents = if is_repeated_pk {
        red_player_percents(victim.karma)
    } else {
        NORMAL_PERCENTS
    };
    if !is_repeated_pk && !is_npc_oid(killer_oid) {
        return None;
    }
    if !is_repeated_pk && seven_signs::festival::is_inside_a_hall(world, victim_oid) {
        return None;
    }
    let in_a_battle_zone =
        pvp::in_pvp_zone(world, victim_oid) || pvp::active_siege_field(world, victim_oid).is_some();
    if !in_a_battle_zone {
        return Some(percents);
    }
    is_red.then_some(ItemDropPercents {
        carried_or_worn: percents.carried_or_worn / 4.0,
        worn_weapon: percents.worn_weapon / 4.0,
    })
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
            && !t.is_time_limited()
    }) && !items::item_mana::is_shadow_item(item.mana_left)
        && items::augment_trade_allowed(world, item)
        && !is_listed(&rates.karma_nondroppable_items)
        && !is_listed(&rates.karma_nondroppable_pet_items)
}

/// Roll every item on its own; when more than five fall, five of them are
/// picked at random.
fn pick_falling_items(
    world: &mut World,
    bag: &Inventory,
    percents: ItemDropPercents,
) -> Vec<ItemInstance> {
    let mut falling = Vec::new();
    for item in bag.items() {
        if !may_fall(world, item) {
            continue;
        }
        let is_worn_weapon = bag.paperdoll_slot_of(item.object_id).is_some()
            && world
                .data
                .item_data
                .get(item.item_id)
                .is_some_and(|t| t.type2 == item_data::TYPE2_WEAPON);
        let percent = if is_worn_weapon {
            percents.worn_weapon
        } else {
            percents.carried_or_worn
        };
        if f64::from(world.roll(10_000)) < percent * 100.0 {
            falling.push(*item);
        }
    }
    while falling.len() > MAX_ITEMS_DROPPED_AT_DEATH {
        let kept = world.roll(falling.len() as i32) as usize;
        falling.remove(kept);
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

/// CT_0 `Player.onDieDropItem` with the rules of C4.
pub(crate) fn drop_player_items(world: &mut World, victim_oid: i32, killer_oid: i32) {
    if super::is_lucky(world, victim_oid)
        || super::death_penalty::is_guarded_by_a_raid_charm(world, victim_oid, killer_oid)
    {
        return;
    }
    let Some(percents) = percents_for(world, victim_oid, killer_oid) else {
        return;
    };
    let Some(bag) = world.objects.get_component::<Inventory>(&victim_oid).cloned() else {
        return;
    };
    let falling = pick_falling_items(world, &bag, percents);
    if falling.is_empty() {
        return;
    }
    let mut dropped_worn_item = false;
    for item in &falling {
        if bag.paperdoll_slot_of(item.object_id).is_some() {
            if let Some(inv) = world.objects.get_component_mut::<Inventory>(&victim_oid) {
                inv.unequip_item(item.object_id);
            }
            // While the instance is still in the bag: afterwards nothing is
            // left to read its augment options from.
            stats::options::remove_item_options(world, victim_oid, item.object_id);
            dropped_worn_item = true;
        }
        // The picked instance itself, not another copy of the same item.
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
        // The client draws the worn gear from its own snapshot, and lost gear
        // can change the grade and weight penalties.
        items::refresh_equip_state(world, client_id, victim_oid);
        items::refresh_after_paperdoll_change(world, victim_oid);
    }
}
