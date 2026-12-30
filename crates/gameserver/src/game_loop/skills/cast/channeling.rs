//! Skills that work as long as the caster channels them.

use super::abort_cast;
use super::live_cast_skill;
use super::resolve_cast_target;
use super::target_state;
use crate::game_loop::helpers::client_for_player;
use crate::game_loop::helpers::send_sm_bare_to_player;
use crate::game_loop::helpers::send_to_client;
use crate::game_loop::skills::effects::apply_skill_effects;
use crate::game_loop::skills::shots;
use crate::game_loop::skills::skill_by_id;
use crate::game_loop::space::position::maybe_position;
use crate::model::Player;
use crate::model::components::stats::Vitals;
use crate::model::skill::Skill;
use crate::network::server_packets;
use crate::scheduler::ScheduledTask;
use crate::scheduler::ms_to_ticks;
use crate::world::World;

/// One tick of a channeled skill: takes the MP, finds the creatures that are in the area
/// now, and affects those in range and in sight. The skill ends when the MP run out.
///
/// If `channeling_skill_id` names another skill, the targets get that skill instead, see
/// [`apply_channeled_skill`]. Battle Force (426) gives the buff 5104 and Spell Force (427)
/// the buff 5105.
pub(crate) fn handle_channeling_tick(world: &mut World, player_object_id: i32, cast_seq: u64) {
    use server_packets::sm_ids;

    // The tick may belong to a cast that is over by now.
    let Some((cast, skill)) = live_cast_skill(world, player_object_id, cast_seq) else {
        return;
    };
    let client_id = client_for_player(world, player_object_id);

    if skill.mp_per_channeling > 0 {
        let Some(vitals) = world.objects.get_component_mut::<Vitals>(&player_object_id) else {
            return;
        };
        if vitals.cur_mp < skill.mp_per_channeling as f64 {
            send_sm_bare_to_player(
                world,
                player_object_id,
                sm_ids::YOUR_SKILL_WAS_REMOVED_DUE_TO_A_LACK_OF_MP,
            );
            abort_cast(world, player_object_id);
            return;
        }
        vitals.cur_mp -= skill.mp_per_channeling as f64;
        let mp = vitals.cur_mp as i32;
        if let Some(cid) = client_id {
            send_to_client(
                world,
                cid,
                server_packets::status_update(
                    player_object_id,
                    &[(server_packets::status_update_type::CUR_MP, mp)],
                ),
            );
        }
        crate::game_loop::party::notify_party_vitals(world, player_object_id);
    }

    // The next tick is scheduled first, so the skill goes on even when nobody is in the
    // area.
    world.scheduler.schedule(
        world.tick + ms_to_ticks(skill.channeling_tick_ms),
        ScheduledTask::ChannelingTick {
            player_object_id,
            cast_seq,
        },
    );

    // The target and the affected creatures are searched again on every tick.
    let target_oid = {
        let Some(player) = world.objects.get_component::<Player>(&player_object_id) else {
            return;
        };
        let Some(pos) = maybe_position(world, player_object_id) else {
            return;
        };
        match resolve_cast_target(
            world,
            player,
            &pos,
            Some(cast.target_object_id),
            &skill,
            false,
            false,
        ) {
            Ok(oid) => oid,
            Err(_) => return, // quiet: skip this tick, keep channeling
        }
    };
    if super::target::needs_sight(skill.target_type)
        && !super::target::sees_target(world, player_object_id, target_oid)
    {
        return;
    }
    let affected = crate::game_loop::skills::affect::targets_affected(
        world,
        player_object_id,
        target_oid,
        &skill,
    );
    // Volcano and the skills like it name themselves: they deal damage and give no other skill.
    let channels_a_skill = skill.channeling_skill_id > 0 && skill.channeling_skill_id != skill.id;
    if affected.is_empty() || (skill.channeling_effects.is_empty() && !channels_a_skill) {
        return;
    }
    // The caster counts as a channeler for every target, even for one that is out of range
    // or out of sight.
    if channels_a_skill {
        for &target in &affected {
            if target == player_object_id {
                continue;
            }
            world
                .channelized
                .entry(target)
                .or_default()
                .entry(skill.channeling_skill_id)
                .or_default()
                .insert(player_object_id);
        }
    }
    let Some(caster_pos) = maybe_position(world, player_object_id) else {
        return;
    };
    let scoped = Skill {
        self_continuous: false,
        effects: skill.channeling_effects.clone(),
        ..skill.clone()
    };
    for target in affected {
        if target == player_object_id {
            continue; // the ground sentinel, never a victim of its own cast
        }
        if target_state(world, target).is_none() {
            continue;
        }
        let Some(pos) = maybe_position(world, target) else {
            continue;
        };
        if skill.effect_range > 0
            && crate::geo::distance::dist3d_xyz(
                pos.x,
                pos.y,
                pos.z,
                caster_pos.x,
                caster_pos.y,
                caster_pos.z,
            ) > skill.effect_range as f64
        {
            continue;
        }
        if !world.geo.can_see_target(
            caster_pos.x,
            caster_pos.y,
            caster_pos.z,
            pos.x,
            pos.y,
            pos.z,
        ) {
            continue;
        }
        if channels_a_skill {
            apply_channeled_skill(world, player_object_id, target, &skill);
            continue;
        }
        // Only the effects are applied on a tick. The hate and the PvP flag come once, at
        // the end of the cast.
        apply_skill_effects(world, player_object_id, target, &scoped);
        renew_channeling_shot(world, player_object_id, &skill);
    }
}

