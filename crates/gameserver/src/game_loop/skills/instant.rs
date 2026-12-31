//! The instant effects of skills, one function for each larger
//! [`crate::model::skill::effects::SkillEffect`]. [`super::effects::apply_skill_effects`]
//! calls them.

use super::effects;
use crate::game_loop::net::broadcast;
use crate::game_loop::npc::is_chest;
use crate::game_loop::space::position;
use crate::game_loop::{helpers, npc};
use crate::model::components::skills::Buffs;
use crate::model::components::stats::{CombatStats, Vitals};
use crate::model::formulas;
use crate::model::skill::Skill;
use crate::network::server_packets;
use crate::world::World;

use crate::network::server_packets::{SmParam, sm_ids};

/// What the instant effects of one cast share.
#[derive(Clone, Copy)]
pub(super) struct CastCtx {
    pub caster_oid: i32,
    pub target_oid: i32,
    /// The cast is a magic critical. It is rolled once per cast.
    pub mcrit: bool,
    /// Whether a soulshot is charged.
    pub ss: bool,
    pub sps: bool,
    pub bss: bool,
    /// The damage factor of the spiritshots: 1, 2 or 4.
    pub magic_shots_bonus: f64,
}

/// The damage of a spell against world state: official C4's formula and level
/// resist ([`formulas::magic::calc_magic_dam`]). A shield does not block it.
fn magic_damage(
    world: &mut World,
    ctx: &CastCtx,
    skill: &Skill,
    power: f64,
    spell: effects::ResistedSpell,
) -> f64 {
    use crate::game_loop::combat;
    use crate::model::stats::Stat;
    let CastCtx {
        caster_oid,
        target_oid,
        mcrit,
        magic_shots_bonus,
        ..
    } = *ctx;
    let pvp_damage_stat = if skill.magic_type == 1 {
        Stat::PvpMagicalSkillDamage
    } else {
        Stat::PvpPhysicalSkillDamage
    };
    let m_def = effects::target_m_def(world, target_oid);
    // Nothing else changes the damage of a cubic: no resist and no critical.
    // Its power already contains its magic attack.
    if effects::credited_creature(world, caster_oid) != caster_oid {
        return (91.0 * power / m_def).trunc();
    }
    let m_atk = effects::caster_m_atk(world, caster_oid);
    let resist = effects::roll_magic_resist(world, caster_oid, target_oid, skill, spell);
    formulas::magic::calc_magic_dam(&formulas::magic::MagicDam {
        m_atk,
        m_def,
        power,
        shots_mul: magic_shots_bonus,
        resist,
        mcrit,
        mcrit_dmg: helpers::stat_value(world, caster_oid, Stat::MagicCriticalDamage, 1.0),
        pvp_dmg: combat::pvp_dmg(world, caster_oid, target_oid, pvp_damage_stat),
        attribute: effects::attribute_mod(world, caster_oid, target_oid, skill),
    })
    .trunc()
}

/// Applies the damage of a spell, with the critical roll of the cast.
fn apply_magic_hit(
    world: &mut World,
    ctx: &CastCtx,
    skill: &Skill,
    damage: f64,
    caster_name: &str,
) {
    effects::apply_skill_damage(
        world,
        ctx.caster_oid,
        ctx.target_oid,
        effects::SkillHit {
            damage,
            crit: ctx.mcrit,
            is_magic: true,
            caster_name,
            over_hit: skill.over_hit,
            skill_id: skill.id,
            ..Default::default()
        },
    );
}

pub(super) fn magical_attack(world: &mut World, ctx: &CastCtx, skill: &Skill, power: f64) {
    let caster_name = effects::caster_display_name(world, ctx.caster_oid);
    let damage = magic_damage(world, ctx, skill, power, effects::ResistedSpell::Nuke);
    apply_magic_hit(world, ctx, skill, damage, &caster_name);
}

/// The creature in the middle of the area takes the full damage, one at its edge 30 %.
pub(super) fn magical_attack_by_distance(
    world: &mut World,
    ctx: &CastCtx,
    skill: &Skill,
    power: f64,
) {
    const LOSS_AT_THE_EDGE: f64 = 0.7;

    let caster_name = effects::caster_display_name(world, ctx.caster_oid);
    let center = world
        .objects
        .get_component::<crate::model::components::combat::Casting>(&ctx.caster_oid)
        .map_or(ctx.caster_oid, |cast| cast.0.target_object_id);
    let distance = crate::geo::distance::distance_3d(world, center, ctx.target_oid).unwrap_or(0.0);
    let share_of_radius = (distance / f64::from(skill.affect_range.max(1))).min(1.0);
    let full_damage = magic_damage(world, ctx, skill, power, effects::ResistedSpell::Nuke);
    let damage = (full_damage * (1.0 - share_of_radius * LOSS_AT_THE_EDGE)).trunc();
    apply_magic_hit(world, ctx, skill, damage, &caster_name);
}

