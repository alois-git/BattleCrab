//! Season transitions: noble ranks, trade points, the olympiad-end crowning,
//! the end-of-month snapshot, leaderboards and the validation-day end.

use super::UNCLAIMED_POINTS_VAR;
use super::arm_comp_schedule;
use super::compute_heroes;
use super::fire_at;
use super::is_online;
use super::next_olympiad_end;
use super::save_all;
use crate::db::DbCommand;
use crate::db::HeroRow;
use crate::db::OlympiadEomRow;
use crate::game_loop::clans::clan_of_or_zero;
use crate::network::server_packets as sp;
use crate::network::server_packets::SmParam;
use crate::network::server_packets::sm_ids;
use crate::scheduler::ScheduledTask;
use crate::world::World;
/// Matches a noble needs in the round to be ranked and paid gate passes
/// (`GET_ALL_CLASSIFIED_NOBLESS`).
const MIN_MATCHES_FOR_PASSES: i32 = 9;
/// Matches a noble needs to appear on the ranking page.
const MIN_MATCHES_FOR_LEADER_BOARD: i32 = 4;
/// The ranking page shows ten names, more while the points tie, never past
/// the query's `LIMIT 15`.
const LEADER_BOARD_NAMES: usize = 10;
const LEADER_BOARD_ROWS: usize = 15;

/// `Olympiad.loadNoblesRank` + `getNoblessePasses`: every noble with at least
/// 9 matches and some points banks them as gate-pass points on the
/// `UNCLAIMED_OLYMPIAD_POINTS` variable (a claimed hero adds
/// `OlympiadHeroPoints`), and their round points drop to 0. The 1–5 rank
/// tiers CT_0 computes only gate who is paid, so they are not kept.
fn store_noblesse_passes(world: &mut World) {
    let classified: Vec<i32> = world
        .olympiad
        .nobles
        .iter()
        .filter(|(_, n)| n.comp_done >= MIN_MATCHES_FOR_PASSES && n.points > 0)
        .map(|(&id, _)| id)
        .collect();
    let hero_points = world.cfg.olympiad.hero_points;
    for oid in classified {
        let hero = world.olympiad.is_hero(oid);
        let Some(noble) = world.olympiad.nobles.get_mut(&oid) else {
            continue;
        };
        let points = noble.points + if hero { hero_points } else { 0 };
        noble.points = 0;
        if !crate::game_loop::helpers::set_player_var_int(world, oid, UNCLAIMED_POINTS_VAR, points) {
            let _ = world.db.send(DbCommand::StoreCharVar {
                char_id: oid,
                var: UNCLAIMED_POINTS_VAR.to_string(),
                value: points.to_string(),
            });
        }
    }
}

