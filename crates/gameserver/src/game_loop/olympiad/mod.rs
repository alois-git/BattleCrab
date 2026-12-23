//! The Grand Olympiad, ported from CT_0 `mechanics/olympiad/`: registration,
//! the daily competition window, the weekly points, the matches, the round
//! end with its heroes, and persistence. `docs/pure-interlude/olympiad_port.md`
//! lists what differs from the Java.
use crate::config::OlympiadConfig;
use crate::config::olympiad::OlympiadPeriod;
use crate::db::{DbCommand, OlympiadEomRow, OlympiadNobleRow};
use crate::game_loop::time::MILLIS_PER_DAY;
use crate::model::olympiad::NobleStats;
use crate::network::server_packets::sm_ids;
use crate::scheduler::{ScheduledTask, ms_to_ticks};
use crate::world::World;

/// How often the match maker sweeps while the window is open (CT_0
/// `OlympiadManager.run`'s `wait(30000)`).
const GAME_MANAGER_PERIOD_MS: i64 = 30_000;
/// The hero animation played on claiming (Java `new SocialAction(id, 20016)`).
const HERO_SOCIAL_ACTION: i32 = 20016;
/// Java `Hero.ACTION_RAID_KILLED` — the diary entry written by `setRBkilled`.
const HERO_ACTION_RAID_KILLED: i32 = 1;
/// Java `Hero.ACTION_HERO_GAINED` — the diary entry written by `setHeroGained`.
const HERO_ACTION_GAINED_HERO: i32 = 2;
/// Java `Hero.ACTION_CASTLE_TAKEN` — the diary entry written by `setCastleTaken`.
pub(crate) const HERO_ACTION_CASTLE_TAKEN: i32 = 3;
/// Noon, as milliseconds past midnight: a round ends at noon.
const NOON_MS_OF_DAY: i64 = 12 * 3600 * 1000;
/// "The registration period has ended" goes out this long before the window
/// closes.
const REGISTRATION_END_NOTICE_BEFORE_END_MS: i64 = 600_000;
/// The weekly points a noble may bank on top of 10 points per match played:
/// `OlympiadWeeklyPoints × 4`.
const WEEKS_OF_BANKED_POINTS: i32 = 4;

/// The per-character variable holding points earned this round but not yet
/// exchanged for gate passes (Java `Olympiad.UNCLAIMED_OLYMPIAD_POINTS_VAR`).
pub(crate) const UNCLAIMED_POINTS_VAR: &str = "UNCLAIMED_OLYMPIAD_POINTS";

/// CT_0's points clamp, used on load and by the weekly points:
/// `[0, OlympiadMaxPoints × done + OlympiadWeeklyPoints × 4]`.
pub(crate) fn clamp_points(cfg: &OlympiadConfig, points: i32, comp_done: i32) -> i32 {
    points.clamp(0, (cfg.max_points * comp_done + cfg.weekly_points * WEEKS_OF_BANKED_POINTS).max(0))
}

/// Days since the epoch of a civil date (proleptic Gregorian).
pub(crate) fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// `Olympiad.setNewOlympiadEnd`: by default the round ends on the 1st of next
/// month at noon; with `OlympiadUseCustomPeriodSettings` it runs
/// `OlympiadPeriodMultiplier` days or weeks from noon today, less the
/// validation day.
pub(crate) fn next_olympiad_end(cfg: &OlympiadConfig, now_ms: i64) -> i64 {
    let noon_today = now_ms - ms_of_day(now_ms) + NOON_MS_OF_DAY;
    let multiplier = i64::from(cfg.period_multiplier.max(1));
    if !cfg.use_custom_period_settings {
        let (year, month, _) = commons::util::civil_from_days(now_ms.div_euclid(MILLIS_PER_DAY));
        let (year, month) = if month == 12 { (year + 1, 1) } else { (year, month + 1) };
        return days_from_civil(year, month, 1) * MILLIS_PER_DAY + NOON_MS_OF_DAY;
    }
    match cfg.period {
        OlympiadPeriod::Day => noon_today + (multiplier - 1) * MILLIS_PER_DAY,
        OlympiadPeriod::Week => noon_today + (multiplier * 7 - 1) * MILLIS_PER_DAY,
        OlympiadPeriod::Month => {
            let (year, month, day) = commons::util::civil_from_days(now_ms.div_euclid(MILLIS_PER_DAY));
            let months = month - 1 + multiplier;
            days_from_civil(year + months / 12, months % 12 + 1, day) * MILLIS_PER_DAY + NOON_MS_OF_DAY
                - MILLIS_PER_DAY
        }
    }
}