/// Drains MP. The target can resist the skill or block part of it with its shield. It
/// cannot lose more MP than it has.
pub(super) fn magical_attack_mp(
    world: &mut World,
    ctx: &CastCtx,
    skill: &Skill,
    power: f64,
    critical: bool,
    _critical_limit: f64,
) {
    let CastCtx {
        caster_oid,
        target_oid,
        mcrit,
        magic_shots_bonus,
        ..
    } = *ctx;
    if crate::game_loop::abnormal::is_mp_blocked(world, target_oid) {
        return;
    }
    let m_atk = effects::caster_m_atk(world, caster_oid);
    let m_def = effects::target_m_def(world, target_oid);
    // A target that is immune to debuffs never loses MP. The magic defence only counts
    // against harmful skills.
    let defence = if skill.is_bad() { m_def } else { 0.0 };
    let trait_bonus =
        effects::calc_general_trait_bonus(world, caster_oid, target_oid, skill.trait_type, false);
    let gaussian = world.roll_gaussian();
    let immune =
        skill.is_debuff && crate::game_loop::abnormal::is_debuff_blocked(world, target_oid);
    if immune || !formulas::magic::calc_magic_affected(m_atk, defence, trait_bonus, gaussian) {
        helpers::send_sm_bare_to_player(world, caster_oid, sm_ids::YOUR_ATTACK_HAS_FAILED);
        let msg = format!(
            "{} resisted {}'s magic.",
            effects::creature_name(world, target_oid),
            effects::caster_display_name(world, caster_oid)
        );
        helpers::send_message_to_player(world, target_oid, &msg);
        return;
    }

    let shield = crate::game_loop::combat::roll_shield(
        world,
        caster_oid,
        target_oid,
        skill.ignore_shield,
        formulas::physical::ShieldAttack::Skill,
    );
    let drain_crit = critical && mcrit;
    let target_max_mp = world
        .objects
        .get_component::<Vitals>(&target_oid)
        .map(|v| v.max_mp as f64)
        .unwrap_or(0.0);
    let damage = if shield == formulas::physical::SHIELD_PERFECT {
        1.0
    } else {
        let m_def = m_def
            + if shield == formulas::physical::SHIELD_SUCCEED {
                crate::game_loop::combat::shield_stats(world, target_oid).0
            } else {
                0.0
            };
        // A player whose drain is resisted gets half of it.
        let failed = world.cfg.character.magic_failures
            && !effects::roll_magic_success(world, caster_oid, target_oid, skill);
        let caster_is_player = world
            .objects
            .has_component::<crate::model::Player>(&caster_oid);
        if failed {
            let caster_name = effects::caster_display_name(world, caster_oid);
            let target_name = effects::creature_name(world, target_oid);
            if caster_is_player {
                helpers::send_message_to_player(
                    world,
                    caster_oid,
                    &format!(
                        "Damage is decreased because {target_name} resisted {caster_name}'s magic."
                    ),
                );
            }
            helpers::send_message_to_player(
                world,
                target_oid,
                &format!("{target_name} weakly resisted {caster_name}'s magic."),
            );
        }
        formulas::magic::calc_mana_dam(
            m_atk,
            m_def,
            target_max_mp,
            power,
            magic_shots_bonus,
            failed && caster_is_player,
            drain_crit,
            trait_bonus,
        )
    };

    // The target cannot lose more MP than it has, and the message shows the real loss.
    let drained = {
        let Some(v) = world.objects.get_component_mut::<Vitals>(&target_oid) else {
            return;
        };
        let drained = v.cur_mp.min(damage.max(0.0));
        if damage > 0.0 {
            v.cur_mp -= drained;
        }
        drained
    };
    if drain_crit {
        helpers::send_sm_bare_to_player(world, caster_oid, sm_ids::MAGIC_CRITICAL_HIT);
    }
    helpers::send_sm_to_player(
        world,
        target_oid,
        sm_ids::S2_S_MP_HAS_BEEN_DRAINED_BY_S1,
        &[
            SmParam::Text(effects::caster_display_name(world, caster_oid)),
            SmParam::Int(drained as i32),
        ],
    );
    helpers::send_sm_to_player(
        world,
        caster_oid,
        sm_ids::YOUR_OPPONENT_S_MP_WAS_REDUCED_BY_S1,
        &[SmParam::Int(drained as i32)],
    );
    effects::broadcast_vitals(world, target_oid);
}

