//! Sitting down and standing up.
//!
//! Both take 2.5 seconds. A player counts as sitting as soon as the animation starts, but
//! can only act again when it ends. A player who stands up counts as sitting until the end
//! of the animation. Regeneration and refused actions depend on sitting, not on the
//! animation.
//!
//! A member of the clan that owns the castle can sit on its throne by targeting it. If the
//! throne is taken, the player sits next to it.

use crate::game_loop::helpers::is_dead;
use crate::game_loop::helpers::send_sm_to_player;
use crate::game_loop::net::broadcast;
use crate::game_loop::space::position::maybe_position;
use crate::model::Player;
use crate::network::server_packets;
use crate::scheduler::ScheduledTask;
use crate::world::World;

/// `ChangeWaitType.WT_SITTING` / `WT_STANDING`.
const WT_SITTING: i32 = 0;
const WT_STANDING: i32 = 1;

/// 2.5 seconds.
const ANIMATION_TICKS: u64 = 25;

pub(crate) fn is_sitting(world: &World, object_id: i32) -> bool {
    world
        .objects
        .get_component::<Player>(&object_id)
        .is_some_and(|p| p.sitting)
}

/// Whether the player is resting, from sitting down until fully up again. A resting player
/// cannot move, follow, pick up, talk to NPCs, attack or cast.
pub(crate) fn is_resting(world: &World, object_id: i32) -> bool {
    is_sitting(world, object_id)
}

const THRONE_INTERACTION_DISTANCE: f64 = 150.0;

/// Action 0: sits down or stands up. With a throne as target, the player sits on it.
pub(crate) fn handle_sit_stand(world: &mut World, object_id: i32, target: Option<i32>) {
    // A mounted player cannot sit.
    if world
        .objects
        .get_component::<Player>(&object_id)
        .is_some_and(Player::is_mounted)
    {
        return;
    }
    if !is_sitting(world, object_id)
        && let Some(throne_id) = target.and_then(|t| throne_in_reach(world, object_id, t))
        && is_own_throne(world, object_id, target.unwrap_or(0))
        && !is_throne_taken(world, object_id, target.unwrap_or(0), throne_id)
    {
        let cs = server_packets::chair_sit(object_id, throne_id);
        crate::game_loop::helpers::send_to_player(world, object_id, cs.clone());
        sit_down(world, object_id);
        world.objects.add_components(
            &object_id,
            crate::model::components::player::ThroneSeat(throne_id),
        );
        broadcast::broadcast_to_others(world, object_id, &cs);
        return;
    }
    // A player who plays dead stands up and does not sit down.
    if crate::game_loop::abnormal::flags_of(world, object_id)
        & crate::model::skill::effect_flag::FAKE_DEATH
        != 0
    {
        crate::game_loop::skills::effects::stop_fake_death(world, object_id);
        return;
    }
    if is_sitting(world, object_id) {
        stand_up(world, object_id);
    } else {
        sit_down(world, object_id);
    }
}

/// The throne's template id when `target` is a type-1 static object inside a
/// castle and within reach (2D) of the player.
pub(crate) fn throne_in_reach(world: &World, object_id: i32, target: i32) -> Option<i32> {
    let static_id = world
        .objects
        .get_component::<crate::model::static_object::StaticObj>(&target)?
        .static_id;
    let is_throne = world
        .data
        .static_object_data
        .objects
        .iter()
        .any(|t| t.id == static_id && t.kind == 1);
    if !is_throne {
        return None;
    }
    let (me, it) = (
        maybe_position(world, object_id)?,
        maybe_position(world, target)?,
    );
    let (dx, dy) = ((me.x - it.x) as f64, (me.y - it.y) as f64);
    if dx * dx + dy * dy > THRONE_INTERACTION_DISTANCE * THRONE_INTERACTION_DISTANCE {
        return None;
    }
    world.data.zone_data.siege_castle_at(it.x, it.y, it.z)?;
    Some(static_id)
}

/// The throne stands in a castle that the player's clan owns.
fn is_own_throne(world: &World, object_id: i32, throne_oid: i32) -> bool {
    let Some(pos) = maybe_position(world, throne_oid) else {
        return false;
    };
    let Some(castle_id) = world.data.zone_data.siege_castle_at(pos.x, pos.y, pos.z) else {
        return false;
    };
    let clan_id = world
        .objects
        .get_component::<Player>(&object_id)
        .map_or(0, |p| p.clan_id);
    clan_id > 0 && crate::game_loop::manor::castle_owner_clan_id(world, castle_id) == Some(clan_id)
}

/// Whether another player already sits on the throne.
fn is_throne_taken(world: &World, object_id: i32, throne_oid: i32, throne_id: i32) -> bool {
    let Some(region) = world
        .objects
        .get_component::<crate::model::components::space::RegionCell>(&throne_oid)
        .map(|r| r.0)
    else {
        return false;
    };
    world.players_visible_from(region).any(|oid| {
        oid != object_id
            && is_sitting(world, oid)
            && world
                .objects
                .get_component::<crate::model::components::player::ThroneSeat>(&oid)
                .is_some_and(|seat| seat.0 == throne_id)
    })
}

