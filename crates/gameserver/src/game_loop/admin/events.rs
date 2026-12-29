//! `//event_start` and `//event_stop`: starts or stops an event. There is no schedule, so a
//! GM does it by hand.

use super::send_message;
use crate::game_loop::events;
use crate::world::World;

/// `//event_start [name]`: without a name it is the first one.
pub(super) fn admin_event_start(world: &mut World, client_id: u32, args: &[&str]) {
    let name = args.first().copied().unwrap_or(events::EVENT_NAMES[0]);
    if !events::EVENT_NAMES.contains(&name) {
        send_message(
            world,
            client_id,
            &format!(
                "Unknown event '{name}'. Known: {}.",
                events::EVENT_NAMES.join(", ")
            ),
        );
        return;
    }
    if events::start(world, name) {
        send_message(world, client_id, &format!("Event '{name}' started."));
    } else {
        send_message(
            world,
            client_id,
            &format!("Event '{name}' could not start (already running?)."),
        );
    }
}

/// `//event_stop [name]`: without a name it is the first event.
pub(super) fn admin_event_stop(world: &mut World, client_id: u32, args: &[&str]) {
    let name = args.first().copied().unwrap_or(events::EVENT_NAMES[0]);
    if events::stop(world, name) {
        send_message(world, client_id, &format!("Event '{name}' stopped."));
    } else {
        send_message(
            world,
            client_id,
            &format!("Event '{name}' was not running."),
        );
    }
}

/// `//event_bypass <name> <bypass>`: the buttons on the page of an event.
pub(super) fn admin_event_bypass(world: &mut World, client_id: u32, gm: i32, args: &[&str]) {
    let (Some(&name), bypass) = (args.first(), args.get(1).copied().unwrap_or("")) else {
        send_message(
            world,
            client_id,
            "Usage: //event_bypass <eventname> <bypass>",
        );
        return;
    };
    events::bypass(world, client_id, gm, name, bypass);
}
