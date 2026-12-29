use super::apply_block_actions_interrupt;
use super::apply_buff_to_npc;
use super::apply_mute_interrupt;
use super::apply_root_interrupt;
use super::attribute_mod;
use super::buffs_snapshot;
use super::calc_general_trait_bonus;
use super::calc_skill_mastery;
use super::creature_level;
use super::creature_name;
use super::expire_buffs_where;
use super::fear_can_start;
use super::hidden_buffs;
use super::ticks::end_buff;
use super::merge_attack_traits;
use super::merge_defence_traits;
use super::merge_skill_rates;
use super::recompute_max_vitals;
use super::schedule_dam_over_time;
use crate::game_loop::net::broadcast;
use crate::game_loop::space::position::maybe_position;
use crate::game_loop::time::TICKS_PER_SECOND;
use crate::game_loop::{helpers, skills};

use crate::model::components::skills::Buffs;
use crate::model::components::stats::StatModifiers;
use crate::model::Player;
use crate::model::ShotType;
use crate::model::formulas;
use crate::model::skill::Skill;
use crate::model::skill::abnormal::abnormal_type_client_id;
use crate::model::skill::active_buff::ActiveBuff;
use crate::model::skill::effects::SkillEffect;
use crate::network::server_packets;
use crate::scheduler::ScheduledTask;
use crate::world::World;

/// The continuous half of Java `Skill.applyEffects` — everything that turns a
/// cast into one timed `ActiveBuff` on the target — split out from the instant
/// (damage/heal) half above so it can be driven on its own.
///
/// `abnormal_time_override` is Java's `abnormalTime` parameter: `None` uses the
/// skill's own `abnormalTime`, `Some(secs)` overrides it. Buff restore at login
/// is the caller that passes it, mirroring Java `restoreEffects`'
/// `skill.applyEffects(this, this, false, remainingTime)` — the `instant =
/// false` there is exactly why this half has to be separable, since a restored
/// buff must not re-fire the skill's damage or heal.
/// `Grow.onStart` / `Grow.onExit` — swap an NPC's collision cylinder between
/// its template's normal and `grown` measurements.
///
/// Java reads the template on both edges rather than remembering what it
/// replaced, so a mob that grew keeps its *template's* normal size on exit even
/// if something else changed the cylinder meanwhile. Ported as written: it is
/// the same read either way, just a different pair of fields.
///
/// A template with no `grown` values (0.0) is left alone — Java would shrink it
/// to nothing, which is plainly not the intent and which no carrier hits, since
/// every NPC that casts a `Grow` skill declares both.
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

