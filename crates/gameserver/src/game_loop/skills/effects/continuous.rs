use super::apply_block_actions_interrupt;
use super::apply_buff_to_npc;
use super::apply_mute_interrupt;
use super::apply_root_interrupt;
use super::attribute_mod;
use super::calc_general_trait_bonus;
use super::calc_skill_mastery;
use super::creature_level;
use super::creature_name;
use super::fear_can_start;
use super::hidden_buffs;
use super::merge_attack_traits;
use super::merge_defence_traits;
use super::merge_skill_rates;
use super::recompute_max_vitals;
use super::schedule_dam_over_time;
use super::ticks::end_buff;
use crate::game_loop::net::broadcast;
use crate::game_loop::space::position::maybe_position;
use crate::game_loop::time::TICKS_PER_SECOND;
use crate::game_loop::{helpers, skills};

use crate::model::Player;
use crate::model::ShotType;
use crate::model::components::skills::Buffs;
use crate::model::components::stats::StatModifiers;
use crate::model::formulas;
use crate::model::skill::Skill;
use crate::model::skill::abnormal::abnormal_type_client_id;
use crate::model::skill::active_buff::ActiveBuff;
use crate::model::skill::effects::SkillEffect;
use crate::model::skill::target::OperateType;
use crate::network::server_packets;
use crate::scheduler::ScheduledTask;
use crate::world::World;

/// The expiry tick of a buff that lasts until something removes it.
const NEVER_EXPIRES: u64 = u64::MAX;

/// Gives an NPC the larger size of its template, or its normal size again. Without a larger
/// size in the template nothing changes.
pub(crate) fn set_collision_grown(world: &mut World, npc_oid: i32, grown: bool) {
    let Some(size) = world
        .objects
        .get_component::<crate::model::npc::Npc>(&npc_oid)
        .and_then(|n| world.data.npc_data.get(n.npc_id))
        .map(|t| {
            if grown {
                (t.collision_radius_grown, t.collision_height_grown)
            } else {
                (t.collision_radius, t.collision_height)
            }
        })
        .filter(|(r, h)| *r > 0.0 && *h > 0.0)
    else {
        return;
    };
    if let Some(c) = world
        .objects
        .get_component_mut::<crate::model::components::space::Collision>(&npc_oid)
    {
        c.radius = size.0;
        c.height = size.1;
    }
}

/// Gives the target the buff of the skill, with all its lasting effects. Returns whether the
/// buff has been applied.
///
/// `abnormal_time_override` is the stored time of a buff that is restored at login.
pub(crate) fn apply_continuous_effects(
    world: &mut World,
    caster_oid: i32,
    target_oid: i32,
    skill: &Skill,
    abnormal_time_override: Option<i32>,
) -> bool {
    if !has_lasting_effects(skill) {
        return false;
    }
    // Every lasting effect can fail, also on the caster. A buff that is restored at login
    // has already succeeded, so it is put back without a roll, as on C4.
    let is_restored = abnormal_time_override.is_some();
    if is_restored {
        if helpers::is_dead(world, target_oid) {
            return false;
        }
    } else if skill.operate_type != OperateType::Toggle
        && !effect_success(world, caster_oid, target_oid, skill)
    {
        return false;
    }
    // A buff that is weaker than the one it would replace is refused before it has any side
    // effect.
    let refused = world
        .objects
        .get_component::<Buffs>(&target_oid)
        .is_some_and(|b| b.refuses(skill) || debuff_holds_out(world, b, skill));
    if refused {
        return false;
    }

    end_displaced_buffs(world, target_oid, skill);
    let buff = build_buff(world, caster_oid, target_oid, skill, abnormal_time_override);
    apply_traits_and_size(world, target_oid, skill);
    if crate::game_loop::combat::is_npc_oid(target_oid) {
        give_buff_to_npc(world, caster_oid, target_oid, skill, buff)
    } else {
        give_buff_to_player(world, caster_oid, target_oid, skill, buff)
    }
}

fn has_lasting_effects(skill: &Skill) -> bool {
    skill.effect_flags() != 0
        || skill.effects.iter().any(needs_its_buff)
        || !skill.stat_modifier_effects().is_empty()
}

