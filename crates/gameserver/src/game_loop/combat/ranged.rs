//! Attacks with a bow or crossbow. A shot differs from a normal swing:
//!
//! 1. It needs arrows of the weapon's grade, which are put into the left hand
//!    automatically.
//! 2. It costs MP and one arrow.
//! 3. After it the bow is reloaded, which the player sees as a red bar.

use crate::data::item_data::kinds::{EtcItemType, WeaponType};
use crate::game_loop::character::inventory;
use crate::game_loop::helpers::{send_action_failed, spend_mp};
use crate::model::inventory::{Inventory, PaperdollSlot};
use crate::network::server_packets::{self, sm_ids};
use crate::world::World;

use crate::game_loop::helpers::client_for_player;

/// The color of the bar while a bow is reloaded.
const GAUGE_RED: i32 = 0;

/// The equipped weapon's type, or `None` when unarmed. A monster or a summon
/// has the attack type of its template (`<attack type="BOW">`).
pub(crate) fn equipped_weapon_type(world: &World, object_id: i32) -> Option<WeaponType> {
    if let Some(template) = crate::game_loop::npc::npc_template(world, object_id) {
        return Some(WeaponType::from_name(&template.base_attack_type));
    }
    let inv = world.objects.get_component::<Inventory>(&object_id)?;
    let rhand = inv.paperdoll_item_id(PaperdollSlot::RHand);
    if rhand == 0 {
        return None;
    }
    Some(world.data.item_data.weapon_type(rhand))
}

/// Whether the weapon is a bow or a crossbow.
pub(crate) fn is_ranged(t: WeaponType) -> bool {
    matches!(
        t,
        WeaponType::Bow | WeaponType::Crossbow | WeaponType::TwoHandCrossbow
    )
}

fn is_crossbow(t: WeaponType) -> bool {
    matches!(t, WeaponType::Crossbow | WeaponType::TwoHandCrossbow)
}

/// Why a ranged swing was refused, so the caller can send the right reply.
pub(crate) enum RangedRefusal {
    /// The bow is not reloaded yet.
    Reloading,
    OutOfAmmo,
    NotEnoughMp,
}

/// Whether the attacker's bow is not ready yet for the next shot.
pub(crate) fn is_reloading(world: &World, attacker_oid: i32) -> bool {
    world
        .objects
        .get_component::<crate::model::components::combat::RangedReload>(&attacker_oid)
        .is_some_and(|r| r.ready_at_tick > world.tick)
}

/// Checks whether the attacker can shoot, and then takes the arrow and the MP and starts
/// reloading. Returns the time until the next shot.
///
/// The reload starts when the swing of `swing_ms` ends, as on the official C4 server: at
/// 300 attack speed a bow with a reuse of 1500 needs 1666 + 1665 ms. A monster archer
/// reloads as well, but needs neither arrows nor MP.
pub(crate) fn prepare_ranged_shot(
    world: &mut World,
    attacker_oid: i32,
    weapon_type: WeaponType,
    swing_ms: i32,
) -> Result<i32, RangedRefusal> {
    if is_reloading(world, attacker_oid) {
        return Err(RangedRefusal::Reloading);
    }
    if !super::is_npc_oid(attacker_oid) {
        spend_arrow_and_mp(world, attacker_oid, weapon_type)?;
    }

    let shot_ms = swing_ms + reload_time_ms(world, attacker_oid);
    world.objects.add_components(
        &attacker_oid,
        crate::model::components::combat::RangedReload {
            ready_at_tick: world.tick + crate::scheduler::ms_to_ticks(shot_ms),
        },
    );
    crate::game_loop::helpers::send_to_player(
        world,
        attacker_oid,
        server_packets::setup_gauge(attacker_oid, GAUGE_RED, shot_ms),
    );
    Ok(shot_ms)
}

fn spend_arrow_and_mp(
    world: &mut World,
    attacker_oid: i32,
    weapon_type: WeaponType,
) -> Result<(), RangedRefusal> {
    let ammo_type = if is_crossbow(weapon_type) {
        EtcItemType::Bolt
    } else {
        EtcItemType::Arrow
    };

    let equipped = equipped_ammo(world, attacker_oid, ammo_type);
    let ammo_object_id = match equipped {
        Some(oid) => oid,
        None => match equip_ammunition(world, attacker_oid, ammo_type) {
            Some(oid) => oid,
            None => return Err(RangedRefusal::OutOfAmmo),
        },
    };

    let mp_cost = shot_mp_cost(world, attacker_oid);
    if mp_cost > 0.0 {
        let cur_mp = world
            .objects
            .get_component::<crate::model::components::stats::Vitals>(&attacker_oid)
            .map(|v| v.cur_mp)
            .unwrap_or(0.0);
        if cur_mp < mp_cost {
            return Err(RangedRefusal::NotEnoughMp);
        }
        spend_mp(world, attacker_oid, mp_cost);
    }

    consume_one(world, attacker_oid, ammo_object_id);
    Ok(())
}

