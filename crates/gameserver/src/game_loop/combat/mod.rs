//! Normal attacks, damage and everything around fighting.
//!
//! - `intent`: what a player is trying to do, and the walk to the target.
//! - `attack`: a single swing, with the further targets of a polearm.
//! - `damage`: how players and NPCs take damage, including reflection and drained HP.
//!
//! The stats of a fighter ([`Combatant`]) and the rolls for criticals and shields are in
//! this file.

use crate::model::components::combat::AttackState;
use crate::model::components::space::{Collision, Position};
use crate::model::components::stats::{CombatStats, Vitals};
use crate::model::formulas;

use crate::model::movement;

use crate::model::stats::BaseStat;

use crate::network::server_packets;

use crate::world::World;

pub(crate) mod attack;
mod damage;
pub(crate) mod death;
pub(crate) mod duel;
mod intent;
pub mod pvp;
pub(in crate::game_loop) mod ranged;
pub(crate) mod spawn_protection;
pub(crate) mod summon_messages;
pub(in crate::game_loop) mod target;

pub(crate) use attack::{abort_attack, attacker_display_name, do_auto_attack, handle_attack_hit};
pub(crate) use damage::{
    ATTACK_TIMEOUT_TICKS, apply_attack_damage, apply_attack_damage_ex, apply_physical_damage,
    npc_receive_damage, npc_wake_on_attacked, player_receive_damage_ex,
};
#[cfg(test)]
pub(crate) use damage::{player_receive_damage, reflected_damage};

use crate::game_loop::net::broadcast;
pub(crate) use intent::{
    apply_door_damage, arrived_revalidate, handle_attack_request, on_player_swing_end,
    pause_blocked_chase, pawn_destination, player_cast_think, player_combat_tick,
    player_item_cast_think, resume_attack_intent, run_queued_action, start_attack_intent,
    start_interact_intent, start_pickup_intent, stop_follow,
};

/// 15 seconds.
pub(crate) const COMBAT_STANCE_TICKS: u64 = 150;

/// The object ids of NPCs start here. Lower ones belong to players and items.
pub(crate) fn is_npc_oid(object_id: i32) -> bool {
    object_id >= crate::game_loop::npc::FIRST_NPC_OBJECT_ID
}

pub(crate) fn vitals_of(world: &World, object_id: i32) -> Option<&Vitals> {
    world.objects.get_component::<Vitals>(&object_id)
}

/// Whether the target of an attack is dead or gone. A broken siege gate counts as dead.
pub(crate) fn target_is_dead(world: &World, object_id: i32) -> bool {
    if let Some(door) = world
        .objects
        .get_component::<crate::model::door::Door>(&object_id)
    {
        return door.current_hp <= 0;
    }
    vitals_of(world, object_id).is_none_or(|v| v.dead)
}

/// The values of a player, an NPC or a siege door that matter in a fight.
pub(crate) struct Combatant {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub collision_radius: f64,
    /// Infinite for a siege gate, which can be hit at any height.
    pub collision_height: f64,
    pub dead: bool,
    pub accuracy: i32,
    pub evasion: i32,
    pub p_atk_spd: i32,
    pub atk_range: i32,
}

/// The collision radius of a siege door. With it an attacker strikes at the front of the
/// gate and not at its centre.
pub(crate) const DOOR_COLLISION_RADIUS: f64 = 80.0;

pub(crate) fn combatant(world: &World, object_id: i32) -> Option<Combatant> {
    // A siege door has none of the components of a creature, so its values are put together
    // here. A broken door counts as dead, and a door cannot dodge.
    if let Some(door) = world
        .objects
        .get_component::<crate::model::door::Door>(&object_id)
    {
        let pos = world.objects.get_component::<Position>(&object_id)?;
        return Some(Combatant {
            x: pos.x,
            y: pos.y,
            z: pos.z,
            collision_radius: DOOR_COLLISION_RADIUS,
            collision_height: f64::INFINITY,
            dead: door.current_hp <= 0,
            accuracy: 0,
            evasion: 0,
            p_atk_spd: 0,
            atk_range: 0,
        });
    }
    let pos = world.objects.get_component::<Position>(&object_id)?;
    let collision = world.objects.get_component::<Collision>(&object_id)?;
    let vitals = world.objects.get_component::<Vitals>(&object_id)?;
    let cs = world.objects.get_component::<CombatStats>(&object_id)?;
    Some(Combatant {
        x: pos.x,
        y: pos.y,
        z: pos.z,
        collision_radius: collision.radius,
        collision_height: collision.height,
        dead: vitals.dead,
        accuracy: cs.accuracy,
        // Some passives, such as Acrobatic Move (225), give evasion only while running, so
        // this part is computed for each attack.
        evasion: cs.evasion + move_type_evasion_bonus(world, object_id),
        p_atk_spd: cs.p_atk_spd,
        atk_range: cs.atk_range,
    })
}

