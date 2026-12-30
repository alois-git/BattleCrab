use super::SkillHit;
use super::apply_skill_damage;
use super::apply_skill_effects;
use super::broadcast_vitals;
use super::buff_level;
use super::buffs_snapshot;
use super::dot_interval_ticks;
use super::dot_tick_damage;
use super::fear_can_start;
use super::recompute_max_vitals;
use super::recompute_npc_buffed_stats;
use super::refresh_abnormal_visuals;
use super::refresh_summon_info;
use super::remove_attack_traits;
use super::remove_defence_traits;
use super::remove_skill_rates;
use super::set_collision_grown;
use super::stop_fake_death;
use super::{FEAR_DISTANCE, run_from};
use super::{forget_hidden_buffs, hidden_buffs};
use crate::game_loop::abnormal::has_buff;
use crate::game_loop::{helpers, skills};

use crate::model::components::combat::FearSource;
use crate::model::components::skills::Buffs;
use crate::model::components::stats::StatModifiers;
use crate::model::components::stats::Vitals;
use crate::model::skill::Skill;
use crate::model::skill::active_buff::ActiveBuff;
use crate::model::skill::effects::SkillEffect;
use crate::network::server_packets;
use crate::scheduler::ScheduledTask;
use crate::world::World;

/// One tick of the effects that act repeatedly, such as poison. It then schedules the next
/// one.
///
/// The ticks stop when the target is dead or when the buff that started them is gone. A new
/// cast of the same skill has its own ticks. Unless the effect may kill, it leaves the
/// target at least 1 HP.
pub(crate) fn handle_dam_over_time_tick(
    world: &mut World,
    caster_oid: i32,
    target_oid: i32,
    skill_id: i32,
    skill_level: i32,
    buff_instance_id: u64,
) {
    let armed_by_live_buff = world
        .objects
        .get_component::<Buffs>(&target_oid)
        .is_some_and(|b| b.0.iter().any(|x| x.instance_id == buff_instance_id));
    if !armed_by_live_buff {
        return;
    }
    if helpers::is_dead(world, target_oid) {
        return;
    }
    let Some(skill) = skills::skill_by_id(world, skill_id, skill_level) else {
        return;
    };
    // Only a player gets the damage message.
    let caster_name = helpers::player_name_or_empty(world, caster_oid);

    let ratio_ms = world.cfg.character.effect_tick_ratio_ms;
    let mut interval = 0;
    // A toggle switches itself off when it cannot go on, for example without MP.
    let mut deactivate_toggle = false;
    let is_toggle = skill.operate_type == crate::model::skill::target::OperateType::Toggle;

    for effect in &skill.effects {
        match effect {
            // A negative power drains HP, as the price of some toggles.
            SkillEffect::HealOverTime { power, ticks } if *ticks > 0 => {
                interval = dot_interval_ticks(*ticks, ratio_ms);
                let Some(v) = world.objects.get_component::<Vitals>(&target_oid).copied() else {
                    continue;
                };
                let max_hp = v.max_hp as f64;
                // A heal is skipped at full HP.
                if *power > 0.0 {
                    if v.cur_hp >= max_hp {
                        deactivate_toggle |= is_toggle;
                        continue;
                    }
                } else if v.cur_hp - *power <= 0.0 {
                    deactivate_toggle |= is_toggle;
                    continue;
                }
                let mut hp = v.cur_hp + dot_tick_damage(*power, *ticks, ratio_ms);
                // A drain leaves at least 1 HP.
                hp = if *power > 0.0 {
                    hp.min(max_hp)
                } else {
                    hp.max(1.0)
                };
                if let Some(vit) = world.objects.get_component_mut::<Vitals>(&target_oid) {
                    vit.cur_hp = hp;
                }
                broadcast_vitals(world, target_oid);
            }
            // Keep running away from where the caster stood.
            SkillEffect::Fear { ticks } if *ticks > 0 => {
                interval = dot_interval_ticks(*ticks, ratio_ms);
                if fear_can_start(world, target_oid) {
                    let source = world
                        .objects
                        .get_component::<FearSource>(&target_oid)
                        .map(|source| (source.x, source.y));
                    run_from(world, source, target_oid, FEAR_DISTANCE);
                }
            }
            // Ends when the player stands up or runs out of MP, but not at full HP, because
            // it is for hiding.
            SkillEffect::ChameleonRest { power, ticks } if *ticks > 0 => {
                interval = dot_interval_ticks(*ticks, ratio_ms);
                if world
                    .objects
                    .has_component::<crate::model::Player>(&target_oid)
                    && !crate::game_loop::character::sit_stand::is_sitting(world, target_oid)
                {
                    deactivate_toggle |= is_toggle;
                    continue;
                }
                let Some(v) = world.objects.get_component::<Vitals>(&target_oid).copied() else {
                    continue;
                };
                let drain = dot_tick_damage(*power, *ticks, ratio_ms);
                // A tick that costs exactly the rest of the MP still works.
                if drain > v.cur_mp {
                    helpers::send_sm_bare_to_player(
                        world,
                        target_oid,
                        server_packets::sm_ids::YOUR_SKILL_WAS_REMOVED_DUE_TO_A_LACK_OF_MP,
                    );
                    deactivate_toggle = true;
                    continue;
                }
                helpers::spend_mp(world, target_oid, drain);
                broadcast_vitals(world, target_oid);
            }
            // A positive power stops at full MP. A negative one never takes the last point
            // of MP.
            SkillEffect::ManaHealOverTime { power, ticks } if *ticks > 0 => {
                interval = dot_interval_ticks(*ticks, ratio_ms);
                let Some(v) = world.objects.get_component::<Vitals>(&target_oid).copied() else {
                    continue;
                };
                if v.dead {
                    continue;
                }
                let ceiling = v.max_mp as f64;
                if *power > 0.0 {
                    if v.cur_mp >= ceiling {
                        continue;
                    }
                } else if v.cur_mp - *power <= 0.0 {
                    continue;
                }
                let delta = dot_tick_damage(*power, *ticks, ratio_ms);
                let restored = if *power > 0.0 {
                    (v.cur_mp + delta).min(ceiling)
                } else {
                    (v.cur_mp + delta).max(1.0)
                };
                if let Some(vit) = world.objects.get_component_mut::<Vitals>(&target_oid) {
                    vit.cur_mp = restored;
                }
                broadcast_vitals(world, target_oid);
            }
            // Costs MP and ends in two more cases than the other toggles.
            SkillEffect::Relax { power, ticks } if *ticks > 0 => {
                interval = dot_interval_ticks(*ticks, ratio_ms);
                // Standing up ends the toggle.
                if world
                    .objects
                    .has_component::<crate::model::Player>(&target_oid)
                    && !crate::game_loop::character::sit_stand::is_sitting(world, target_oid)
                {
                    deactivate_toggle |= is_toggle;
                    continue;
                }
                let Some(v) = world.objects.get_component::<Vitals>(&target_oid).copied() else {
                    continue;
                };
                // It ends at full HP, with its own message.
                if v.cur_hp + 1.0 > v.max_hp as f64 && is_toggle {
                    helpers::send_sm_bare_to_player(world, target_oid, server_packets::sm_ids::THAT_SKILL_HAS_BEEN_DE_ACTIVATED_AS_HP_WAS_FULLY_RECOVERED);
                    deactivate_toggle = true;
                    continue;
                }
                let drain = dot_tick_damage(*power, *ticks, ratio_ms);
                if drain > v.cur_mp && is_toggle {
                    helpers::send_sm_bare_to_player(
                        world,
                        target_oid,
                        server_packets::sm_ids::YOUR_SKILL_WAS_REMOVED_DUE_TO_A_LACK_OF_MP,
                    );
                    deactivate_toggle = true;
                    continue;
                }
                helpers::spend_mp(world, target_oid, drain);
                broadcast_vitals(world, target_oid);
            }
            // The MP cost of a fighter toggle. It switches itself off when the MP runs out.
            SkillEffect::MpConsumePerLevel { power, ticks } if *ticks > 0 => {
                interval = dot_interval_ticks(*ticks, ratio_ms);
                let Some(v) = world.objects.get_component::<Vitals>(&target_oid).copied() else {
                    continue;
                };
                let level = super::player_or_npc_level(world, target_oid);
                let drain = mp_consume_per_level(dot_tick_damage(*power, *ticks, ratio_ms), level);
                if drain > v.cur_mp {
                    helpers::send_sm_bare_to_player(
                        world,
                        target_oid,
                        server_packets::sm_ids::YOUR_SKILL_WAS_REMOVED_DUE_TO_A_LACK_OF_MP,
                    );
                    deactivate_toggle |= is_toggle;
                    continue;
                }
                helpers::spend_mp(world, target_oid, drain);
                broadcast_vitals(world, target_oid);
            }
            SkillEffect::ManaDamOverTime { power, ticks }
            | SkillEffect::FakeDeath { power, ticks }
                if *ticks > 0 =>
            {
                interval = dot_interval_ticks(*ticks, ratio_ms);
                let Some(v) = world.objects.get_component::<Vitals>(&target_oid).copied() else {
                    continue;
                };
                let drain = dot_tick_damage(*power, *ticks, ratio_ms);
                if drain > v.cur_mp && is_toggle {
                    helpers::send_sm_bare_to_player(
                        world,
                        target_oid,
                        server_packets::sm_ids::YOUR_SKILL_WAS_REMOVED_DUE_TO_A_LACK_OF_MP,
                    );
                    deactivate_toggle = true;
                    continue;
                }
                helpers::spend_mp(world, target_oid, drain);
                broadcast_vitals(world, target_oid);
            }
            _ => {}
        }

        let SkillEffect::DamOverTime {
            power,
            ticks,
            can_kill,
        } = effect
        else {
            continue;
        };
        if *ticks <= 0 {
            continue;
        }
        interval = dot_interval_ticks(*ticks, ratio_ms);
        let mut damage = dot_tick_damage(*power, *ticks, ratio_ms);
        // Unless the effect may kill, the target keeps 1 HP.
        if !*can_kill {
            let cur_hp = world
                .objects
                .get_component::<Vitals>(&target_oid)
                .map(|v| v.cur_hp)
                .unwrap_or(0.0);
            if cur_hp <= 1.0 {
                continue;
            }
            if damage >= cur_hp - 1.0 {
                damage = cur_hp - 1.0;
            }
        }
        if damage > 0.0 {
            apply_skill_damage(
                world,
                caster_oid,
                target_oid,
                SkillHit {
                    damage,
                    is_magic: skill.magic_type == 1,
                    caster_name: &caster_name,
                    is_dot: true,
                    skill_id: skill.id,
                    ..Default::default()
                },
            );
            if helpers::is_dead(world, target_oid) {
                return;
            }
        }
    }
    if deactivate_toggle {
        handle_buff_expire(world, target_oid, skill_id);
        return;
    }
    if interval > 0 {
        world.scheduler.schedule(
            world.tick + interval,
            ScheduledTask::DamOverTimeTick {
                caster: caster_oid,
                target: target_oid,
                skill_id,
                skill_level,
                buff_instance_id,
            },
        );
    }
}

