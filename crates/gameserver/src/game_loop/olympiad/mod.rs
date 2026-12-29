//! The Grand Olympiad: registration, the daily match hours, the matches, the
//! weekly points, the end of the season with its heroes, and what is saved.
//!
//! As in aCis (`Olympiad.onTick`), one timer looks at the clock every second and
//! does whatever is due. A server that was down when a season ended or when the
//! weekly points were due therefore catches up when it starts.
use crate::db::{DbCommand, OlympiadEomRow, OlympiadNobleRow};
use crate::game_loop::time::{MILLIS_PER_MINUTE, TICKS_PER_SECOND};
use crate::model::olympiad::NobleStats;
use crate::network::server_packets::sm_ids;
use crate::scheduler::{ScheduledTask, ms_to_ticks};
use crate::world::World;

/// The hero animation played on claiming.
const HERO_SOCIAL_ACTION: i32 = 16;
/// Java `Hero.ACTION_RAID_KILLED` — the diary entry written by `setRBkilled`.
const HERO_ACTION_RAID_KILLED: i32 = 1;
/// Java `Hero.ACTION_HERO_GAINED` — the diary entry written by `setHeroGained`.
const HERO_ACTION_GAINED_HERO: i32 = 2;
/// Java `Hero.ACTION_CASTLE_TAKEN` — the diary entry written by `setCastleTaken`.
pub(crate) const HERO_ACTION_CASTLE_TAKEN: i32 = 3;
/// Registration closes this long before the match hours end.
const REGISTRATION_CLOSES_BEFORE_END_MS: i64 = 10 * MILLIS_PER_MINUTE;
/// Matches a noble needs in a season to become a hero and to appear on the
/// ranking page.
const MIN_MATCHES_TO_BE_CLASSED: i32 = 9;

/// The per-character variable holding the points of the last season that can
/// still be exchanged for gate passes.
pub(crate) const UNCLAIMED_POINTS_VAR: &str = "UNCLAIMED_OLYMPIAD_POINTS";

/// Convert a delay to a scheduler tick, never the current one.
fn fire_at(world: &World, delay_ms: i64) -> u64 {
    world.tick + ms_to_ticks(delay_ms).max(1)
}

/// Start the timer, once the saved season and the heroes have been applied.
pub(crate) fn schedule_at_boot(world: &mut World) {
    schedule_next_tick(world);
}

fn schedule_next_tick(world: &mut World) {
    world
        .scheduler
        .schedule(world.tick + TICKS_PER_SECOND, ScheduledTask::OlympiadTick);
}

pub(crate) fn handle_tick(world: &mut World) {
    advance(world, commons::util::now_millis());
    schedule_next_tick(world);
}

/// Do whatever is due at `now_ms`. The season ends once the last match is over,
/// so that no result lands in the wrong season. Until then no match starts.
pub(crate) fn advance(world: &mut World, now_ms: i64) {
    follow_match_hours(world, now_ms);
    give_due_weekly_points(world, now_ms);
    let season_end = calendar::season_end_ms(&world.cfg.olympiad, world.olympiad.season_start_ms);
    let season_is_over = world.olympiad.end_requested || now_ms >= season_end;
    if !season_is_over {
        matches::make_matches(world);
    } else if world.olympiad.matches.is_empty() {
        end_season(world, now_ms);
        give_due_weekly_points(world, now_ms);
    }
}

fn follow_match_hours(world: &mut World, now_ms: i64) {
    let end_ms = calendar::match_hours_end_ms(&world.cfg.olympiad, now_ms);
    match (world.olympiad.in_comp_period, end_ms) {
        (false, Some(end_ms)) => open_match_hours(world, end_ms - now_ms),
        (true, None) => close_match_hours(world),
        _ => {}
    }
    if let Some(end_ms) = end_ms
        && end_ms - now_ms <= REGISTRATION_CLOSES_BEFORE_END_MS
        && !world.olympiad.registration_end_announced
    {
        world.olympiad.registration_end_announced = true;
        broadcast_sm(
            world,
            sm_ids::THE_GRAND_OLYMPIAD_REGISTRATION_PERIOD_HAS_ENDED,
        );
    }
}

pub(crate) fn open_match_hours(world: &mut World, length_ms: i64) {
    world.olympiad.in_comp_period = true;
    world.olympiad.registration_end_announced = false;
    world.olympiad.last_classed_delay_notice_tick = world.tick;
    world.olympiad.last_non_classed_delay_notice_tick = world.tick;
    world.olympiad.comp_end_tick = fire_at(world, length_ms);
    broadcast_sm(
        world,
        sm_ids::SHARPEN_YOUR_SWORDS_TIGHTEN_THE_STITCHINGS_IN_YOUR_ARMOR_AND_MAKE_HASTE_TO_A_GRAND_OLYMPIAD_MANAGER_BATTLES_IN_THE_GRAND_OLYMPIAD_GAMES_ARE_NOW_TAKING_PLACE,
    );
    tracing::info!("Olympiad: match hours started.");
}