/// A dagger blow, as in aCis. It succeeds by [`blow_chance`] and then deals
/// [`calc_blow_damage`](formulas::physical_skill::calc_blow_damage), doubled by a critical.
/// The target's chance to dodge comes before, in `apply_skill_effects`.
pub(super) fn blow(
    world: &mut World,
    ctx: &CastCtx,
    skill: &Skill,
    power: f64,
    chance_bonus: f64,
    critical_chance: Option<f64>,
    is_backstab: bool,
) {
    use crate::game_loop::combat;
    use crate::model::stats::{BaseStat, Stat};
    let CastCtx {
        caster_oid,
        target_oid,
        ss,
        ..
    } = *ctx;
    let chance = blow_chance(world, caster_oid, target_oid, chance_bonus, is_backstab);
    if f64::from(world.roll(10_000)) / 100.0 >= chance.percent() {
        return;
    }
    let caster_name = effects::caster_display_name(world, caster_oid);
    let shield = combat::roll_shield(
        world,
        caster_oid,
        target_oid,
        skill.ignore_shield,
        formulas::physical::ShieldAttack::Blow,
    );
    let mut damage = if shield == formulas::physical::SHIELD_PERFECT {
        1.0
    } else {
        let p_atk = world
            .objects
            .get_component::<CombatStats>(&caster_oid)
            .map_or(0.0, |c| c.p_atk);
        let mut defence = effects::target_p_def(world, target_oid);
        if shield == formulas::physical::SHIELD_SUCCEED {
            defence += combat::shield_stats(world, target_oid).0;
        }
        let other_mul = effects::random_damage_multiplier_of(world, caster_oid)
            * effects::calc_weapon_trait_bonus(world, caster_oid, target_oid)
            * effects::calc_general_trait_bonus(
                world,
                caster_oid,
                target_oid,
                skill.trait_type,
                true,
            )
            * effects::attribute_mod(world, caster_oid, target_oid, skill)
            * combat::pvp_dmg(world, caster_oid, target_oid, Stat::PvpPhysicalSkillDamage);
        formulas::physical_skill::calc_blow_damage(&formulas::physical_skill::BlowDam {
            p_atk,
            power,
            defence,
            ss,
            position: chance.position,
            cd: combat::crit_damage(world, caster_oid, chance.position),
            other_mul,
            is_backstab,
        })
    };
    if let Some(critical_chance) = critical_chance {
        let dex_bonus = effects::base_stat_bonus(world, caster_oid, BaseStat::Dex);
        let base_rate = critical_chance * dex_bonus;
        if combat::roll_crit(world, caster_oid, target_oid, Some(base_rate)) {
            damage *= 2.0;
        }
    }
    effects::apply_skill_damage(
        world,
        caster_oid,
        target_oid,
        effects::SkillHit {
            damage,
            crit: true,
            caster_name: &caster_name,
            over_hit: skill.over_hit,
            skill_id: skill.id,
            directly_to_hp: skill.damage_directly_to_hp,
            ..Default::default()
        },
    );
}

fn blow_chance(
    world: &World,
    caster_oid: i32,
    target_oid: i32,
    chance_bonus: f64,
    is_backstab: bool,
) -> formulas::physical_skill::BlowChance {
    use crate::game_loop::{combat, space::position::maybe_position};
    use crate::model::stats::{BaseStat, Stat};
    let position = combat::position_of(world, caster_oid, target_oid);
    let height_of = |oid: i32| maybe_position(world, oid).map_or(0, |p| p.z);
    formulas::physical_skill::BlowChance {
        weapon_critical_percent: weapon_critical_percent(world, caster_oid),
        chance_bonus,
        dex_bonus: effects::base_stat_bonus(world, caster_oid, BaseStat::Dex),
        blow_rate_mul: helpers::stat_value(world, caster_oid, Stat::BlowRate, 1.0),
        position_buff_mul: combat::crit_rate_position_mul(world, caster_oid, position),
        position,
        height_above_target: height_of(caster_oid) - height_of(target_oid),
        is_backstab,
    }
}

/// The critical rate of the weapon in hand, without DEX and buffs, or the base
/// rate of an unarmed creature.
fn weapon_critical_percent(world: &World, oid: i32) -> f64 {
    use crate::model::inventory::{Inventory, PaperdollSlot};
    use crate::model::stats::Stat;
    if let Some(template) = npc::npc_template(world, oid) {
        return template.base_crit_rate;
    }
    let of_weapon = world
        .objects
        .get_component::<Inventory>(&oid)
        .and_then(|inventory| inventory.paperdoll_item(PaperdollSlot::RHand))
        .and_then(|weapon| world.data.item_data.item_stats(weapon.item_id))
        .and_then(|stats| {
            let rate = stats.bonuses.iter().find(|b| b.0 == Stat::CriticalRate);
            rate.map(|b| b.1)
        });
    const UNARMED_PERCENT: f64 = 4.0;
    of_weapon.unwrap_or(UNARMED_PERCENT)
}

