//! The timed phases of a cast: the launch, the finish with the effects, and the end of the
//! cool-down, when the next order of the player starts.

use super::apply_cast_consequences;
use super::calc_buff_debuff_reflection;
use super::in_cast_range;
use super::matchup_effects;
use super::stop_casting;
use super::target_state;
use crate::game_loop::common::maybe_distance_too_far;
use crate::game_loop::net::broadcast;
use crate::game_loop::space::position::maybe_position;
use crate::game_loop::{helpers, npc};

use crate::game_loop::items::cursed_weapon;
use crate::game_loop::skills::effects::{
    EffectPart, apply_effect_part, apply_skill_effects, effect_success,
};
use crate::game_loop::skills::shots;
use crate::game_loop::space::position;
use crate::game_loop::space::sight::can_see;
use crate::model::CastState;
use crate::model::components::combat::{Casting, Intent, QueuedAction};
use crate::model::components::space::Position;
use crate::model::components::stats::Vitals;
use crate::model::skill::Skill;
use crate::network::server_packets;
use crate::scheduler::ScheduledTask;
use crate::scheduler::ms_to_ticks;
use crate::world::World;

/// The running cast that a timer belongs to, or `None` when that cast is over.
pub(crate) fn live_cast(world: &World, player_object_id: i32, cast_seq: u64) -> Option<CastState> {
    world
        .objects
        .get_component::<Casting>(&player_object_id)
        .map(|c| c.0.clone())
        .filter(|c| c.seq == cast_seq)
}

/// The cast that a scheduled phase belongs to, and its skill. `None` when that cast has
/// ended in the meantime.
pub(super) fn live_cast_skill(
    world: &World,
    player_object_id: i32,
    cast_seq: u64,
) -> Option<(CastState, Skill)> {
    let cast = live_cast(world, player_object_id, cast_seq)?;
    let skill = world
        .data
        .skill_data
        .get_enchanted(cast.skill_id, cast.skill_level, cast.skill_sub_level)
        .cloned()?;
    Some((cast, skill))
}

/// The launch of a cast, its first phase. When the target is out of `effect_range`, the
/// cast stops without `MagicSkillCanceled`. Otherwise the cast can no longer be aborted,
/// and its end is scheduled.
pub(crate) fn handle_skill_launch(world: &mut World, player_object_id: i32, cast_seq: u64) {
    let Some((cast, skill)) = live_cast_skill(world, player_object_id, cast_seq) else {
        return;
    };

    if target_state(world, cast.target_object_id).is_none() {
        stop_casting(world, player_object_id);
        return;
    }

    if skill.effect_range > 0 && cast.target_object_id != player_object_id {
        let Some(caster_pos) = maybe_position(world, player_object_id) else {
            return;
        };
        if !in_cast_range(
            world,
            player_object_id,
            &caster_pos,
            cast.target_object_id,
            skill.effect_range,
            true,
        ) {
            maybe_distance_too_far(world, player_object_id);
            stop_casting(world, player_object_id);
            return;
        }
    }

    // The target may have gone behind a wall during the cast.
    if super::target::needs_sight(skill.target_type)
        && cast.target_object_id != player_object_id
        && !world
            .objects
            .has_component::<crate::model::door::Door>(&cast.target_object_id)
        && !can_see(world, player_object_id, cast.target_object_id)
    {
        helpers::send_sm_bare_to_player(
            world,
            player_object_id,
            server_packets::sm_ids::CANNOT_SEE_TARGET,
        );
        super::abort_cast(world, player_object_id);
        return;
    }

    // Who gets hit is decided here, at the launch, as on official C4: the
    // client plays the impact on this list and the hit uses it unchanged.
    let affected = crate::game_loop::skills::affect::targets_affected(
        world,
        player_object_id,
        cast.target_object_id,
        &skill,
    );
    let shown_targets = if affected.is_empty() {
        std::slice::from_ref(&cast.target_object_id)
    } else {
        &affected[..]
    };
    broadcast::broadcast_including_self(
        world,
        player_object_id,
        &server_packets::magic_skill_launched(
            player_object_id,
            skill.id,
            skill.level,
            shown_targets,
        ),
    );

    if let Some(c) = world
        .objects
        .get_component_mut::<Casting>(&player_object_id)
    {
        c.0.launched = true;
        c.0.affected = affected;
    }
    world.scheduler.schedule(
        world.tick + ms_to_ticks(cast.cancel_ms),
        ScheduledTask::SkillFinish {
            player_object_id,
            cast_seq,
        },
    );
}

