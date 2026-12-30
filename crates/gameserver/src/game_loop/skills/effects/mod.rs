//! Applies the effects of a skill to one target. Instant effects are handled here and in
//! [`instant`], lasting ones in `continuous`.

use crate::game_loop::helpers::client_for_player;
use crate::game_loop::skills::skill_by_id;
use crate::game_loop::space::position::maybe_position;
use crate::model::components::combat::FearSource;
use crate::model::components::skills::Buffs;
use crate::model::components::stats::{BaseStats, CombatStats, StatModifiers};
use crate::model::formulas;
use crate::model::skill::Skill;
use crate::model::skill::active_buff::ActiveBuff;
use crate::model::skill::effects::SkillEffect;
use crate::network::server_packets;
use crate::scheduler::ScheduledTask;
use crate::world::World;

use super::instant;
use crate::game_loop::helpers::send_sm_to_player;
mod aggro;
mod continuous;
pub(crate) mod control;
mod creature;
pub(crate) mod ct0;
pub(crate) mod damage;
mod dispel;
pub(crate) mod fly;
mod gathering;
mod hidden_buffs;
pub(crate) mod summoning;
pub(crate) mod support;
mod ticks;
mod traits;
mod triggers;
mod vitals;

use crate::game_loop::npc::ai::force_attack_target;
pub(crate) use aggro::{add_hate, delete_hate, delete_hate_of_me, randomize_hate, target_me};
pub(crate) use continuous::{
    apply_continuous_effects, broadcast_change_wait_type, effect_success,
    end_fake_death_protection, has_just_stood_up, refresh_abnormal_visuals,
    restore_persisted_buffs, set_collision_grown, stop_fake_death,
};
pub(crate) use control::{
    FEAR_DISTANCE, apply_block_actions_interrupt, apply_mute_interrupt, apply_root_interrupt,
    bluff, break_fake_death_on_hit, confuse_chance_passes, confusion_victim, end_walk, fake_death,
    fear_can_start, retarget_onto, run_from, skill_turning, stop_effects_on_damage, try_break_stun,
};
#[cfg(test)]
pub(crate) use creature::creature_level_for_test;
pub(crate) use creature::{creature_level, creature_name, credited_creature};
pub(crate) use damage::{
    PhysSkillHit, SkillHit, apply_buff_to_npc, apply_skill_damage, attribute_mod,
    attribute_mod_no_skill, broadcast_vitals, caster_m_atk, dot_interval_ticks, dot_tick_damage,
    phys_skill_damage, physical_attack, recompute_max_vitals, recompute_npc_buffed_stats,
    refresh_summon_info, schedule_dam_over_time, soulshot_multiplier, target_m_def, target_p_def,
};
pub(crate) use dispel::{dispel_all, dispel_by_category, remove_all_effects};
pub(crate) use gathering::{
    apply_consume_body, apply_harvesting, apply_sow, apply_spoil, apply_sweeper,
};
#[cfg(test)]
pub(crate) use gathering::{calc_harvest_success, calc_sow_success};
pub(crate) use hidden_buffs::forget_hidden_buffs;
pub(crate) use summoning::{betray, summon_npc};
pub(crate) use summoning::{call_party, call_pc, call_pc_player, teleport_to_target};
pub(crate) use support::send_sm;
pub(crate) use support::{
    ResistedSpell, broadcast_social_action, change_appearance, focus_momentum, give_item,
    give_item_random, give_sp, grant_and_notify, open_recipe_book, random_damage_multiplier_of,
    roll_magic_resist, roll_magic_success,
};
pub(crate) use ticks::{
    expire_active_buffs, expire_buffs_where, handle_buff_expire, handle_dam_over_time_tick,
};
pub(crate) use traits::{
    base_stat, base_stat_bonus, buff_level, calc_attack_trait_bonus, calc_general_trait_bonus,
    calc_weapon_trait_bonus, caster_display_name, caster_str_bonus, merge_attack_traits,
    merge_defence_traits, merge_skill_rates, mp_consume_for, player_or_npc_level,
    refresh_passive_skill_rates, refresh_passive_traits, remove_attack_traits,
    remove_defence_traits, remove_skill_rates, reuse_time_for,
};
pub(crate) use triggers::{
    fire_damage_received_triggers, fire_option_attack_triggers, fire_option_cast_triggers,
};
#[cfg(test)]
pub(crate) use vitals::recharge_level_penalty;
pub(crate) use vitals::{ManaHealKind, cp, hp_by_level, mana_heal, mp_restore, rebalance_party_hp};