/// A player who pressed Sit while walking sits down on arrival.
pub(crate) fn on_player_arrived(world: &mut World, object_id: i32) {
    let Some(pending) = world
        .objects
        .remove_component::<crate::model::components::player::SitOnArrival>(&object_id)
    else {
        return;
    };
    handle_sit_stand(world, object_id, pending.target);
}

pub(crate) fn sit_down(world: &mut World, object_id: i32) {
    if world
        .objects
        .has_component::<crate::model::components::combat::Casting>(&object_id)
    {
        send_sm_to_player(
            world,
            object_id,
            server_packets::sm_ids::S1_2,
            &[server_packets::SmParam::Text(
                "Cannot sit while casting.".into(),
            )],
        );
        return;
    }
    // A player in the middle of an attack does not sit down.
    let mid_swing = world
        .objects
        .get_component::<crate::model::components::combat::AttackState>(&object_id)
        .is_some_and(|st| st.attack_end_tick > world.tick);
    if is_sitting(world, object_id)
        || mid_swing
        || crate::game_loop::abnormal::is_blocked_from_actions(world, object_id)
        || crate::game_loop::abnormal::is_control_blocked(world, object_id)
        || crate::game_loop::activities::fishing::is_fishing(world, object_id)
    {
        return;
    }

    // Sitting down ends the current attack but not the combat stance. Do not remove the
    // whole `AttackState`: it also holds the end of the stance, and without it the client
    // would show the stance forever.
    if let Some(st) = world
        .objects
        .get_component_mut::<crate::model::components::combat::AttackState>(&object_id)
    {
        st.attack_end_tick = 0;
    }
    world
        .objects
        .remove_component::<crate::model::components::combat::Intent>(&object_id);
    if let Some(p) = world.objects.get_component_mut::<Player>(&object_id) {
        p.sitting = true;
    }
    // Sitting down also drops the target and stops the movement.
    world
        .objects
        .remove_component::<crate::model::components::space::Movement>(&object_id);
    crate::game_loop::combat::target::drop_target_notify(world, object_id);
    broadcast_wait_type(world, object_id, WT_SITTING);
    set_action_block(world, object_id, true);
    world.scheduler.schedule(
        world.tick + ANIMATION_TICKS,
        ScheduledTask::SitDownFinish { object_id },
    );
}

pub(crate) fn stand_up(world: &mut World, object_id: i32) {
    // The owner of an open private store stays seated.
    let refuses = !is_sitting(world, object_id)
        || world
            .objects
            .get_component::<Player>(&object_id)
            .is_some_and(|p| p.store_type != 0)
        || is_dead(world, object_id);
    if refuses {
        return;
    }
    // Relax only works while sitting. End it at once, so that the player does not pay MP
    // until its next tick.
    world
        .objects
        .remove_component::<crate::model::components::player::ThroneSeat>(&object_id);
    stop_relaxing(world, object_id);
    broadcast_wait_type(world, object_id, WT_STANDING);
    // The flag clears only when the animation finishes, not now.
    world.scheduler.schedule(
        world.tick + ANIMATION_TICKS,
        ScheduledTask::StandUpFinish { object_id },
    );
}

/// Makes a seated player stand up, closing their store first.
pub(crate) fn interrupt_rest(world: &mut World, object_id: i32) {
    if !is_sitting(world, object_id) {
        return;
    }
    let has_open_store = world
        .objects
        .get_component::<Player>(&object_id)
        .is_some_and(|p| p.store_type != 0);
    if has_open_store {
        crate::game_loop::commerce::private_store::close_any_store(world, object_id);
    }
    stand_up(world, object_id);
}

/// Ends the toggles that only work while sitting.
fn stop_relaxing(world: &mut World, object_id: i32) {
    crate::game_loop::skills::effects::expire_buffs_where(world, object_id, |world, buff| {
        !buff.passive
            && world
                .data
                .skill_data
                .get(buff.skill_id, buff.skill_level)
                .is_some_and(|s| {
                    s.effects.iter().any(|e| {
                        matches!(
                            e,
                            crate::model::skill::effects::SkillEffect::Relax { .. }
                                | crate::model::skill::effects::SkillEffect::ChameleonRest { .. }
                        )
                    })
                })
    });
}

/// The player sits now and can act again.
pub(crate) fn handle_sit_down_finish(world: &mut World, object_id: i32) {
    set_action_block(world, object_id, false);
}

pub(crate) fn handle_stand_up_finish(world: &mut World, object_id: i32) {
    if let Some(p) = world.objects.get_component_mut::<Player>(&object_id) {
        p.sitting = false;
    }
    // Standing changes the regeneration, so the client needs new values.
    super::player_info::broadcast_user_info(world, object_id);
}

fn set_action_block(world: &mut World, object_id: i32, blocked: bool) {
    use crate::model::components::combat::SitBlock;
    if blocked {
        world.objects.add_components(&object_id, SitBlock);
    } else {
        world.objects.remove_component::<SitBlock>(&object_id);
    }
}

fn broadcast_wait_type(world: &World, object_id: i32, wait_type: i32) {
    let Some(pos) = maybe_position(world, object_id) else {
        return;
    };
    let pkt = server_packets::change_wait_type(object_id, wait_type, pos.x, pos.y, pos.z);
    broadcast::broadcast_including_self(world, object_id, &pkt);
}