/// Day of week for an epoch-millis instant, 0 = Sunday … 6 = Saturday (epoch
/// day 0, 1970-01-01, was a Thursday → offset 4).
fn day_of_week(now_ms: i64) -> i64 {
    (now_ms.div_euclid(MILLIS_PER_DAY) + 4).rem_euclid(7)
}

fn ms_of_day(now_ms: i64) -> i64 {
    now_ms.rem_euclid(MILLIS_PER_DAY)
}

/// The days the window opens, 0 = Sunday: every day, unless the custom period
/// settings name `OlympiadCompetitionDays` (Java `Calendar` numbering, Sunday
/// = 1).
fn competition_days(cfg: &OlympiadConfig) -> Vec<i64> {
    if !cfg.use_custom_period_settings {
        return (0..7).collect();
    }
    cfg.competition_days.iter().map(|&d| (i64::from(d) - 1).rem_euclid(7)).collect()
}

/// Whether `now_ms` falls inside a competition window.
pub(crate) fn in_comp_window(cfg: &OlympiadConfig, now_ms: i64) -> bool {
    let start = cfg.comp_start_ms_of_day();
    competition_days(cfg).contains(&day_of_week(now_ms))
        && (start..start + cfg.comp_period_ms).contains(&ms_of_day(now_ms))
}

/// The epoch-millis instant the window covering `now_ms` closes.
fn window_end(cfg: &OlympiadConfig, now_ms: i64) -> i64 {
    now_ms - ms_of_day(now_ms) + cfg.comp_start_ms_of_day() + cfg.comp_period_ms
}

/// Milliseconds from `now_ms` to the next window opening strictly in the
/// future (Java `getMillisToCompBegin` / `setNewCompBegin`).
pub(crate) fn next_comp_start_delay_ms(cfg: &OlympiadConfig, now_ms: i64) -> i64 {
    let days = competition_days(cfg);
    let today_start = now_ms - ms_of_day(now_ms) + cfg.comp_start_ms_of_day();
    for d in 0..8 {
        let candidate = today_start + d * MILLIS_PER_DAY;
        if candidate > now_ms && days.contains(&day_of_week(candidate)) {
            return candidate - now_ms;
        }
    }
    MILLIS_PER_DAY
}

/// Convert a wall-clock delay to a scheduler fire tick (>= next tick).
fn fire_at(world: &World, delay_ms: i64) -> u64 {
    // `.max(1)` on the *ticks*: the Olympiad poll must always land on a later
    // tick, or a zero-delay reschedule would spin inside one tick.
    world.tick + ms_to_ticks(delay_ms).max(1)
}

/// Arm the competition-window and weekly-refresh schedules at boot (Java
/// `Olympiad.init` + `scheduleWeeklyChange`). Called once the persisted state
/// has been applied.
pub(crate) fn schedule_at_boot(world: &mut World) {
    let now = commons::util::now_millis();
    let wk_delay = world.olympiad.next_weekly_change - now;
    world.scheduler.schedule(
        fire_at(world, wk_delay),
        ScheduledTask::OlympiadWeeklyChange,
    );
    if world.olympiad.period == 0 {
        arm_comp_schedule(world, now);
        if world.olympiad.olympiad_end <= now {
            // Fresh install, or the end elapsed while the server was down: set a
            // new period boundary rather than ending instantly.
            world.olympiad.olympiad_end = next_olympiad_end(&world.cfg.olympiad, now);
        }
        world.scheduler.schedule(
            fire_at(world, world.olympiad.olympiad_end - now),
            ScheduledTask::OlympiadEnd,
        );
    } else {
        world.scheduler.schedule(
            fire_at(world, world.olympiad.validation_end - now),
            ScheduledTask::OlympiadValidationEnd,
        );
    }
}