/// The end of a cast, its second phase: takes the MP and HP and applies the effects. The
/// caster is then free, or waits for the skill's cool time first.
pub(crate) fn handle_skill_finish(world: &mut World, player_object_id: i32, cast_seq: u64) {
    use crate::game_loop::skills::{cubic, effects};

    let Some((cast, skill)) = live_cast_skill(world, player_object_id, cast_seq) else {
        return;
    };
    if !pay_rest_of_cost(world, player_object_id, &skill) {
        return;
    }

    let affected = targets_still_affected(world, &cast, &skill);
    // The witnesses are chosen before the effects, which can move or kill somebody.
    let witnesses = npcs_seeing_cast_of(world, player_object_id);
    for &target_oid in &affected {
        apply_cast_to_target(world, player_object_id, target_oid, &skill);
    }

    effects::spend_skill_charges(world, player_object_id, &skill);
    cubic::on_owner_skill(world, player_object_id, cast.target_object_id, &skill);
    notify_witnesses(world, player_object_id, &skill, &affected, &witnesses);

    // Some skills also have an effect on their caster, for example Blinding Blow (321).
    if !skill.self_effects.is_empty() {
        let self_skill = Skill {
            self_continuous: false,
            effects: skill.self_effects.clone(),
            ..skill.clone()
        };
        apply_skill_effects(world, player_object_id, player_object_id, &self_skill);
    }
    if !affected.is_empty() || !skill.self_effects.is_empty() {
        shots::spend_skill_shot(world, player_object_id, &skill);
    }

    // The skills that an augmentation casts after a magic or a physical skill.
    effects::fire_option_cast_triggers(
        world,
        player_object_id,
        affected.first().copied().unwrap_or(cast.target_object_id),
        skill.magic_type,
    );
    crate::game_loop::items::item_skills::cast_weapon_skill_on_magic(
        world,
        player_object_id,
        cast.target_object_id,
        &skill,
    );

    // Once per cast, not once per target.
    if skill.is_bad() {
        // A harmful skill draws the weapon and starts the 15 seconds of combat in which the
        // player cannot log out.
        crate::game_loop::combat::refresh_attack_stance(world, player_object_id);
    }

    // The next cast or swing starts with its shot already charged.
    shots::recharge_skill_shots(world, player_object_id, &skill);

    // The caster stays busy for the cool time of the skill.
    let cool_ticks = ms_to_ticks(cast.cool_ms);
    if cool_ticks == 0 {
        handle_cast_end(world, player_object_id, cast_seq);
    } else {
        world.scheduler.schedule(
            world.tick + cool_ticks,
            ScheduledTask::CastEnd {
                player_object_id,
                cast_seq,
            },
        );
    }
}

/// Takes the MP and HP that the skill costs at its end. If the caster no longer has enough,
/// the cast stops and this returns `false`. The initial cost is not given back.
fn pay_rest_of_cost(world: &mut World, caster_oid: i32, skill: &Skill) -> bool {
    use server_packets::{sm_ids, status_update_type};

    let client_id = helpers::client_for_player(world, caster_oid);
    let scaled_mp_consume =
        crate::game_loop::skills::effects::mp_consume_for(world, caster_oid, skill);
    let Some(vitals) = world.objects.get_component_mut::<Vitals>(&caster_oid) else {
        return false;
    };

    let missing = if vitals.cur_mp < scaled_mp_consume as f64 {
        Some(sm_ids::NOT_ENOUGH_MP)
    } else if vitals.cur_hp < f64::from(skill.hp_consume) {
        Some(sm_ids::NOT_ENOUGH_HP)
    } else {
        None
    };
    if let Some(message_id) = missing {
        if let Some(client_id) = client_id {
            helpers::send_sm_and_action_failed(world, client_id, message_id, &[]);
        }
        stop_casting(world, caster_oid);
        return false;
    }

    let mut updates = Vec::new();
    // A skill without an MP cost stays free, whatever the MP rates are.
    if skill.mp_consume > 0 {
        vitals.cur_mp = (vitals.cur_mp - scaled_mp_consume as f64).max(0.0);
        updates.push((status_update_type::CUR_MP, vitals.cur_mp as i32));
    }
    if skill.hp_consume > 0 {
        vitals.cur_hp = (vitals.cur_hp - f64::from(skill.hp_consume)).max(1.0);
        updates.push((status_update_type::CUR_HP, vitals.cur_hp as i32));
    }
    if !updates.is_empty() {
        if let Some(client_id) = client_id {
            helpers::send_to_client(
                world,
                client_id,
                server_packets::status_update(caster_oid, &updates),
            );
        }
        crate::game_loop::party::notify_party_vitals(world, caster_oid);
    }
    true
}

