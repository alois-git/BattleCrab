//! CT_0 Interlude effect handlers with no Classic counterpart in the engine
//! (`dist/game/data/scripts/handlers/skill/effects/*.java` in CT_0):
//! `ElementSeed`, `CpDamPercent`, `Distrust`, `MpByLevel`, `RunAway`, and the
//! `START` effect scope (`SkillCaster.startCasting`).

use bevy_ecs::component::Component;
use crate::game_loop::helpers;
use crate::game_loop::npc;
use crate::model::components::stats::{BaseStats, PlayerVitals, StatModifiers, Vitals};
use crate::model::formulas;
use crate::model::skill::Skill;
use crate::model::skill::effects::SkillEffect;
use crate::model::stats::{BaseStat, Element};
use crate::network::server_packets::{SmParam, sm_ids};
use crate::scheduler::{ScheduledTask, ms_to_ticks};
use crate::world::World;

/// How long a seed keeps the whole set alive (`Player.addElementSeed`:
/// "Unless a new seed is added within 5 seconds, all seeds disappear").
const ELEMENT_SEED_MS: i32 = 5000;

/// `Player._elementSeeds` / `_elementSeedTime`: the Seed of Fire/Water/Wind
/// (1285–1287) counters the Elemental Symphony line (1288–1294, 1326, 1327)
/// spends through `OpElementSeed`. Kept as a component, not on `Player`,
/// because only a caster of the seeds ever carries one.
#[derive(Component, Debug, Clone, Copy, Default)]
pub(crate) struct ElementSeeds {
    /// FIRE, WATER, WIND, EARTH — the four elements Java's map holds.
    pub counts: [i32; 4],
    /// The tick after which every count reads 0.
    pub expires_at_tick: u64,
}

fn seed_slot(element: Element) -> Option<usize> {
    match element {
        Element::Fire => Some(0),
        Element::Water => Some(1),
        Element::Wind => Some(2),
        Element::Earth => Some(3),
        _ => None,
    }
}

/// `ElementSeed.instant` → `Player.addElementSeed`: a player only; a seed
/// landing after the 5 s window first clears every count, then this one
/// counts and the window restarts.
pub(crate) fn add_element_seed(world: &mut World, target_oid: i32, element: Element) {
    if !world
        .objects
        .has_component::<crate::model::Player>(&target_oid)
    {
        return;
    }
    let Some(slot) = seed_slot(element) else {
        return;
    };
    let now = world.tick;
    let mut seeds = world
        .objects
        .get_component::<ElementSeeds>(&target_oid)
        .copied()
        .unwrap_or_default();
    if now > seeds.expires_at_tick {
        seeds.counts = [0; 4];
    }
    seeds.counts[slot] += 1;
    seeds.expires_at_tick = now + ms_to_ticks(ELEMENT_SEED_MS);
    world.objects.add_components(&target_oid, seeds);
}

/// `Player.getElementSeedCount(element)`; `None` sums every element
/// (`OpElementSeedSkillCondition`'s no-element branch: "two seeds of the same
/// element are two forces").
pub(crate) fn element_seed_count(world: &World, oid: i32, element: Option<Element>) -> i32 {
    let Some(seeds) = world.objects.get_component::<ElementSeeds>(&oid) else {
        return 0;
    };
    if world.tick > seeds.expires_at_tick {
        return 0;
    }
    match element {
        Some(e) => seed_slot(e).map_or(0, |slot| seeds.counts[slot]),
        None => seeds.counts.iter().sum(),
    }
}