pub(super) fn lethal(
    world: &mut World,
    ctx: &CastCtx,
    skill: &Skill,
    full_lethal: f64,
    half_lethal: f64,
) {
    let CastCtx {
        caster_oid,
        target_oid,
        ..
    } = *ctx;
    // A target more than 6 levels above the skill is refused silently.
    let target_level = effects::creature_level(world, target_oid);
    if skill.magic_level < target_level - 6 {
        return;
    }
    // Raid bosses, doors and siege headquarters cannot be killed by a lethal strike.
    let is_raid = npc::is_raid_npc(world, target_oid);
    if is_raid
        || world
            .objects
            .has_component::<crate::model::door::Door>(&target_oid)
        || world
            .objects
            .has_component::<crate::model::components::combat::NotLethalable>(&target_oid)
    {
        return;
    }
    if crate::game_loop::abnormal::is_hp_blocked(world, target_oid) {
        return;
    }
    let caster_client = helpers::client_for_player(world, caster_oid);
    let is_player_target = world
        .objects
        .get_component::<crate::model::Player>(&target_oid)
        .is_some();
    // One roll decides between a lethal strike, a half kill and nothing. The element, the
    // trait and the target's level change both chances. As in aCis a stronger target lowers
    // them.
    let level_factor = formulas::land_rate::lethal_level_factor(
        target_level - effects::creature_level(world, caster_oid),
    );
    let mult = (level_factor
        * effects::attribute_mod(world, caster_oid, target_oid, skill)
        * effects::calc_general_trait_bonus(
            world,
            caster_oid,
            target_oid,
            skill.trait_type,
            false,
        ))
    .max(0.0);
    let full_chance = (full_lethal * mult).clamp(0.0, 100.0);
    let half_chance = (half_lethal * mult).clamp(0.0, 100.0);
    let roll = world.roll(1_000_000) as f64 / 10_000.0;
    // Guards and townspeople lose nothing.
    let monster_or_summon = crate::game_loop::combat::is_npc_oid(target_oid)
        && (crate::game_loop::combat::is_attackable(world, target_oid)
            || world
                .objects
                .has_component::<crate::model::components::summons::ServitorOf>(&target_oid));
    if roll < full_chance {
        if is_player_target {
            if let Some(v) = world
                .objects
                .get_component_mut::<crate::model::components::stats::PlayerVitals>(&target_oid)
            {
                v.cur_cp = 1.0;
            }
            if let Some(v) = world.objects.get_component_mut::<Vitals>(&target_oid) {
                v.cur_hp = 1.0;
            }
            helpers::send_sm_bare_to_player(world, target_oid, sm_ids::LETHAL_STRIKE);
        } else if monster_or_summon
            && let Some(v) = world.objects.get_component_mut::<Vitals>(&target_oid)
        {
            v.cur_hp = 1.0;
        }
        effects::broadcast_vitals(world, target_oid);
        if let Some(client_id) = caster_client {
            helpers::send_sm_bare_to_client(
                world,
                client_id,
                sm_ids::YOUR_LETHAL_STRIKE_WAS_SUCCESSFUL,
            );
        }
    } else if roll < (full_chance + half_chance).clamp(0.0, 100.0) {
        if is_player_target {
            if let Some(v) = world
                .objects
                .get_component_mut::<crate::model::components::stats::PlayerVitals>(&target_oid)
            {
                v.cur_cp = 1.0;
            }
            helpers::send_message_to_player(world, target_oid, "Half-Kill!");
            helpers::send_message_to_player(
                world,
                target_oid,
                "Your CP was drained because you were hit with a Half-Kill skill.",
            );
        } else if monster_or_summon
            && let Some(v) = world.objects.get_component_mut::<Vitals>(&target_oid)
        {
            v.cur_hp *= 0.5;
        }
        effects::broadcast_vitals(world, target_oid);
        if let Some(client_id) = caster_client {
            helpers::send_message(world, client_id, "Half-Kill!");
        }
    }
    // The target may counter the skill even when the lethal strike failed. This is a second
    // chance, because the damage of the same skill has already given it one.
    crate::game_loop::skills::effects::damage::calc_counter_attack(
        world, caster_oid, target_oid, skill.id, false,
    );
}