/// The creatures chosen at the launch, minus those that died since (unless the skill is for
/// corpses). The main target stays in: each effect decides what it does to a dead one.
fn targets_still_affected(world: &World, cast: &CastState, skill: &Skill) -> Vec<i32> {
    let hits_the_dead = crate::game_loop::skills::affect::affects_the_dead(skill);
    cast.affected
        .iter()
        .copied()
        .filter(|&oid| target_state(world, oid).is_some())
        .filter(|&oid| {
            hits_the_dead || oid == cast.target_object_id || !helpers::is_dead(world, oid)
        })
        .collect()
}

/// Every NPC near the caster sees the cast, not only the targets.
fn npcs_seeing_cast_of(world: &World, caster_oid: i32) -> Vec<i32> {
    const SKILL_SEE_RANGE: f64 = 1000.0;

    let (Some(caster_pos), Some(caster_region)) = (
        maybe_position(world, caster_oid),
        position::region_cell_of(world, caster_oid),
    ) else {
        return Vec::new();
    };
    world
        .npcs_visible_from(caster_region)
        .into_iter()
        .filter(|oid| {
            world
                .objects
                .get_component::<Position>(oid)
                .is_some_and(|p| caster_pos.distance_2d(p) <= SKILL_SEE_RANGE)
        })
        .collect()
}

/// Applies a finished cast to one of its targets.
fn apply_cast_to_target(world: &mut World, caster_oid: i32, target_oid: i32, skill: &Skill) {
    // The effects on an earlier target may have killed or removed this one.
    if target_state(world, target_oid).is_none() {
        return;
    }
    if !cursed_weapon::blocks_support_skill(world, caster_oid, target_oid, skill) {
        let is_reflected = calc_buff_debuff_reflection(world, target_oid, skill);
        if is_reflected {
            apply_reflected_debuff(world, caster_oid, target_oid, skill);
        } else {
            apply_skill_effects(world, caster_oid, target_oid, skill);
        }
        apply_matchup_effects(world, caster_oid, target_oid, skill, is_reflected);
    }
    // The caster cast a harmful skill at this target, reflected or not.
    apply_cast_consequences(world, caster_oid, target_oid, skill);
}

/// A reflected debuff puts its lasting effects on its own caster. Instant effects such as
/// damage still hit the target.
fn apply_reflected_debuff(world: &mut World, caster_oid: i32, target_oid: i32, skill: &Skill) {
    // As on C4 the chance is that of the creature the debuff was cast
    // at. What gets through hits the caster without another roll.
    if effect_success(world, caster_oid, target_oid, skill) {
        let sent_back = Skill {
            activate_rate: -1,
            ..skill.clone()
        };
        apply_effect_part(
            world,
            target_oid,
            caster_oid,
            &sent_back,
            EffectPart::Lasting,
        );
    }
    apply_effect_part(world, caster_oid, target_oid, skill, EffectPart::Instant);
}

