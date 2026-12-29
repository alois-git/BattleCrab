//! Earning PC-café points, if `PcCafeEnabled` is on. `PcCafeRetailLike` selects one of two
//! ways:
//!
//! - on: every `PcCafeRewardTime` the player gets a fixed number of points.
//! - off: every gain of experience also gives `exp * 0.0001 * rate` points.

use crate::game_loop::helpers::send_to_player;
use crate::model::Player;
use crate::network::server_packets::{self, SmParam, sm_ids};
use crate::scheduler::ScheduledTask;
use crate::world::World;

use crate::game_loop::helpers::client_for_player;

pub(crate) fn points_of(world: &World, object_id: i32) -> i32 {
    world
        .objects
        .get_component::<Player>(&object_id)
        .map(|p| p.pccafe_points)
        .unwrap_or(0)
}

/// Gives the points, up to the maximum, and tells the player.
fn award(world: &mut World, object_id: i32, mut points: i32, message_id: i16) {
    let max = world.cfg.premium.pc_cafe_max_points;
    let current = points_of(world, object_id);
    if current + points > max {
        points = max - current;
    }
    send_to_player(
        world,
        object_id,
        server_packets::system_message_with(message_id, &[SmParam::Int(points)]),
    );
    let total = current + points;
    if let Some(p) = world.objects.get_component_mut::<Player>(&object_id) {
        p.pccafe_points = total;
    }
    send_to_player(
        world,
        object_id,
        server_packets::ex_pccafe_point_info(total, points, 1),
    );
}

/// Doubles the points by chance. Returns the points and the message to show.
fn maybe_double(world: &mut World, points: i32, single_message: i16) -> (i32, i16) {
    if world.cfg.premium.pc_cafe_enable_double_points
        && world.roll(100) < world.cfg.premium.pc_cafe_double_points_chance
    {
        (
            points * 2,
            sm_ids::DOUBLE_POINTS_YOU_ACQUIRED_S1_PC_BANG_POINT,
        )
    } else {
        (points, single_message)
    }
}

/// A random value from half of the points to all of them.
fn randomize(world: &mut World, points: i32) -> i32 {
    let low = points / 2;
    if points <= low {
        return points;
    }
    low + world.roll(points - low + 1)
}

/// Starts the timer that pays the player points. Buying premium calls this again, and then
/// the new timer replaces the old one.
pub(crate) fn run(world: &mut World, player_object_id: i32) {
    if !world.cfg.premium.pc_cafe_enabled || !world.cfg.premium.pc_cafe_retail_like {
        return;
    }
    if world
        .objects
        .get_component::<Player>(&player_object_id)
        .is_none()
    {
        return;
    }
    let seq = world.next_pc_cafe_seq();
    if let Some(p) = world.objects.get_component_mut::<Player>(&player_object_id) {
        p.pc_cafe_seq = seq;
    }
    let period = reward_period_ticks(world);
    world.scheduler.schedule(
        world.tick + period,
        ScheduledTask::PcCafeReward {
            player_object_id,
            seq,
        },
    );
}

/// `PcCafeRewardTime` in ticks, at least 1.
fn reward_period_ticks(world: &World) -> u64 {
    crate::scheduler::ms_to_ticks(world.cfg.premium.pc_cafe_reward_time).max(1)
}

/// The `PcCafeReward` task body: `giveRetailPcCafePont`, then reschedule.
pub(crate) fn handle_reward(world: &mut World, player_object_id: i32, seq: u64) {
    // The player has left, or a newer timer is running.
    let Some(p) = world.objects.get_component::<Player>(&player_object_id) else {
        return;
    };
    if p.pc_cafe_seq != seq {
        return;
    }
    give_retail_point(world, player_object_id);
    let period = reward_period_ticks(world);
    world.scheduler.schedule(
        world.tick + period,
        ScheduledTask::PcCafeReward {
            player_object_id,
            seq,
        },
    );
}

/// Gives the fixed number of points after each interval.
pub(crate) fn give_retail_point(world: &mut World, player_object_id: i32) {
    let cfg = &world.cfg.premium;
    if !cfg.pc_cafe_enabled || !cfg.pc_cafe_retail_like {
        return;
    }
    // A character with an offline shop is still in the world, but earns nothing.
    if client_for_player(world, player_object_id).is_none()
        || world.offline_traders.contains_key(&player_object_id)
    {
        return;
    }
    if cfg.pc_cafe_only_premium
        && !crate::game_loop::admin::premium::has_premium_status(world, player_object_id)
    {
        return;
    }

    let mut points = world.cfg.premium.acquisition_pc_cafe_retail_like_points;
    if points_of(world, player_object_id) >= world.cfg.premium.pc_cafe_max_points {
        crate::game_loop::helpers::send_message_to_player(
            world,
            player_object_id,
            "The maximum accumulation allowed of PC cafe points has been exceeded. You can no longer acquire PC cafe points.",
        );
        return;
    }
    if world.cfg.premium.pc_cafe_random_point {
        points = randomize(world, points);
    }
    let (points, message_id) = maybe_double(world, points, sm_ids::YOU_ACQUIRED_S1_PC_BANG_POINT);
    award(world, player_object_id, points, message_id);
}

/// Gives points for gained experience. Does nothing if `PcCafeRetailLike` is on.
pub(crate) fn give_point(world: &mut World, player_object_id: i32, exp: f64) {
    let cfg = &world.cfg.premium;
    if cfg.pc_cafe_retail_like || !cfg.pc_cafe_enabled {
        return;
    }
    // No points from a peace/PVP/siege zone, from a jailed player, or from
    // someone who isn't really here.
    let in_zone = |kind: ZoneKind| {
        crate::game_loop::space::zones::has_zone_flag(world, player_object_id, kind)
    };
    use crate::data::zone_data::ZoneKind;
    if in_zone(ZoneKind::Peace) || in_zone(ZoneKind::Pvp) || in_zone(ZoneKind::Siege) {
        return;
    }
    if client_for_player(world, player_object_id).is_none()
        || world
            .objects
            .get_component::<Player>(&player_object_id)
            .is_some_and(|p| p.jailed)
    {
        return;
    }
    if world.cfg.premium.pc_cafe_only_premium
        && !crate::game_loop::admin::premium::has_premium_status(world, player_object_id)
    {
        return;
    }
    if points_of(world, player_object_id) >= world.cfg.premium.pc_cafe_max_points {
        crate::game_loop::helpers::send_message_to_player(
            world,
            player_object_id,
            "The maximum accumulation allowed of PC cafe points has been exceeded. You can no longer acquire PC cafe points.",
        );
        return;
    }

    let mut points = (exp * 0.0001 * world.cfg.premium.pc_cafe_point_rate) as i32;
    if world.cfg.premium.pc_cafe_random_point {
        points = randomize(world, points);
    }
    // A kill too small to earn anything still pays 1 point, `RewardLowExpKills`
    // percent of the time.
    if points == 0
        && exp > 0.0
        && world.cfg.premium.pc_cafe_reward_low_exp_kills
        && world.roll(100) < world.cfg.premium.pc_cafe_low_exp_kills_chance
    {
        points = 1;
    }
    if points <= 0 {
        return;
    }
    let (points, message_id) = maybe_double(world, points, sm_ids::YOU_ACQUIRED_S1_PC_BANG_POINT);
    award(world, player_object_id, points, message_id);
}

pub(crate) fn on_enter_world(world: &mut World, player_object_id: i32) {
    run(world, player_object_id);
}
