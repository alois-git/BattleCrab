use super::attacker_display_name;
use super::is_npc_oid;
use super::refresh_attack_stance;
use crate::game_loop::net::broadcast;
use crate::game_loop::npc::ai::hit_response;
use crate::game_loop::skills::cast::break_cast;
use crate::game_loop::space::position;
use crate::game_loop::{helpers, npc};
use crate::model::components::combat::Casting;
use crate::model::components::stats::PlayerVitals;
use crate::model::components::stats::Speeds;
use crate::model::components::stats::Vitals;
use crate::model::formulas;
use crate::model::npc::NpcAi;
use crate::model::npc::NpcIntention;
use crate::model::npc::{AggroList, Npc};
use crate::model::stats::{BaseStat, Stat};
use crate::network::server_packets;
use crate::network::server_packets::SmParam;
use crate::network::server_packets::sm_ids;
use crate::world::World;

/// `magic_type` of a physical skill. 1 is magic, 2 a static skill such as a
/// scroll of escape.
const PHYSICAL_SKILL_MAGIC_TYPE: i32 = 0;

/// Damage application shared by auto-attacks and skill hits: route to the
/// right victim kind, waking NPC AI / breaking player casts / killing at 0 HP.
/// `is_dot` is Java `CreatureStatus.reduceHp`'s `isDOT` — the one exemption
/// from `HP_BLOCK` (Celestial Shield, …).
///
/// `skill_magic` is `None` for an auto-attack and `Some(is_magic)` for a skill
/// hit. CT_0 `Creature.onHitTimer` — the auto-attack hit only — wraps the HP
/// reduction with the target's **damage reflect** and the attacker's
/// **vampiric absorb**; skill damage gets neither.
pub(crate) fn apply_attack_damage(
    world: &mut World,
    attacker: i32,
    target: i32,
    damage: f64,
    is_dot: bool,
    skill_magic: Option<bool>,
) {
    let on_hit = skill_magic.is_none() && !is_dot && damage > 0.0;
    let is_bow = on_hit
        && super::ranged::is_ranged(
            super::ranged::equipped_weapon_type(world, attacker).unwrap_or_default(),
        );
    let reflected = if on_hit && !is_bow {
        reflected_damage(world, attacker, target, damage)
    } else {
        0.0
    };
    apply_physical_damage(
        world,
        attacker,
        target,
        damage,
        is_dot,
        skill_magic.is_some(),
    );
    if reflected > 0.0 {
        apply_physical_damage(world, target, attacker, reflected, false, false);
    }
    if on_hit && !is_bow {
        absorb_damage(world, attacker, damage);
    }
    crate::game_loop::servitor::tamed_beast::on_owner_attacked(world, target, attacker);
    // Java `OnCreatureDamageReceived`, fired from `reduceCurrentHp` alongside
    // `OnCreatureDamageDealt` — so unlike the attack-side twin (which the
    // autoattack path fires, since `allowSkillAttack` defaults false) this one
    // sees **skill damage too**. `TriggerSkillByDamage` listens on it.
    crate::game_loop::skills::effects::fire_damage_received_triggers(
        world,
        target,
        attacker,
        damage as i32,
        is_dot,
    );
}

/// CT_0 `Creature.onHitTimer`'s absorb block: `ABSORB_DAMAGE_PERCENT` (and
/// `ABSORB_MANA_DAMAGE_PERCENT`) of the hit, truncated, capped by the
/// attacker's missing recoverable HP (MP). No chance roll, no PvP gate.
fn absorb_damage(world: &mut World, attacker: i32, damage: f64) {
    use crate::model::stats::Stat;
    let Some(v) = world.objects.get_component::<Vitals>(&attacker).copied() else {
        return;
    };
    let hp_percent = helpers::stat_value(world, attacker, Stat::AbsorbDamagePercent, 0.0);
    if hp_percent > 0.0 {
        let recoverable = crate::game_loop::skills::effects::max_recoverable(
            world,
            attacker,
            Stat::MaxRecoverableHp,
            v.max_hp as f64,
        );
        let max_can_absorb = (recoverable - v.cur_hp).trunc();
        let absorbed = ((hp_percent / 100.0) * damage).trunc().min(max_can_absorb);
        if absorbed > 0.0 {
            helpers::absorb_into_hp(world, attacker, absorbed);
        }
    }
    let mp_percent = helpers::stat_value(world, attacker, Stat::AbsorbManaDamagePercent, 0.0);
    if mp_percent > 0.0 {
        let max_can_absorb = (v.max_mp as f64 - v.cur_mp).trunc();
        let absorbed = ((mp_percent / 100.0) * damage).trunc().min(max_can_absorb);
        if absorbed > 0.0
            && let Some(vm) = world.objects.get_component_mut::<Vitals>(&attacker)
        {
            vm.cur_mp = (vm.cur_mp + absorbed).min(vm.max_mp as f64);
        }
    }
    if hp_percent > 0.0 || mp_percent > 0.0 {
        crate::game_loop::skills::effects::broadcast_vitals(world, attacker);
    }
}