/// Applies the effects that the skill has only against monsters or only against players.
fn apply_matchup_effects(
    world: &mut World,
    caster_oid: i32,
    target_oid: i32,
    skill: &Skill,
    is_reflected: bool,
) {
    let extra = matchup_effects(world, caster_oid, target_oid, skill).unwrap_or_default();
    if extra.is_empty() {
        return;
    }
    let scoped = Skill {
        self_continuous: false,
        effects: extra,
        ..skill.clone()
    };
    let part = if is_reflected {
        EffectPart::Instant
    } else {
        EffectPart::All
    };
    apply_effect_part(world, caster_oid, target_oid, &scoped, part);
}

/// Tells the scripts of the NPCs that saw the cast. Whoever helps an opponent of a fighting
/// monster also draws its hate. This is why healing the tank can pull the monster to the
/// healer. Only support by a player or a summon does this.
fn notify_witnesses(
    world: &mut World,
    caster_oid: i32,
    skill: &Skill,
    affected: &[i32],
    witnesses: &[i32],
) {
    let is_support_by_playable = helpers::is_playable(world, caster_oid) && skill.effect_point > 0;
    for &witness in witnesses {
        crate::game_loop::safe_spots::on_spell_seen(world, witness, caster_oid);
        crate::game_loop::seven_signs::festival::monsters::on_skill_seen(
            world, witness, caster_oid,
        );
        if let Some(npc_id) = npc::npc_id_of(world, witness) {
            crate::game_loop::quests::notify_skill_see(
                world,
                caster_oid,
                witness,
                npc_id,
                skill.id,
                affected.contains(&witness),
            );
        }
        if is_support_by_playable && is_fighting_one_of(world, witness, affected) {
            let level = npc::npc_template(world, witness).map_or(1, |tpl| tpl.level);
            let hate = f64::from(skill.effect_point) * 150.0 / f64::from(level + 7)
                * npc::ai::hit_response::hate_ratio(world, witness, caster_oid);
            npc::minions::add_hate(world, witness, caster_oid, hate);
        }
    }
}

/// Whether the monster is attacking, and its current target or the monster itself is among
/// these creatures. The creature it hates most counts as its current target.
fn is_fighting_one_of(world: &World, monster: i32, creatures: &[i32]) -> bool {
    use crate::model::npc::{AggroList, NpcAi, NpcIntention};

    let is_fighting = world
        .objects
        .get_component::<NpcAi>(&monster)
        .is_some_and(|ai| ai.intention == NpcIntention::Attack)
        && npc::npc_template(world, monster).is_some_and(|tpl| tpl.is_auto_attackable());
    let current_target = world
        .objects
        .get_component::<AggroList>(&monster)
        .and_then(|a| a.most_hated());
    is_fighting
        && creatures
            .iter()
            .any(|&oid| Some(oid) == current_target || oid == monster)
}

/// The cool time is over and the caster is free.
pub(crate) fn handle_cast_end(world: &mut World, player_object_id: i32, cast_seq: u64) {
    let Some(cast) = live_cast(world, player_object_id, cast_seq) else {
        return;
    };
    let (skill_id, target) = (cast.skill_id, cast.target_object_id);
    // Whatever the player ordered during the cast goes first.
    let has_newer_order = world
        .objects
        .has_component::<QueuedAction>(&player_object_id)
        || world.objects.has_component::<Intent>(&player_object_id);
    stop_casting(world, player_object_id);
    if cast.attacks_after && !has_newer_order {
        attack_after_cast(world, player_object_id, target);
    }
    // Tells the monster AI and the script of the NPC that its cast has ended.
    let npc_id = npc::npc_id_of(world, player_object_id);
    if let Some(npc_id) = npc_id {
        npc::ai::on_npc_cast_finished(world, player_object_id);
        crate::game_loop::quests::notify_spell_finished(
            world,
            player_object_id,
            npc_id,
            skill_id,
            target,
        );
    }
}

/// A physical skill such as Power Strike leaves the player attacking its
/// target ([`crate::model::skill::NextAction::Attack`]).
fn attack_after_cast(world: &mut World, player_object_id: i32, target_oid: i32) {
    let can_attack = target_oid != player_object_id
        && target_state(world, target_oid).is_some()
        && crate::game_loop::combat::target::is_auto_attackable(
            world,
            player_object_id,
            target_oid,
        );
    if can_attack {
        crate::game_loop::combat::resume_attack_intent(world, player_object_id, target_oid);
    }
}