pub(super) fn hp_drain(
    world: &mut World,
    ctx: &CastCtx,
    skill: &Skill,
    power: f64,
    percentage: f64,
) {
    let CastCtx {
        caster_oid,
        target_oid,
        ..
    } = *ctx;
    let caster_name = effects::caster_display_name(world, caster_oid);
    let damage = magic_damage(world, ctx, skill, power, effects::ResistedSpell::Drain);
    // What a cubic drains heals its owner.
    let caster_oid = effects::credited_creature(world, caster_oid);

    // The caster gets back a share of the HP that the target really loses, at most those it
    // had left. When a player or a summon drains, the target's CP take the damage first and
    // heal nothing.
    let cur_hp = world
        .objects
        .get_component::<Vitals>(&target_oid)
        .map(|v| v.cur_hp.floor())
        .unwrap_or(0.0);
    let cp_soak = if helpers::is_playable(world, caster_oid) {
        world
            .objects
            .get_component::<crate::model::components::stats::PlayerVitals>(&target_oid)
            .map(|v| v.cur_cp.floor())
            .unwrap_or(0.0)
    } else {
        0.0
    };
    let drain = (damage - cp_soak).clamp(0.0, cur_hp);
    let heal = (percentage / 100.0) * drain;
    if heal > 0.0 {
        helpers::absorb_into_hp(world, caster_oid, heal);
        if let Some(client_id) = helpers::client_for_player(world, caster_oid) {
            let cur = world
                .objects
                .get_component::<Vitals>(&caster_oid)
                .map(|v| v.cur_hp as i32)
                .unwrap_or(0);
            helpers::send_to_client(
                world,
                client_id,
                server_packets::status_update(
                    caster_oid,
                    &[(server_packets::status_update_type::CUR_HP, cur)],
                ),
            );
            crate::game_loop::party::notify_party_vitals(world, caster_oid);
        }
    }
    apply_magic_hit(world, ctx, skill, damage, &caster_name);
}

pub(super) fn open_door(
    world: &mut World,
    ctx: &CastCtx,
    _skill: &Skill,
    chance: i32,
    is_item: bool,
) {
    let CastCtx {
        caster_oid,
        target_oid,
        ..
    } = *ctx;
    let Some(door_id) = world
        .objects
        .get_component::<crate::model::door::Door>(&target_oid)
        .map(|d| d.door_id)
    else {
        return;
    };
    if crate::game_loop::helpers::instance_of(world, caster_oid)
        != crate::game_loop::helpers::instance_of(world, target_oid)
    {
        return;
    }
    let openable_by_skill = world
        .data
        .door_data
        .get(door_id)
        .is_some_and(|t| t.open_method == crate::data::door_data::DoorOpenMethod::BySkill);
    if !openable_by_skill && !is_item {
        effects::send_sm(world, caster_oid, sm_ids::THIS_DOOR_CANNOT_BE_UNLOCKED);
        return;
    }
    let already_open = world.geo.doors.is_open(door_id);
    if world.roll(100) < chance && !already_open {
        crate::game_loop::npc::doors::open_door(world, target_oid);
    } else {
        effects::send_sm(
            world,
            caster_oid,
            sm_ids::YOU_HAVE_FAILED_TO_UNLOCK_THE_DOOR,
        );
    }
}

pub(super) fn open_chest(world: &mut World, ctx: &CastCtx) {
    let CastCtx {
        caster_oid,
        target_oid,
        ..
    } = *ctx;
    let dead = helpers::is_dead(world, target_oid);
    if !is_chest(world, target_oid)
        || dead
        || crate::game_loop::helpers::instance_of(world, caster_oid)
            != crate::game_loop::helpers::instance_of(world, target_oid)
    {
        return;
    }
    let player_level = effects::creature_level(world, caster_oid);
    let chest_level = effects::creature_level(world, target_oid);
    let band = if player_level <= 77 { 6 } else { 5 };
    if (chest_level - player_level).abs() <= band {
        effects::broadcast_social_action(world, caster_oid, 3);
        if let Some(n) = world
            .objects
            .get_component_mut::<crate::model::npc::Npc>(&target_oid)
        {
            n.special_drop = true;
            n.must_reward_exp_sp = false;
        }
        let max_hp = world
            .objects
            .get_component::<Vitals>(&target_oid)
            .map(|v| v.max_hp as f64)
            .unwrap_or(0.0);
        crate::game_loop::combat::npc_receive_damage(world, target_oid, caster_oid, max_hp, false);
    } else {
        // A chest that cannot be opened attacks the caster.
        effects::broadcast_social_action(world, caster_oid, 13);
        crate::game_loop::npc::minions::add_hate(world, target_oid, caster_oid, 1.0);
    }
}