/// Removes every buff that the predicate selects, and returns how many there were.
pub(crate) fn expire_buffs_where(
    world: &mut World,
    object_id: i32,
    matches: impl Fn(&World, &ActiveBuff) -> bool,
) -> usize {
    let skill_ids: Vec<i32> = buffs_snapshot(world, object_id, |buff| {
        matches(world, buff).then_some(buff.skill_id)
    });
    let count = skill_ids.len();
    for skill_id in skill_ids {
        handle_buff_expire(world, object_id, skill_id);
    }
    count
}

/// Removes all buffs and debuffs but keeps the passives, such as clan skills and grade
/// penalties.
pub(crate) fn expire_active_buffs(world: &mut World, object_id: i32) -> usize {
    forget_hidden_buffs(world, object_id, |_| true);
    expire_buffs_where(world, object_id, |_, buff| !buff.passive)
}

/// Removes a buff, whether it has expired or was dispelled, and then applies the skill's
/// end effects. Nothing happens if the buff is already gone.
pub(crate) fn handle_buff_expire(world: &mut World, player_object_id: i32, skill_id: i32) {
    let level = buff_level(world, player_object_id, skill_id);
    let ended_herb_type = world
        .data
        .skill_data
        .get(skill_id, level)
        .filter(|skill| skill.abnormal_instant && has_buff(world, player_object_id, skill_id))
        .map(|skill| skill.abnormal_type.clone());
    end_buff(world, player_object_id, skill_id);
    if let Some(abnormal_type) = ended_herb_type {
        hidden_buffs::bring_back(world, player_object_id, &abnormal_type);
    }
}