/// Empty the waiting lists. Matches that are already running are played out.
pub(crate) fn close_match_hours(world: &mut World) {
    world.olympiad.in_comp_period = false;
    world.olympiad.non_class_registers.clear();
    world.olympiad.class_registers.clear();
    broadcast_sm(
        world,
        sm_ids::MUCH_CARNAGE_HAS_BEEN_LEFT_FOR_THE_CLEANUP_CREW_OF_THE_OLYMPIAD_STADIUM_BATTLES_IN_THE_GRAND_OLYMPIAD_GAMES_ARE_NOW_OVER,
    );
    tracing::info!("Olympiad: match hours over.");
    save_all(world);
}

fn broadcast_sm(world: &World, sm: i16) {
    world.broadcast_to_all_online(&crate::network::server_packets::system_message_with(
        sm,
        &[],
    ));
}

/// Every noble gets the weekly points, also one who has not fought this season.
fn give_due_weekly_points(world: &mut World, now_ms: i64) {
    let cfg = &world.cfg.olympiad;
    let due = calendar::weekly_bonuses_due(cfg, world.olympiad.season_start_ms, now_ms);
    let missing = due - world.olympiad.weekly_bonuses_given;
    if missing <= 0 {
        return;
    }
    let points = cfg.weekly_points * missing;
    for noble in world.olympiad.nobles.values_mut() {
        noble.points += points;
    }
    world.olympiad.weekly_bonuses_given = due;
    save_all(world);
}

mod calendar;
mod heroes;
pub(crate) mod manager;
pub(crate) mod matches;
mod observer;
mod registration;
mod season;

pub(crate) use calendar::days_from_civil;
pub(crate) use heroes::{
    add_diary_entry, apply_hero_records_loaded, apply_heroes_loaded, claim_hero, compute_heroes,
    on_enter_world, record_raid_kill, save_hero_messages, show_hero_diary, show_hero_fights,
};
use matches::is_online;
#[cfg(test)]
pub(crate) use matches::start_match;
pub(crate) use matches::{
    count_damage, fighter_falls, handle_countdown, handle_match_tick, in_match, strip_buffs,
};
pub(crate) use observer::{enter_observer, is_observing, leave_observer, send_match_list};
use registration::send_sm_int;
pub(crate) use registration::{
    Registration, register, remove_disconnected_competitor, unregister, waiting_list,
};
pub(crate) use season::{class_leader_board, end_season, request_season_end};

/// Apply the saved season and nobles. A server that has never saved a season
/// starts with the one of the current month.
pub(crate) fn apply_loaded(
    world: &mut World,
    season: SavedSeason,
    nobles: Vec<OlympiadNobleRow>,
    eom: Vec<OlympiadEomRow>,
) {
    let now_ms = commons::util::now_millis();
    let cfg = &world.cfg.olympiad;
    let (season_start_ms, weekly_bonuses_given) = if season.start_ms == 0 {
        let start_ms = calendar::season_start_ms(cfg, now_ms);
        (
            start_ms,
            calendar::weekly_bonuses_due(cfg, start_ms, now_ms),
        )
    } else {
        (season.start_ms, season.weekly_bonuses_given)
    };
    let oly = &mut world.olympiad;
    oly.eom_nobles = eom;
    oly.current_cycle = season.cycle;
    oly.season_start_ms = season_start_ms;
    oly.weekly_bonuses_given = weekly_bonuses_given;
    oly.nobles = nobles
        .into_iter()
        .map(|n| {
            (
                n.char_id,
                NobleStats {
                    class_id: n.class_id,
                    name: n.name,
                    points: n.points,
                    comp_done: n.comp_done,
                    comp_won: n.comp_won,
                    comp_lost: n.comp_lost,
                    comp_drawn: n.comp_drawn,
                },
            )
        })
        .collect();
    tracing::info!(
        "GameLoop: loaded Olympiad (season {}, {} nobles).",
        season.cycle,
        world.olympiad.nobles.len()
    );
}

pub(crate) use crate::db::SavedOlympiadSeason as SavedSeason;

/// Save the season and every noble.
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
        season: SavedSeason {
            cycle: oly.current_cycle,
            start_ms: oly.season_start_ms,
            weekly_bonuses_given: oly.weekly_bonuses_given,
        },
        nobles,
    });
}
