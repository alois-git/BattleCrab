//! The event engine — the Rust counterpart of the `Event`-derived scripts
//! (`Event extends Quest`, adding `eventStart`/`eventStop`/`eventBypass`) plus
//! their schedule. Java has no central engine class; each event drives itself.
//! The port centralizes the *lifecycle* (start/stop a named event) so the admin
//! trigger — and, later, a cron schedule — can drive any registered event,
//! while each event's logic and state live in its own module.
//!
//! Only the Race is ported; the other custom events, TvT included, are not
//! retail Interlude and stay out of this port. An event starts from the cron
//! schedule in its `config.xml` ([`schedule_at_boot`]; none in this dist) or
//! from `//event_start` (`game_loop/admin/events.rs`).

use crate::model::Player;
use crate::scripts::race;
use crate::world::World;

/// The events the engine knows, for the admin panel / listing.
pub(crate) const EVENT_NAMES: &[&str] = &[race::NAME];

/// `Event.eventStart(eventMaker)` for the named event. Returns `false` when the
/// name is unknown or the event refused to start (already running).
pub(crate) fn start(world: &mut World, name: &str) -> bool {
    match name {
        race::NAME => race::event_start(world),
        _ => false,
    }
}

/// `Event.eventStop()` for the named event. Returns `false` when the name is
/// unknown or the event was not running.
pub(crate) fn stop(world: &mut World, name: &str) -> bool {
    match name {
        race::NAME => race::event_stop(world),
        _ => false,
    }
}

/// Java's per-event `loadConfig()`: read each event's `config.xml`, parse its
/// `<schedule pattern="…">` entries, and arm the first firing of each. Called
/// once at boot; every firing re-arms itself.
pub(crate) fn schedule_at_boot(world: &mut World) {
    let root = world.data.root.clone();
    for (name, dir) in [(race::NAME, "Race")] {
        let path = format!("{root}data/scripts/custom/events/{dir}/config.xml");
        for (index, pattern) in load_schedule(&path).into_iter().enumerate() {
            arm_schedule(world, name, index, &pattern);
        }
    }
}

/// `Player.isOnEvent()`: set by an event script while the player takes part.
/// No ported event sets it, but the core checks that read it stay.
pub(crate) fn is_on_event(world: &World, player: i32) -> bool {
    world
        .objects
        .get_component::<Player>(&player)
        .is_some_and(|p| p.on_event)
}

/// `isOnEvent() && !isOnSoloEvent() && getTeam() == target.getTeam()`: two
/// players on the same event team.
pub(crate) fn same_team(world: &World, a: i32, b: i32) -> bool {
    let team_of = |player: i32| {
        world
            .objects
            .get_component::<Player>(&player)
            .map_or(0, |p| p.team)
    };
    is_on_event(world, a) && team_of(a) != 0 && team_of(a) == team_of(b)
}

/// `Event.eventBypass`, from `//event_bypass <name> <bypass>`. Only the Race
/// answers it.
pub(crate) fn bypass(world: &mut World, client_id: u32, player: i32, name: &str, bypass: &str) {
    if name == race::NAME {
        race::event_bypass(world, client_id, player, bypass);
    }
}

/// The `<schedule pattern="…">` entries of an event's `config.xml`.
pub(crate) fn load_schedule(path: &str) -> Vec<String> {
    let Ok(text) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut reader = quick_xml::Reader::from_str(&text);
    reader.config_mut().trim_text(true);
    let mut buf = Vec::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(quick_xml::events::Event::Start(e)) | Ok(quick_xml::events::Event::Empty(e)) => {
                if e.name().as_ref() == "schedule"
                    && let Some(pattern) = e
                        .attributes()
                        .flatten()
                        .find(|a| a.key.as_ref() == "pattern")
                        .map(|a| a.value.into_owned())
                {
                    out.push(pattern);
                }
            }
            Ok(quick_xml::events::Event::Eof) | Err(_) => break,
            _ => {}
        }
        buf.clear();
    }
    out
}

/// Arm one schedule slot's next firing (Java `getTimers().addTimer("Schedule<n>",
/// …, schedulingPattern.getDelayToNextFromNow())`).
pub(crate) fn arm_schedule(world: &mut World, name: &'static str, index: usize, pattern: &str) {
    let Some(parsed) = commons::cron::SchedulingPattern::parse(pattern) else {
        tracing::warn!("Events: bad schedule pattern [{pattern}], ignored.");
        return;
    };
    // The patterns are in local time.
    let now = crate::game_loop::time::wall_clock(commons::util::now_millis());
    let Some(delay_ms) = parsed.delay_from(now) else {
        tracing::warn!("Events: schedule pattern [{pattern}] never fires, ignored.");
        return;
    };
    tracing::info!(
        "Events: {} scheduled in {} s (pattern [{pattern}]).",
        name,
        delay_ms / 1000
    );
    crate::game_loop::time::schedule_in_ms(
        world,
        delay_ms,
        crate::scheduler::ScheduledTask::EventSchedule {
            name,
            index,
            pattern: pattern.to_string(),
        },
    );
}

/// A schedule slot fired: start the event and re-arm for the next occurrence
/// (Java re-adds the timer with `getDelayToNextFromNow() + 1000`).
pub(crate) fn on_schedule_fired(
    world: &mut World,
    name: &'static str,
    index: usize,
    pattern: String,
) {
    start(world, name);
    arm_schedule(world, name, index, &pattern);
}