/// CT_0 `Creature.onHitTimer`'s reflect block: unless the target is
/// invulnerable, or a raid hit by a player more than 8 levels above it,
/// `(int)(REFLECT_DAMAGE_PERCENT / 100 · damage)` capped at the target's
/// max HP comes back at the attacker.
pub(crate) fn reflected_damage(world: &World, attacker: i32, target: i32, damage: f64) -> f64 {
    use crate::model::stats::Stat;
    if helpers::is_dead(world, target)
        || crate::game_loop::skills::abnormal::is_hp_blocked(world, target)
        || world
            .objects
            .get_component::<crate::model::components::player::AdminFlags>(&target)
            .is_some_and(|f| f.invul)
    {
        return 0.0;
    }
    if npc::is_raid_npc(world, target) && !is_npc_oid(attacker) {
        let attacker_level = helpers::level_of(world, attacker).unwrap_or(0);
        let target_level = helpers::level_of(world, target).unwrap_or(0);
        if attacker_level > target_level + 8 {
            return 0.0;
        }
    }
    let percent = helpers::stat_value(world, target, Stat::ReflectDamagePercent, 0.0);
    if percent <= 0.0 {
        return 0.0;
    }
    let max_hp = world
        .objects
        .get_component::<Vitals>(&target)
        .map(|v| v.max_hp as f64)
        .unwrap_or(0.0);
    ((percent / 100.0) * damage).trunc().min(max_hp)
}

/// `from_skill` is Java's `skill != null` at the `reduceCurrentHp` call — the
/// discriminator `Attackable.reduceCurrentHp` uses to decide whether the
/// attacker's `HATE_ATTACK` scales the hate generated. Reflect and zone damage
/// pass `false`: Java hands `null` for the skill on both paths.
pub(crate) fn apply_physical_damage(
    world: &mut World,
    attacker: i32,
    target: i32,
    damage: f64,
    is_dot: bool,
    from_skill: bool,
) {
    if !is_dot && crate::game_loop::abnormal::is_hp_blocked(world, target) {
        return;
    }
    if is_npc_oid(target) {
        // `CreatureStatus.reduceHp`: `if (!isDOT && !isHPConsumption) { if
        // (awake) creature.stopEffectsOnDamage(); … }` — a slept mob wakes on
        // the first blow, but a DoT tick alone will not rouse it. (The player
        // twin below is deliberately *not* DoT-gated; see there.)
        //
        // Java's `awake` is `(skill == null) || !skill.isToggle()`. No ported
        // damage source is a toggle — the toggles that cost HP drain `Vitals`
        // directly as `isHPConsumption`, which never reaches this path — so it
        // is always true here and is not threaded through.
        //
        // The same method rolls the stun break, for every creature.
        if !is_dot {
            crate::game_loop::skills::effects::stop_effects_on_damage(world, target);
            crate::game_loop::skills::effects::try_break_stun(world, target);
        }
        // `skill_magic.is_none()` is Java's `skill == null` — the *auto-attack*
        // discriminator `Attackable.reduceCurrentHp` uses to decide whether
        // `HATE_ATTACK` applies (G34 S4).
        let cause = match (is_dot, from_skill) {
            (true, _) => DamageCause::OverTime,
            (false, true) => DamageCause::Skill,
            (false, false) => DamageCause::AutoAttack,
        };
        npc_lose_hp(world, target, attacker, damage, cause);
    } else {
        // `Creature.reduceCurrentHp`: `if (isPlayer() && isFakeDeath() &&
        // Config.FAKE_DEATH_DAMAGE_STAND && amount > 0) stopFakeDeath(true)`.
        // With the key off a rogue could feign death and soak a whole fight
        // from the floor, which is why this dist turns it on.
        if damage > 0.0 && world.cfg.character.fake_death_damage_stand {
            crate::game_loop::skills::effects::break_fake_death_on_damage(world, target);
        }
        // `PlayerStatus.reduceHp`: `if (!isDOT) { if (calcStunBreak(...))
        // stopStunning(true); }` — a hit can shake a stun off. DoT ticks are
        // excluded, so a poison cannot free you.
        if !is_dot {
            crate::game_loop::skills::effects::try_break_stun(world, target);
        }
        player_receive_damage(world, target, attacker, damage);
    }
    if !is_dot {
        roll_cast_interruption(world, attacker, target, damage);
    }
}

