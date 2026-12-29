//! Effects that restore HP, MP and CP.

use super::broadcast_vitals;
use super::caster_display_name;
use super::player_or_npc_level;
use crate::game_loop::helpers;
use crate::game_loop::space::position::maybe_position;
use crate::model::components::stats::StatModifiers;
use crate::model::components::stats::Vitals;
use crate::model::skill::Skill;
use crate::network::server_packets;
use crate::world::World;

/// How much MP a recharge gives this target, with its bonuses such as Higher Mana Gain
/// (285).
pub(crate) fn mana_charge_of(world: &World, target_oid: i32, amount: f64) -> f64 {
    use crate::model::stats::Stat;
    let Some(mods) = world.objects.get_component::<StatModifiers>(&target_oid) else {
        return amount;
    };
    crate::model::stat_finalize::finalize(mods, Stat::ManaCharge, amount)
}

/// A recharge gives less to targets far above the magic level of the skill. Up to 5 levels
/// above cost nothing, each further level costs 10 %, and from 15 levels on nothing is
/// left.
pub(crate) fn recharge_level_penalty(target_level: i32, skill_magic_level: i32) -> f64 {
    let diff = target_level - skill_magic_level;
    if diff <= 5 {
        return 1.0;
    }
    if diff >= 15 {
        return 0.0;
    }
    1.0 - ((diff - 5) as f64 / 10.0)
}

/// Restores MP up to the maximum and tells both sides. It does nothing for the dead, for
/// doors or when the MP are blocked.
pub(crate) fn restore_mp(world: &mut World, caster_oid: i32, target_oid: i32, amount: f64) {
    use server_packets::{SmParam, sm_ids};
    if helpers::is_dead(world, target_oid) {
        return;
    }
    if crate::game_loop::abnormal::is_mp_blocked(world, target_oid) {
        return;
    }
    let restored = {
        let Some(v) = world.objects.get_component_mut::<Vitals>(&target_oid) else {
            return;
        };
        let headroom = (v.max_mp as f64 - v.cur_mp).max(0.0);
        let restored = amount.min(headroom).max(0.0);
        if restored != 0.0 {
            v.cur_mp += restored;
        }
        restored
    };
    if restored != 0.0 {
        broadcast_vitals(world, target_oid);
    }
    // The message is sent even when nothing was restored.
    if let Some(cid) = helpers::client_for_player(world, target_oid) {
        let pkt = if caster_oid != target_oid {
            server_packets::system_message_with(
                sm_ids::S1_MP_HAS_BEEN_RESTORED,
                &[
                    SmParam::Text(caster_display_name(world, caster_oid)),
                    SmParam::Int(restored as i32),
                ],
            )
        } else {
            server_packets::system_message_with(
                sm_ids::S1_MP_HAS_BEEN_RESTORED,
                &[SmParam::Int(restored as i32)],
            )
        };
        helpers::send_to_client(world, cid, pkt);
    }
}

/// Balance Life (1043): gives every living party member in range, with their pets and
/// servitors, the same percentage of HP. The total stays the same. Without a party nothing
/// happens.
pub(crate) fn rebalance_party_hp(world: &mut World, caster_oid: i32, skill: &Skill) {
    if !world
        .objects
        .has_component::<crate::model::Player>(&caster_oid)
    {
        return;
    }
    let Some(members) = crate::game_loop::party::party_members(world, caster_oid) else {
        return;
    };
    let Some(origin) = maybe_position(world, caster_oid) else {
        return;
    };
    let range = skill.affect_range;
    let in_range = |world: &World, oid: i32| -> bool {
        // A range of 0 means no limit.
        if range <= 0 {
            return true;
        }
        crate::geo::distance::within_3d_xyz(world, oid, origin.x, origin.y, origin.z, range as f64)
    };

    // Every member with their pet and servitor.
    let mut touched: Vec<i32> = Vec::new();
    for member in &members {
        for oid in std::iter::once(*member)
            .chain(crate::game_loop::servitor::pet_of(world, *member))
            .chain(crate::game_loop::servitor::servitor_of(world, *member))
        {
            let alive = world
                .objects
                .get_component::<Vitals>(&oid)
                .is_some_and(|v| !v.dead);
            if alive && in_range(world, oid) {
                touched.push(oid);
            }
        }
    }

    let (mut full_hp, mut current_hp) = (0.0f64, 0.0f64);
    for &oid in &touched {
        if let Some(v) = world.objects.get_component::<Vitals>(&oid) {
            full_hp += v.max_hp as f64;
            current_hp += v.cur_hp;
        }
    }
    if full_hp <= 0.0 {
        return;
    }
    let percent = current_hp / full_hp;

    for &oid in &touched {
        let Some(v) = world.objects.get_component::<Vitals>(&oid).copied() else {
            continue;
        };
        let mut new_hp = v.max_hp as f64 * percent;
        if new_hp > v.cur_hp {
            new_hp = new_hp.min(v.max_hp as f64);
        }
        if let Some(vit) = world.objects.get_component_mut::<Vitals>(&oid) {
            vit.cur_hp = new_hp.clamp(0.0, vit.max_hp as f64);
        }
        broadcast_vitals(world, oid);
    }
}