/// `CpDamPercent.instant` — Wrath (320) / Touch of Death (342): take `power`
/// percent of the victim's **current** CP. Players only; the hit can break a cast
/// (`Formulas.calcAtkBreak`; a player is never `isRaid`).
pub(crate) fn cp_dam_percent(world: &mut World, target_oid: i32, power: f64) {
    let Some(pv) = world.objects.get_component::<PlayerVitals>(&target_oid).copied() else {
        return;
    };
    let damage = ((pv.cur_cp * power) / 100.0).trunc();
    let casting = world
        .objects
        .get_component::<crate::model::components::combat::Casting>(&target_oid)
        .is_some_and(|c| !c.0.launched);
    if casting {
        let men = world
            .objects
            .get_component::<BaseStats>(&target_oid)
            .map_or(0, |b| b.men);
        let men_bonus = world.data.stat_bonus.bonus(BaseStat::Men, men);
        let (cancel_add, cancel_mul) = world
            .objects
            .get_component::<StatModifiers>(&target_oid)
            .map(|m| {
                use crate::model::stats::Stat::AttackCancel;
                (
                    m.add.get(&AttackCancel).copied().unwrap_or(0.0),
                    m.mul.get(&AttackCancel).copied().unwrap_or(1.0),
                )
            })
            .unwrap_or((0.0, 1.0));
        let roll = world.roll(100);
        let applies = world.cfg.character.alt_game_cancel_cast;
        if formulas::progression::calc_atk_break(
            damage, men_bonus, roll, cancel_add, cancel_mul, applies,
        ) {
            crate::game_loop::skills::cast::break_cast(world, target_oid);
        }
    }
    if damage > 0.0 {
        if let Some(v) = world.objects.get_component_mut::<PlayerVitals>(&target_oid) {
            v.cur_cp = (v.cur_cp - damage).max(0.0);
        }
        super::damage::broadcast_vitals(world, target_oid);
    }
}

/// `MpByLevel.instant` — Sweeper's enchant route (42, +141..+170): a flat MP
/// restore on the **effector**, clamped to max MP, with `S1_MP_HAS_BEEN_RESTORED`
/// (sent even when nothing was restored — Java has no zero guard here).
pub(crate) fn mp_by_level(world: &mut World, caster_oid: i32, power: f64) {
    let Some(v) = world.objects.get_component::<Vitals>(&caster_oid).copied() else {
        return;
    };
    let absorb = (v.cur_mp + power).min(v.max_mp as f64);
    let restored = (absorb - v.cur_mp) as i32;
    if let Some(v) = world.objects.get_component_mut::<Vitals>(&caster_oid) {
        v.cur_mp = absorb;
    }
    helpers::send_sm_to_player(
        world,
        caster_oid,
        sm_ids::S1_MP_HAS_BEEN_RESTORED,
        &[SmParam::Int(restored)],
    );
    super::damage::broadcast_vitals(world, caster_oid);
}

/// Turns a duration of the skill data into the tick at which it is over.
fn tick_after(world: &World, seconds: i32) -> u64 {
    world.tick + seconds.max(0) as u64 * crate::game_loop::time::TICKS_PER_SECOND
}

/// A monster that runs from `from_oid` and does nothing else.
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct RunningAway {
    from_oid: i32,
    until_tick: u64,
}

/// `RunAway` — Banish Undead (405), Banish Seraph (450), Mass Fear (1381), Turn
/// Undead (1400) and the fear skills (65, 1092, 1169): the monster drops its
/// cast and runs from the caster for some seconds (aCis `IRunAway`; CT_0 makes
/// it run once). The roll is the one of C4 (0x7ae4a0), and a failure is told.
pub(crate) fn run_away(
    world: &mut World,
    caster_oid: i32,
    target_oid: i32,
    skill: &Skill,
    chance: i32,
    seconds: i32,
) {
    let is_monster =
        npc::npc_template(world, target_oid).is_some_and(|t| t.is_attackable_class());
    if !is_monster
        || helpers::is_dead(world, target_oid)
        || !super::control::fear_can_start(world, target_oid)
    {
        return;
    }
    if !super::control::confuse_chance_passes(world, caster_oid, target_oid, skill, chance) {
        helpers::send_sm_bare_to_player(world, caster_oid, sm_ids::YOUR_FEAR_SPELL_FAILED);
        return;
    }
    crate::game_loop::skills::cast::abort_cast(world, target_oid);
    let until_tick = tick_after(world, seconds);
    world.objects.add_components(
        &target_oid,
        RunningAway { from_oid: caster_oid, until_tick },
    );
    run_from_the_caster(world, target_oid, caster_oid);
}

