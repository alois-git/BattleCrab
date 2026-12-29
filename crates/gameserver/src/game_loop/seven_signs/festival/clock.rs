//! When the festivals start. Every hall opens at minutes 0, 20 and 40 of each
//! hour, and parties enter during the two minutes before.

use super::run;
use crate::game_loop::npc;
use crate::game_loop::time::wall_clock;
use crate::world::World;

const MS_PER_MINUTE: i64 = 60_000;
const SLOT_MINUTES: i64 = 20;
const REGISTRATION_MINUTE: i64 = 18;
/// A hall opens only when the competition lasts at least this much longer.
const FESTIVAL_LENGTH_MS: i64 = 18 * MS_PER_MINUTE;
/// How far back the clock looks for minutes a slow server missed.
const MISSED_MINUTES_LIMIT: i64 = 2;
const SHOUTING_GUIDES: [i32; 2] = [31127, 31137];

const REGISTER_NOW: &str = "The main event will start in 2 minutes. Please register now.";
const STARTING: &str = "The main event is now starting.";
const CLOSING_SOON: &str = "The main event will close in 5 minutes.";
const PREPARE_FOR_NEXT: &str =
    "The main event will finish in 2 minutes. Please prepare for the next game.";
const LAST_FESTIVAL_ENDING: &str =
    "The Festival of Darkness will end in 2 minutes. This was the last one of the competition.";

/// Whether parties can enter a festival now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Registration {
    Open,
    OpensInMinutes(i64),
    /// No further festival fits before the end of the competition.
    Closed,
}

pub(crate) fn registration(world: &World) -> Registration {
    if !world.seven_signs.is_competition() {
        return Registration::Closed;
    }
    let minute = world.now_millis().div_euclid(MS_PER_MINUTE);
    let minute_of_slot = minute_of_slot(minute);
    let next_opening_minute = minute - minute_of_slot + SLOT_MINUTES;
    if !has_time_for_a_festival(world, next_opening_minute) {
        Registration::Closed
    } else if minute_of_slot >= REGISTRATION_MINUTE {
        Registration::Open
    } else {
        Registration::OpensInMinutes(REGISTRATION_MINUTE - minute_of_slot)
    }
}

/// Minutes since the server's clock last showed minute 0, 20 or 40.
fn minute_of_slot(minute: i64) -> i64 {
    wall_clock(minute * MS_PER_MINUTE)
        .div_euclid(MS_PER_MINUTE)
        .rem_euclid(SLOT_MINUTES)
}

fn competition_left_ms(world: &World, minute: i64) -> i64 {
    world.seven_signs.next_period_change_ms - minute * MS_PER_MINUTE
}

fn has_time_for_a_festival(world: &World, opening_minute: i64) -> bool {
    competition_left_ms(world, opening_minute) >= FESTIVAL_LENGTH_MS
}

/// Does what each new minute asks for, once.
pub(super) fn check(world: &mut World) {
    let minute = world.now_millis().div_euclid(MS_PER_MINUTE);
    let first_minute = match world.festival.last_clock_minute {
        Some(last) => (last + 1).max(minute - MISSED_MINUTES_LIMIT),
        None => minute,
    };
    for due_minute in first_minute..=minute {
        world.festival.last_clock_minute = Some(due_minute);
        act_on_minute(world, due_minute);
    }
    if registration(world) != Registration::Open {
        run::free_halls_without_a_run(world);
    }
}

fn act_on_minute(world: &mut World, minute: i64) {
    match minute_of_slot(minute) {
        0 if has_time_for_a_festival(world, minute) => {
            shout_from_the_first_guides(world, STARTING);
            run::open_all_rooms(world, minute * MS_PER_MINUTE);
        }
        13 => shout_from_the_first_guides(world, CLOSING_SOON),
        16 => {
            let has_next_slot = competition_left_ms(world, minute) >= SLOT_MINUTES * MS_PER_MINUTE;
            let text = if has_next_slot {
                PREPARE_FOR_NEXT
            } else {
                LAST_FESTIVAL_ENDING
            };
            shout_from_the_first_guides(world, text);
        }
        REGISTRATION_MINUTE => {
            let opening_minute = minute + SLOT_MINUTES - REGISTRATION_MINUTE;
            if has_time_for_a_festival(world, opening_minute) {
                shout_from_the_first_guides(world, REGISTER_NOW);
            }
        }
        _ => {}
    }
}

fn shout_from_the_first_guides(world: &World, text: &str) {
    for guide_id in SHOUTING_GUIDES {
        if let Some(&guide) = world.npcs_by_id.get(&guide_id).and_then(|oids| oids.last()) {
            npc::say::npc_shout_text(world, guide, text);
        }
    }
}
