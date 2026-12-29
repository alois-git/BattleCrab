//! Tells both sides how much time the battle has left.

use super::{announce, schedule};
use crate::game_loop::time::{MILLIS_PER_HOUR, MILLIS_PER_MINUTE, MILLIS_PER_SECOND};
use crate::model::siege::SiegeSide;
use crate::network::server_packets::{SmParam, sm_ids};
use crate::scheduler::ScheduledTask;
use crate::world::World;

/// The times left that are announced, longest first.
const ANNOUNCED_SECONDS: [i64; 15] = [3600, 1800, 600, 300, 60, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1];

pub(super) fn arm_next_announcement(world: &mut World, castle_id: i32) {
    let Some(siege) = world.sieges.get(&castle_id) else {
        return;
    };
    let time_left_ms = siege.time_left_ms(world.tick);
    let timer_seq = siege.timer_seq;
    let next = ANNOUNCED_SECONDS
        .into_iter()
        .find(|seconds| seconds * MILLIS_PER_SECOND < time_left_ms);
    let Some(seconds_left) = next else {
        return;
    };
    let task = ScheduledTask::SiegeTimeLeft {
        castle_id,
        seconds_left,
        timer_seq,
    };
    let delay_ms = time_left_ms - seconds_left * MILLIS_PER_SECOND;
    crate::game_loop::time::schedule_in_ms(world, delay_ms, task);
}

pub(crate) fn handle_time_left(
    world: &mut World,
    castle_id: i32,
    seconds_left: i64,
    timer_seq: u64,
) {
    if !schedule::is_current_timer(world, castle_id, timer_seq) {
        return;
    }
    let millis_left = seconds_left * MILLIS_PER_SECOND;
    let (message_id, amount) = if millis_left >= MILLIS_PER_HOUR {
        (
            sm_ids::S1_HOUR_S_UNTIL_CASTLE_SIEGE_CONCLUSION,
            millis_left / MILLIS_PER_HOUR,
        )
    } else if millis_left >= MILLIS_PER_MINUTE {
        (
            sm_ids::S1_MINUTE_S_UNTIL_CASTLE_SIEGE_CONCLUSION,
            millis_left / MILLIS_PER_MINUTE,
        )
    } else {
        (sm_ids::CASTLE_SIEGE_S1_SECOND_S_LEFT, seconds_left)
    };
    announce(
        world,
        castle_id,
        SiegeSide::Both,
        message_id,
        &[SmParam::Int(amount as i32)],
    );
    arm_next_announcement(world, castle_id);
}