/// The attacker's critical bonus for the side from which they attack, for example from
/// Focus Chance (356). It is 1 without such a skill.
pub(crate) fn crit_rate_position_mul(
    world: &World,
    object_id: i32,
    position: movement::Position,
) -> f64 {
    world
        .objects
        .get_component::<crate::model::components::stats::StatModifiers>(&object_id)
        .and_then(|m| {
            m.by_position
                .get(&(crate::model::stats::Stat::CriticalRate, position))
                .copied()
        })
        .unwrap_or(1.0)
}

/// The stats of the attacker that change the damage of a critical hit from this position.
pub(crate) fn crit_damage(
    world: &World,
    attacker_oid: i32,
    position: movement::Position,
) -> formulas::physical::CritDamage {
    use crate::game_loop::helpers::stat_value;
    use crate::model::components::stats::StatModifiers;
    use crate::model::stats::Stat;
    let position_mul = world
        .objects
        .get_component::<StatModifiers>(&attacker_oid)
        .map(|m| m.position_value(Stat::CriticalDamage, position))
        .unwrap_or(1.0);
    formulas::physical::CritDamage {
        crit_dmg: stat_value(world, attacker_oid, Stat::CriticalDamage, 1.0),
        position_mul,
        crit_dmg_add: stat_value(world, attacker_oid, Stat::CriticalDamageAdd, 0.0),
    }
}

/// The extra evasion while running, from Acrobatic Move (225).
fn move_type_evasion_bonus(world: &World, object_id: i32) -> i32 {
    let Some(mods) = world
        .objects
        .get_component::<crate::model::components::stats::StatModifiers>(&object_id)
    else {
        return 0;
    };
    let move_type = crate::game_loop::stats::regen::move_type_of(world, object_id);
    mods.move_type_value(crate::model::stats::Stat::EvasionRate, move_type) as i32
}

/// The shield defence of a creature and its chance to block. Both are 0 without a shield.
///
/// A monster has no equipment. Its template says how it blocks, as on the official C4
/// server.
pub(crate) fn shield_stats(world: &World, object_id: i32) -> (f64, f64) {
    use crate::model::components::stats::{BaseStats, StatModifiers};
    use crate::model::inventory::{Inventory, PaperdollSlot};
    use crate::model::stats::Stat;
    if let Some(template) = crate::game_loop::npc::npc_template(world, object_id) {
        if template.base_shield_rate_percent <= 0.0 {
            return (0.0, 0.0);
        }
        let no_buffs = crate::model::components::skills::Buffs::default();
        let buffs = world.objects.get_component(&object_id).unwrap_or(&no_buffs);
        let mods = crate::model::npc_stats::npc_stat_modifiers(&world.data, template, buffs);
        let finalize = crate::model::stat_finalize::finalize;
        let dex_bonus = world
            .data
            .stat_bonus
            .bonus(BaseStat::Dex, template.base_dex);
        return (
            finalize(&mods, Stat::ShieldDefence, template.base_shield_defence),
            finalize(
                &mods,
                Stat::ShieldDefenceRate,
                template.base_shield_rate_percent,
            ) * dex_bonus,
        );
    }
    let Some(base) = world.objects.get_component::<BaseStats>(&object_id) else {
        return (0.0, 0.0);
    };
    let Some(inventory) = world.objects.get_component::<Inventory>(&object_id) else {
        return (0.0, 0.0);
    };
    let Some(item) = inventory.paperdoll_item(PaperdollSlot::LHand) else {
        return (0.0, 0.0);
    };
    let is_armor = world
        .data
        .item_data
        .get(item.item_id)
        .is_some_and(|t| t.kind == crate::data::item_data::kinds::ItemKind::Armor);
    if !is_armor {
        return (0.0, 0.0);
    }
    let stats = world.data.item_data.item_stats(item.item_id);
    let def = stats.and_then(|s| s.shield_def).unwrap_or(0) as f64
        + if inventory.stat_enchant_level(item) > 0 {
            crate::model::enchant_bonus::enchant_def_bonus(inventory.stat_enchant_level(item))
        } else {
            0.0
        };
    let rate = stats.and_then(|s| s.shield_rate).unwrap_or(0) as f64;
    let (def, rate) = match world.objects.get_component::<StatModifiers>(&object_id) {
        Some(mods) => (
            crate::model::stat_finalize::finalize(mods, Stat::ShieldDefence, def),
            crate::model::stat_finalize::finalize(mods, Stat::ShieldDefenceRate, rate),
        ),
        None => (def, rate),
    };
    (
        def,
        rate * world.data.stat_bonus.bonus(BaseStat::Dex, base.dex),
    )
}

