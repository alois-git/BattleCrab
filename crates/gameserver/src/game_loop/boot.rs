//! Fills the world at boot and saves it at shutdown.

use super::commerce::offline_trade;
use super::events;
use super::items::cursed_weapon;
use super::net;
use super::olympiad;
use super::space::boats;
use super::upkeep::daily_tasks;
use super::upkeep::restart;
use crate::game_loop::items::ground_items;
use crate::game_loop::npc::area;
use crate::game_loop::npc::bosses::boss_respawn;
use crate::game_loop::npc::doors;
use crate::scheduler::ScheduledTask;
use crate::world::World;
/// Prepares the world before anyone can log in: NPCs, doors and the regular tasks.
pub(super) fn boot(world: &mut World) {
    let _ = world
        .db
        .send(crate::db::DbCommand::MarkAllCharactersOffline);
    crate::game_loop::npc::spawn_all(world);
    // DoorData's boot spawn (entities + BY_TIME cycles; the collision grid
    // was registered into the GeoEngine in main.rs, before it was shared).
    crate::model::door::spawn_doors(world);
    doors::start_time_cycles(world);
    crate::model::static_object::spawn_static_objects(world);
    daily_tasks::schedule_initial_daily_reset(world);
    daily_tasks::schedule_castle_tax_day(world);
    crate::game_loop::character::reco::schedule_recommend_reset(world);
    restart::schedule_server_restart(world);
    // Grand bosses are not spawned here. Their data arrives later from the database
    // (`DbEvent::GrandBossesLoaded`), and that handler spawns them.
    boats::spawn_boats(world);
    // Toma is not in the spawn data. His script puts him into the world and moves him.
    area::spawn_at_boot(world);
    // Lets the quests set up what they need at boot, such as their own NPCs.
    crate::game_loop::quests::notify_load(world);
    events::schedule_at_boot(world);
    // Checks once a second which creatures came into the sight of an NPC. It reschedules
    // itself.
    world
        .scheduler
        .schedule(world.tick + 10, ScheduledTask::CreatureSeeSweep);
    // The Monster Race starts when its history has been loaded, see
    // `monster_race::on_mdt_loaded`.
}

/// Saves everything at shutdown. The game thread ends after this, and only then the
/// database thread is told to stop, so it still handles all these commands.
pub(super) fn shutdown_flush(world: &mut World) {
    net::save_all_players(world);
    let _ = world
        .db
        .send(crate::db::DbCommand::MarkAllCharactersOffline);
    // Only needed if the offline shops are not saved during play. Otherwise the rows are
    // already up to date.
    offline_trade::store_offliners(world);
    // The raid bosses keep their HP after a restart.
    boss_respawn::save_all_bosses(world);
    crate::game_loop::grand_boss::store_all(world);
    olympiad::save_all(world);
    olympiad::save_hero_messages(world);
    // `Shutdown`: `saveSevenSignsData` + `saveSevenSignsStatus`.
    crate::game_loop::seven_signs::save_on_shutdown(world);
    // During play a cursed weapon is only saved when it changes hands or kills. Without
    // this, a restart would lose what happened since.
    cursed_weapon::save_all(world);
    if world.cfg.general.alt_fish_championship_enabled {
        crate::game_loop::activities::fishing::championship::save(world);
    }
    // Items on the ground are otherwise only saved from time to time.
    ground_items::store_all(world);
}