/// A hit may interrupt the spell its target is casting, as on the official C4
/// server (`CSkillAction2::OnDamaged`). Players, summons, monsters and raid
/// bosses are all concerned. A physical skill is never interrupted, nor is a
/// spell that has already launched.
fn roll_cast_interruption(world: &mut World, attacker: i32, target: i32, damage: f64) {
    if !world.cfg.character.alt_game_cancel_cast
        || damage <= 0.0
        || attacker == target
        || helpers::is_dead(world, target)
        || is_unharmed_by_hits(world, target)
    {
        return;
    }
    let casts_a_spell = world
        .objects
        .get_component::<Casting>(&target)
        .filter(|cast| !cast.0.launched)
        .and_then(|cast| {
            world.data.skill_data.get_enchanted(
                cast.0.skill_id,
                cast.0.skill_level,
                cast.0.skill_sub_level,
            )
        })
        .is_some_and(|skill| skill.magic_type != PHYSICAL_SKILL_MAGIC_TYPE);
    if !casts_a_spell {
        return;
    }
    let max_hp = world
        .objects
        .get_component::<Vitals>(&target)
        .map_or(0, |v| v.max_hp);
    let chance_percent = formulas::progression::cast_interruption_chance_percent(
        &formulas::progression::HitOnCaster {
            damage,
            caster_max_hp: f64::from(max_hp),
            caster_level: helpers::level_of(world, target).unwrap_or(1),
            caster_men: crate::game_loop::skills::effects::base_stat(world, target, BaseStat::Men),
            attacker_level: helpers::level_of(world, attacker).unwrap_or(1),
            cancel_damage_add: helpers::stat_add(world, target, Stat::AttackCancel),
            cancel_damage_factor: helpers::stat_mul(world, target, Stat::AttackCancel),
        },
    );
    if world.roll(100) < chance_percent {
        break_cast(world, target);
    }
}

/// `//invul`, or a summon whose owner is still protected after entering the
/// world.
fn is_unharmed_by_hits(world: &World, object_id: i32) -> bool {
    world
        .objects
        .get_component::<crate::model::components::player::AdminFlags>(&object_id)
        .is_some_and(|flags| flags.invul)
        || crate::game_loop::servitor::owner_of(world, object_id)
            .is_some_and(|owner| super::spawn_protection::is_protected(world, owner))
}

/// `Attackable.reduceCurrentHp` → `addDamage`/`addDamageHate` + the
/// `onEvtAttacked` AI reaction, then the HP cut and `doDie`.
pub(crate) fn npc_receive_damage(
    world: &mut World,
    npc_oid: i32,
    attacker_oid: i32,
    damage: f64,
    auto_attack: bool,
) {
    let cause = if auto_attack {
        DamageCause::AutoAttack
    } else {
        DamageCause::Skill
    };
    npc_lose_hp(world, npc_oid, attacker_oid, damage, cause);
}

#[derive(Clone, Copy, PartialEq)]
enum DamageCause {
    AutoAttack,
    Skill,
    /// Poison and bleeding. They count for the reward but provoke nobody.
    OverTime,
}