/// Tells the player why the shot did not happen.
pub(crate) fn report_refusal(world: &mut World, attacker_oid: i32, why: RangedRefusal) {
    let Some(client_id) = client_for_player(world, attacker_oid) else {
        return;
    };
    match why {
        // The shot is tried again on the next tick.
        RangedRefusal::Reloading => {
            send_action_failed(world, client_id);
        }
        RangedRefusal::OutOfAmmo => {
            world
                .objects
                .remove_component::<crate::model::components::combat::Intent>(&attacker_oid);
            crate::game_loop::helpers::send_sm_and_action_failed(
                world,
                client_id,
                sm_ids::YOU_HAVE_RUN_OUT_OF_ARROWS,
                &[],
            );
        }
        RangedRefusal::NotEnoughMp => {
            crate::game_loop::helpers::send_sm_and_action_failed(
                world,
                client_id,
                sm_ids::NOT_ENOUGH_MP,
                &[],
            );
        }
    }
}

/// The object id of the currently equipped ammunition, when it is of `kind`.
fn equipped_ammo(world: &World, object_id: i32, kind: EtcItemType) -> Option<i32> {
    let inv = world.objects.get_component::<Inventory>(&object_id)?;
    let lhand_id = inv.paperdoll_item_id(PaperdollSlot::LHand);
    if lhand_id == 0 {
        return None;
    }
    if world.data.item_data.get(lhand_id).map(|t| t.etc_item_type) != Some(kind) {
        return None;
    }
    inv.first_of_item(lhand_id).map(|i| i.object_id)
}

/// Puts the first stack of arrows or bolts of the bow's grade into the left hand.
fn equip_ammunition(world: &mut World, object_id: i32, kind: EtcItemType) -> Option<i32> {
    let bow_grade = {
        let inv = world.objects.get_component::<Inventory>(&object_id)?;
        let rhand = inv.paperdoll_item_id(PaperdollSlot::RHand);
        world.data.item_data.get(rhand)?.crystal_type
    };
    let found = {
        let inv = world.objects.get_component::<Inventory>(&object_id)?;
        inv.items()
            .iter()
            .find(|i| {
                world
                    .data
                    .item_data
                    .get(i.item_id)
                    .is_some_and(|t| t.etc_item_type == kind && t.crystal_type == bow_grade)
            })
            .map(|i| i.object_id)
    }?;
    // The ordinary way to equip refuses arrows and would take off the bow.
    world
        .objects
        .get_component_mut::<Inventory>(&object_id)
        .map(|inv| inv.equip_ammunition(found));
    Some(found)
}

/// Uses up one arrow. When it was the last one, the left hand is empty afterwards and the
/// stats are computed again. Arrows that never run out are not touched.
fn consume_one(world: &mut World, object_id: i32, ammo_object_id: i32) {
    let Some((item_id, left)) = world
        .objects
        .get_component::<Inventory>(&object_id)
        .and_then(|inv| {
            inv.by_object_id(ammo_object_id)
                .map(|i| (i.item_id, i.count))
        })
    else {
        return;
    };
    if world
        .data
        .item_data
        .get(item_id)
        .is_some_and(|t| t.is_infinite)
    {
        return;
    }

    if left > 1 {
        let changes = world
            .objects
            .get_component_mut::<Inventory>(&object_id)
            .map(|inv| inv.remove_item(item_id, 1))
            .unwrap_or_default();
        inventory::send_inventory_update(world, object_id, changes);
        return;
    }
    // The last arrow is taken off like any other worn item, and the whole item list is
    // sent.
    let _ = crate::game_loop::items::destroy_item_by_id(world, object_id, item_id, 1);
    inventory::send_inventory_item_list(world, object_id);
}

/// The MP that one shot costs. Some weapons have a chance to need less.
fn shot_mp_cost(world: &mut World, object_id: i32) -> f64 {
    let Some(inv) = world.objects.get_component::<Inventory>(&object_id) else {
        return 0.0;
    };
    let rhand = inv.paperdoll_item_id(PaperdollSlot::RHand);
    let Some(t) = world.data.item_data.get(rhand) else {
        return 0.0;
    };
    let (base, reduced, chance) = (
        t.mp_consume,
        t.reduced_mp_consume,
        t.reduced_mp_consume_chance,
    );
    if reduced > 0 && world.roll(100) < chance {
        reduced as f64
    } else {
        base as f64
    }
}

/// The time to reload in ms: the weapon's reuse delay times 333 / attack speed.
fn reload_time_ms(world: &World, object_id: i32) -> i32 {
    let p_atk_spd = world
        .objects
        .get_component::<crate::model::components::stats::CombatStats>(&object_id)
        .map(|c| c.p_atk_spd)
        .unwrap_or(1);
    let reuse_delay = match crate::game_loop::npc::npc_template(world, object_id) {
        Some(template) => template.base_reuse_delay_ms,
        None => world
            .objects
            .get_component::<Inventory>(&object_id)
            .map(|inv| inv.paperdoll_item_id(PaperdollSlot::RHand))
            .and_then(|id| world.data.item_data.get(id))
            .map_or(0, |t| t.reuse_delay),
    };
    crate::model::formulas::timing::calculate_reuse_time(reuse_delay, p_atk_spd)
}