pub(super) fn unsummon(world: &mut World, ctx: &CastCtx, skill: &Skill, chance: i32) {
    let CastCtx {
        caster_oid,
        target_oid,
        ..
    } = *ctx;
    // The target must be a summon.
    let Some(owner) = crate::game_loop::servitor::owner_of(world, target_oid) else {
        return;
    };
    // A negative chance always succeeds. Otherwise the target may be at most 9 levels above
    // the magic level of the skill.
    if chance >= 0 {
        let target_level = effects::creature_level(world, target_oid);
        if skill.magic_level > 0 && (target_level - 9) > skill.magic_level {
            return;
        }
        let rate = chance as f64
            * effects::attribute_mod(world, caster_oid, target_oid, skill)
            * effects::calc_general_trait_bonus(
                world,
                caster_oid,
                target_oid,
                skill.trait_type,
                false,
            );
        if rate < 100.0 && rate <= world.roll(100) as f64 {
            return;
        }
    }
    // Saves the state of a pet before it goes.
    crate::game_loop::servitor::sync_pet_row(world, owner);
    crate::game_loop::servitor::unsummon_servitor(world, owner);
}

pub(super) fn death_link(world: &mut World, ctx: &CastCtx, skill: &Skill, power: f64) {
    let CastCtx { caster_oid, .. } = *ctx;
    let Some(v) = world.objects.get_component::<Vitals>(&caster_oid).copied() else {
        return;
    };
    if v.dead {
        return;
    }
    let scaled = power * formulas::physical::hp_link_multiplier(v.cur_hp, f64::from(v.max_hp));
    let caster_name = effects::caster_display_name(world, caster_oid);
    let damage = magic_damage(world, ctx, skill, scaled, effects::ResistedSpell::DeathLink);
    apply_magic_hit(world, ctx, skill, damage, &caster_name);
}

/// Heals an NPC and shows its new HP to everyone nearby. It does nothing if the NPC is dead
/// or gone.
pub(crate) fn heal_npc(world: &mut World, target_oid: i32, amount: f64) {
    let hp = {
        let Some(vitals) = world.objects.get_component_mut::<Vitals>(&target_oid) else {
            return;
        };
        if vitals.dead {
            return;
        }
        vitals.cur_hp = (vitals.cur_hp + amount).min(vitals.max_hp as f64);
        (vitals.cur_hp as i32, vitals.max_hp)
    };
    let Some(region) = position::region_cell_of(world, target_oid) else {
        return;
    };
    broadcast::broadcast_near_region(
        world,
        region,
        &server_packets::status_update(
            target_oid,
            &[
                (server_packets::status_update_type::MAX_HP, hp.1),
                (server_packets::status_update_type::CUR_HP, hp.0),
            ],
        ),
    );
}

/// Tells the healed player how many HP were restored and by whom, and shows the new HP to
/// the party.
fn notify_heal(world: &mut World, caster_oid: i32, target_oid: i32, healed: f64) {
    // Some passives, such as Final Frenzy, only work below a certain HP and may end now.
    crate::game_loop::stats::passive_skills::refresh_on_hp_change(world, target_oid);
    let caster_oid = effects::credited_creature(world, caster_oid);
    let caster_name = effects::caster_display_name(world, caster_oid);
    let Some(client_id) = helpers::client_for_player(world, target_oid) else {
        return;
    };
    if target_oid != caster_oid {
        helpers::send_sm_to_client(
            world,
            client_id,
            sm_ids::S2_HP_HAS_BEEN_RESTORED_BY_S1,
            &[
                SmParam::PlayerName(caster_name),
                SmParam::Int(healed as i32),
            ],
        );
    } else {
        helpers::send_sm_to_client(
            world,
            client_id,
            sm_ids::S1_HP_HAS_BEEN_RESTORED,
            &[SmParam::Int(healed as i32)],
        );
    }
    let cur_hp = world
        .objects
        .get_component::<Vitals>(&target_oid)
        .map(|v| v.cur_hp as i32)
        .unwrap_or(0);
    helpers::send_to_client(
        world,
        client_id,
        server_packets::status_update(
            target_oid,
            &[(server_packets::status_update_type::CUR_HP, cur_hp)],
        ),
    );
    crate::game_loop::party::notify_party_vitals(world, target_oid);
}

/// A heal does nothing on the dead, nor on a target whose HP is blocked
/// (Celestial Shield).
fn can_be_healed(world: &World, target_oid: i32) -> bool {
    !helpers::is_dead(world, target_oid)
        && !crate::game_loop::abnormal::is_hp_blocked(world, target_oid)
}