/// Whether the effect changes no stat and has no flag, but still works only while its buff is
/// there.
fn needs_its_buff(effect: &SkillEffect) -> bool {
    matches!(
        effect,
        // These work through a repeating tick, which stops when the buff is gone.
        SkillEffect::DamOverTime { .. }
            | SkillEffect::HealOverTime { .. }
            | SkillEffect::ManaDamOverTime { .. }
            | SkillEffect::ManaHealOverTime { .. }
            | SkillEffect::MpConsumePerLevel { .. }
            | SkillEffect::Relax { .. }
            | SkillEffect::ChameleonRest { .. }
            | SkillEffect::Fear { .. }
            | SkillEffect::FakeDeath { .. }
            // Other code asks for these, or for their values.
            | SkillEffect::ProtectionBlessing
            | SkillEffect::ChangeFishingMastery
            | SkillEffect::Debuff
            | SkillEffect::DefenceTrait { .. }
            | SkillEffect::MagicMpCost { .. }
            | SkillEffect::Reuse { .. }
            | SkillEffect::DamageShield { .. }
            | SkillEffect::AttackTrait { .. }
            | SkillEffect::Lucky
            | SkillEffect::Grow
            // When these expire, [`handle_buff_expire`] undoes what they did. Without a buff
            // the locked target of `TargetMe`, for example, would stay locked for ever.
            | SkillEffect::TargetMe
            | SkillEffect::SkillEvasion { .. }
            // `night_stats` fills in the bonus after the buff has been added.
            | SkillEffect::NightStatModify { .. }
            // The trigger is found by looking through the buffs.
            | SkillEffect::TriggerSkillByDamage { .. }
    )
}

/// Buffs that are pushed out by the new one are removed completely first, so that their side
/// effects are undone too.
fn end_displaced_buffs(world: &mut World, target_oid: i32, skill: &Skill) {
    let max_held = crate::model::player_buffs::max_held_buffs(
        &world.data,
        world.objects.get_component::<StatModifiers>(&target_oid),
    );
    let displaced = world
        .objects
        .get_component::<Buffs>(&target_oid)
        .map(|b| b.displaced_by(skill.id, &skill.abnormal_type, skill.buff_slot(), max_held))
        .unwrap_or_default();
    let hidden = hidden_buffs::hidden_by(world, target_oid, skill);
    for skill_id in displaced {
        end_buff(world, target_oid, skill_id);
    }
    hidden_buffs::hide(world, target_oid, &skill.abnormal_type, hidden);
}

fn build_buff(
    world: &mut World,
    caster_oid: i32,
    target_oid: i32,
    skill: &Skill,
    abnormal_time_override: Option<i32>,
) -> ActiveBuff {
    // Skill Mastery (331) may double the duration of any buff that is not static. This roll
    // is separate from the one that clears the cooldown.
    let mastered = skill.magic_type != 2 && calc_skill_mastery(world, caster_oid, skill);
    let base_abnormal_time = if mastered {
        skill.abnormal_time * 2
    } else {
        skill.abnormal_time
    };
    // The stored time of a restored buff comes before the normal duration, if it is
    // positive.
    let abnormal_time = abnormal_time_override
        .filter(|&t| t > 0)
        .unwrap_or(base_abnormal_time);
    let expires_at_tick = if abnormal_time <= 0 {
        NEVER_EXPIRES
    } else {
        world.tick + abnormal_time as u64 * TICKS_PER_SECOND
    };
    let instance_id = world.next_buff_instance_id;
    world.next_buff_instance_id += 1;
    ActiveBuff {
        skill_id: skill.id,
        skill_level: skill.level,
        abnormal_type_client_id: abnormal_type_client_id(&skill.abnormal_type),
        abnormal_type: skill.abnormal_type.clone(),
        abnormal_level: skill.abnormal_level,
        slot: skill.buff_slot(),
        expires_at_tick,
        // The effects that a skill puts on its own caster show an icon only to the caster.
        displayed: !skill.self_continuous
            || caster_oid == target_oid
            || skill.self_effects.is_empty(),
        passive: false,
        effect_flags: landing_effect_flags(world, target_oid, skill),
        abnormal_visuals: skill.abnormal_visuals.clone(),
        effects: skill.stat_modifier_effects(),
        instance_id,
        landed_at_tick: world.tick,
    }
}