/// Rolls whether the target blocks with its shield, and tells it, following official C4. A
/// shield covers 90° in front, more with Aegis. A perfect block needs a second roll.
/// `ignore_shield` is for skills that a shield cannot block.
pub(crate) fn roll_shield(
    world: &mut World,
    attacker_oid: i32,
    target_oid: i32,
    ignore_shield: bool,
    attack: formulas::physical::ShieldAttack,
) -> u8 {
    if ignore_shield {
        return formulas::physical::SHIELD_NONE;
    }
    let (_, rate) = shield_stats(world, target_oid);
    if rate <= 1e-6 {
        return formulas::physical::SHIELD_NONE;
    }
    let extra_angle = crate::game_loop::helpers::stat_value(
        world,
        target_oid,
        crate::model::stats::Stat::ShieldDefenceAngle,
        0.0,
    );
    let out_of_arc = match (
        world.objects.get_component::<Position>(&attacker_oid),
        world.objects.get_component::<Position>(&target_oid),
    ) {
        (Some(a), Some(t)) => {
            let bearing = ((a.y - t.y) as f64).atan2((a.x - t.x) as f64).to_degrees();
            let facing = crate::game_loop::skills::affect::heading_to_degree(t.heading);
            formulas::physical::outside_shield_arc(facing, bearing, extra_angle)
        }
        _ => false,
    };
    let dex = match crate::game_loop::npc::npc_template(world, target_oid) {
        Some(template) => Some(template.base_dex),
        None => world
            .objects
            .get_component::<crate::model::components::stats::BaseStats>(&target_oid)
            .map(|base| base.dex),
    };
    let dex_bonus = dex.map_or(1.0, |dex| world.data.stat_bonus.bonus(BaseStat::Dex, dex));
    let block_roll = world.roll(10_000) as f64 / 100.0;
    let perfect_roll = world.roll(10_000) as f64 / 100.0;
    let shield = formulas::physical::calc_shield_use(
        rate,
        attack,
        out_of_arc,
        dex_bonus,
        block_roll,
        perfect_roll,
    );
    match shield {
        formulas::physical::SHIELD_SUCCEED => crate::game_loop::helpers::send_sm_bare_to_player(
            world,
            target_oid,
            crate::network::server_packets::sm_ids::YOUR_SHIELD_DEFENSE_HAS_SUCCEEDED,
        ),
        formulas::physical::SHIELD_PERFECT => crate::game_loop::helpers::send_sm_bare_to_player(
            world,
            target_oid,
            crate::network::server_packets::sm_ids::YOUR_EXCELLENT_SHIELD_DEFENSE_WAS_A_SUCCESS,
        ),
        _ => {}
    }
    shield
}

/// The side from which the attacker strikes. `Front` if either has no position.
pub(crate) fn position_of(world: &World, attacker_oid: i32, target_oid: i32) -> movement::Position {
    match (
        world.objects.get_component::<Position>(&attacker_oid),
        world.objects.get_component::<Position>(&target_oid),
    ) {
        (Some(a), Some(t)) => movement::get_position(a.x, a.y, t.x, t.y, t.heading),
        _ => movement::Position::Front,
    }
}