/// Collects something from each buff of the creature, so that the caller can change the
/// world while going through the result. `None` leaves a buff out.
pub(crate) fn buffs_snapshot<T>(
    world: &World,
    object_id: i32,
    f: impl FnMut(&ActiveBuff) -> Option<T>,
) -> Vec<T> {
    world
        .objects
        .get_component::<Buffs>(&object_id)
        .map(|buffs| buffs.0.iter().filter_map(f).collect())
        .unwrap_or_default()
}

/// The effects that a target can dodge with its skill evasion. A new damage effect must be
/// added here.
fn is_damage_effect(effect: &SkillEffect) -> bool {
    matches!(
        effect,
        SkillEffect::PhysicalAttack { .. }
            | SkillEffect::PhysicalAttackHpLink { .. }
            | SkillEffect::Blow { .. }
            | SkillEffect::EnergyAttack { .. }
    )
}

/// Whether the target dodges the skill. Magic skills and debuffs cannot be dodged. Both
/// sides get a message.
fn skill_evasion_dodges(
    world: &mut World,
    caster_oid: i32,
    target_oid: i32,
    skill: &Skill,
) -> bool {
    if skill.magic_type == 1 || skill.is_debuff {
        return false;
    }
    let chance = world
        .objects
        .get_component::<StatModifiers>(&target_oid)
        .and_then(|m| m.skill_evasion.get(&0).copied())
        .unwrap_or(0.0);
    if chance <= 0.0 || (world.roll(100) as f64) >= chance {
        return false;
    }
    let (caster_name, target_name) = (
        creature_name(world, caster_oid),
        creature_name(world, target_oid),
    );
    send_sm_to_player(
        world,
        caster_oid,
        server_packets::sm_ids::S1_DODGES_THE_ATTACK,
        &[server_packets::SmParam::Text(target_name)],
    );
    send_sm_to_player(
        world,
        target_oid,
        server_packets::sm_ids::YOU_DODGE_S1_S_ATTACK,
        &[server_packets::SmParam::Text(caster_name)],
    );
    true
}

/// Rolls the caster's Skill Mastery (330 / 331) for one skill, as official C4
/// does: the chance in percent is the bonus of the mastery's base stat, halved
/// for a magic skill. Example: STR bonus 1.3 gives 1.3 %, and 14.3 % while
/// Focus Skill Mastery (334) multiplies it by 11.
///
/// `Stat::SkillMastery` holds the ordinal of that base stat, not an amount;
/// without it there is no roll.
pub(crate) fn calc_skill_mastery(world: &mut World, caster_oid: i32, skill: &Skill) -> bool {
    use crate::model::stats::{BaseStat, Stat};
    let Some(mods) = world.objects.get_component::<StatModifiers>(&caster_oid) else {
        return false;
    };
    let Some(ordinal) = mods.add.get(&Stat::SkillMastery).copied() else {
        return false;
    };
    let rate = mods
        .mul
        .get(&Stat::SkillMasteryRate)
        .copied()
        .unwrap_or(1.0);
    let Some(base_stat) = BaseStat::from_ordinal(ordinal as i32) else {
        return false;
    };
    let Some(base) =
        world
            .objects
            .get_component::<BaseStats>(&caster_oid)
            .map(|b| match base_stat {
                BaseStat::Str => b.str_,
                BaseStat::Dex => b.dex,
                BaseStat::Con => b.con,
                BaseStat::Int => b.int_,
                BaseStat::Wit => b.wit,
                BaseStat::Men => b.men,
            })
    else {
        return false;
    };
    let magic_factor = if skill.magic_type == 1 { 0.5 } else { 1.0 };
    let chance_percent = world.data.stat_bonus.bonus(base_stat, base) * rate * magic_factor;
    f64::from(world.roll(10_000)) / 100.0 < chance_percent
}

/// Starts the ten minutes after which the Force charges are lost. As on official C4 they
/// begin with the first charge, and more charges do not start them again.
pub(crate) fn start_charge_expiry(world: &mut World, player_oid: i32) {
    const CHARGE_LIFETIME_TICKS: u64 = 6_000;

    let Some(p) = world
        .objects
        .get_component_mut::<crate::model::Player>(&player_oid)
    else {
        return;
    };
    p.charges_seq = p.charges_seq.wrapping_add(1);
    let seq = p.charges_seq;
    world.scheduler.schedule(
        world.tick + CHARGE_LIFETIME_TICKS,
        ScheduledTask::ResetCharges { player_oid, seq },
    );
}