/// Gives the bearer of the buff its resistances, attack bonuses, rates and larger size.
fn apply_traits_and_size(world: &mut World, target_oid: i32, skill: &Skill) {
    for effect in &skill.effects {
        match effect {
            SkillEffect::DefenceTrait { traits } => merge_defence_traits(world, target_oid, traits),
            SkillEffect::AttackTrait { traits } => merge_attack_traits(world, target_oid, traits),
            SkillEffect::Grow => set_collision_grown(world, target_oid, true),
            _ => {}
        }
    }
    merge_skill_rates(world, target_oid, skill);
}

/// An NPC has no buff icons; its stats are worked out again.
fn give_buff_to_npc(
    world: &mut World,
    caster_oid: i32,
    npc_oid: i32,
    skill: &Skill,
    buff: ActiveBuff,
) -> bool {
    let (instance_id, expires_at_tick) = (buff.instance_id, buff.expires_at_tick);
    if !apply_buff_to_npc(world, npc_oid, buff) {
        return false;
    }
    schedule_dam_over_time(world, caster_oid, npc_oid, skill, instance_id);
    interrupt_disabled_target(world, npc_oid, skill);
    schedule_buff_expiry(world, npc_oid, skill.id, expires_at_tick);
    true
}

fn give_buff_to_player(
    world: &mut World,
    caster_oid: i32,
    player_oid: i32,
    skill: &Skill,
    buff: ActiveBuff,
) -> bool {
    let (instance_id, expires_at_tick) = (buff.instance_id, buff.expires_at_tick);
    // A target without these components cannot have a buff.
    let landed =
        crate::game_loop::stats::context::with_stat_ctx(world, player_oid, |ctx| ctx.apply(buff))
            .unwrap_or(false);
    // A refused buff changes nothing. Its end must not be scheduled either, because
    // that would remove the stronger buff with the same skill id too early.
    if !landed {
        return false;
    }
    schedule_dam_over_time(world, caster_oid, player_oid, skill, instance_id);
    schedule_buff_expiry(world, player_oid, skill.id, expires_at_tick);
    show_buff_icons(world, player_oid, skill.id);
    // The maximum HP, MP and CP are not part of `recalculate_stats`.
    recompute_max_vitals(world, player_oid);
    interrupt_disabled_target(world, player_oid, skill);
    // Shows the new stats and speed to the player and to everyone nearby.
    crate::game_loop::character::player_info::broadcast_user_info(world, player_oid);
    if !skill.abnormal_visuals.is_empty() {
        refresh_abnormal_visuals(world, player_oid);
    }
    true
}

/// Stops what the target is doing if the new buff forbids it.
fn interrupt_disabled_target(world: &mut World, target_oid: i32, skill: &Skill) {
    if skill.effect_flags() & crate::model::skill::effect_flag::BLOCK_ACTIONS != 0 {
        apply_block_actions_interrupt(world, target_oid);
    }
    apply_root_interrupt(world, target_oid, skill);
    apply_mute_interrupt(world, target_oid, skill);
}

fn schedule_buff_expiry(world: &mut World, target_oid: i32, skill_id: i32, expires_at_tick: u64) {
    if expires_at_tick == NEVER_EXPIRES {
        return;
    }
    world.scheduler.schedule(
        expires_at_tick,
        ScheduledTask::BuffExpire {
            player_object_id: target_oid,
            skill_id,
        },
    );
}