/// Where a normal hit comes from. A gate has no side or back.
fn normal_hit_position_of(world: &World, attacker_oid: i32, target_oid: i32) -> movement::Position {
    let is_gate = world
        .objects
        .has_component::<crate::model::door::Door>(&target_oid);
    match (
        world.objects.get_component::<Position>(&attacker_oid),
        world.objects.get_component::<Position>(&target_oid),
    ) {
        (Some(a), Some(t)) if !is_gate => movement::get_position(a.x, a.y, t.x, t.y, t.heading),
        _ => movement::Position::Front,
    }
}

/// Whether a hit is critical. The rate of a skill is `base rate * 10 * STR bonus`. That of
/// a normal hit comes from [`formulas::physical::auto_attack_crit_rate`].
pub(crate) fn roll_crit(
    world: &mut World,
    attacker_oid: i32,
    target_oid: i32,
    skill_base_crit_rate: Option<f64>,
) -> bool {
    use crate::model::components::stats::CombatStats;
    let rate = match skill_base_crit_rate {
        Some(base) => formulas::physical::skill_crit_rate(
            base,
            crate::game_loop::skills::effects::caster_str_bonus(world, attacker_oid),
        ),
        None => {
            let crit_hit = world
                .objects
                .get_component::<CombatStats>(&attacker_oid)
                .map(|c| c.crit_hit)
                .unwrap_or(0.0);
            let position = normal_hit_position_of(world, attacker_oid, target_oid);
            let z_of = |oid: i32| {
                world
                    .objects
                    .get_component::<Position>(&oid)
                    .map_or(0, |pos| pos.z)
            };
            formulas::physical::auto_attack_crit_rate(
                crit_hit,
                crit_rate_position_mul(world, attacker_oid, position),
                position,
                z_of(attacker_oid) - z_of(target_oid),
            )
        }
    };
    let roll = world.roll(1000);
    formulas::physical::calc_crit(rate, roll)
}

/// The damage of a normal hit (aCis formula). Rolls the attacker's random spread.
pub(crate) fn normal_hit_damage(
    world: &mut World,
    attacker_oid: i32,
    target_oid: i32,
    shield: u8,
    crit: bool,
    ss: bool,
) -> f64 {
    use crate::game_loop::skills::effects;
    use crate::model::stats::Stat;
    if shield == formulas::physical::SHIELD_PERFECT {
        return 1.0;
    }
    let p_atk = world
        .objects
        .get_component::<crate::model::components::stats::CombatStats>(&attacker_oid)
        .map_or(0.0, |c| c.p_atk);
    let mut defence = effects::target_p_def(world, target_oid);
    if shield == formulas::physical::SHIELD_SUCCEED {
        defence += shield_stats(world, target_oid).0;
    }
    let position = normal_hit_position_of(world, attacker_oid, target_oid);
    let other_factors = effects::random_damage_multiplier_of(world, attacker_oid)
        * effects::calc_attack_trait_bonus(world, attacker_oid, target_oid)
        * effects::attribute_mod_no_skill(world, attacker_oid, target_oid)
        * pvp_dmg(
            world,
            attacker_oid,
            target_oid,
            Stat::PvpPhysicalAttackDamage,
        );
    formulas::physical::calc_normal_hit_damage(&formulas::physical::NormalHit {
        p_atk,
        defence,
        soulshot_factor: effects::soulshot_multiplier(world, attacker_oid, ss),
        crit,
        position,
        cd: crit_damage(world, attacker_oid, position),
        other_factors,
    })
}

/// The attacker's PvP damage bonus, or 1 unless both sides are players or summons.
pub(crate) fn pvp_dmg(
    world: &World,
    attacker_oid: i32,
    target_oid: i32,
    stat: crate::model::stats::Stat,
) -> f64 {
    if is_pvp(world, attacker_oid, target_oid) {
        crate::game_loop::helpers::stat_value(world, attacker_oid, stat, 1.0)
    } else {
        1.0
    }
}

/// Whether both are players or summons.
pub(crate) fn is_pvp(world: &World, attacker_oid: i32, target_oid: i32) -> bool {
    crate::game_loop::helpers::is_playable(world, attacker_oid)
        && crate::game_loop::helpers::is_playable(world, target_oid)
}