/// `OlympiadEndTask`: the monthly round ends — enter the validation period,
/// crown the new heroes, and schedule the return to a fresh cycle.
pub(crate) fn handle_olympiad_end(world: &mut World) {
    if world.olympiad.period != 0 {
        return;
    }
    let ended = sp::system_message_with(
        sm_ids::PERIOD_S1_OF_THE_GRAND_OLYMPIAD_GAMES_HAS_NOW_ENDED,
        &[SmParam::Int(world.olympiad.current_cycle)],
    );
    world.broadcast_to_all_online(&ended);
    crate::game_loop::helpers::announce_to_all_online(world, "Olympiad Validation Period has began");
    world.olympiad.period = 1;

    // `Hero.resetData`: no hero has diary or fight pages until claimed.
    world.olympiad.hero_diary.clear();
    world.olympiad.hero_fights.clear();
    // Uncrown the previous cycle's (online) heroes and take their hero items,
    // then the offline owners' (`deleteItemsInDb`); then crown the new ones.
    let old: Vec<i32> = world.olympiad.heroes.iter().map(|(id, _)| *id).collect();
    for id in old {
        if is_online(world, id) {
            crate::game_loop::admin::hero::set_hero(world, id, false);
            destroy_hero_items(world, id);
        }
    }
    let _ = world.db.send(DbCommand::DeleteHeroItems);
    // The new crown grants **no** status yet: Java's `computeNewHeroes` writes
    // `claimed = false` and stops, so each hero must collect the title at the
    // Monument of Heroes (`claim_hero`) before `setHero` runs.
    let heroes = compute_heroes(world);
    world.olympiad.heroes = heroes;
    // Record each new hero's display data (name from the noble, clan from the
    // online player) for the `ExHeroList` window.
    world.olympiad.hero_info.clear();
    let crowned: Vec<i32> = world.olympiad.heroes.iter().map(|(id, _)| *id).collect();
    for id in crowned {
        let name = world
            .olympiad
            .nobles
            .get(&id)
            .map(|n| n.name.clone())
            .unwrap_or_default();
        let clan_id = clan_of_or_zero(world, id);
        world.olympiad.hero_info.insert(
            id,
            crate::model::olympiad::HeroInfo {
                name,
                clan_id,
                // A freshly-crowned hero has not written any words yet.
                message: String::new(),
            },
        );
    }
    tracing::info!(
        "Olympiad: round {} ended; {} heroes crowned.",
        world.olympiad.current_cycle,
        world.olympiad.heroes.len()
    );
    // Persist the crown (Java `Hero.computeNewHeroes`): bump each hero's count
    // and replace the `heroes` table so it survives relogs and applies to
    // offline heroes on their next login.
    let hero_rows: Vec<HeroRow> = world
        .olympiad
        .heroes
        .iter()
        .map(|&(char_id, class_id)| {
            let count = world
                .olympiad
                .hero_counts
                .get(&char_id)
                .copied()
                .unwrap_or(0)
                + 1;
            world.olympiad.hero_counts.insert(char_id, count);
            let info = world.olympiad.hero_info.get(&char_id);
            HeroRow {
                char_id,
                class_id,
                count,
                // Not persisted (no columns), but carried for consistency.
                name: info.map(|i| i.name.clone()).unwrap_or_default(),
                clan_id: info.map(|i| i.clan_id).unwrap_or(0),
                message: info.map(|i| i.message.clone()).unwrap_or_default(),
                // Java `computeNewHeroes` writes `claimed = false` for both the
                // re-crowned and the newly crowned: a fresh cycle must be
                // collected again at the monument.
                claimed: false,
                played: true,
            }
        })
        .collect();
    world.olympiad.claimed_heroes.clear();
    let _ = world.db.send(DbCommand::SaveHeroes { heroes: hero_rows });

    let now = commons::util::now_millis();
    let validation_period = world.cfg.olympiad.validation_period_ms;
    world.olympiad.validation_end = now + validation_period;
    save_all(world);
    // `updateMonthlyData`, which Java runs right after `saveOlympiadStatus`:
    // freeze this cycle's nobles as the leaderboard the Olympiad Manager shows
    // until the next round ends. The DB half rides the same channel behind
    // `save_all`'s `SaveOlympiad`, so it copies rows that are already written.
    snapshot_eom(world);
    store_noblesse_passes(world);
    world.scheduler.schedule(
        fire_at(world, validation_period),
        ScheduledTask::OlympiadValidationEnd,
    );
}

/// Java `Olympiad.updateMonthlyData` — replace the end-of-cycle snapshot with a
/// copy of the live nobles, in memory and in `olympiad_nobles_eom`.
fn snapshot_eom(world: &mut World) {
    world.olympiad.eom_nobles = world
        .olympiad
        .nobles
        .values()
        .map(|n| OlympiadEomRow {
            class_id: n.class_id,
            name: n.name.clone(),
            points: n.points,
            comp_done: n.comp_done,
            comp_won: n.comp_won,
        })
        .collect();
    let _ = world.db.send(DbCommand::SnapshotOlympiadEom);
}