pub(crate) fn apply_continuous_effects(
    world: &mut World,
    caster_oid: i32,
    target_oid: i32,
    skill: &Skill,
    abnormal_time_override: Option<i32>,
) -> bool {
    // Continuous effects → one ActiveBuff on the target (`applyEffects`).
    let buff_effects = skill.stat_modifier_effects();
    // A `DamOverTime` (poison/bleed) debuff has no stat modifier but still
    // lands as a timed buff (for the icon + expiry) whose ticks are armed
    // below — so it must not bail here on an empty `buff_effects`.
    // Any effect whose whole job happens on the periodic tick chain: it carries
    // no stat modifier, but the buff must still land (for the icon, the expiry
    // and — crucially — to keep the tick chain alive, which stops the moment
    // the buff is gone).
    let has_periodic = skill.effects.iter().any(|e| {
        matches!(
            e,
            SkillEffect::DamOverTime { .. }
                | SkillEffect::HealOverTime { .. }
                | SkillEffect::ManaDamOverTime { .. }
                | SkillEffect::ManaHealOverTime { .. }
                | SkillEffect::MpConsumePerLevel { .. }
                | SkillEffect::Relax { .. }
                | SkillEffect::ChameleonRest { .. }
                | SkillEffect::Fear { .. }
                | SkillEffect::FakeDeath { .. }
                | SkillEffect::CallSkillOnActionTime { .. }
        )
    });
    // Blessing of Protection, DefenceTrait (Mental Shield / Resist Shock) and
    // VampiricAttack (Vampiric Rage) likewise carry no `StatModifier` and must
    // still land as a timed buff (their abnormal + duration). That is a
    // statement about the *shape* of their effects, not about coverage: two of
    // the three are fully modelled — `DefenceTrait` merges into
    // `DefenceTraits` further down this function, and `VampiricAttack` pumps
    // `AbsorbDamagePercent`/`VampiricSum`, which `combat::damage`'s
    // `absorb_damage_to_hp` reads. They just do it outside the buff's stat map.
    // Stun/sleep/paralyze/root carry no stat modifier either — their whole
    // mechanic is the abnormal flag — so they must survive this guard too.
    // State-only effects carry no stat modifier: the CC flags, and
    // `BlockAbnormalSlot`'s blocked-type set. Both must survive the
    // empty-effects guard or the buff is dropped whole and never lands.
    let has_state_flag = skill.effect_flags() != 0 || !skill.blocked_abnormals().is_empty();
    let has_iconless_buff = skill.effects.iter().any(|e| {
        matches!(
            e,
            SkillEffect::ProtectionBlessing
                | SkillEffect::ChangeFishingMastery
                | SkillEffect::Debuff
                | SkillEffect::DefenceTrait { .. }
                | SkillEffect::VampiricAttack { .. }
                | SkillEffect::MagicMpCost { .. }
                | SkillEffect::Reuse { .. }
                | SkillEffect::DamageShield { .. }
                | SkillEffect::AttackTrait { .. }
                // `TargetMe` carries no stat modifier and stamps no
                // `effect_flag` — its whole mechanic is the `LockedTarget`
                // component, which `handle_buff_expire` clears. Without this
                // the buff is dropped by the guard, the expiry hook never
                // runs, and the taunt lock becomes **permanent**. Fifth slice
                // caught by this guard; any new modifier-less effect must join
                // one of its three categories.
                | SkillEffect::TargetMe
                // `SkillEvasion` likewise: its contribution lives in a
                // per-magicType map that only `handle_buff_expire` unmerges,
                // so a dropped buff makes the dodge chance permanent.
                | SkillEffect::SkillEvasion { .. }
            // `Lucky` is an empty effect in Java too — `Player.isLucky()` asks
            // whether the buff is *present*, so landing is the whole job.
            | SkillEffect::Lucky
            // `Grow` is modifier-less in the same way: the swell is applied by
            // its `onStart` and undone by `handle_buff_expire`, so a buff
            // dropped by this guard would leave the mob permanently grown.
            // Every real carrier also has a stat half (Might 4028 pumps PAtk),
            // which is why this was survivable — but relying on a *sibling*
            // effect to keep the buff alive is exactly the trap the comments
            // above record, so `Grow` joins the list on its own account.
            | SkillEffect::Grow
            // Its grant is written *after* the buff lands (by `night_stats`),
            // so at guard time it looks modifier-less. Tenth slice caught here.
            | SkillEffect::NightStatModify { .. }
            // The two listener-shaped triggers: Java attaches their listener to
            // the **buff**, and this port finds them by scanning the bearer's
            // buff list, so a dropped buff means the trigger never fires at
            // all. Seventh and eighth slices caught by this guard.
            | SkillEffect::TriggerSkillByDamage { .. }
            | SkillEffect::TriggerSkillByMagicType { .. }
        )
    });
    if buff_effects.is_empty() && !has_periodic && !has_iconless_buff && !has_state_flag {
        return false;
    }

    // CT_0 `Formulas.calcEffectSuccess`, run by `Skill.applyEffects` for
    // every continuous (non-toggle) skill — self-casts included.
    // A restored effect already landed before the logout, so C4 puts it back
    // without a roll (`ReplyLoadAbnormalStatus`, 0x58c970).
    let is_restored = abnormal_time_override.is_some();
    if is_restored {
        if helpers::is_dead(world, target_oid) {
            return false;
        }
    } else if skill.operate_type != crate::model::skill::target::OperateType::Toggle
        && !effect_success(world, caster_oid, target_oid, skill)
    {
        return false;
    }
    // Java `EffectList` only schedules a stop task when the effect's time is
    // positive; a toggle or a 0-`abnormalTime` buff (e.g. Super Haste 7029,
    // `operateType=T`) persists until it's toggled/removed. Model that as a
    // sentinel expiry with no `BuffExpire` schedule, else it would vanish the
    // same tick it lands.
    // `EffectList.addActive`'s blocked-slot gate: a buff whose abnormal type is
    // in the target's blocked set (from a live `BlockAbnormalSlot`) can't land
    // at all. This is what keeps two Prophecies off the same character.
    // "NONE" is the no-abnormal sentinel and is never blockable.
    if skill.abnormal_type != "NONE" {
        let blocked = world
            .objects
            .get_component::<Buffs>(&target_oid)
            .is_some_and(|b| {
                b.0.iter()
                    .any(|x| x.blocked_abnormals.contains(&skill.abnormal_type))
            });
        if blocked {
            return false;
        }
    }
    // `EffectList.addActive` refuses a buff whose slot holder outranks it
    // before any of its `onStart` work runs, so check it before the side
    // effects below; the landing itself re-applies the same rule.
    let max_held = crate::model::player_buffs::max_held_buffs(
        &world.data,
        world.objects.get_component::<StatModifiers>(&target_oid),
    );
    let refused = world
        .objects
        .get_component::<Buffs>(&target_oid)
        .is_some_and(|b| b.refuses(skill) || debuff_holds_out(world, b, skill));
    if refused {
        return false;
    }
    // `EffectList.addActive` then removes what the buff pushes out, its slot
    // holder and the oldest of a full pool, through the full `remove`: their
    // `onExit` (traits, Grow, skill rates…) and END-scope skills run before
    // this buff's `onStart`. Landing them by dropping the row instead left
    // those side effects on the bearer for good.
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

    // `CallSkillOnActionTime.onStart`: strip whatever the bearer holds of the
    // pulsed skill's abnormal type, then block that type for as long as the
    // aura is up (`onExit` unblocks — here the block simply leaves with the
    // buff that carries it). It is what keeps a second knight's aura off an
    // aura holder, and the holder's own pulse off themselves.
    let pulsed_abnormals: Vec<String> = skill
        .effects
        .iter()
        .filter_map(|e| match e {
            SkillEffect::CallSkillOnActionTime {
                skill_id,
                skill_level,
                ..
            } => world
                .data
                .skill_data
                .get(*skill_id, *skill_level)
                .map(|s| s.abnormal_type.clone()),
            _ => None,
        })
        .collect();
    if !pulsed_abnormals.is_empty() {
        expire_buffs_where(world, target_oid, |_, b| {
            pulsed_abnormals.contains(&b.abnormal_type)
        });
    }

    // `Formulas.calcEffectAbnormalTime`, which every `BuffInfo` runs through its
    // constructor:
    //
    // ```java
    // int time = (skill == null) || skill.isPassive() || skill.isToggle() ? -1 : skill.getAbnormalTime();
    // if ((skill != null) && !skill.isStatic() && calcSkillMastery(caster, skill)) time *= 2;
    // ```
    //
    // **A Skill Mastery proc doubles the duration.** This is a second, wholly
    // independent roll from the one `apply_reuse` makes to collapse the
    // cooldown, and — unlike that one — it is *not* gated to `operateType A1`:
    // Java excludes only static skills here. So an Eva's Saint who learns Skill
    // Mastery (331, level 77) rolls it on every buff they land and sometimes
    // gets twice the duration, which is the whole reason the skill is worth
    // 11 M SP to a healer. `magic_type == 2` is `isStatic()`.
    //
    // The passive/toggle `-1` branch is shape, not behaviour: no toggle on this
    // dist declares an `abnormalTime`, so it is already 0 → permanent.
    let mastered = skill.magic_type != 2 && calc_skill_mastery(world, caster_oid, skill);
    let base_abnormal_time = if mastered {
        skill.abnormal_time * 2
    } else {
        skill.abnormal_time
    };
    // Java `BuffInfo.setAbnormalTime` is applied only for a *positive* override
    // ("if equal or lesser than zero will be ignored"), so a bad stored value
    // falls back to the skill's own duration rather than making the buff permanent.
    // It also lands *after* the constructor, so an override beats the doubling.
    let abnormal_time = abnormal_time_override
        .filter(|&t| t > 0)
        .unwrap_or(base_abnormal_time);
    let permanent = abnormal_time <= 0;
    let expires_at_tick = if permanent {
        u64::MAX
    } else {
        world.tick + abnormal_time as u64 * 10
    };
    let buff = ActiveBuff {
        skill_id: skill.id,
        skill_level: skill.level,
        abnormal_type_client_id: abnormal_type_client_id(&skill.abnormal_type),
        abnormal_type: skill.abnormal_type.clone(),
        abnormal_level: skill.abnormal_level,
        slot: skill.buff_slot(),
        expires_at_tick,
        // `BuffInfo.isDisplayedForEffected()`. A self-continuous skill that
        // also has `<selfEffects>` shows no icon to anyone but the caster.
        displayed: !skill.self_continuous
            || caster_oid == target_oid
            || skill.self_effects.is_empty(),
        passive: false,
        effect_flags: landing_effect_flags(world, target_oid, skill),
        blocked_abnormals: [skill.blocked_abnormals(), pulsed_abnormals].concat(),
        abnormal_visuals: skill.abnormal_visuals.clone(),
        effects: buff_effects,
        instance_id: world.next_buff_instance_id,
        landed_at_tick: world.tick,
    };
    world.next_buff_instance_id += 1;
    let buff_instance_id = buff.instance_id;

    // Java's `ACTIVE_KNOCKBACKS`: a creature already held down by one
    // knock-down is not thrown again by another. A buff this skill is about to
    // replace does not count — Java exits it (clearing the entry) before the
    // new one starts.
    //
    // The set is static and only `onExit` clears it, so in Java the *instant*
    // push — which has no exit — marks its victim for the life of the server
    // and can never move them twice. That half is a leak, not a rule, and is
    // not reproduced: an instant push is never guarded here.
    let knocked_down = buffs_snapshot(world, target_oid, |b| {
        let replaced = if skill.abnormal_type == "NONE" {
            b.skill_id == skill.id
        } else {
            b.abnormal_type == skill.abnormal_type
        };
        (!replaced).then_some((b.skill_id, b.skill_level))
    })
    .into_iter()
    .any(|(id, level)| {
        world.data.skill_data.get(id, level).is_some_and(|s| {
            s.effects.iter().any(|e| {
                matches!(
                    e,
                    SkillEffect::KnockBack {
                        knock_down: true,
                        ..
                    }
                )
            })
        })
    });

    // `DefenceTrait.onStart` — merge the buff's per-trait resistances. Done
    // here, above the NPC/player split, because a resisted mob is as real as a
    // resisted player.
    for effect in &skill.effects {
        match effect {
            SkillEffect::DefenceTrait { traits } => merge_defence_traits(world, target_oid, traits),
            // `AttackTrait.onStart` — the attacker-side twin. Note it merges
            // onto the **effected**, which for these self-buffs is the caster.
            SkillEffect::AttackTrait { traits } => merge_attack_traits(world, target_oid, traits),
            // `Grow.onStart` — `setCollisionHeight/Radius(getTemplate()
            // .getCollision*Grown())`, NPCs only.
            SkillEffect::Grow => set_collision_grown(world, target_oid, true),
            // `KnockBack.continuousInstant` — the knock-down push. The
            // `startParalyze()` beside it is the `BLOCK_ACTIONS` interrupt the
            // landed buff triggers below.
            SkillEffect::KnockBack {
                distance,
                knock_down: true,
                fly_type,
            } if !knocked_down => {
                super::knock_back(world, caster_oid, target_oid, *distance, true, *fly_type);
            }
            _ => {}
        }
    }
    // `MagicMpCost.onStart` / `Reuse.onStart` — same place, same reasoning.
    merge_skill_rates(world, target_oid, skill);

    // NPC target: buffs modify the mob's server-side stats. There are no buff
    // icons, because those are self-only.
    if crate::game_loop::combat::is_npc_oid(target_oid) {
        if !apply_buff_to_npc(world, target_oid, buff) {
            return false;
        }
        schedule_dam_over_time(world, caster_oid, target_oid, skill, buff_instance_id);
        if skill.effect_flags() & crate::model::skill::effect_flag::BLOCK_ACTIONS != 0 {
            apply_block_actions_interrupt(world, target_oid);
        }
        apply_root_interrupt(world, target_oid, skill);
        apply_mute_interrupt(world, target_oid, skill);
        if !permanent {
            world.scheduler.schedule(
                expires_at_tick,
                ScheduledTask::BuffExpire {
                    player_object_id: target_oid,
                    skill_id: skill.id,
                },
            );
        }
        // The NPC branch is the *success* tail, not a guard: the buff was
        // applied, so an `onStart` side effect keyed on landing (the DoT
        // magic-crit burst) is due.
        return true;
    }
    {
        // A target missing any of the seven components can't hold a buff, which
        // is the same "didn't land" answer a refusal gives.
        let landed = crate::game_loop::stats::context::with_stat_ctx(world, target_oid, |ctx| {
            ctx.apply(buff)
        })
        .unwrap_or(false);
        // A refused buff (a same-type buff of equal/higher level is already up)
        // changes nothing — don't schedule its expiry (a stale `BuffExpire` on a
        // shared skill id would drop the surviving buff early) or rebroadcast.
        if !landed {
            return false;
        }
        schedule_dam_over_time(world, caster_oid, target_oid, skill, buff_instance_id);
        if !permanent {
            world.scheduler.schedule(
                expires_at_tick,
                ScheduledTask::BuffExpire {
                    player_object_id: target_oid,
                    skill_id: skill.id,
                },
            );
        }
        let now = world.tick;
        if let Some(buffs) = world.objects.get_component::<Buffs>(&target_oid) {
            helpers::send_to_player(
                world,
                target_oid,
                crate::network::enter_world::abnormal_status_update(buffs, now),
            );
            // CT_0 `EffectList.shortBuffStatusUpdate(info)` for a healing
            // potion.
            if let Some(potion) = buffs
                .0
                .iter()
                .find(|b| b.skill_id == skill.id && crate::network::enter_world::is_short_buff(b))
            {
                let remaining_secs = if potion.expires_at_tick == u64::MAX {
                    -1
                } else {
                    (potion.expires_at_tick.saturating_sub(now) / 10) as i32
                };
                helpers::send_to_player(
                    world,
                    target_oid,
                    crate::network::server_packets::short_buff_status_update(
                        potion.skill_id,
                        potion.skill_level,
                        remaining_secs,
                    ),
                );
            }
        }
        // Max HP/MP/CP live on a separate path from `recalculate_stats`; fold
        // the buff's MaxHp/MaxMp/MaxCp modifiers into them too (e.g. a +MP buff).
        recompute_max_vitals(world, target_oid);
        if skill.effect_flags() & crate::model::skill::effect_flag::BLOCK_ACTIONS != 0 {
            apply_block_actions_interrupt(world, target_oid);
        }
        apply_root_interrupt(world, target_oid, skill);
        apply_mute_interrupt(world, target_oid, skill);
        // A stat buff changed pAtk/pDef/speed/…; Java's `recalculateStats(true)`
        // follows with `broadcastUserInfo()`. Without this the client shows the
        // buff icon but never the changed stats or movement speed (and other
        // players never see the speed change).
        crate::game_loop::character::player_info::broadcast_user_info(world, target_oid);
        // Java pushes the visual set only from `startAbnormalVisualEffect` /
        // `stopAbnormalVisualEffect`, i.e. only when the set actually changed —
        // not on every buff. A skill with no `<abnormalVisualEffect>` can't have
        // changed anything, so it sends nothing.
        if !skill.abnormal_visuals.is_empty() {
            refresh_abnormal_visuals(world, target_oid);
        }
    }
    true
}