/// Empties the Force pool.
pub(crate) fn clear_charges(world: &mut World, player_oid: i32) {
    if let Some(p) = world
        .objects
        .get_component_mut::<crate::model::Player>(&player_oid)
    {
        p.charges = 0;
    }
}

/// Takes the Force charges a finished cast costs. As in aCis, Sonic Storm (7),
/// Sonic Buster (9), Force Burst (17) and Force Storm (35) only need charges and
/// cost none.
pub(crate) fn spend_skill_charges(world: &mut World, caster_oid: i32, skill: &Skill) {
    if skill.charge_consume <= 0 {
        return;
    }
    let Some(p) = world
        .objects
        .get_component_mut::<crate::model::Player>(&caster_oid)
    else {
        return;
    };
    p.charges = (p.charges - skill.charge_consume).max(0);
    if let Some(client_id) = client_for_player(world, caster_oid) {
        crate::game_loop::helpers::send_etc_status_update(world, client_id, caster_oid);
    }
}

/// Removes all Force charges and empties the gauge on the player's screen.
pub(crate) fn reset_charges(world: &mut World, player_oid: i32, seq: u64) {
    let stale = world
        .objects
        .get_component::<crate::model::Player>(&player_oid)
        .is_none_or(|p| p.charges_seq != seq || p.charges <= 0);
    if stale {
        return;
    }
    if let Some(p) = world
        .objects
        .get_component_mut::<crate::model::Player>(&player_oid)
    {
        p.charges = 0;
    }
    if let Some(client_id) = client_for_player(world, player_oid) {
        crate::game_loop::helpers::send_etc_status_update(world, client_id, player_oid);
    }
}

/// Which effects of a skill to apply. A reflected debuff sends the lasting
/// ones back to its caster and the instant ones to its target.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum EffectPart {
    All,
    Instant,
    Lasting,
}

/// Lasting effects that already do something when they start.
fn acts_when_it_starts(effect: &SkillEffect) -> bool {
    matches!(
        effect,
        SkillEffect::Betray
            | SkillEffect::ChameleonRest { .. }
            | SkillEffect::FakeDeath { .. }
            | SkillEffect::Fear { .. }
            | SkillEffect::NightStatModify { .. }
            | SkillEffect::PvpFlag
            | SkillEffect::Relax { .. }
            | SkillEffect::SkillEvasion { .. }
            | SkillEffect::TargetMe
    )
}

pub(crate) fn apply_skill_effects(
    world: &mut World,
    caster_oid: i32,
    target_oid: i32,
    skill: &Skill,
) {
    apply_effect_part(world, caster_oid, target_oid, skill, EffectPart::All);
}