fn npc_lose_hp(
    world: &mut World,
    npc_oid: i32,
    attacker_oid: i32,
    damage: f64,
    cause: DamageCause,
) {
    let provokes = cause != DamageCause::OverTime;
    if helpers::is_dead(world, npc_oid) {
        return;
    }
    // `Summon.isInvul() = super.isInvul() || _owner.isSpawnProtected()`: while
    // a character is inside their entry grace period their *servitor* is
    // genuinely invulnerable — an asymmetry with the owner, who is only
    // ignored by monsters. Nothing else in the port makes an NPC invulnerable
    // through its owner, so the check lives here rather than in a shared
    // predicate.
    if crate::game_loop::servitor::owner_of(world, npc_oid)
        .is_some_and(|owner| super::spawn_protection::is_protected(world, owner))
    {
        return;
    }
    // `ai/others/Servitors/SinEater`'s `ON_CREATURE_ATTACKED` bark (a no-op for
    // every other NPC).
    crate::scripts::sin_eater::on_attacked(world, npc_oid);
    // `SiegeFlagStatus.reduceHp` — an advanced HQ takes half. **Deliberately
    // not** Java's arithmetic, which omits an `else` and so applies `value/2`
    // *and* `value` for 1.5x; see `AdvancedHeadquarter` and
    // docs/CUSTOM_DIST_DEVIATIONS.md.
    let damage = if world
        .objects
        .has_component::<crate::model::components::player::AdvancedHeadquarter>(&npc_oid)
    {
        damage / 2.0
    } else {
        damage
    };
    if !world.objects.has_component::<Npc>(&npc_oid) {
        return;
    }
    let now = world.tick;
    // Resolved before the component borrow below. `CHAMPION_HP == 0` disables
    // the division in Java (the `!= 0` guard), so it maps to a ×1 divisor.
    let champion_divisor = {
        let cfg = &world.cfg.champion;
        let is_champion = cfg.enable
            && world
                .objects
                .get_component::<Npc>(&npc_oid)
                .is_some_and(|n| n.champion);
        if is_champion && cfg.hp != 0 {
            cfg.hp as f64
        } else {
            1.0
        }
    };

    let hate_attack_mul = if cause == DamageCause::AutoAttack {
        helpers::stat_mul(world, attacker_oid, crate::model::stats::Stat::HateAttack)
    } else {
        1.0
    };
    let mut became_running = false;
    let mut died = false;
    // `SummonAI.onEvtAttacked` — an **owned summon** is not an `Attackable` in
    // Java and does not retaliate on its own. It reacts only in the
    // `ServitorMode` "defending" stance (`_isDefending`, action 1104); the
    // passive stance runs `avoidAttack` instead, which merely sidesteps.
    //
    // SKIP(census): the sidestep. `avoidAttack` sets `_startAvoid`, and the
    // summon shuffles a few units away on the next AI run — cosmetic movement
    // with no combat consequence, and the port has no avoid state to hang it
    // on.
    //
    // Java's `defendAttack` also declines when the attacker *is* the owner, so
    // a stray AoE from its own master cannot turn a summon on them.
    let summon_retaliates = match world
        .objects
        .get_component::<crate::model::components::summons::ServitorOf>(&npc_oid)
    {
        Some(link) => link.defending && link.owner_object_id != attacker_oid,
        None => true,
    };
    // CT_0 `setInvul`: the hit still counts for hate and scripts, only the HP
    // stays.
    let is_invulnerable = world
        .objects
        .get_component::<crate::model::components::player::AdminFlags>(&npc_oid)
        .is_some_and(|flags| flags.invul);
    // `AttackableAI.onEvtAttacked`: an NPC whose core AI a script disabled
    // still hates and runs, but does not turn on its attacker.
    let core_ai_disabled = npc::core_ai_disabled(world, npc_oid);
    // `addDamage`: hate = damage·100 / (level + 7).
    //
    // `Attackable.reduceCurrentHp` then scales it by the attacker's
    // `HATE_ATTACK` — but **only when `skill == null`**, i.e. for an
    // auto-attack. A skill's hate is deliberately not amplified, which is
    // why Sword/Blunt Weapon Mastery (217) helps a tank hold aggro through
    // ordinary swings and does nothing for their taunts.
    let hate = hit_response::hate_of_hit(world, npc_oid, attacker_oid, damage) * hate_attack_mul;
    let previous_target = world
        .objects
        .get_component::<AggroList>(&npc_oid)
        .and_then(AggroList::most_hated);
    let mut is_woken = false;
    let (cur_hp, max_hp) = {
        let Some((mut aggro, mut ai, mut vitals, mut speeds)) =
            world
                .objects
                .get_many_mut::<(&mut AggroList, &mut NpcAi, &mut Vitals, &mut Speeds)>(&npc_oid)
        else {
            return;
        };
        // The damage tally is kept either way — it is what `doDie` reads to
        // decide who gets the kill credit, and that is true of a summon that
        // never fought back.
        let entry = aggro.0.entry(attacker_oid).or_default();
        entry.damage += damage;
        if summon_retaliates && provokes {
            entry.hate += hate;
            if ai.global_aggro < 0 {
                ai.global_aggro = 0;
            }
            ai.attack_timeout_tick = now + ATTACK_TIMEOUT_TICKS;
            if !speeds.running {
                speeds.running = true;
                became_running = true;
            }
            if !core_ai_disabled && !ai.is_retreating() {
                is_woken = ai.intention != NpcIntention::Attack;
                ai.intention = NpcIntention::Attack;
            }
        }

        // `Creature.reduceCurrentHp`'s champion arm: the hit is divided by
        // `ChampionHp` — Java models a champion's bulk as damage reduction,
        // **not** as a bigger HP pool, so the health bar still reads 100 % and
        // the mob simply takes ten times as many swings to fall. Hate above is
        // deliberately computed from the *undivided* damage, as in Java, where
        // `Attackable.reduceCurrentHp` calls `addDamageHate` before delegating
        // the HP cut to `super`.
        if !is_invulnerable {
            vitals.cur_hp -= damage / champion_divisor;
        }
        if vitals.cur_hp <= 0.0 {
            vitals.cur_hp = 0.0;
            died = true;
        }
        (vitals.cur_hp as i32, vitals.max_hp)
    };
    if !died {
        crate::game_loop::npc::bosses::combat::slow_strider_rider(world, npc_oid, attacker_oid);
    }
    // The hit that brings the curse still counts, so this comes after the damage.
    crate::game_loop::raid_curse::on_raid_attacked(world, npc_oid, attacker_oid);
    if !died && provokes {
        crate::game_loop::safe_spots::on_hit(world, npc_oid, attacker_oid, hate);
        if is_woken {
            npc::ai::answer_attack_soon(world, npc_oid);
        }
    }
    if provokes {
        hit_response::on_monster_hit(
            world,
            &hit_response::Hit {
                victim: npc_oid,
                attacker: attacker_oid,
                damage,
                victims_target: previous_target,
                is_deadly: died,
            },
        );
    }

    // Same method's loot-privilege block: a big-enough command channel claims
    // (or refreshes) raid looting rights with this hit.
    crate::game_loop::party::command_channel::on_raid_attacked_loot_rights(
        world,
        npc_oid,
        attacker_oid,
    );

    let is_skill = world.quest_attack_skill.is_some();
    crate::game_loop::seven_signs::festival::monsters::on_attacked(world, npc_oid, attacker_oid, is_skill);

    // Quest `onAttack` (Java `addAttackId` scripts, notified from
    // `Attackable.reduceCurrentHp` before any death processing). The acting
    // player is the attacker itself, or — for a servitor/pet blow, Java's
    // `isSummon` branch — its owner.
    let quest_attacker = if world
        .objects
        .has_component::<crate::model::Player>(&attacker_oid)
    {
        Some((attacker_oid, false))
    } else {
        crate::game_loop::servitor::owner_of(world, attacker_oid).map(|owner| (owner, true))
    };
    if let Some((player_oid, is_summon)) = quest_attacker {
        let npc_id = npc::npc_id_of(world, npc_oid).unwrap_or(0);
        let skill_id = world.quest_attack_skill;
        crate::game_loop::quests::notify_attack_with_damage(
            world, player_oid, npc_oid, npc_id, skill_id, is_summon, damage,
        );
    }
    let Some(region) = position::region_cell_of(world, npc_oid) else {
        return;
    };

    if became_running {
        broadcast::broadcast_near_region_in(
            world,
            region,
            helpers::instance_of(world, npc_oid),
            &server_packets::change_move_type(npc_oid, true),
        );
    }
    if died {
        npc::npc_do_die(world, npc_oid, attacker_oid);
        return;
    }
    // `broadcastStatusUpdate` — the HP bar for everyone targeting it.
    broadcast::broadcast_near_region_in(
        world,
        region,
        helpers::instance_of(world, npc_oid),
        &server_packets::status_update(
            npc_oid,
            &[
                (server_packets::status_update_type::MAX_HP, max_hp),
                (server_packets::status_update_type::CUR_HP, cur_hp),
            ],
        ),
    );
}