/// Java `Player.restoreEffects` (buff half): re-apply the buffs a character was
/// carrying at logout, each with the remaining time that was stored — the
/// countdown resumes where it stopped rather than accounting for the time spent
/// offline, which is what makes an hour-long buff still an hour long after an
/// overnight logout.
///
/// Runs after the character is spawned, since applying a buff touches the live
/// stat/scheduler/packet paths. Each row goes through
/// [`apply_continuous_effects`] with the stored duration as Java's custom
/// `abnormalTime`, self-cast (`effector == effected`, matching Java's
/// `applyEffects(this, this, …)`), which also means the debuff resist roll is
/// skipped — a debuff that was up at logout comes back rather than getting a
/// second chance to be resisted.
///
/// A row whose skill no longer exists (datapack change, skill removed) is
/// dropped silently, like Java's `skill == null` continue.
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

/// Push the creature's current abnormal-visual set to their **own** client —
/// on Interlude that is a `UserInfo` (the masks ride in it). The set other
/// people see rides the `CharInfo` that `broadcast_user_info` already sends.
pub(crate) fn refresh_abnormal_visuals(world: &World, object_id: i32) {
    if helpers::client_for_player(world, object_id).is_none() {
        return;
    }
    crate::game_loop::character::player_info::send_user_info(world, object_id);
}