pub(crate) fn apply_effect_part(
    world: &mut World,
    caster_oid: i32,
    target_oid: i32,
    skill: &Skill,
    part: EffectPart,
) {
    // The magic critical is rolled once for the whole skill.
    let m_crit_rate = world
        .objects
        .get_component::<CombatStats>(&caster_oid)
        .map(|c| c.m_crit_hit)
        .unwrap_or(0.0);
    let mcrit = formulas::magic::calc_magic_crit(m_crit_rate, world.roll(1000));

    // The shots are only read here. The cast spends them once, after its last
    // effect (`shots::spend_skill_shot`).
    let is_charged = |shot| super::shots::is_shot_charged(world, caster_oid, shot);
    let sps = skill.uses_spiritshot() && is_charged(crate::model::ShotType::Spiritshots);
    let bss = skill.uses_spiritshot() && is_charged(crate::model::ShotType::BlessedSpiritshots);
    let magic_shots_bonus = if bss {
        4.0
    } else if sps {
        2.0
    } else {
        1.0
    };

    let ss = !skill.uses_spiritshot() && is_charged(crate::model::ShotType::Soulshots);

    let ctx = instant::CastCtx {
        caster_oid,
        target_oid,
        mcrit,
        ss,
        sps,
        bss,
        magic_shots_bonus,
    };

    for effect in &skill.effects {
        let is_in_this_part = match part {
            EffectPart::All => true,
            EffectPart::Instant => !acts_when_it_starts(effect),
            EffectPart::Lasting => acts_when_it_starts(effect),
        };
        if !is_in_this_part {
            continue;
        }
        // Each damage effect can be dodged on its own. The debuff of the same skill may
        // still succeed.
        if is_damage_effect(effect) && skill_evasion_dodges(world, caster_oid, target_oid, skill) {
            continue;
        }
        match effect {
            // A mounted player feeds the mount. A pet that eats by itself is handled in
            // `servitor::apply_food_skill`.
            SkillEffect::Feed { ride, wyvern, .. } => {
                let mount_type = world
                    .objects
                    .get_component::<crate::model::Player>(&target_oid)
                    .map_or(0, |p| p.mount_type);
                if mount_type != 0 {
                    // Mount type 2 is the wyvern.
                    let amount = if mount_type == 2 { *wyvern } else { *ride };
                    let current = world
                        .objects
                        .get_component::<crate::model::Player>(&target_oid)
                        .map_or(0, |p| p.mount_feed);
                    crate::game_loop::admin::mounts::set_current_feed(
                        world,
                        target_oid,
                        current + amount,
                    );
                }
            }
            SkillEffect::SummonCubic { cubic_id, cubic_level, chances } => {
                crate::game_loop::skills::cubic::give_cubic(world, caster_oid, target_oid, *cubic_id, *cubic_level, *chances);
            }
            SkillEffect::SummonNpc { npc_id, npc_count, despawn_delay } => {
                summon_npc(world, target_oid, skill, *npc_id, *npc_count, *despawn_delay);
            }
            SkillEffect::MagicalAttack { power } => instant::magical_attack(world, &ctx, skill, *power),
            SkillEffect::ManaHeal { power } => {
                mana_heal(world, caster_oid, target_oid, skill, *power, ManaHealKind::Flat);
            }
            SkillEffect::ManaHealByLevel { power } => {
                mana_heal(world, caster_oid, target_oid, skill, *power, ManaHealKind::ByLevel);
            }
            SkillEffect::ManaHealPercent { power } => {
                mana_heal(world, caster_oid, target_oid, skill, *power, ManaHealKind::Percent);
            }
            SkillEffect::MpRestore { amount, percent } => {
                mp_restore(world, caster_oid, target_oid, *amount, *percent);
            }
            // This only asks the dead player. The resurrection happens when they accept,
            // see `death::handle_revive_answer`.
            SkillEffect::Resurrection { power, hp_percent, mp_percent, cp_percent } => {
                crate::game_loop::death::revive_request(
                    world,
                    caster_oid,
                    target_oid,
                    *power,
                    *hp_percent,
                    *mp_percent,
                    *cp_percent,
                    skill.id,
                );
            }
            // The player already holds the collar of the pet.
            SkillEffect::SummonPet => {
                crate::game_loop::servitor::summon_pet(world, target_oid);
            }
            SkillEffect::Summon {
                npc_id,
                life_time,
                consume_item_id,
                consume_item_count,
                owner_exp_share,
            } => {
                let servitor = crate::game_loop::servitor::summon_servitor(
                    world,
                    target_oid,
                    *npc_id,
                    skill.id,
                    *life_time,
                    *consume_item_id,
                    *consume_item_count,
                );
                if let Some(servitor) = servitor {
                    world.objects.add_components(
                        &servitor,
                        crate::model::components::summons::OwnerExpShare(*owner_exp_share),
                    );
                }
            }
            // A monster attacks a random creature nearby. A player only changes the
            // selected target.
            SkillEffect::Confuse { chance } => {
                if !confuse_chance_passes(world, caster_oid, target_oid, skill, *chance) {
                    crate::game_loop::helpers::send_sm_bare_to_player(
                        world,
                        caster_oid,
                        server_packets::sm_ids::YOUR_CONFUSION_SPELL_FAILED,
                    );
                    continue;
                }
                let Some(victim) = confusion_victim(world, target_oid) else { continue };
                retarget_onto(world, target_oid, victim);
            }
            SkillEffect::FlyAway { radius } => fly::throw_away(world, caster_oid, target_oid, *radius),
            SkillEffect::FlySelf { .. } => fly::finish_charge(world, caster_oid),
            SkillEffect::ElementSeed { element } => ct0::add_element_seed(world, target_oid, *element),
            SkillEffect::CpDamPercent { power } => ct0::cp_dam_percent(world, target_oid, *power),
            SkillEffect::MpByLevel { power } => ct0::mp_by_level(world, caster_oid, *power),
            SkillEffect::RunAway { chance, seconds } => {
                ct0::run_away(world, caster_oid, target_oid, skill, *chance, *seconds);
            }
            SkillEffect::Distrust { chance, seconds } => {
                ct0::distrust(world, caster_oid, target_oid, skill, *chance, *seconds);
            }
            // The buff itself does the work of these three. `ClanGate` also sends its
            // message below, when the buff is active.
            SkillEffect::ChangeFishingMastery | SkillEffect::Debuff | SkillEffect::ClanGate => {}
            SkillEffect::StaticDamage { power } => {
                ct0::static_damage(world, caster_oid, target_oid, skill, *power);
            }
            SkillEffect::RandomizeHate { chance } => {
                randomize_hate(world, caster_oid, target_oid, skill, *chance);
            }
            // Drains MP instead of HP, with its own formula, critical limit and chance.
            SkillEffect::MagicalAttackMp { power, critical, critical_limit } => instant::magical_attack_mp(world, &ctx, skill, *power, *critical, *critical_limit),
            SkillEffect::PhysicalAttack { power, p_atk_mod, p_def_mod, critical_chance, ignore_shield_defence }
            // The same formula with one more factor at the end.
            | SkillEffect::PhysicalAttackHpLink { power, p_atk_mod, p_def_mod, critical_chance, ignore_shield_defence } => {
                let hp_link = matches!(effect, SkillEffect::PhysicalAttackHpLink { .. });
                physical_attack(
                    world,
                    caster_oid,
                    target_oid,
                    skill,
                    ss,
                    *power,
                    *p_atk_mod,
                    *p_def_mod,
                    *critical_chance,
                    *ignore_shield_defence,
                    hp_link,
                );
            }
            // Works only through its buff.
            SkillEffect::PolearmSingleTarget => {}
            // Casts another skill at once and for free. A skill that calls itself at the
            // same level is skipped, because it would never end.
            SkillEffect::CallSkill {
                skill_id,
                skill_level,
                chance,
            } => {
                if *skill_id == skill.id && *skill_level == skill.level {
                    continue;
                }
                if *chance < 100 && world.roll(100) > *chance {
                    continue;
                }
                let Some(called) = skill_by_id(world, *skill_id, *skill_level)
                else {
                    continue;
                };
                apply_skill_effects(world, caster_oid, target_oid, &called);
            }
            // The bonus is set at once, so that a cast during the night works immediately.
            SkillEffect::NightStatModify { .. } => {
                let night = crate::game_loop::upkeep::game_time::is_night_at(commons::util::now_millis());
                crate::game_loop::stats::night_stats::refresh_one(world, target_oid, night);
            }
            // This acts when the buff is removed by death, see [`handle_buff_expire`].
            SkillEffect::ResurrectionSpecial { .. } => {}
            SkillEffect::Betray => betray(world, caster_oid, target_oid),
            // The buff itself roots the servitor.
            SkillEffect::ImmobilePetBuff => {}
            // Chant of Gate (1429) teleports the party to the caster without asking them.
            SkillEffect::CallParty => {
                call_party(world, caster_oid);
            }
            SkillEffect::Blow { power, chance_bonus, critical_chance, backstab } => instant::blow(world, &ctx, skill, *power, *chance_bonus, *critical_chance, *backstab),
            SkillEffect::Lethal { full_lethal, half_lethal } => instant::lethal(world, &ctx, skill, *full_lethal, *half_lethal),
            SkillEffect::HpDrain { power, percentage } => instant::hp_drain(world, &ctx, skill, *power, *percentage),
            // Unlock (27) on a door.
            SkillEffect::OpenDoor { chance, is_item } => instant::open_door(world, &ctx, skill, *chance, *is_item),
            // Unlock (27) on a chest. The levels decide, not a roll: a chest of a suitable
            // level opens, any other one attacks. An opened chest drops its loot but gives
            // no XP.
            SkillEffect::OpenChest => instant::open_chest(world, &ctx),
            SkillEffect::Bluff { chance } => {
                bluff(world, caster_oid, target_oid, skill, *chance);
            }
            // Erase (1395) sends away the summon it is cast on.
            SkillEffect::Unsummon { chance } => instant::unsummon(world, &ctx, skill, *chance),
            // Curse Death Link (1159) is stronger the fewer HP the caster has: `power * (2
            // - 2 * HP / max HP)`. At full HP it does nothing.
            SkillEffect::DeathLink { power } => instant::death_link(world, &ctx, skill, *power),
            SkillEffect::HpByLevel { power } => hp_by_level(world, caster_oid, *power),
            SkillEffect::Heal { power } => instant::heal(world, &ctx, skill, *power),
            SkillEffect::HealPercent { power } => instant::heal_percent(world, &ctx, skill, *power),
            SkillEffect::FocusMomentum { amount, max_charges } => {
                focus_momentum(world, target_oid, *amount, *max_charges);
            }
            SkillEffect::EnergyAttack { power, critical_chance, p_def_mod, ignore_shield_defence } => instant::energy_attack(world, &ctx, skill, *power, *critical_chance, *p_def_mod, *ignore_shield_defence),
            SkillEffect::GiveItem { item_id, item_count, item_enchant_level } => {
                give_item(world, target_oid, *item_id, *item_count, *item_enchant_level);
            }
            SkillEffect::GiveItemRandom { groups } => {
                give_item_random(world, target_oid, groups);
            }
            SkillEffect::GiveSp { sp } => give_sp(world, caster_oid, target_oid, *sp),
            SkillEffect::ChangeAppearance { part, value } => {
                change_appearance(world, target_oid, *part, *value);
            }
            // Lowers a player's Death Penalty by one level.
            SkillEffect::Recovery => {
                if world.objects.has_component::<crate::model::Player>(&target_oid) {
                    crate::game_loop::combat::death::death_penalty::decrease(world, target_oid);
                }
            }
            SkillEffect::FishingCast => {
                crate::game_loop::activities::fishing::cast_line(world, caster_oid);
            }
            SkillEffect::Pumping { power } => {
                crate::game_loop::activities::fishing::combat::apply_fishing_move(
                    world,
                    caster_oid,
                    crate::game_loop::activities::fishing::combat::FishingMove::Pumping,
                    *power,
                    skill.level,
                );
            }
            SkillEffect::Reeling { power } => {
                crate::game_loop::activities::fishing::combat::apply_fishing_move(
                    world,
                    caster_oid,
                    crate::game_loop::activities::fishing::combat::FishingMove::Reeling,
                    *power,
                    skill.level,
                );
            }
            SkillEffect::TeleportToTarget => {
                teleport_to_target(world, caster_oid, target_oid);
            }
            SkillEffect::Escape { dest } => {
                if may_escape(world, caster_oid, target_oid) {
                    escape_to(world, target_oid, *dest);
                }
            }
            // The scrolls that lead to a fixed place.
            SkillEffect::Teleport { x, y, z } => {
                if may_escape(world, caster_oid, target_oid) {
                    crate::game_loop::death::teleport_player(world, target_oid, *x, *y, *z);
                }
            }
            // Changes HP by a fixed amount or by a percentage of the maximum HP. It does
            // not work on raid bosses, doors or protected HP.
            SkillEffect::Hp { amount, percent } => instant::hp(world, &ctx, *amount, *percent),
            SkillEffect::CallPc { item_id, item_count } => {
                call_pc_player(world, caster_oid, target_oid, *item_id, *item_count);
                call_pc(world, caster_oid, target_oid, skill);
            }
            SkillEffect::CreateHeadquarter { advanced } => {
                // The siege rules are checked inside.
                crate::game_loop::siege::place_siege_flag(world, caster_oid, *advanced);
            }
            SkillEffect::TakeCastle => {
                crate::game_loop::siege::engrave(world, caster_oid, target_oid);
            }
            SkillEffect::OpenRecipeBook { dwarven } => {
                open_recipe_book(world, caster_oid, *dwarven);
            }
            SkillEffect::Spoil => {
                apply_spoil(world, caster_oid, target_oid, skill);
            }
            SkillEffect::Sweeper => {
                apply_sweeper(world, caster_oid, target_oid);
            }
            SkillEffect::Sow => {
                apply_sow(world, caster_oid, target_oid);
            }
            SkillEffect::Harvesting => {
                apply_harvesting(world, caster_oid, target_oid);
            }
            SkillEffect::ConsumeBody => {
                apply_consume_body(world, caster_oid, target_oid);
            }
            // Its critical first hit comes below, because it only happens if the debuff
            // succeeded.
            SkillEffect::DamOverTime { .. } => {}
            SkillEffect::DispelAll => dispel_all(world, target_oid, skill.magic_level),
            SkillEffect::Grow => {}
            SkillEffect::DispelBySlot { dispel } => instant::dispel_by_slot(world, &ctx, skill, dispel),
            SkillEffect::DispelBySlotProbability { dispel, rate } => instant::dispel_by_slot_probability(world, &ctx, dispel, *rate),
            SkillEffect::DispelByCategory { slot, rate, max } => {
                dispel_by_category(world, target_oid, skill, slot, *rate, *max);
            }
            // The player can be attacked freely while the debuff lasts.
            SkillEffect::PvpFlag => {
                crate::game_loop::combat::pvp::update_pvp_flag(world, target_oid, 1);
            }
            SkillEffect::StatModifier(_) => {} // collected below
            // These effects work only through the flag of their buff, see
            // `game_loop::abnormal`.
            SkillEffect::BlockActions { .. }
            | SkillEffect::Root
            | SkillEffect::Mute
            | SkillEffect::PhysicalMute
            | SkillEffect::DebuffBlock
            // Monsters that look for players check the `SILENT_MOVE` flag
            // (`npc_ai::notices_target`).
            | SkillEffect::SilentMove
            | SkillEffect::Lucky
            | SkillEffect::BuffBlock
            | SkillEffect::Passive
            | SkillEffect::BlockMove
            | SkillEffect::TriggerSkillByDamage { .. }
            | SkillEffect::NoblesseBless
            | SkillEffect::DamageBlock { .. } => {}
            SkillEffect::FakeDeath { .. } => fake_death(world, target_oid),
            // The victim runs for the first time further below, when the fear has
            // succeeded.
            SkillEffect::Fear { .. } => {}
            // May make the target lose its own target and stop what it is doing.
            SkillEffect::TargetCancel { chance } => instant::target_cancel(world, &ctx, skill, *chance),
            // The chance to dodge skills of this magic type. It ends with the buff.
            SkillEffect::SkillEvasion { magic_type, amount } => {
                // Not every NPC has `StatModifiers`, so they are added if they are missing.
                let mut mods = world
                    .objects
                    .get_component::<StatModifiers>(&target_oid)
                    .cloned()
                    .unwrap_or_default();
                *mods.skill_evasion.entry(*magic_type).or_insert(0.0) += *amount;
                world.objects.add_components(&target_oid, mods);
            }
            SkillEffect::SkillTurning {
                chance,
                static_chance,
            } => {
                skill_turning(world, caster_oid, target_oid, skill, *chance, *static_chance);
            }
            SkillEffect::TargetMe => target_me(world, caster_oid, target_oid, skill, None),
            SkillEffect::TargetMeProbability { chance } => {
                target_me(world, caster_oid, target_oid, skill, Some(*chance));
            }
            // The caster becomes the creature that the monster hates most, by a small
            // margin. Others can therefore still win it back.
            SkillEffect::GetAgro => force_attack_target(world, target_oid, caster_oid),
            SkillEffect::AddHate { power } => add_hate(world, caster_oid, target_oid, *power),
            SkillEffect::DeleteHate { chance } => {
                delete_hate(world, caster_oid, target_oid, skill, *chance)
            }
            SkillEffect::DeleteHateOfMe { chance } => {
                delete_hate_of_me(world, caster_oid, target_oid, skill, *chance);
            }
            // These effects work through the ticks of their buff.
            SkillEffect::HealOverTime { .. } | SkillEffect::ManaDamOverTime { .. } | SkillEffect::ManaHealOverTime { .. } | SkillEffect::MpConsumePerLevel { .. } => {}
            // The player sits down.
            SkillEffect::Relax { .. } | SkillEffect::ChameleonRest { .. } => {
                if world.objects.has_component::<crate::model::Player>(&target_oid)
                    && !crate::game_loop::character::sit_stand::is_sitting(world, target_oid)
                {
                    crate::game_loop::character::sit_stand::sit_down(world, target_oid);
                }
            }
            // Balance Life (1043) gives every member of the party the same percentage of
            // HP. The total stays the same.
            SkillEffect::RebalanceHp => {
                rebalance_party_hp(world, caster_oid, skill);
            }
            SkillEffect::Cp { amount, percent } => cp(world, target_oid, *amount, *percent),
            SkillEffect::ProtectionBlessing => {}
            // These effects work through their buff and act when the bearer attacks or is
            // attacked.
            SkillEffect::DefenceTrait { .. }
            | SkillEffect::AttackTrait { .. } => {}
            // These also work only through their buff.
            SkillEffect::MagicMpCost { .. }
            | SkillEffect::Reuse { .. }
            | SkillEffect::DamageShield { .. } => {}
        }
    }

    if part != EffectPart::Instant
        && apply_continuous_effects(world, caster_oid, target_oid, skill, None)
    {
        // The victim runs away from the caster at once. The next runs follow with the ticks
        // of the buff. A sitting victim only stands up at first.
        if skill
            .effects
            .iter()
            .any(|e| matches!(e, SkillEffect::Fear { .. }))
            && fear_can_start(world, target_oid)
        {
            crate::game_loop::skills::cast::abort_cast(world, target_oid);
            crate::game_loop::character::sit_stand::interrupt_rest(world, target_oid);
            crate::game_loop::activities::fishing::stop_fishing(world, target_oid);
            if let Some(caster_at) = maybe_position(world, caster_oid) {
                let source = FearSource {
                    x: caster_at.x,
                    y: caster_at.y,
                };
                world.objects.add_components(&target_oid, source);
                run_from(world, Some((source.x, source.y)), target_oid, FEAR_DISTANCE);
            }
        }
        if skill
            .effects
            .iter()
            .any(|e| matches!(e, SkillEffect::ClanGate))
        {
            ct0::tell_clan_that_the_gate_is_open(world, target_oid);
        }
    }
}