/// `AttackableAI.MAX_ATTACK_TIMEOUT`: 1200 game ticks (120 s) without combat
/// activity against the target ends the chase.
pub(crate) const ATTACK_TIMEOUT_TICKS: u64 = 1200;

/// `AI.notifyEvent(EVT_ATTACKED, attacker)` → `AttackableAI.onEvtAttacked`
/// with no HP change: the aggro/wake half of `npc_receive_damage`, used by
/// non-damaging offensive effects (Spoil). `addDamageHate(attacker, 0, 1)`
/// (hate += 1), reset the calm-after-spawn counter, arm the timeout, run, and
/// switch to the attack intention. No StatusUpdate — HP didn't move.
pub(crate) fn npc_wake_on_attacked(world: &mut World, npc_oid: i32, attacker_oid: i32) {
    if helpers::is_dead(world, npc_oid) {
        return;
    }
    // `Attackable.addDamageHate` → `MinionList.onAssist`: hitting one member of
    // a pack pulls in the leader and the rest of the escort.
    npc::minions::on_assist(world, npc_oid, attacker_oid);
    let now = world.tick;
    let core_ai_disabled = npc::core_ai_disabled(world, npc_oid);
    let (became_running, is_woken) = {
        let Some((mut aggro, mut ai, mut speeds)) =
            world
                .objects
                .get_many_mut::<(&mut AggroList, &mut NpcAi, &mut Speeds)>(&npc_oid)
        else {
            return;
        };
        aggro.0.entry(attacker_oid).or_default().hate += 1.0;
        if ai.global_aggro < 0 {
            ai.global_aggro = 0;
        }
        ai.attack_timeout_tick = now + ATTACK_TIMEOUT_TICKS;
        let is_woken =
            !core_ai_disabled && !ai.is_retreating() && ai.intention != NpcIntention::Attack;
        if is_woken {
            ai.intention = NpcIntention::Attack;
        }
        let was_running = speeds.running;
        speeds.running = true;
        (!was_running, is_woken)
    };
    if is_woken {
        npc::ai::answer_attack_soon(world, npc_oid);
    }
    if became_running && let Some(region) = position::region_cell_of(world, npc_oid) {
        broadcast::broadcast_near_region_in(
            world,
            region,
            helpers::instance_of(world, npc_oid),
            &server_packets::change_move_type(npc_oid, true),
        );
    }
}