fn run_from_the_caster(world: &mut World, target_oid: i32, caster_oid: i32) {
    let source = crate::game_loop::space::position::maybe_position(world, caster_oid)
        .map(|at| (at.x, at.y));
    super::control::run_from(world, source, target_oid, super::FEAR_DISTANCE);
}

/// Sends a monster that runs away on its next stretch. False once its time is
/// over: then its own AI has it back.
pub(crate) fn keeps_running_away(world: &mut World, npc_oid: i32) -> bool {
    let Some(flight) = world.objects.get_component::<RunningAway>(&npc_oid).copied() else {
        return false;
    };
    if world.tick >= flight.until_tick {
        world.objects.remove_component::<RunningAway>(&npc_oid);
        return false;
    }
    if !world
        .objects
        .has_component::<crate::model::components::space::Movement>(&npc_oid)
    {
        run_from_the_caster(world, npc_oid, flight.from_oid);
    }
    true
}

/// The monster that Curse Discord points its victim at (CT_0 `DistrustAI`'s
/// `_forcedTarget`). Until its time is over the victim's attack think ignores
/// its hate list and goes for this target only.
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct DistrustTarget {
    pub(crate) target_oid: i32,
    pub(crate) until_tick: u64,
}

/// Java's `!effected.isMonster() || effected instanceof Chest || isRaid() ||
/// isRaidMinion()` exclusions, shared by the victim and the new target.
fn distrustable(world: &World, oid: i32) -> bool {
    npc::npc_template(world, oid)
        .is_some_and(|t| t.is_monster() && t.type_name != "Chest" && !t.is_raid())
        && !npc::minions::is_raid_minion(world, oid)
}

/// `StaticDamage.instant`: Forgiveness (3260) and Pardon (3262) take a fixed
/// amount of HP, whatever the stats of either side.
pub(crate) fn static_damage(
    world: &mut World,
    caster_oid: i32,
    target_oid: i32,
    skill: &Skill,
    damage: f64,
) {
    let caster_plays_dead = crate::game_loop::abnormal::flags_of(world, caster_oid)
        & crate::model::skill::effect_flag::FAKE_DEATH
        != 0;
    if helpers::is_dead(world, caster_oid) || caster_plays_dead {
        return;
    }
    let caster_name = super::caster_display_name(world, caster_oid);
    super::damage::apply_skill_damage(
        world,
        caster_oid,
        target_oid,
        super::damage::SkillHit {
            damage,
            caster_name: &caster_name,
            skill_id: skill.id,
            ..Default::default()
        },
    );
}

/// `ClanGate.onStart`: every online clan member hears about the portal, except
/// the one who opened it.
pub(crate) fn tell_clan_that_the_gate_is_open(world: &World, gate_opener_oid: i32) {
    let Some((clan_id, ..)) = crate::game_loop::clans::clan_membership(world, gate_opener_oid)
    else {
        return;
    };
    for member_oid in crate::game_loop::clans::clan_skills::online_members(world, clan_id) {
        if member_oid != gate_opener_oid {
            helpers::send_sm_bare_to_player(
                world,
                member_oid,
                sm_ids::COURT_MAGICIAN_THE_PORTAL_HAS_BEEN_CREATED,
            );
        }
    }
}

/// `Distrust` — Curse Discord (1163): a living, non-chest, non-raid monster
/// turns on a random other such monster within 1100
/// (`World.getRandomVisibleObjectInRange`). Anything else answers
/// `INVALID_TARGET` to the caster; a failed roll or no candidate is silent.
pub(crate) fn distrust(
    world: &mut World,
    caster_oid: i32,
    target_oid: i32,
    skill: &Skill,
    chance: i32,
    seconds: i32,
) {
    if helpers::is_dead(world, target_oid) || !distrustable(world, target_oid) {
        helpers::send_sm_bare_to_player(world, caster_oid, sm_ids::INVALID_TARGET);
        return;
    }
    if !super::control::confuse_chance_passes(world, caster_oid, target_oid, skill, chance) {
        return;
    }
    let Some(origin) = crate::game_loop::space::position::maybe_position(world, target_oid) else {
        return;
    };
    let candidates: Vec<i32> =
        crate::game_loop::space::visibility::visible_creatures(world, target_oid)
            .into_iter()
            .filter(|&oid| oid != target_oid)
            .filter(|&oid| !helpers::is_dead(world, oid) && distrustable(world, oid))
            .filter(|&oid| {
                crate::game_loop::space::position::maybe_position(world, oid).is_some_and(|p| {
                    crate::geo::distance::dist3d_xyz(origin.x, origin.y, origin.z, p.x, p.y, p.z)
                        <= 1100.0
                })
            })
            .collect();
    if candidates.is_empty() {
        return;
    }
    let pick = candidates[world.roll(candidates.len() as i32) as usize];
    let until_tick = tick_after(world, seconds);
    world
        .objects
        .add_components(&target_oid, DistrustTarget { target_oid: pick, until_tick });
    crate::game_loop::npc::ai::force_attack_target(world, target_oid, pick);
    helpers::send_sm_bare_to_player(
        world,
        caster_oid,
        sm_ids::YOU_HAVE_SUCCEEDED_IN_CONFUSING_THE_ENEMY,
    );
}