/// `Olympiad.getClassLeaderBoard`: the class's nobles of the last completed
/// round (`OlympiadShowMonthlyWinners`, else the live round) with at least 4
/// matches, by points, matches and wins; ten names, more while the points
/// tie, then sorted by name.
pub(crate) fn class_leader_board(world: &World, class_id: i32) -> Vec<String> {
    let mut rows: Vec<OlympiadEomRow> = if world.cfg.olympiad.show_monthly_winners {
        world.olympiad.eom_nobles.iter().filter(|n| n.class_id == class_id).cloned().collect()
    } else {
        world
            .olympiad
            .nobles
            .values()
            .filter(|n| n.class_id == class_id)
            .map(|n| OlympiadEomRow {
                class_id: n.class_id,
                name: n.name.clone(),
                points: n.points,
                comp_done: n.comp_done,
                comp_won: n.comp_won,
            })
            .collect()
    };
    rows.retain(|n| n.comp_done >= MIN_MATCHES_FOR_LEADER_BOARD);
    rows.sort_by(|a, b| {
        b.points
            .cmp(&a.points)
            .then(b.comp_done.cmp(&a.comp_done))
            .then(b.comp_won.cmp(&a.comp_won))
    });
    let mut names: Vec<String> = Vec::new();
    let mut last_points = 0;
    for row in rows.into_iter().take(LEADER_BOARD_ROWS) {
        if names.len() >= LEADER_BOARD_NAMES && row.points != last_points {
            break;
        }
        last_points = row.points;
        names.push(row.name);
    }
    names.sort_by_key(|n| n.to_lowercase());
    names
}

/// `ValidationEndTask`: the validation period ends — start a new cycle's
/// competition period with a clean noble table.
pub(crate) fn handle_validation_end(world: &mut World) {
    crate::game_loop::helpers::announce_to_all_online(world, "Olympiad Validation Period has ended");
    world.olympiad.period = 0;
    world.olympiad.current_cycle += 1;
    world.olympiad.nobles.clear(); // `deleteNobles` (TRUNCATE olympiad_nobles)
    let now = commons::util::now_millis();
    world.olympiad.olympiad_end = next_olympiad_end(&world.cfg.olympiad, now);
    world.olympiad.next_weekly_change = now + world.cfg.olympiad.weekly_period_ms;
    let started = sp::system_message_with(
        sm_ids::PERIOD_S1_OF_THE_GRAND_OLYMPIAD_GAMES_HAS_STARTED,
        &[SmParam::Int(world.olympiad.current_cycle)],
    );
    world.broadcast_to_all_online(&started);
    save_all(world);
    tracing::info!(
        "Olympiad: validation ended; cycle {} begins.",
        world.olympiad.current_cycle
    );
    // Re-arm the competition window + the next period end.
    arm_comp_schedule(world, now);
    world.scheduler.schedule(
        fire_at(world, world.olympiad.olympiad_end - now),
        ScheduledTask::OlympiadEnd,
    );
}

/// `computeNewHeroes`' item sweep on an online former hero: unequip and
/// destroy every hero item, then one `InventoryUpdate`.
fn destroy_hero_items(world: &mut World, object_id: i32) {
    use crate::model::inventory::Inventory;
    let hero_items: Vec<(i32, i64)> = world
        .objects
        .get_component::<Inventory>(&object_id)
        .map(|inv| {
            inv.items()
                .iter()
                .filter(|item| crate::game_loop::items::is_hero_item(item.item_id))
                .map(|item| (item.object_id, item.count))
                .collect()
        })
        .unwrap_or_default();
    let changes: Vec<_> = hero_items
        .into_iter()
        .filter_map(|(item_oid, count)| {
            crate::game_loop::items::destroy_item_by_object_id(world, object_id, item_oid, count)
        })
        .collect();
    if !changes.is_empty() {
        crate::game_loop::character::inventory::send_inventory_update(world, object_id, changes);
    }
    crate::game_loop::character::player_info::broadcast_user_info(world, object_id);
}