/// Shows the player all their buff icons, and the separate icon of a healing potion if the
/// new buff is one.
fn show_buff_icons(world: &World, player_oid: i32, new_skill_id: i32) {
    use crate::network::enter_world::{abnormal_status_update, is_short_buff};

    let Some(buffs) = world.objects.get_component::<Buffs>(&player_oid) else {
        return;
    };
    let now = world.tick;
    helpers::send_to_player(world, player_oid, abnormal_status_update(buffs, now));
    crate::game_loop::party::show_buffs_to_party(world, player_oid);
    let Some(potion) = buffs
        .0
        .iter()
        .find(|b| b.skill_id == new_skill_id && is_short_buff(b))
    else {
        return;
    };
    let remaining_secs = if potion.expires_at_tick == NEVER_EXPIRES {
        -1
    } else {
        (potion.expires_at_tick.saturating_sub(now) / TICKS_PER_SECOND) as i32
    };
    helpers::send_to_player(
        world,
        player_oid,
        server_packets::short_buff_status_update(
            potion.skill_id,
            potion.skill_level,
            remaining_secs,
        ),
    );
}

/// Gives a character the buffs from the last logout again, with the time that was left
/// then. The time offline does not count.
///
/// Debuffs come back without a chance to resist them. A buff whose skill no longer exists
/// is dropped.
pub(crate) fn restore_persisted_buffs(
    world: &mut World,
    object_id: i32,
    rows: &[crate::db::SkillBuffRow],
) {
    for row in rows {
        let Some(skill) = skills::skill_by_id(world, row.skill_id, row.skill_level) else {
            continue;
        };
        apply_continuous_effects(
            world,
            object_id,
            object_id,
            &skill,
            Some(row.remaining_time_secs),
        );
    }
}

/// Shows the player their own visual effects. The others see them in `CharInfo`, which
/// [`broadcast_user_info`](crate::game_loop::character::player_info::broadcast_user_info)
/// sends.
pub(crate) fn refresh_abnormal_visuals(world: &World, object_id: i32) {
    if helpers::client_for_player(world, object_id).is_none() {
        return;
    }
    crate::game_loop::character::player_info::send_user_info(world, object_id);
}

/// Shows the pose of a character, such as fake death, to everyone nearby and to the player.
pub(crate) fn broadcast_change_wait_type(world: &mut World, object_id: i32, move_type: i32) {
    let Some(pos) = maybe_position(world, object_id) else {
        return;
    };
    let pkt = server_packets::change_wait_type(object_id, move_type, pos.x, pos.y, pos.z);
    broadcast::broadcast_including_self(world, object_id, &pkt);
}

const UNNOTICED_AFTER_FAKE_DEATH_TICKS: u64 = 3 * TICKS_PER_SECOND;

pub(crate) fn has_just_stood_up(world: &World, object_id: i32) -> bool {
    world
        .objects
        .get_component::<Player>(&object_id)
        .is_some_and(|player| player.stood_up_from_fake_death_until_tick > world.tick)
}

/// Attacking or casting makes monsters notice the player again.
pub(crate) fn end_fake_death_protection(world: &mut World, object_id: i32) {
    if let Some(player) = world.objects.get_component_mut::<Player>(&object_id) {
        player.stood_up_from_fake_death_until_tick = 0;
    }
}

/// The percentage of fake deaths that fool the monsters (`p_avoid_agro` of the
/// C4 skill data).
const FAKE_DEATH_SUCCESS_PERCENT: i32 = 70;

/// The flags that an effect gives its bearer. A raid boss is not feared. A fake death fools
/// every monster or none, with one roll per use as on the official C4 server.
fn landing_effect_flags(world: &World, target_oid: i32, skill: &Skill) -> u32 {
    use crate::model::skill::effect_flag;
    let mut flags = skill.effect_flags();
    if !fear_can_start(world, target_oid) {
        flags &= !effect_flag::FEAR;
    }
    if flags & effect_flag::FAKE_DEATH != 0 && world.roll(100) >= FAKE_DEATH_SUCCESS_PERCENT {
        flags &= !(effect_flag::FOOLS_MONSTERS | effect_flag::SILENT_MOVE);
    }
    flags
}

/// The player stands up from a fake death. The client also needs `Revive` for this.
///
/// Monsters then ignore the player for three seconds, unless the player attacks or casts.
/// Another fake death is not possible in that time, as in aCis.
pub(crate) fn stop_fake_death(world: &mut World, object_id: i32) {
    if let Some(player) = world.objects.get_component_mut::<Player>(&object_id) {
        player.stood_up_from_fake_death_until_tick = world.tick + UNNOTICED_AFTER_FAKE_DEATH_TICKS;
    }
    broadcast_change_wait_type(world, object_id, server_packets::wait_type::STOP_FAKEDEATH);
    let pkt = server_packets::revive(object_id);
    broadcast::broadcast_including_self(world, object_id, &pkt);
}