pub(super) fn heal(world: &mut World, ctx: &CastCtx, skill: &Skill, power: f64) {
    let CastCtx {
        caster_oid,
        target_oid,
        sps,
        bss,
        ..
    } = *ctx;
    if !can_be_healed(world, target_oid) {
        return;
    }
    let m_atk = effects::caster_m_atk(world, caster_oid);
    // Any spiritshot of a monster counts as a blessed one.
    let is_plain_npc = crate::game_loop::combat::is_npc_oid(caster_oid)
        && crate::game_loop::servitor::owner_of(world, caster_oid).is_none();
    let mut amount = formulas::heal::calc_heal(
        power,
        m_atk,
        sps,
        bss || (sps && is_plain_npc),
        skill.magic_level,
        skill.magic_type == 2,
    );
    // The target's bonus to received healing.
    if skill.magic_type != 2 {
        amount = helpers::stat_value(
            world,
            target_oid,
            crate::model::stats::Stat::HealEffect,
            amount,
        );
    }
    if crate::game_loop::combat::is_npc_oid(target_oid) {
        heal_npc(world, target_oid, amount);
        return;
    }
    let max_hp = world
        .objects
        .get_component::<Vitals>(&target_oid)
        .map(|v| v.max_hp as f64)
        .unwrap_or(0.0);
    let healed = {
        let Some(vitals) = world.objects.get_component_mut::<Vitals>(&target_oid) else {
            return;
        };
        let amount = amount.min((max_hp - vitals.cur_hp).max(0.0));
        vitals.cur_hp += amount;
        amount
    };
    notify_heal(world, caster_oid, target_oid, healed);
}

pub(super) fn heal_percent(world: &mut World, ctx: &CastCtx, skill: &Skill, power: f64) {
    let CastCtx {
        caster_oid,
        target_oid,
        ..
    } = *ctx;
    let Some(max_hp) = world
        .objects
        .get_component::<Vitals>(&target_oid)
        .map(|v| v.max_hp as f64)
    else {
        return;
    };
    // A percentage of the maximum HP. The target's healing bonus does not count.
    let amount = if power == 100.0 {
        max_hp
    } else {
        max_hp * power / 100.0
    };
    if amount < 0.0 {
        // A negative power does damage instead.
        let caster_name = effects::caster_display_name(world, caster_oid);
        effects::apply_skill_damage(
            world,
            caster_oid,
            target_oid,
            effects::SkillHit {
                damage: -amount,
                is_magic: skill.magic_type == 1,
                caster_name: &caster_name,
                skill_id: skill.id,
                ..Default::default()
            },
        );
        return;
    }
    if !can_be_healed(world, target_oid) {
        return;
    }
    if crate::game_loop::combat::is_npc_oid(target_oid) {
        heal_npc(world, target_oid, amount);
        return;
    }
    let healed = {
        let Some(vitals) = world.objects.get_component_mut::<Vitals>(&target_oid) else {
            return;
        };
        let amount = amount.min((vitals.max_hp as f64 - vitals.cur_hp).max(0.0));
        vitals.cur_hp += amount;
        amount
    };
    notify_heal(world, caster_oid, target_oid, healed);
}

/// The hit of a charge skill. The charges held before the cast takes its cost
/// raise the damage; [`effects::spend_skill_charges`] takes the cost after the
/// last target, so an area skill hits all of them with the same boost.
#[allow(clippy::too_many_arguments)]
pub(super) fn energy_attack(
    world: &mut World,
    ctx: &CastCtx,
    skill: &Skill,
    power: f64,
    critical_chance: f64,
    _p_def_mod: f64,
    ignore_shield_defence: bool,
) {
    let CastCtx {
        caster_oid,
        target_oid,
        ss,
        ..
    } = *ctx;
    let charges_multiplier = helpers::player(world, caster_oid).map_or(1.0, |p| {
        formulas::physical_skill::charges_multiplier(p.charges)
    });
    let caster_name = effects::caster_display_name(world, caster_oid);
    let shield = crate::game_loop::combat::roll_shield(
        world,
        caster_oid,
        target_oid,
        ignore_shield_defence,
        formulas::physical::ShieldAttack::Skill,
    );
    let crit = effects::caster_str_bonus(world, caster_oid) * critical_chance
        > f64::from(world.roll(1_000_000)) / 10_000.0;
    let hit = effects::PhysSkillHit {
        skill,
        power,
        shield,
        crit,
        soulshot_mul: effects::soulshot_multiplier(world, caster_oid, ss),
        has_random_spread: false,
    };
    let damage =
        effects::phys_skill_damage(world, caster_oid, target_oid, &hit) * charges_multiplier;
    effects::apply_skill_damage(
        world,
        caster_oid,
        target_oid,
        effects::SkillHit {
            damage,
            crit,
            caster_name: &caster_name,
            over_hit: skill.over_hit,
            skill_id: skill.id,
            ..Default::default()
        },
    );
}