/// Open the window now if we are inside one, otherwise schedule the next.
fn arm_comp_schedule(world: &mut World, now: i64) {
    if in_comp_window(&world.cfg.olympiad, now) {
        open_comp_window(world, now);
    } else {
        world.scheduler.schedule(
            fire_at(world, next_comp_start_delay_ms(&world.cfg.olympiad, now)),
            ScheduledTask::OlympiadCompStart,
        );
    }
}

/// `updateCompStatus`'s start task: open the window, announce it, start the
/// match maker, and schedule the registration-end notice and the close.
fn open_comp_window(world: &mut World, now: i64) {
    world.olympiad.in_comp_period = true;
    world.olympiad.idle_sweeps = 0;
    let end = window_end(&world.cfg.olympiad, now);
    world.olympiad.comp_end_tick = fire_at(world, end - now);
    world
        .scheduler
        .schedule(world.olympiad.comp_end_tick, ScheduledTask::OlympiadCompEnd);
    let notice_in = end - now - REGISTRATION_END_NOTICE_BEFORE_END_MS;
    if notice_in > 0 {
        world
            .scheduler
            .schedule(fire_at(world, notice_in), ScheduledTask::OlympiadRegistrationEnd);
    }
    broadcast_sm(
        world,
        sm_ids::SHARPEN_YOUR_SWORDS_TIGHTEN_THE_STITCHINGS_IN_YOUR_ARMOR_AND_MAKE_HASTE_TO_A_GRAND_OLYMPIAD_MANAGER_BATTLES_IN_THE_GRAND_OLYMPIAD_GAMES_ARE_NOW_TAKING_PLACE,
    );
    tracing::info!("Olympiad: competition window open.");
    world.scheduler.schedule(
        fire_at(world, GAME_MANAGER_PERIOD_MS),
        ScheduledTask::OlympiadGameManager,
    );
}

fn broadcast_sm(world: &World, sm: i16) {
    world.broadcast_to_all_online(&crate::network::server_packets::system_message_with(sm, &[]));
}

/// `OlympiadCompStart`: begin the day's competition window.
pub(crate) fn handle_comp_start(world: &mut World) {
    if world.olympiad.period != 0 {
        return;
    }
    open_comp_window(world, commons::util::now_millis());
}

/// "The Grand Olympiad registration period has ended."
pub(crate) fn handle_registration_end(world: &mut World) {
    if world.olympiad.in_comp_period {
        broadcast_sm(world, sm_ids::THE_GRAND_OLYMPIAD_REGISTRATION_PERIOD_HAS_ENDED);
    }
}

/// `updateCompStatus`'s end task: close the window, clear the waiting lists
/// (matches already running play out), save, and schedule the next window.
pub(crate) fn handle_comp_end(world: &mut World) {
    if world.olympiad.period != 0 {
        return;
    }
    world.olympiad.in_comp_period = false;
    world.olympiad.non_class_registers.clear();
    world.olympiad.class_registers.clear();
    broadcast_sm(
        world,
        sm_ids::MUCH_CARNAGE_HAS_BEEN_LEFT_FOR_THE_CLEANUP_CREW_OF_THE_OLYMPIAD_STADIUM_BATTLES_IN_THE_GRAND_OLYMPIAD_GAMES_ARE_NOW_OVER,
    );
    tracing::info!("Olympiad: competition window closed.");
    save_all(world);
    let now = commons::util::now_millis();
    world.scheduler.schedule(
        fire_at(world, next_comp_start_delay_ms(&world.cfg.olympiad, now)),
        ScheduledTask::OlympiadCompStart,
    );
}