/// Whether a lasting effect succeeds on the target. The caster and the target get the
/// messages.
///
/// - Someone immune to debuffs resists every debuff, and someone immune to buffs gets no
///   buffs from others.
/// - A skill without an activation rate, or without a basic property to resist it, always
///   succeeds.
/// - Otherwise the chance is `(magic level - target level + 3) * level bonus rate +
///   activation rate + 30 - the target's basic property`. It is multiplied for the element,
///   the trait, the magic attack and the debuff resistance, and limited to the range of the
///   config.
pub(crate) fn effect_success(
    world: &mut World,
    caster_oid: i32,
    target_oid: i32,
    skill: &Skill,
) -> bool {
    let resisted = |world: &mut World| {
        let target_name = creature_name(world, target_oid);
        helpers::send_to_player(
            world,
            caster_oid,
            server_packets::system_message_with(
                server_packets::sm_ids::S1_HAS_RESISTED_YOUR_S2,
                &[
                    server_packets::SmParam::Text(target_name),
                    server_packets::SmParam::SkillName {
                        id: skill.id,
                        level: skill.level,
                    },
                ],
            ),
        );
    };
    if helpers::is_dead(world, target_oid) {
        return false;
    }
    if skill.is_debuff && crate::game_loop::abnormal::is_debuff_blocked(world, target_oid) {
        resisted(world);
        return false;
    }
    if !skill.is_debuff
        && caster_oid != target_oid
        && crate::game_loop::abnormal::is_buff_blocked(world, target_oid)
    {
        return false;
    }
    let Some(stat) = skill.basic_property.base_stat() else {
        return true;
    };
    if skill.activate_rate == -1 {
        return true;
    }
    let vuln = if skill.is_debuff {
        helpers::stat_value(
            world,
            target_oid,
            crate::model::stats::Stat::ResistAbnormalDebuff,
            0.0,
        )
    } else {
        0.0
    };
    let m_atk_mod = if skill.magic_type == 1 {
        let is_charged = |shot| skills::shots::is_shot_charged(world, caster_oid, shot);
        let spiritshot_factor = if is_charged(ShotType::BlessedSpiritshots) {
            4.0
        } else if is_charged(ShotType::Spiritshots) {
            2.0
        } else {
            1.0
        };
        formulas::land_rate::effect_m_atk_mod(
            super::caster_m_atk(world, caster_oid),
            spiritshot_factor,
            super::target_m_def(world, target_oid),
        )
    } else {
        1.0
    };
    let rate = formulas::land_rate::calc_effect_land_rate(&formulas::land_rate::EffectSuccess {
        magic_level: skill.magic_level,
        activate_rate: skill.activate_rate,
        lvl_bonus_rate: skill.lvl_bonus_rate,
        has_basic_property: true,
        target_level: creature_level(world, target_oid),
        target_base_stat: super::base_stat(world, target_oid, stat),
        element_mod: attribute_mod(world, caster_oid, target_oid, skill),
        trait_mod: calc_general_trait_bonus(world, caster_oid, target_oid, skill.trait_type, false),
        vuln,
        m_atk_mod,
        bounds: formulas::land_rate::LandRateBounds::of(&world.cfg.character),
    });
    if rate <= world.roll(100) as f64 {
        resisted(world);
        return false;
    }
    true
}

/// With `DebuffOverridesBuff` a buff cannot replace a debuff of the same abnormal type and
/// level.
fn debuff_holds_out(world: &World, buffs: &Buffs, skill: &Skill) -> bool {
    world.cfg.character.debuff_overrides_buff
        && !skill.is_debuff
        && buffs.rival_of(skill).is_some_and(|held| {
            held.abnormal_level == skill.abnormal_level
                && world
                    .data
                    .skill_data
                    .get(held.skill_id, held.skill_level)
                    .is_some_and(|s| s.is_debuff)
        })
}