/// [`handle_buff_expire`] for a buff that makes room for another one: what it hid
/// does not come back.
pub(super) fn end_buff(world: &mut World, player_object_id: i32, skill_id: i32) {
    // Read before the buff is removed.
    let was_active = has_buff(world, player_object_id, skill_id);
    let end_effects = world
        .data
        .skill_data
        .get(skill_id, 1)
        .map(|s| s.end_effects.clone())
        .unwrap_or_default();

    handle_buff_expire_inner(world, player_object_id, skill_id);

    // Anchor (1170) for example paralyses its victim when its first stage ends. The buff is
    // already gone here, so the new effect can take its place.
    if was_active && !end_effects.is_empty() {
        let called = Skill {
            self_continuous: false,
            effects: end_effects,
            ..skills::skill_by_id(world, skill_id, 1).unwrap_or_default()
        };
        apply_skill_effects(world, player_object_id, player_object_id, &called);
    }
}

fn handle_buff_expire_inner(world: &mut World, player_object_id: i32, skill_id: i32) {
    // This removes the buff whether its time is over or not. The scheduler checks the time
    // before it calls this.
    let still_active = has_buff(world, player_object_id, skill_id);
    if !still_active {
        return;
    }
    // The NPC gets its normal size back.
    let expiring_level = buff_level(world, player_object_id, skill_id);
    if world
        .data
        .skill_data
        .get(skill_id, expiring_level)
        .is_some_and(|s| s.effects.iter().any(|e| matches!(e, SkillEffect::Grow)))
    {
        set_collision_grown(world, player_object_id, false);
    }

    // When this buff is removed by death, its bearer is asked to be resurrected. This does
    // not work in an Olympiad match, which it would decide.
    let in_olympiad_match = crate::game_loop::olympiad::in_match(world, player_object_id);
    if !in_olympiad_match
        && let Some(res) = world.data.skill_data.get(skill_id, 1).and_then(|s| {
            s.effects.iter().find_map(|e| match e {
                SkillEffect::ResurrectionSpecial {
                    power,
                    hp_percent,
                    mp_percent,
                    cp_percent,
                } => Some((*power, *hp_percent, *mp_percent, *cp_percent)),
                _ => None,
            })
        })
    {
        let (power, hp, mp, cp) = res;
        crate::game_loop::death::revive_request(
            world,
            player_object_id,
            player_object_id,
            power,
            hp,
            mp,
            cp,
            skill_id,
        );
    }
    // The chance to dodge skills is not a normal stat, so it is removed here.
    if let Some(evasions) = world.data.skill_data.get(skill_id, 1).map(|s| {
        s.effects
            .iter()
            .filter_map(|e| match e {
                SkillEffect::SkillEvasion { magic_type, amount } => Some((*magic_type, *amount)),
                _ => None,
            })
            .collect::<Vec<_>>()
    }) && !evasions.is_empty()
        && let Some(mods) = world
            .objects
            .get_component_mut::<StatModifiers>(&player_object_id)
    {
        for (magic_type, amount) in evasions {
            let entry = mods.skill_evasion.entry(magic_type).or_insert(0.0);
            *entry = (*entry - amount).max(0.0);
        }
    }
    let ends_pvp_flag = world.data.skill_data.get(skill_id, 1).is_some_and(|skill| {
        skill
            .effects
            .iter()
            .any(|e| matches!(e, SkillEffect::PvpFlag))
    });
    if ends_pvp_flag {
        crate::game_loop::combat::pvp::update_pvp_flag(world, player_object_id, 0);
    }
    // The victim of the taunt can choose another target again.
    if world
        .data
        .skill_data
        .get(skill_id, 1)
        .is_some_and(|s| s.effects.iter().any(|e| matches!(e, SkillEffect::TargetMe)))
    {
        world
            .objects
            .remove_component::<crate::model::components::combat::LockedTarget>(&player_object_id);
    }
    // The resistances are removed first, while the buff is still there. This is for players
    // and NPCs.
    if let Some(effects) = world
        .data
        .skill_data
        .get(skill_id, buff_level(world, player_object_id, skill_id))
        .map(|s| s.effects.clone())
    {
        for effect in &effects {
            match effect {
                SkillEffect::DefenceTrait { traits } => {
                    remove_defence_traits(world, player_object_id, traits)
                }
                SkillEffect::AttackTrait { traits } => {
                    remove_attack_traits(world, player_object_id, traits)
                }
                _ => {}
            }
        }
    }
    if let Some(skill) = skills::skill_by_id(
        world,
        skill_id,
        buff_level(world, player_object_id, skill_id),
    ) {
        remove_skill_rates(world, player_object_id, &skill);
    }
    // If the buff had no visual effect, there is nothing to update.
    let had_visuals = world
        .objects
        .get_component::<Buffs>(&player_object_id)
        .is_some_and(|b| {
            b.0.iter()
                .any(|x| x.skill_id == skill_id && !x.abnormal_visuals.is_empty())
        });
    // Removes the icon of a healing potion.
    let was_short_buff = world
        .objects
        .get_component::<Buffs>(&player_object_id)
        .is_some_and(|b| {
            b.0.iter()
                .any(|x| x.skill_id == skill_id && crate::network::enter_world::is_short_buff(x))
        });
    fn is_effect(world: &World, object_id: i32, skill_id: i32, effect: u32) -> bool {
        world
            .objects
            .get_component::<Buffs>(&object_id)
            .is_some_and(|b| {
                b.0.iter()
                    .any(|x| x.skill_id == skill_id && x.effect_flags & effect != 0)
            })
    }
    if crate::game_loop::combat::is_npc_oid(player_object_id) {
        // When the fear ends, a monster must decide again at once. Otherwise it would
        // finish its last run first.
        let was_afraid = is_effect(
            world,
            player_object_id,
            skill_id,
            crate::model::skill::effect_flag::FEAR,
        );
        let was_rooted = is_effect(
            world,
            player_object_id,
            skill_id,
            crate::model::skill::effect_flag::ROOTED,
        );
        if let Some(b) = world.objects.get_component_mut::<Buffs>(&player_object_id) {
            b.0.retain(|x| x.skill_id != skill_id);
        }
        if was_afraid
            && let Some(ai) = world
                .objects
                .get_component_mut::<crate::model::npc::NpcAi>(&player_object_id)
            && ai.intention == crate::model::npc::NpcIntention::MoveTo
        {
            ai.intention = crate::model::npc::NpcIntention::Active;
        }
        recompute_npc_buffed_stats(world, player_object_id);
        // Otherwise the client keeps showing the speed of the buff.
        refresh_summon_info(world, player_object_id);
        if was_afraid || was_rooted {
            crate::game_loop::npc::ai::think_now(world, player_object_id);
        }
        return;
    }
    // When the fake death ends, the player stands up.
    let was_fake_dead = is_effect(
        world,
        player_object_id,
        skill_id,
        crate::model::skill::effect_flag::FAKE_DEATH,
    );
    if was_fake_dead {
        stop_fake_death(world, player_object_id);
    }
    crate::game_loop::stats::context::with_stat_ctx(world, player_object_id, |ctx| {
        ctx.remove(skill_id)
    });
    // Without a buff on maximum HP, MP or CP the current value can be too high.
    recompute_max_vitals(world, player_object_id);
    let now = world.tick;
    // Shows the normal stats and speed again.
    crate::game_loop::character::player_info::broadcast_user_info(world, player_object_id);
    if had_visuals {
        refresh_abnormal_visuals(world, player_object_id);
    }
    if let Some(buffs) = world.objects.get_component::<Buffs>(&player_object_id) {
        helpers::send_to_player(
            world,
            player_object_id,
            crate::network::enter_world::abnormal_status_update(buffs, now),
        );
    }
    crate::game_loop::party::show_buffs_to_party(world, player_object_id);
    if was_short_buff {
        helpers::send_to_player(
            world,
            player_object_id,
            crate::network::server_packets::short_buff_status_update(0, 0, 0),
        );
    }
}

/// The MP a fighter toggle takes, by the level of its user, as on official C4
/// (`CSkillEffect_c_mp_by_level`): 5.1 times the base at level 40, 9.9 at 80.
pub(crate) fn mp_consume_per_level(base: f64, level: i32) -> f64 {
    let level = f64::from(level);
    base * ((0.0027 * level.powi(2)) - (0.00002 * level.powi(3)) + (0.0203 * level) + 1.2171)
}