/// `scheduleWeeklyChange` / `addWeeklyPoints`: every noble gets the weekly
/// points, clamped as on load (skipped during the validation period).
pub(crate) fn handle_weekly_change(world: &mut World) {
    let cfg = world.cfg.olympiad.clone();
    if world.olympiad.period == 0 {
        for noble in world.olympiad.nobles.values_mut() {
            noble.points = clamp_points(&cfg, noble.points + cfg.weekly_points, noble.comp_done);
        }
    }
    let now = commons::util::now_millis();
    world.olympiad.next_weekly_change = now + cfg.weekly_period_ms;
    world.scheduler.schedule(
        fire_at(world, cfg.weekly_period_ms),
        ScheduledTask::OlympiadWeeklyChange,
    );
}

mod heroes;
pub(crate) mod manager;
pub(crate) mod matches;
mod observer;
mod registration;
mod season;

pub(crate) use heroes::{
    add_diary_entry, apply_hero_records_loaded, apply_heroes_loaded, claim_hero, compute_heroes,
    on_enter_world, record_raid_kill, save_hero_messages, show_hero_diary, show_hero_fights,
};
use matches::is_online;
#[cfg(test)]
pub(crate) use matches::start_match;
pub(crate) use matches::{
    handle_countdown, handle_game_manager, handle_match_tick, in_match, strip_buffs,
};
pub(crate) use observer::{enter_observer, is_observing, leave_observer, send_match_list};
use registration::send_sm_int;
pub(crate) use registration::{register, remove_disconnected_competitor, unregister, waiting_list};
pub(crate) use season::{class_leader_board, handle_olympiad_end, handle_validation_end};

/// Apply the boot-loaded `olympiad_data` + `olympiad_nobles` (Java
/// `Olympiad.load` / `loadNoblesRank`) into the live state.
pub(crate) fn apply_loaded(
    world: &mut World,
    current_cycle: i32,
    period: i32,
    olympiad_end: i64,
    validation_end: i64,
    next_weekly_change: i64,
    nobles: Vec<OlympiadNobleRow>,
    eom: Vec<OlympiadEomRow>,
) {
    let cfg = world.cfg.olympiad.clone();
    let oly = &mut world.olympiad;
    oly.eom_nobles = eom;
    oly.current_cycle = current_cycle;
    oly.period = period;
    oly.olympiad_end = olympiad_end;
    oly.validation_end = validation_end;
    oly.next_weekly_change = next_weekly_change;
    oly.nobles = nobles
        .into_iter()
        .map(|n| {
            (
                n.char_id,
                NobleStats {
                    class_id: n.class_id,
                    name: n.name,
                    points: clamp_points(&cfg, n.points, n.comp_done),
                    comp_done: n.comp_done,
                    comp_won: n.comp_won,
                    comp_lost: n.comp_lost,
                    comp_drawn: n.comp_drawn,
                },
            )
        })
        .collect();
    tracing::info!(
        "GameLoop: loaded Olympiad (cycle {current_cycle}, period {period}, {} nobles).",
        world.olympiad.nobles.len()
    );
}

/// `Olympiad.saveOlympiadStatus` + `saveNobleData` — persist the period row and
/// every noble record. Called on shutdown (and can be called on demand).
pub(crate) fn save_all(world: &World) {
    let oly = &world.olympiad;
    let nobles = oly
        .nobles
        .iter()
        .map(|(&char_id, n)| OlympiadNobleRow {
            char_id,
            name: String::new(),
            class_id: n.class_id,
            points: n.points,
            comp_done: n.comp_done,
            comp_won: n.comp_won,
            comp_lost: n.comp_lost,
            comp_drawn: n.comp_drawn,
        })
        .collect();
    let _ = world.db.send(DbCommand::SaveOlympiad {
        current_cycle: oly.current_cycle,
        period: oly.period,
        olympiad_end: oly.olympiad_end,
        validation_end: oly.validation_end,
        next_weekly_change: oly.next_weekly_change,
        nobles,
    });
}