/// How a skill computes the MP it restores.
pub(crate) enum ManaHealKind {
    Flat,
    ByLevel,
    Percent,
}

/// Recharge bonuses add at most 70 % to the power, as on the official C4 server.
const MAX_RECHARGE_WITH_BONUSES: f64 = 1.7;

/// The MP that a mana heal gives.
pub(crate) fn mana_heal(
    world: &mut World,
    caster_oid: i32,
    target_oid: i32,
    skill: &Skill,
    power: f64,
    kind: ManaHealKind,
) {
    let max_mp = world
        .objects
        .get_component::<Vitals>(&target_oid)
        .map(|v| v.max_mp as f64)
        .unwrap_or(0.0);
    let amount = match kind {
        // A percentage of the maximum MP.
        ManaHealKind::Percent => (max_mp * power) / 100.0,
        // The power plus the target's recharge bonus.
        ManaHealKind::Flat => mana_charge_of(world, target_oid, power),
        // Mana Charge counts first, then the penalty for the level difference.
        ManaHealKind::ByLevel => {
            let charged =
                mana_charge_of(world, target_oid, power).min(power * MAX_RECHARGE_WITH_BONUSES);
            charged
                * recharge_level_penalty(player_or_npc_level(world, target_oid), skill.magic_level)
        }
    };
    restore_mp(world, caster_oid, target_oid, amount);
}

/// Restores a fixed amount of MP or a percentage of the maximum.
pub(crate) fn mp_restore(
    world: &mut World,
    caster_oid: i32,
    target_oid: i32,
    amount: f64,
    percent: bool,
) {
    let max_mp = world
        .objects
        .get_component::<Vitals>(&target_oid)
        .map(|v| v.max_mp as f64)
        .unwrap_or(0.0);
    let amount = if percent {
        (max_mp * amount) / 100.0
    } else {
        amount
    };
    restore_mp(world, caster_oid, target_oid, amount);
}

/// Heals the caster. Life Scavenge (46) and Corpse Life Drain (1151) use the target only as
/// a corpse.
pub(crate) fn hp_by_level(world: &mut World, caster_oid: i32, power: f64) {
    use server_packets::{SmParam, sm_ids};
    let Some(v) = world.objects.get_component::<Vitals>(&caster_oid).copied() else {
        return;
    };
    let restored = ((v.cur_hp + power).min(v.max_hp as f64) - v.cur_hp).trunc();
    if restored <= 0.0 {
        return;
    }
    if let Some(v) = world.objects.get_component_mut::<Vitals>(&caster_oid) {
        v.cur_hp += restored;
    }
    crate::game_loop::stats::passive_skills::refresh_on_hp_change(world, caster_oid);
    helpers::send_sm_to_player(
        world,
        caster_oid,
        sm_ids::S1_HP_HAS_BEEN_RESTORED,
        &[SmParam::Int(restored as i32)],
    );
    broadcast_vitals(world, caster_oid);
}

/// Gives CP: a fixed amount or a percentage of the maximum CP. It does nothing for the
/// dead, for doors or when the HP are protected.
pub(crate) fn cp(world: &mut World, target_oid: i32, amount: f64, percent: bool) {
    if crate::game_loop::helpers::is_dead(world, target_oid)
        || world
            .objects
            .has_component::<crate::model::door::Door>(&target_oid)
        || crate::game_loop::abnormal::is_hp_blocked(world, target_oid)
    {
        return;
    }
    let Some(pv) = world
        .objects
        .get_component::<crate::model::components::stats::PlayerVitals>(&target_oid)
        .copied()
    else {
        return; // NPCs have no CP pool
    };
    let basic = if percent {
        pv.max_cp as f64 * amount / 100.0
    } else {
        amount
    };
    let headroom = (pv.max_cp as f64 - pv.cur_cp).max(0.0);
    let delta = if basic >= 0.0 {
        basic.min(headroom)
    } else {
        basic
    };
    if delta != 0.0 {
        if let Some(v) = world
            .objects
            .get_component_mut::<crate::model::components::stats::PlayerVitals>(&target_oid)
        {
            v.cur_cp = (v.cur_cp + delta).clamp(0.0, v.max_cp as f64);
        }
        broadcast_vitals(world, target_oid);
    }
}