/// Ends a Curse Discord whose time is over, as `Distrust.onExit` does: no forced
/// target, no target, back to active. The hate the forced attack built up goes
/// with it.
pub(crate) fn end_distrust_when_over(world: &mut World, target_oid: i32) {
    let Some(DistrustTarget { target_oid: forced, until_tick }) = world
        .objects
        .get_component::<DistrustTarget>(&target_oid)
        .copied()
    else {
        return;
    };
    if world.tick < until_tick {
        return;
    }
    world.objects.remove_component::<DistrustTarget>(&target_oid);
    if helpers::is_dead(world, target_oid) {
        return;
    }
    if let Some(aggro) = world
        .objects
        .get_component_mut::<crate::model::npc::AggroList>(&target_oid)
    {
        aggro.0.remove(&forced);
    }
    crate::game_loop::npc::ai::set_active(world, target_oid);
}

/// Java `skill.applyEffectScope(EffectScope.START, …, applyInstantEffects =
/// true, addContinuousEffects = false)` from `SkillCaster.startCasting`: the
/// start effects' instant halves, on the primary target, once the cast has
/// paid its costs. `cast_ms` is the cast's full duration (hit + cool), already
/// scaled by casting speed — `ConsumeBody` times the corpse's decay off it.
pub(crate) fn apply_start_effects(
    world: &mut World,
    caster_oid: i32,
    target_oid: i32,
    skill: &Skill,
    cast_ms: i32,
) {
    for effect in &skill.start_effects {
        match effect {
            SkillEffect::SummonNpc {
                npc_id,
                npc_count,
                despawn_delay,
            } => super::summoning::summon_npc(
                world,
                target_oid,
                skill,
                *npc_id,
                *npc_count,
                *despawn_delay,
            ),
            // `ConsumeBody.instant` with `skill.hasEffects(START)`: the corpse
            // decays when the cast ends (`calcAtkSpd(hitTime + coolTime)`)
            // rather than at once, so the summon rises from it.
            SkillEffect::ConsumeBody => consume_body_after(world, target_oid, cast_ms),
            _ => super::apply_skill_effects(
                world,
                caster_oid,
                target_oid,
                &Skill {
                    effects: vec![effect.clone()],
                    ..skill.clone()
                },
            ),
        }
    }
}

/// `DecayTaskManager.cancel(effected)` + `schedule(onDecay, delay)`: re-arm a
/// dead NPC's decay `delay_ms` from now. The original `NpcDecay` task still
/// fires later, but on an entity that is gone by then, which is a no-op.
fn consume_body_after(world: &mut World, target_oid: i32, delay_ms: i32) {
    if !crate::game_loop::combat::is_npc_oid(target_oid) || !helpers::is_dead(world, target_oid) {
        return;
    }
    let at = world.tick + ms_to_ticks(delay_ms.max(0));
    if let Some(n) = world
        .objects
        .get_component_mut::<crate::model::npc::Npc>(&target_oid)
    {
        n.decay_at_tick = at;
    }
    world.scheduler.schedule(
        at,
        ScheduledTask::NpcDecay {
            npc_object_id: target_oid,
        },
    );
}