/// `PlayerStatus.reduceHp` for a physical hit: CP absorbs first only against
/// playable attackers (mobs bite straight into HP), 0 HP → `doDie`.
/// `PlayerStatus.reduceHp`'s `TRANSFER_DAMAGE_SUMMON_PERCENT` block — returns
/// the damage left for the owner after the servitor's share.
///
/// Java's three guards all matter: there must *be* a first servitor, it must be
/// within 1000 units, and the transfer is clamped to `currentHp - 1` so Transfer
/// Pain can never kill the pet it is protecting you with.
fn transfer_damage_to_servitor(
    world: &mut World,
    player_oid: i32,
    attacker_oid: i32,
    damage: f64,
) -> f64 {
    let percent = helpers::stat_add(
        world,
        player_oid,
        crate::model::stats::Stat::TransferDamageSummonPercent,
    );
    if percent <= 0.0 {
        return damage;
    }
    let Some(servitor) = crate::game_loop::servitor::servitor_of(world, player_oid) else {
        return damage;
    };
    if !crate::geo::distance::within_3d(world, player_oid, servitor, 1000.0) {
        return damage;
    }
    // Java truncates to int on both sides before dividing.
    let mut transferred = ((damage as i32) * (percent as i32)) as f64 / 100.0;
    let servitor_hp = world
        .objects
        .get_component::<Vitals>(&servitor)
        .map(|v| v.cur_hp)
        .unwrap_or(0.0);
    transferred = transferred.min(servitor_hp - 1.0);
    if transferred <= 0.0 {
        return damage;
    }
    npc_receive_damage(world, servitor, attacker_oid, transferred, false);
    damage - transferred
}