/// Whether the NPC is a monster or a guard.
pub(crate) fn is_attackable(world: &World, oid: i32) -> bool {
    world
        .objects
        .get_component::<crate::model::npc::Npc>(&oid)
        .and_then(|n| world.data.npc_data.get(n.npc_id))
        .is_some_and(|t| t.is_attackable_class())
}

/// Whether a normal attack of `range` reaches the target, as on the official C4 server. The
/// range counts from body to body, and a difference in height between the two bodies uses
/// up a part of it.
///
/// For example, with a range of 40, a target whose feet are 30 above the attacker's head
/// must stand within √(40² − 30²) = 26 of the attacker.
pub(crate) fn is_in_attack_range(attacker: &Combatant, target: &Combatant, range: f64) -> bool {
    let horizontal_gap =
        distance_2d(attacker, target) - attacker.collision_radius - target.collision_radius;
    let height_gap = height_gap(attacker, target);
    if height_gap == 0.0 {
        return horizontal_gap <= range;
    }
    height_gap.hypot(horizontal_gap.max(0.0)) <= range
}

/// The free height between two bodies, 0 when they are (almost) level.
fn height_gap(a: &Combatant, b: &Combatant) -> f64 {
    const TOLERANCE: f64 = 25.0;
    let bottom_and_top = |c: &Combatant| {
        let half_height = c.collision_height / 2.0;
        (f64::from(c.z) - half_height, f64::from(c.z) + half_height)
    };
    let (a_bottom, a_top) = bottom_and_top(a);
    let (b_bottom, b_top) = bottom_and_top(b);
    let gap = (b_bottom - a_top).max(a_bottom - b_top);
    if gap > TOLERANCE { gap } else { 0.0 }
}

pub(crate) fn distance_2d(a: &Combatant, b: &Combatant) -> f64 {
    (((b.x - a.x) as f64).powi(2) + ((b.y - a.y) as f64).powi(2)).sqrt()
}

/// Puts a player into the combat stance or keeps them in it. The clients are only told when
/// it begins. A pet or servitor puts its owner into the stance.
pub(crate) fn refresh_attack_stance(world: &mut World, object_id: i32) {
    let player_object_id =
        crate::game_loop::servitor::owner_of(world, object_id).unwrap_or(object_id);
    let now = world.tick;
    let Some(st) = world
        .objects
        .get_component_mut::<AttackState>(&player_object_id)
    else {
        return;
    };
    let was_in_stance = st.stance_until_tick > now;
    st.stance_until_tick = now + COMBAT_STANCE_TICKS;
    if !was_in_stance {
        broadcast::broadcast_including_self(
            world,
            player_object_id,
            &server_packets::auto_attack_start(player_object_id),
        );
    }
}

/// Once a second: players leave the combat stance 15 seconds after their last fight.
pub(crate) fn stance_tick(world: &mut World) {
    let now = world.tick;
    let mut expired: Vec<i32> = Vec::new();
    world
        .objects
        .for_each_mut::<(&crate::model::Player, &AttackState)>(|(p, st)| {
            if st.stance_until_tick != 0 && st.stance_until_tick <= now {
                expired.push(p.object_id);
            }
        });
    for object_id in expired {
        if let Some(st) = world.objects.get_component_mut::<AttackState>(&object_id) {
            st.stance_until_tick = 0;
        }
        broadcast::broadcast_including_self(
            world,
            object_id,
            &server_packets::auto_attack_stop(object_id),
        );
    }
}

/// Whether the attacker holds a two-handed weapon. Such a weapon hits at another moment of
/// the swing.
pub(crate) fn wields_two_handed(world: &World, attacker_oid: i32) -> bool {
    world
        .objects
        .get_component::<crate::model::inventory::Inventory>(&attacker_oid)
        .is_some_and(|inv| {
            let rhand = inv.paperdoll_item_id(crate::model::inventory::PaperdollSlot::RHand);
            rhand != 0
                && world
                    .data
                    .item_data
                    .get(rhand)
                    .is_some_and(|t| t.body_part == crate::data::item_data::SLOT_LR_HAND)
        })
}

/// Whether the player fought in the last 15 seconds. They cannot log out then.
pub(crate) fn has_attack_stance(world: &World, object_id: i32) -> bool {
    world
        .objects
        .get_component::<AttackState>(&object_id)
        .is_some_and(|st| st.stance_until_tick > world.tick)
}