/// No escape skill takes anybody out of an Olympiad match.
fn may_escape(world: &World, caster_oid: i32, target_oid: i32) -> bool {
    use crate::game_loop::olympiad::in_match;
    world
        .objects
        .has_component::<crate::model::Player>(&target_oid)
        && !in_match(world, caster_oid)
        && !in_match(world, target_oid)
}

/// Where an escape skill or scroll takes the player.
///
/// A player without a castle or clan hall is taken to the town instead. Only the blessed
/// scrolls refuse to work then, through their own condition.
fn escape_to(world: &mut World, player_oid: i32, dest: crate::model::skill::effects::EscapeDest) {
    use crate::model::skill::effects::EscapeDest;

    if let Some((x, y, z)) = match dest {
        EscapeDest::Town => None,
        EscapeDest::ClanHall => clan_hall_escape(world, player_oid),
        EscapeDest::Castle => castle_escape(world, player_oid),
    } {
        crate::game_loop::death::teleport_player(world, player_oid, x, y, z);
        return;
    }

    // Town: the respawn point of the region, or a random one of several if
    // `RandomRespawnInTownEnabled` is on.
    if maybe_position(world, player_oid).is_none() {
        return;
    }
    let pick = if world.cfg.character.random_respawn_in_town {
        world.roll(64) as usize
    } else {
        0
    };
    crate::game_loop::death::teleport_to_town(world, player_oid, pick);
}