pub(crate) fn player_receive_damage(
    world: &mut World,
    player_oid: i32,
    attacker_oid: i32,
    damage: f64,
) {
    player_receive_damage_ex(world, player_oid, attacker_oid, damage, false)
}

/// [`player_receive_damage`] with Java's `directlyToHp` flag exposed —
/// `reduceCurrentHp`'s fifth argument, which `PlayerStatus.reduceHp` reads as
/// "skip the CP pool entirely". Only environmental damage sets it (drowning is
/// the one ported caller); ordinary hits go through the wrapper above.
pub(crate) fn player_receive_damage_ex(
    world: &mut World,
    player_oid: i32,
    attacker_oid: i32,
    damage: f64,
    directly_to_hp: bool,
) {
    // A duel is consequence-free: the losing blow stops at 1 HP and ends the
    // duel instead of killing (Java caps it in the duel damage path, which is
    // why a duel loser stands back up rather than dying).
    if crate::game_loop::combat::duel::duel_lethal_guard(world, attacker_oid, player_oid, damage) {
        return;
    }
    // `PlayerStatus.reduceHp`'s `OFFLINE_MODE_NO_DAMAGE` gate: an unattended
    // shop cannot be hurt at all. Java's condition also re-checks the store
    // type, which is what `is_damage_immune` folds in.
    if crate::game_loop::commerce::offline_trade::is_damage_immune(world, player_oid) {
        return;
    }
    // `PlayerStatus.reduceHp`: `if (!isHPConsumption) { if (awake)
    // stopEffectsOnDamage(); … }` — being hit strips every `<removedOnDamage>`
    // buff, which is what wakes a slept player and un-hides a hidden one.
    //
    // Note this is *not* gated on `isDOT` the way the NPC twin in
    // `apply_physical_damage` is: Java puts the player's `stopEffectsOnDamage`
    // above the `if (!isDOT)` block that guards the stun/real-target breaks, so
    // a poison tick wakes a sleeping player even though it would not wake a
    // sleeping mob. Sits above the stand-up below because Java runs it first.
    crate::game_loop::skills::effects::stop_effects_on_damage(world, player_oid);
    // `PlayerStatus.reduceHp`: being hit stands a seated victim up — and a
    // crafter/shopkeeper loses their store with it. This is why you cannot
    // sit-tank.
    if crate::game_loop::character::sit_stand::is_sitting(world, player_oid) {
        if world
            .objects
            .get_component::<crate::model::Player>(&player_oid)
            .is_some_and(|p| p.store_type != 0)
        {
            crate::game_loop::commerce::private_store::close_any_store(world, player_oid);
        }
        crate::game_loop::character::sit_stand::stand_up(world, player_oid);
    }
    // Summons are NPC objects here, so "playable" can't be read off the
    // object id: a servitor's or pet's hit lands on CP first too.
    let attacker_is_playable = helpers::is_playable(world, attacker_oid);
    // `PlayerStatus.reduceHp` wraps its whole attacker-aware block — the CP
    // absorb *and* the `C1_HAS_RECEIVED_S3_DAMAGE_FROM_C2` line — in
    // `if ((attacker != null) && (attacker != getActiveChar()))`. Damage you
    // deal to yourself is silent and bypasses CP.
    //
    // This is not a corner case: the environmental-damage paths all name the
    // victim as their own attacker (Java's `WaterTask` passes `_player`), so
    // without the guard drowning printed "Bob has received 4 damage from Bob"
    // next to its own "unable to breathe" line, and lava let CP soak the tick.
    let attacker_is_other = attacker_oid != player_oid;
    // GM `//invul`/`//undying` (Java `isInvul`/`isUndying`): invul ignores the
    // hit entirely; undying lets damage apply but floors HP at 1.
    let flags = world
        .objects
        .get_component::<crate::model::components::player::AdminFlags>(&player_oid)
        .copied()
        .unwrap_or_default();
    if flags.invul {
        return;
    }
    // `PlayerStatus.reduceHp`'s transfer block (Transfer Pain 1262), ahead of
    // the CP pool exactly as Java has it: a share of the incoming damage is
    // redirected to the first servitor **within 1000 units**, capped so it can
    // never kill it (`min(summon.getCurrentHp() - 1, tDmg)`), and the
    // player's damage is reduced by whatever actually landed there.
    let damage = transfer_damage_to_servitor(world, player_oid, attacker_oid, damage);
    let mut died = false;
    let (cp_after, hp_after) = {
        let Some((mut vitals, mut pvitals)) = world
            .objects
            .get_many_mut::<(&mut Vitals, &mut PlayerVitals)>(&player_oid)
        else {
            return;
        };
        if vitals.dead {
            return;
        }
        let mut remaining = damage;
        if attacker_is_other && attacker_is_playable && !directly_to_hp {
            let cp_absorb = remaining.min(pvitals.cur_cp);
            pvitals.cur_cp -= cp_absorb;
            remaining -= cp_absorb;
        }
        vitals.cur_hp -= remaining;
        if vitals.cur_hp <= 0.0 {
            if flags.undying {
                vitals.cur_hp = 1.0;
            } else {
                vitals.cur_hp = 0.0;
                died = true;
            }
        }
        (pvitals.cur_cp as i32, vitals.cur_hp as i32)
    };

    // Dropping into an HP-conditioned passive's band turns it on — Java's
    // `ON_CREATURE_HP_CHANGE` listener forcing a stat recompute. This is the
    // *down* direction, and the one that has to be immediate: it is what makes
    // Final Frenzy pay off in the fight that triggered it.
    crate::game_loop::stats::passive_skills::refresh_on_hp_change(world, player_oid);

    // Victim-side damage message + stance. Self-inflicted damage says nothing
    // (see `attacker_is_other`) — the environmental sources send their own
    // line instead, e.g. drowning's "you were unable to breathe".
    if let Some(client_id) =
        helpers::client_for_player(world, player_oid).filter(|_| attacker_is_other)
    {
        // CT_0 `PlayerStatus.reduceHp`: `S1_HIT_YOU_FOR_S2_DAMAGE`.
        let attacker_name = attacker_display_name(world, attacker_oid);
        helpers::send_to_client(
            world,
            client_id,
            server_packets::system_message_with(
                sm_ids::S1_HIT_YOU_FOR_S2_DAMAGE,
                &[attacker_name, SmParam::Int(damage as i32)],
            ),
        );
    }
    if !died {
        refresh_attack_stance(world, player_oid);
    }

    broadcast::broadcast_including_self(
        world,
        player_oid,
        &server_packets::status_update(
            player_oid,
            &[
                (server_packets::status_update_type::CUR_CP, cp_after),
                (server_packets::status_update_type::CUR_HP, hp_after),
            ],
        ),
    );
    crate::game_loop::party::notify_party_vitals(world, player_oid);

    if died {
        crate::game_loop::death::player_do_die(world, player_oid, attacker_oid);
        // CT_0 `PlayerStatus.reduceHp`: after `doDie`, the tutorial's `CE30`.
        if !world.cfg.character.disable_tutorial {
            crate::game_loop::quests::notify_tutorial_event(world, player_oid, "CE30");
        }
        return;
    }
    // CT_0 `PlayerStatus.setCurrentHp`: at or under 30 % HP, the tutorial's
    // `CE45`.
    if !world.cfg.character.disable_tutorial
        && let Some(vitals) = world.objects.get_component::<Vitals>(&player_oid)
        && vitals.cur_hp <= f64::from(vitals.max_hp) * 0.3
    {
        crate::game_loop::quests::notify_tutorial_event(world, player_oid, "CE45");
    }
}
