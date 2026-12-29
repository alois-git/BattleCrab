//! The day of the manor. During the day players trade with the plan of today. At
//! 20:00 that plan is settled and the next one starts. After a few minutes of
//! maintenance the lords can change the plan of the day after, which they pay at
//! 06:00.

use super::persist::{notify_leader, store_manor};
use super::settlement::{
    charge_next_period, gate_next_period_on_treasury, owned_manor_castles, settle_closing_period,
};
use crate::game_loop::time::{MILLIS_PER_DAY, MILLIS_PER_MINUTE, utc_from_wall_clock, wall_clock};
use crate::game_loop::upkeep::global_vars;
use crate::model::manor::ManorMode;
use crate::network::server_packets::sm_ids;
use crate::scheduler::ScheduledTask;
use crate::world::World;

/// The step the manor reached. A server that was down at 06:00 or 20:00 does the
/// missed steps when it starts again.
const SAVED_MODE_VAR: &str = "ManorMode";

/// When each mode starts, in minutes after midnight.
#[derive(Debug, Clone, Copy)]
pub(super) struct ModeTimes {
    pub(super) approved: i64,
    pub(super) maintenance: i64,
    pub(super) modifiable: i64,
}

fn mode_times(world: &World) -> ModeTimes {
    let g = &world.cfg.general;
    let maintenance = i64::from(g.alt_manor_refresh_time * 60 + g.alt_manor_refresh_min);
    ModeTimes {
        approved: i64::from(g.alt_manor_approve_time * 60 + g.alt_manor_approve_min),
        maintenance,
        modifiable: maintenance + i64::from(g.alt_manor_maintenance_min),
    }
}

pub(super) fn mode_at(utc_millis: i64, times: ModeTimes) -> ManorMode {
    let minute_of_day = wall_clock(utc_millis).rem_euclid(MILLIS_PER_DAY) / MILLIS_PER_MINUTE;
    if minute_of_day < times.approved || minute_of_day >= times.modifiable {
        ManorMode::Modifiable
    } else if minute_of_day >= times.maintenance {
        ManorMode::Maintenance
    } else {
        ManorMode::Approved
    }
}

/// When this mode ends the next time.
pub(super) fn next_mode_change_millis(mode: ManorMode, now_millis: i64, times: ModeTimes) -> i64 {
    let end_minute = match mode {
        ManorMode::Modifiable => times.approved,
        ManorMode::Maintenance => times.modifiable,
        ManorMode::Approved | ManorMode::Disabled => times.maintenance,
    };
    let now_on_wall = wall_clock(now_millis);
    let midnight = now_on_wall - now_on_wall.rem_euclid(MILLIS_PER_DAY);
    let end_today = midnight + end_minute * MILLIS_PER_MINUTE;
    let end = if end_today > now_on_wall {
        end_today
    } else {
        end_today + MILLIS_PER_DAY
    };
    utc_from_wall_clock(end)
}

pub(crate) fn schedule_manor_at_boot(world: &mut World) {
    if !world.cfg.general.allow_manor {
        world.manor.set_mode(ManorMode::Disabled);
        return;
    }
    let now = commons::util::now_millis();
    let mode_now = mode_at(now, mode_times(world));
    let saved_mode = global_vars::get(world, SAVED_MODE_VAR).and_then(ManorMode::from_name);
    world.manor.set_mode(saved_mode.unwrap_or(mode_now));
    while world.manor.mode() != mode_now {
        start_next_mode(world);
    }
    save_mode(world);
    arm_next_mode_change(world, now);
}

fn save_mode(world: &mut World) {
    let name = world.manor.mode().name();
    global_vars::set(world, SAVED_MODE_VAR, name);
}

pub(crate) fn next_mode_change_at(world: &World, now_millis: i64) -> i64 {
    next_mode_change_millis(world.manor.mode(), now_millis, mode_times(world))
}

fn arm_next_mode_change(world: &mut World, now_millis: i64) {
    let at = next_mode_change_at(world, now_millis);
    crate::game_loop::time::schedule_in_ms(world, at - now_millis, ScheduledTask::ManorModeChange);
}

pub(crate) fn advance_manor_mode(world: &mut World) {
    if world.manor.mode() == ManorMode::Disabled {
        return;
    }
    start_next_mode(world);
    save_mode(world);
    arm_next_mode_change(world, commons::util::now_millis());
}

fn start_next_mode(world: &mut World) {
    let castle_ids = owned_manor_castles(world);
    let next_mode = match world.manor.mode() {
        ManorMode::Approved => {
            for castle_id in castle_ids {
                settle_closing_period(world, castle_id);
                world.manor.roll_period(castle_id);
                gate_next_period_on_treasury(world, castle_id);
                store_manor(world, castle_id);
            }
            ManorMode::Maintenance
        }
        ManorMode::Maintenance => {
            for castle_id in castle_ids {
                notify_leader(
                    world,
                    castle_id,
                    sm_ids::THE_MANOR_INFORMATION_HAS_BEEN_UPDATED,
                );
            }
            ManorMode::Modifiable
        }
        ManorMode::Modifiable => {
            for castle_id in castle_ids {
                charge_next_period(world, castle_id);
                store_manor(world, castle_id);
            }
            ManorMode::Approved
        }
        ManorMode::Disabled => return,
    };
    world.manor.set_mode(next_mode);
}
