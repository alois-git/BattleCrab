//! Starts and stops the custom events. The Race is the only one. An event starts from the
//! schedule in its `config.xml` or with `//event_start`.

use crate::model::Player;
use crate::scripts::race;
use crate::world::World;

/// The events the engine knows, for the admin panel / listing.
pub(crate) const EVENT_NAMES: &[&str] = &[race::NAME];

/// Returns false if there is no such event or it refused to start, for example because it
/// is already running.
pub(crate) fn start(world: &mut World, name: &str) -> bool {
    match name {
        race::NAME => race::event_start(world),
        _ => false,
    }
}

/// Returns false if there is no such event or it is not running.
pub(crate) fn stop(world: &mut World, name: &str) -> bool {
    match name {
        race::NAME => race::event_stop(world),
        _ => false,
    }
}

/// Reads the schedule of each event from its `config.xml` and sets the first start. Every
/// start then schedules the next one.
pub(crate) fn schedule_at_boot(world: &mut World) {
    let root = world.data.root.clone();
    for (name, dir) in [(race::NAME, "Race")] {
        let path = format!("{root}data/scripts/custom/events/{dir}/config.xml");
        for (index, pattern) in load_schedule(&path).into_iter().enumerate() {
            arm_schedule(world, name, index, &pattern);
        }
    }
}

/// Whether the player takes part in an event. No event sets this at the moment.
pub(crate) fn is_on_event(world: &World, player: i32) -> bool {
    world
        .objects
        .get_component::<Player>(&player)
        .is_some_and(|p| p.on_event)
}

/// Whether two players are on the same event team.
pub(crate) fn same_team(world: &World, a: i32, b: i32) -> bool {
    let team_of = |player: i32| {
        world
            .objects
            .get_component::<Player>(&player)
            .map_or(0, |p| p.team)
    };
    is_on_event(world, a) && team_of(a) != 0 && team_of(a) == team_of(b)
}

/// Handles `//event_bypass <name> <bypass>`. Only the Race uses it.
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

/// Schedules the next start of an event.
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

/// Starts the event and schedules its next start.
pub(crate) fn on_schedule_fired(
    world: &mut World,
    name: &'static str,
    index: usize,
    pattern: String,
) {
    start(world, name);
    arm_schedule(world, name, index, &pattern);
}