pub(super) fn hp(world: &mut World, ctx: &CastCtx, amount: f64, percent: bool) {
    let CastCtx { target_oid, .. } = *ctx;
    let Some(v) = world.objects.get_component::<Vitals>(&target_oid).copied() else {
        return;
    };
    let is_raid = npc::is_raid_npc(world, target_oid);
    if v.dead
        || is_raid
        || world
            .objects
            .has_component::<crate::model::door::Door>(&target_oid)
        || crate::game_loop::abnormal::is_hp_blocked(world, target_oid)
    {
        return;
    }
    let basic = if percent {
        v.max_hp as f64 * amount / 100.0
    } else {
        amount
    };
    let gain = basic.min((v.max_hp as f64 - v.cur_hp).max(0.0));
    if gain > 0.0 {
        helpers::absorb_into_hp(world, target_oid, gain);
        effects::broadcast_vitals(world, target_oid);
    }
}

/// The skill id and level of every buff on the target.
fn buffs_on(world: &World, target_oid: i32) -> Vec<(i32, i32)> {
    crate::game_loop::skills::effects::buffs_snapshot(world, target_oid, |b| {
        Some((b.skill_id, b.skill_level))
    })
}

pub(super) fn dispel_by_slot(
    world: &mut World,
    ctx: &CastCtx,
    _skill: &Skill,
    dispel: &[(String, i32)],
) {
    let CastCtx { target_oid, .. } = *ctx;
    // Removes every buff of the listed abnormal types, up to the listed abnormal level. A
    // negative level means any level.
    let candidates = buffs_on(world, target_oid);
    let to_dispel: Vec<i32> = candidates
        .into_iter()
        .filter(|&(sid, slvl)| {
            world.data.skill_data.get(sid, slvl).is_some_and(|bs| {
                dispel.iter().any(|(ty, lvl)| {
                    bs.abnormal_type == *ty && (*lvl < 0 || *lvl >= bs.abnormal_level)
                })
            })
        })
        .map(|(sid, _)| sid)
        .collect();
    effects::forget_hidden_buffs(world, target_oid, |buff| {
        dispel
            .iter()
            .any(|(ty, lvl)| buff.abnormal_type == *ty && (*lvl < 0 || *lvl >= buff.abnormal_level))
    });
    for skill_id in to_dispel {
        effects::handle_buff_expire(world, target_oid, skill_id);
    }
}

/// Warrior Bane, Mage Bane and the NPC dispels and cures: each held effect of
/// a listed abnormal type is rolled on its own against the flat rate of the
/// skill, as in aCis.
pub(super) fn dispel_by_slot_probability(
    world: &mut World,
    ctx: &CastCtx,
    dispel: &[String],
    rate_percent: i32,
) {
    let CastCtx { target_oid, .. } = *ctx;
    let mut to_dispel: Vec<i32> = Vec::new();
    for (skill_id, level) in buffs_on(world, target_oid) {
        let is_listed = world
            .data
            .skill_data
            .get(skill_id, level)
            .is_some_and(|held| dispel.contains(&held.abnormal_type));
        if is_listed && world.roll(100) < rate_percent {
            to_dispel.push(skill_id);
        }
    }
    for skill_id in to_dispel {
        effects::handle_buff_expire(world, target_oid, skill_id);
    }
}

pub(super) fn target_cancel(world: &mut World, ctx: &CastCtx, skill: &Skill, chance: i32) {
    let CastCtx {
        caster_oid,
        target_oid,
        ..
    } = *ctx;
    // An invincible target keeps its own target.
    const INVINCIBLE: [&str; 3] = [
        "ABNORMAL_INVINCIBILITY",
        "INVINCIBILITY_SPECIAL",
        "INVINCIBILITY",
    ];
    if world
        .objects
        .get_component::<Buffs>(&target_oid)
        .is_some_and(|b| {
            b.0.iter()
                .any(|x| INVINCIBLE.contains(&x.abnormal_type.as_str()))
        })
    {
        return;
    }
    // The chance also depends on the target's level.
    if !effects::confuse_chance_passes(world, caster_oid, target_oid, skill, chance) {
        return;
    }
    // This also removes the selection from the player's screen.
    if let Some(client_id) = helpers::client_for_player(world, target_oid) {
        crate::game_loop::combat::target::set_target(world, client_id, target_oid, None);
    } else {
        crate::game_loop::combat::target::set_ref(world, target_oid, None);
    }
    world
        .objects
        .remove_component::<crate::model::components::combat::Intent>(&target_oid);
    if world
        .objects
        .has_component::<crate::model::components::combat::Casting>(&target_oid)
    {
        crate::game_loop::skills::cast::stop_casting(world, target_oid);
    }
}