/// A channeled skill uses one shot for each target it hits. A normal cast uses one for all
/// its targets.
fn renew_channeling_shot(world: &mut World, channelizer: i32, skill: &Skill) {
    shots::spend_skill_shot(world, channelizer, skill);
    shots::recharge_skill_shots(world, channelizer, skill);
}

pub(crate) fn buff_level(world: &World, oid: i32, skill_id: i32) -> Option<i32> {
    world
        .objects
        .get_component::<crate::model::components::skills::Buffs>(&oid)
        .and_then(|b| {
            b.0.iter()
                .find(|a| a.skill_id == skill_id)
                .map(|a| a.skill_level)
        })
}
/// Puts the channeled skill on the target. Its level is the number of players who channel
/// it on this target, up to the skill's highest level: one gives Battle Force level 1, two
/// give level 2.
///
/// It is applied only when the target has a weaker one or none.
fn apply_channeled_skill(world: &mut World, channelizer: i32, target: i32, skill: &Skill) {
    let channeled_id = skill.channeling_skill_id;
    let count = world
        .channelized
        .get(&target)
        .and_then(|m| m.get(&channeled_id))
        .map_or(0, |s| s.len()) as i32;
    let level = count.min(world.data.skill_data.max_level(channeled_id));
    if level <= 0 {
        return;
    }
    let current = buff_level(world, target, channeled_id);
    if current.is_some_and(|lvl| lvl >= level) {
        return;
    }
    let Some(channeled) = skill_by_id(world, channeled_id, level) else {
        tracing::warn!(
            "Channeling: skill {} names a non-existent channeling skill {channeled_id}.",
            skill.id
        );
        abort_cast(world, channelizer);
        return;
    };
    if crate::game_loop::helpers::is_playable(world, target) {
        crate::game_loop::combat::pvp::update_pvp_status_target(world, channelizer, target);
    }
    apply_skill_effects(world, channelizer, target, &channeled);
    renew_channeling_shot(world, channelizer, skill);
}

/// The caster stops channeling and no longer counts for the level of the channeled skill on
/// any target.
pub(crate) fn stop_channelizing(world: &mut World, channelizer: i32) {
    world.channelized.retain(|_, per_skill| {
        per_skill.retain(|_, set| {
            set.remove(&channelizer);
            !set.is_empty()
        });
        !per_skill.is_empty()
    });
}