/// The entrance of the clan hall of the player's clan, if it has one.
fn clan_hall_escape(world: &World, player_oid: i32) -> Option<(i32, i32, i32)> {
    let clan_id = world
        .objects
        .get_component::<crate::model::Player>(&player_oid)?
        .clan_id;
    if clan_id == 0 {
        return None;
    }
    world
        .clan_halls
        .values()
        .find(|h| h.owner_id == clan_id)
        .map(|h| h.owner_restart)
}

/// The castle of the player's clan, or the castle that the clan defends in a running siege
/// if the player stands in it. Players with karma arrive at another point.
fn castle_escape(world: &mut World, player_oid: i32) -> Option<(i32, i32, i32)> {
    use crate::model::siege::SiegeClanType;

    let (clan_id, karma) = world
        .objects
        .get_component::<crate::model::Player>(&player_oid)
        .map(|p| (p.clan_id, p.karma))?;
    if clan_id == 0 {
        return None;
    }
    let owned = world
        .clans
        .get(&clan_id)
        .map(|c| c.castle_id)
        .filter(|id| *id > 0);
    let castle_id = match owned {
        Some(id) => id,
        None => {
            // Not the owner: only defenders who stand on castle ground during a siege.
            let pos = world
                .objects
                .get_component::<crate::model::components::space::Position>(&player_oid)?;
            let id = world.data.zone_data.siege_castle_at(pos.x, pos.y, pos.z)?;
            let siege = world.sieges.get(&id)?;
            let defending = siege.in_progress
                && siege.clans.iter().any(|c| {
                    c.clan_id == clan_id
                        && matches!(c.kind, SiegeClanType::Owner | SiegeClanType::Defender)
                });
            defending.then_some(id)?
        }
    };
    let pick = world.roll(64) as usize;
    world
        .data
        .castle_restart_points
        .get(&castle_id)?
        .pick(karma > 0, pick)
}

#[cfg(test)]
mod manor_calc_tests {
    use super::{calc_harvest_success, calc_sow_success};

    #[test]
    fn sow_success_is_level_scaled() {
        // Equal levels: 90 %.
        assert!(calc_sow_success(10, false, 10, 10, 0));
        assert!(calc_sow_success(10, false, 10, 10, 89));
        assert!(!calc_sow_success(10, false, 10, 10, 90));
        assert!(calc_sow_success(10, true, 10, 10, 19));
        assert!(!calc_sow_success(10, true, 10, 10, 20));
        assert!(calc_sow_success(10, false, 10, 40, 0));
        assert!(!calc_sow_success(10, false, 10, 40, 1));
    }

    #[test]
    fn harvest_success_is_floored_at_one_percent() {
        assert!(calc_harvest_success(10, 10, 98));
        assert!(calc_harvest_success(10, 90, 0));
        assert!(!calc_harvest_success(10, 90, 1));
    }
}
