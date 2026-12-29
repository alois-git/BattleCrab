//! The end of a season: the gate passes, the new heroes, the snapshot for the
//! ranking page, and the start of the next season.

use super::UNCLAIMED_POINTS_VAR;
use super::{MIN_MATCHES_TO_BE_CLASSED, calendar, compute_heroes, is_online, save_all};
use crate::db::DbCommand;
use crate::db::HeroRow;
use crate::db::OlympiadEomRow;
use crate::game_loop::clans::clan_of_or_zero;
use crate::model::olympiad::NobleStats;
use crate::network::server_packets as sp;
use crate::network::server_packets::SmParam;
use crate::network::server_packets::sm_ids;
use crate::world::World;

/// A noble with fewer points gets no gate passes for them.
const MIN_POINTS_FOR_PASSES: i32 = 50;
/// Points above this give no further gate passes.
const MAX_POINTS_FOR_PASSES: i32 = 1000;
/// The ranking page shows ten names.
const LEADER_BOARD_NAMES: usize = 10;

/// The points that can be exchanged for gate passes. A new hero gets the hero
/// points on top, whatever the score.
fn points_for_passes(world: &World, noble: i32, score: i32) -> i32 {
    let own_points = if score < MIN_POINTS_FOR_PASSES {
        0
    } else {
        score.min(MAX_POINTS_FOR_PASSES)
    };
    let hero_points = if world.olympiad.is_crowned(noble) {
        world.cfg.olympiad.hero_points
    } else {
        0
    };
    own_points + hero_points
}

/// Every noble can exchange the points of the season for gate passes until the
/// next season ends.
fn store_noblesse_passes(world: &mut World) {
    let payments: Vec<(i32, i32)> = world
        .olympiad
        .nobles
        .iter()
        .map(|(&id, noble)| (id, points_for_passes(world, id, noble.points)))
        .filter(|&(_, points)| points > 0)
        .collect();
    for (oid, points) in payments {
        if !crate::game_loop::helpers::set_player_var_int(world, oid, UNCLAIMED_POINTS_VAR, points)
        {
            let _ = world.db.send(DbCommand::StoreCharVar {
                char_id: oid,
                var: UNCLAIMED_POINTS_VAR.to_string(),
                value: points.to_string(),
            });
        }
    }
}

/// `//endolympiad`: end the season now, or after the matches that are running.
/// Returns whether it has ended already.
pub(crate) fn request_season_end(world: &mut World) -> bool {
    let has_ended = world.olympiad.matches.is_empty();
    if has_ended {
        end_season(world, commons::util::now_millis());
    } else {
        world.olympiad.end_requested = true;
    }
    has_ended
}

/// Close the season, choose its heroes and start the next one at once.
pub(crate) fn end_season(world: &mut World, now_ms: i64) {
    let ended = sp::system_message_with(
        sm_ids::PERIOD_S1_OF_THE_GRAND_OLYMPIAD_GAMES_HAS_NOW_ENDED,
        &[SmParam::Int(world.olympiad.current_cycle)],
    );
    world.broadcast_to_all_online(&ended);

    // The snapshot copies the saved nobles, so they are saved first.
    save_all(world);
    snapshot_eom(world);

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

    store_noblesse_passes(world);
    start_season(world, now_ms);
}

/// Every noble starts again with the starting points and no matches.
fn start_season(world: &mut World, now_ms: i64) {
    let start_points = world.cfg.olympiad.start_points;
    for noble in world.olympiad.nobles.values_mut() {
        let name = std::mem::take(&mut noble.name);
        *noble = NobleStats::fresh(noble.class_id, name, start_points);
    }
    world.olympiad.current_cycle += 1;
    world.olympiad.season_start_ms = calendar::season_start_ms(&world.cfg.olympiad, now_ms);
    world.olympiad.weekly_bonuses_given = 0;
    world.olympiad.end_requested = false;
    let started = sp::system_message_with(
        sm_ids::PERIOD_S1_OF_THE_GRAND_OLYMPIAD_GAMES_HAS_STARTED,
        &[SmParam::Int(world.olympiad.current_cycle)],
    );
    world.broadcast_to_all_online(&started);
    save_all(world);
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

/// The best ten nobles of a class, best first. They come from the last season
/// (`OlympiadShowMonthlyWinners`), or else from the one that is running.
pub(crate) fn class_leader_board(world: &World, class_id: i32) -> Vec<String> {
    let mut rows: Vec<OlympiadEomRow> = if world.cfg.olympiad.show_monthly_winners {
        world
            .olympiad
            .eom_nobles
            .iter()
            .filter(|n| n.class_id == class_id)
            .cloned()
            .collect()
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
    rows.retain(|n| n.comp_done >= MIN_MATCHES_TO_BE_CLASSED);
    rows.sort_by(|a, b| {
        b.points
            .cmp(&a.points)
            .then(b.comp_done.cmp(&a.comp_done))
            .then(b.comp_won.cmp(&a.comp_won))
    });
    rows.into_iter()
        .take(LEADER_BOARD_NAMES)
        .map(|row| row.name)
        .collect()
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