/// `broadcastPacket(new ChangeWaitType(creature, moveType))` — the fake-death
/// pose, sent to observers **and** the player themselves (Java's `Player`
/// override makes `broadcastPacket` include self).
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

/// The flags a landing effect gives its bearer. A raid boss is not feared. A
/// fake death fools every monster or none: the official C4 server rolls once
/// per use (`BroadcastWaitType`, 0x4eb590), CT_0 once per monster.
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

/// `Creature.stopFakeDeath` — get back up: tell every client to end the pose
/// and re-`Revive` the body (Java sends both, with a comment about a client
/// quirk that needs the second one).
///
/// Monsters then ignore the player for three seconds, unless he attacks or
/// casts, and he cannot feign death again meanwhile (aCis `setRecentFakeDeath`).
pub(crate) fn stop_fake_death(world: &mut World, object_id: i32) {
    if let Some(player) = world.objects.get_component_mut::<Player>(&object_id) {
        player.stood_up_from_fake_death_until_tick = world.tick + UNNOTICED_AFTER_FAKE_DEATH_TICKS;
    }
    broadcast_change_wait_type(world, object_id, server_packets::wait_type::STOP_FAKEDEATH);
    let pkt = server_packets::revive(object_id);
    broadcast::broadcast_including_self(world, object_id, &pkt);
}

/// CT_0 `Formulas.calcEffectSuccess(attacker, target, skill)` — the landing
/// gate of a continuous skill, messages included:
///
/// - a debuff on a `DEBUFF_IMMUNITY` target is refused with
///   `S1_HAS_RESISTED_YOUR_S2`; another's buff on a `BUFF_IMMUNITY` target is
///   refused silently;
/// - `activateRate == -1` or `<basicProperty>NONE` land outright;
/// - otherwise `baseMod = (mLvl − tLvl + 3)·lvlBonusRate + activateRate + 30
///   − target's <basicProperty> stat`, times the element, trait, magic-attack
///   and `DEBUFF_VULN` terms, clamped to [Min, Max]AbnormalStateSuccessRate
///   (0 / 95), and resisted when `finalRate <= Rnd.get(100)`.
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
    // `BUFF_VULN` has no source on this dist.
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

/// `DebuffOverridesBuff`: a buff cannot replace a debuff of its abnormal type
/// at the same abnormal level (CT_0 `EffectList.addActive`).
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
