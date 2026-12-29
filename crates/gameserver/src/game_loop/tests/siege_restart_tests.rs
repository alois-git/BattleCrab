//! A castle siege across a server restart. Every restart goes through the real
//! database thread and builds a new world from what it loads.

use super::*;

use crate::db::DbCommand;
use crate::game_loop::npc::npc_do_die;
use crate::game_loop::siege::{self, capture, end_siege, place_siege_flag, start_siege};
use crate::model::components::player::AdvancedHeadquarter;
use crate::model::door::Door;
use crate::model::siege::{BattlefieldNpc, Siege, SiegeClanType};
use crate::scheduler::ScheduledTask;
use models::entity::running_castle_sieges;
use models::sea_orm::{ConnectionTrait, EntityTrait};

const GLUDIO: i32 = 1;
const OWNER_CLAN: i32 = 500;
const OWNER_LEADER: i32 = 5001;
const RED_CLAN: i32 = 600;
const RED_LEADER: i32 = 6001;
const BLUE_CLAN: i32 = 700;
const BLUE_LEADER: i32 = 7001;

const CONTROL_TOWER: i32 = 13002;
const TICKS_PER_MINUTE: u64 = 600;
const MINUTE_MS: i64 = 60_000;
const DAY_MS: i64 = 86_400_000;
const SAVE_PERIOD_MS: i64 = 10_000;

/// In two of Gludio's headquarters areas.
const RED_CAMP: (i32, i32, i32) = (-18000, 115000, -2500);
const BLUE_CAMP: (i32, i32, i32) = (-21000, 110000, -2500);

struct Server {
    world: World,
    db: db::CmdRx,
    database: commons::db::testing::TestDb,
    _links: UnboundedReceiver<LoginLinkCommand>,
}

impl Server {
    /// Gludio belongs to the owner's clan, two clans attack it, and the date of
    /// the siege passed three days ago.
    async fn with_a_siege_due(tag: &str) -> Self {
        let database = migrated_db(tag).await;
        let siege_date = commons::util::now_millis() - 3 * DAY_MS;
        execute(
            &database.url,
            &format!(
                r#"INSERT INTO clan_data (clan_id, clan_name, clan_level, reputation_score, "hasCastle", leader_id)
                   VALUES ({OWNER_CLAN}, 'Owner', 5, 5000, {GLUDIO}, {OWNER_LEADER}),
                          ({RED_CLAN}, 'Red', 5, 0, 0, {RED_LEADER}),
                          ({BLUE_CLAN}, 'Blue', 5, 0, 0, {BLUE_LEADER})"#
            ),
        )
        .await;
        for attacker in [RED_CLAN, BLUE_CLAN] {
            execute(
                &database.url,
                &format!(
                    "INSERT INTO siege_clans (castle_id, clan_id, type, castle_owner)
                     VALUES ({GLUDIO}, {attacker}, 1, 0)"
                ),
            )
            .await;
        }
        execute(
            &database.url,
            &format!(r#"UPDATE castle SET "siegeDate" = {siege_date} WHERE id = {GLUDIO}"#),
        )
        .await;
        Self::boot(database).await
    }

    async fn with_a_running_siege(tag: &str) -> Self {
        let mut server = Self::with_a_siege_due(tag).await;
        let siege_date = commons::util::now_millis() - 3 * DAY_MS;
        server.world.castle_mut(GLUDIO).unwrap().siege_date = siege_date;
        let save_date = DbCommand::UpdateCastleSiegeTime {
            castle_id: GLUDIO,
            siege_date,
        };
        server.world.db.send(save_date).unwrap();
        start_siege(&mut server.world, GLUDIO);
        assert!(server.siege().in_progress);
        server
    }

    async fn boot(database: commons::db::testing::TestDb) -> Self {
        let (mut world, db, links) = quest_test_world();
        world.data.npc_data = dist::npcs_owned();
        world.data.zone_data = crate::data::zone_data::ZoneData::load_from(crate::data::DIST_GAME);
        world.data.siege_towers =
            crate::data::siege_data::load_siege_towers(crate::data::DIST_GAME);
        world.data.flame_towers =
            crate::data::siege_data::load_flame_towers(crate::data::DIST_GAME);
        world.data.garrisons =
            crate::data::castle_garrisons::load_garrisons(crate::data::DIST_GAME);
        world.data.mercenary_tickets =
            crate::data::mercenary_tickets::MercenaryTickets::load_from(crate::data::DIST_GAME);
        world.data.siege_schedule =
            crate::data::siege_data::load_siege_schedule(crate::data::DIST_GAME);
        for door in crate::data::door_data::DoorData::load_from(crate::data::DIST_GAME).doors {
            if world.data.zone_data.siege_castle_at(door.x, door.y, door.z) == Some(GLUDIO) {
                model::door::spawn_door_for_test(&mut world, door);
            }
        }
        for event in run_database_thread(&database.url, Vec::new()).await {
            if matches!(
                event,
                DbEvent::GlobalVariablesLoaded { .. }
                    | DbEvent::CastlesLoaded { .. }
                    | DbEvent::SevenSignsLoaded { .. }
                    | DbEvent::SiegesLoaded { .. }
                    | DbEvent::MercenariesLoaded { .. }
                    | DbEvent::ClansLoaded { .. }
            ) {
                handle_db_event(&mut world, event);
            }
        }
        Self {
            world,
            db,
            database,
            _links: links,
        }
    }

    async fn restart(mut self) -> Self {
        run_database_thread(&self.database.url, drain_db(&mut self.db)).await;
        Self::boot(self.database).await
    }

    async fn restart_with_saved_row_changed(mut self, change: &str) -> Self {
        run_database_thread(&self.database.url, drain_db(&mut self.db)).await;
        execute(&self.database.url, change).await;
        Self::boot(self.database).await
    }

    async fn saved_sieges(&mut self) -> Vec<running_castle_sieges::Model> {
        run_database_thread(&self.database.url, drain_db(&mut self.db)).await;
        let connection = commons::db::connect(&self.database.url, 1).await.unwrap();
        let rows = running_castle_sieges::Entity::find()
            .all(&connection)
            .await
            .unwrap();
        connection.close().await.unwrap();
        rows
    }

    fn siege(&self) -> &Siege {
        &self.world.sieges[&GLUDIO]
    }

    fn siege_date(&self) -> i64 {
        self.world.castle(GLUDIO).unwrap().siege_date
    }

    fn time_left_ms(&self) -> i64 {
        self.siege().time_left_ms(self.world.tick)
    }

    /// The saves happen every 10 seconds, so the time moves in those steps.
    fn wait_minutes(&mut self, minutes: u64) {
        for _ in 0..minutes * 6 {
            self.world.tick += TICKS_PER_MINUTE / 6;
            apply_due_tasks(&mut self.world);
        }
    }

    fn sides(&self) -> Vec<(i32, SiegeClanType)> {
        let mut sides: Vec<_> = self
            .siege()
            .clans
            .iter()
            .map(|c| (c.clan_id, c.kind))
            .collect();
        sides.sort_unstable_by_key(|&(clan_id, _)| clan_id);
        sides
    }

    fn doors(&self) -> Vec<Door> {
        let mut doors: Vec<Door> = self
            .world
            .door_regions
            .values()
            .flatten()
            .map(|oid| {
                self.world
                    .objects
                    .get_component::<Door>(oid)
                    .unwrap()
                    .clone()
            })
            .collect();
        doors.sort_unstable_by_key(|d| d.door_id);
        doors
    }

    fn set_door_hp(&mut self, door_id: i32, hp: i32) {
        let door_oid =
            crate::game_loop::npc::doors::find_shared_door(&self.world, door_id).unwrap();
        let door = self.world.objects.get_component_mut::<Door>(&door_oid);
        door.unwrap().current_hp = hp;
        if hp == 0 {
            crate::game_loop::npc::doors::open_door(&mut self.world, door_oid);
        }
    }

    fn is_door_open(&self, door_id: i32) -> bool {
        self.world.geo.doors.is_open(door_id)
    }

    fn battlefield_npcs(&self, npc_id: i32) -> Vec<BattlefieldNpc> {
        self.siege()
            .battlefield_npcs
            .iter()
            .copied()
            .filter(|n| n.spawn.npc_id == npc_id)
            .collect()
    }

    fn hp_at(&self, x: i32, y: i32) -> Option<i32> {
        let npc = self
            .siege()
            .battlefield_npcs
            .iter()
            .find(|n| (n.spawn.x, n.spawn.y) == (x, y))
            .expect("a tower or guard is posted there");
        let vitals = self.world.objects.get_component::<Vitals>(&npc.npc_oid?)?;
        (!vitals.dead).then_some(vitals.cur_hp as i32)
    }

    fn log_in(&mut self, player: i32, clan_id: i32, (x, y, z): (i32, i32, i32)) {
        let _packets = ingame_player(&mut self.world, player as u32, player, x, y, z);
        self.world
            .objects
            .get_component_mut::<Player>(&player)
            .unwrap()
            .clan_id = clan_id;
        crate::game_loop::clans::on_enter_world(&mut self.world, player as u32, player);
    }

    fn plant_headquarters(
        &mut self,
        leader: i32,
        clan_id: i32,
        camp: (i32, i32, i32),
        advanced: bool,
    ) -> i32 {
        self.log_in(leader, clan_id, camp);
        assert!(place_siege_flag(&mut self.world, leader, advanced));
        self.siege().flag_of(clan_id).unwrap()
    }

    fn armed_timers(&self) -> (usize, usize) {
        let current_timer = self.siege().timer_seq;
        let tasks = self.world.scheduler.pending_tasks_for_test();
        let starts = tasks.iter().filter(|t| {
            matches!(t, ScheduledTask::SiegeStart { castle_id: GLUDIO, timer_seq } if *timer_seq == current_timer)
        });
        let ends = tasks.iter().filter(|t| {
            matches!(t, ScheduledTask::SiegeEnd { castle_id: GLUDIO, timer_seq } if *timer_seq == current_timer)
        });
        (starts.count(), ends.count())
    }

    fn assert_waits_for_the_next_siege(&self) {
        assert!(!self.siege().in_progress);
        assert!(self.siege_date() > commons::util::now_millis());
        assert_eq!(self.armed_timers(), (1, 0));
        assert!(self.siege().battlefield_npcs.is_empty());
    }
}

async fn execute(url: &str, sql: &str) {
    let connection = commons::db::connect(url, 1).await.unwrap();
    connection.execute_unprepared(sql).await.unwrap();
    connection.close().await.unwrap();
}

/// Runs the server's database thread until it has handled `commands`. Returns
/// everything it loaded when it started.
async fn run_database_thread(url: &str, commands: Vec<DbCommand>) -> Vec<DbEvent> {
    let (command_tx, command_rx) = tokio::sync::mpsc::unbounded_channel();
    let (event_tx, event_rx) = std::sync::mpsc::channel();
    let handle = db::spawn(
        url.to_string(),
        1,
        7,
        false,
        db::GroundItemBootConfig {
            save_dropped_item: false,
            clear_dropped_item_table: false,
            empty_dropped_item_table_after_load: false,
        },
        command_rx,
        db::EventTx(event_tx),
    );
    for command in commands {
        command_tx.send(command).unwrap();
    }
    drop(command_tx);
    tokio::task::spawn_blocking(move || handle.join().unwrap())
        .await
        .unwrap();
    event_rx
        .try_iter()
        .filter_map(|event| match event {
            crate::events::GameEvent::Db(event) => Some(event),
            _ => None,
        })
        .collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_siege_continues_with_the_time_it_had_left_and_ends_normally() {
    let mut server = Server::with_a_running_siege("siege_time_left").await;
    server.wait_minutes(30);

    let mut server = server.restart().await;

    assert!(server.siege().in_progress);
    assert!((90 * MINUTE_MS..=90 * MINUTE_MS + SAVE_PERIOD_MS).contains(&server.time_left_ms()));
    assert_eq!(server.armed_timers(), (0, 1));
    assert!(server.siege_date() < commons::util::now_millis());
    let owner_reputation = server.world.clans[&OWNER_CLAN].reputation_score;

    server.wait_minutes(89);
    assert!(server.siege().in_progress);
    server.wait_minutes(2);

    server.assert_waits_for_the_next_siege();
    assert!(server.siege().clans.is_empty());
    assert!(
        server.world.clans[&OWNER_CLAN].reputation_score > owner_reputation,
        "the owner is rewarded for its defence"
    );
    let next_siege_date = server.siege_date();
    let server = server.restart().await;
    server.assert_waits_for_the_next_siege();
    assert_eq!(server.siege_date(), next_siege_date);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_siege_survives_two_restarts() {
    let mut server = Server::with_a_running_siege("siege_two_restarts").await;
    let tower = server.battlefield_npcs(CONTROL_TOWER)[0];
    npc_do_die(&mut server.world, tower.npc_oid.unwrap(), 0);
    server.wait_minutes(30);

    let mut server = server.restart().await;
    server.wait_minutes(30);
    let server = server.restart().await;

    assert!(
        (60 * MINUTE_MS..=60 * MINUTE_MS + 2 * SAVE_PERIOD_MS).contains(&server.time_left_ms())
    );
    assert_eq!(server.hp_at(tower.spawn.x, tower.spawn.y), None);
    assert_eq!(server.siege().control_tower_count, 2);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_owner_still_defends_after_a_restart() {
    let server = Server::with_a_running_siege("siege_sides").await;

    let server = server.restart().await;

    assert_eq!(
        server.sides(),
        [
            (OWNER_CLAN, SiegeClanType::Owner),
            (RED_CLAN, SiegeClanType::Attacker),
            (BLUE_CLAN, SiegeClanType::Attacker),
        ]
    );
    assert!(!server.world.castle(GLUDIO).unwrap().first_mid_victory);
}

/// The castle is captured right before the restart. When the siege ends, the
/// first owner has lost its castle and the captor has won it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_sides_after_a_capture_are_kept() {
    let mut server = Server::with_a_running_siege("siege_capture").await;
    capture(&mut server.world, GLUDIO, RED_CLAN);

    let mut server = server.restart().await;

    assert_eq!(
        server.sides(),
        [
            (OWNER_CLAN, SiegeClanType::Attacker),
            (RED_CLAN, SiegeClanType::Owner),
            (BLUE_CLAN, SiegeClanType::Attacker),
        ]
    );
    assert_eq!(server.siege().first_owner_clan_id, OWNER_CLAN);
    assert!(server.world.castle(GLUDIO).unwrap().first_mid_victory);
    for door in server.doors() {
        assert_eq!(door.current_hp, door.max_hp / 2, "door {}", door.door_id);
    }

    let reputation = |server: &Server, clan_id: i32| server.world.clans[&clan_id].reputation_score;
    let owner_before = reputation(&server, OWNER_CLAN);
    let red_before = reputation(&server, RED_CLAN);
    end_siege(&mut server.world, GLUDIO);
    assert!(reputation(&server, OWNER_CLAN) < owner_before);
    assert!(reputation(&server, RED_CLAN) > red_before);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn broken_and_damaged_doors_stay_so() {
    let mut server = Server::with_a_running_siege("siege_doors").await;
    let doors = server.doors();
    let (broken, damaged) = (&doors[0], &doors[1]);
    server.set_door_hp(broken.door_id, 0);
    server.set_door_hp(damaged.door_id, damaged.max_hp / 3);
    server.wait_minutes(1);

    let server = server.restart().await;

    for door in server.doors() {
        let expected_hp = if door.door_id == broken.door_id {
            0
        } else if door.door_id == damaged.door_id {
            damaged.max_hp / 3
        } else {
            door.max_hp
        };
        assert_eq!(door.current_hp, expected_hp, "door {}", door.door_id);
        assert_eq!(
            server.is_door_open(door.door_id),
            door.door_id == broken.door_id
        );
    }
}

/// One tower has fallen and one is damaged. A dead guard does not come back.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn fallen_towers_and_guards_stay_fallen() {
    let mut server = Server::with_a_running_siege("siege_towers").await;
    let towers = server.battlefield_npcs(CONTROL_TOWER);
    assert_eq!(towers.len(), 3);
    let (fallen, damaged, intact) = (towers[0], towers[1], towers[2]);
    let guard = *server.siege().battlefield_npcs.last().unwrap();
    assert_ne!(guard.spawn.npc_id, CONTROL_TOWER);
    npc_do_die(&mut server.world, fallen.npc_oid.unwrap(), 0);
    npc_do_die(&mut server.world, guard.npc_oid.unwrap(), 0);
    let damaged_vitals = server
        .world
        .objects
        .get_component_mut::<Vitals>(&damaged.npc_oid.unwrap())
        .unwrap();
    let full_hp = damaged_vitals.max_hp;
    damaged_vitals.cur_hp = 7.0;
    let npcs_before = server.siege().battlefield_npcs.len();
    let timer_seq = server.siege().timer_seq;
    siege::handle_scheduled_siege_save(&mut server.world, GLUDIO, timer_seq);

    let mut server = server.restart().await;

    assert_eq!(server.siege().battlefield_npcs.len(), npcs_before);
    assert_eq!(server.hp_at(fallen.spawn.x, fallen.spawn.y), None);
    assert_eq!(server.hp_at(guard.spawn.x, guard.spawn.y), None);
    assert_eq!(server.hp_at(damaged.spawn.x, damaged.spawn.y), Some(7));
    assert_eq!(server.hp_at(intact.spawn.x, intact.spawn.y), Some(full_hp));
    assert_eq!(server.siege().control_tower_count, 2);

    capture(&mut server.world, GLUDIO, RED_CLAN);
    let server = server.restart().await;
    assert_eq!(server.battlefield_npcs(CONTROL_TOWER).len(), 3);
    assert_eq!(
        server.siege().control_tower_count,
        3,
        "the captor got new towers"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn standing_headquarters_are_planted_again() {
    let mut server = Server::with_a_running_siege("siege_headquarters").await;
    let red = server.plant_headquarters(RED_LEADER, RED_CLAN, RED_CAMP, true);
    let blue = server.plant_headquarters(BLUE_LEADER, BLUE_CLAN, BLUE_CAMP, false);
    let red_position = maybe_position(&server.world, red).unwrap();
    server
        .world
        .objects
        .get_component_mut::<Vitals>(&red)
        .unwrap()
        .cur_hp = 11.0;
    npc_do_die(&mut server.world, blue, 0);
    server.wait_minutes(1);
    let red_hp = server
        .world
        .objects
        .get_component::<Vitals>(&red)
        .unwrap()
        .cur_hp as i32;

    let mut server = server.restart().await;

    let red = server
        .siege()
        .flag_of(RED_CLAN)
        .expect("red's headquarters");
    let position = maybe_position(&server.world, red).unwrap();
    assert_eq!(
        (position.x, position.y, position.z),
        (red_position.x, red_position.y, red_position.z)
    );
    let vitals = server.world.objects.get_component::<Vitals>(&red).unwrap();
    assert_eq!(vitals.cur_hp as i32, red_hp);
    assert!(vitals.cur_hp < f64::from(vitals.max_hp));
    assert!(
        server
            .world
            .objects
            .has_component::<AdvancedHeadquarter>(&red)
    );
    assert_eq!(server.siege().flag_of(BLUE_CLAN), None);

    end_siege(&mut server.world, GLUDIO);
    assert!(!server.world.objects.contains_id(&red));
}

/// Everybody logs in again after a restart, so the login gives the side back.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn players_who_log_in_take_the_side_of_their_clan() {
    let server = Server::with_a_running_siege("siege_login").await;
    let mut server = server.restart().await;
    let clanless = 9001;

    server.log_in(OWNER_LEADER, OWNER_CLAN, RED_CAMP);
    server.log_in(RED_LEADER, RED_CLAN, RED_CAMP);
    server.log_in(clanless, 0, RED_CAMP);

    let side = |player: i32| {
        let player = server
            .world
            .objects
            .get_component::<Player>(&player)
            .unwrap();
        (player.siege_state, player.siege_side)
    };
    assert_eq!(side(OWNER_LEADER), (2, GLUDIO));
    assert_eq!(side(RED_LEADER), (1, GLUDIO));
    assert_eq!(side(clanless), (0, 0));
}

/// The castle then waits for its next date, as if the siege had never been
/// saved, and the damaged row is gone.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_damaged_save_gives_the_siege_up() {
    for (tag, damage) in [
        (
            "siege_bad_json",
            "UPDATE running_castle_sieges SET battlefield = '{\"doors\":'",
        ),
        (
            "siege_negative_time",
            "UPDATE running_castle_sieges SET time_left_ms = -1",
        ),
        (
            "siege_endless",
            "UPDATE running_castle_sieges SET time_left_ms = 99999999999",
        ),
        ("siege_no_attackers", "DELETE FROM siege_clans"),
        (
            "siege_no_owner",
            "UPDATE running_castle_sieges SET captured = 1",
        ),
    ] {
        let mut server = Server::with_a_running_siege(tag).await;
        server.wait_minutes(1);
        if tag == "siege_no_owner" {
            let lose_castle = DbCommand::UpdateClanCastle {
                clan_id: OWNER_CLAN,
                castle_id: 0,
            };
            server.world.db.send(lose_castle).unwrap();
        }

        let mut server = server.restart_with_saved_row_changed(damage).await;

        server.assert_waits_for_the_next_siege();
        assert!(server.saved_sieges().await.is_empty(), "{tag}");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_save_for_an_unknown_castle_is_dropped() {
    let server = Server::with_a_running_siege("siege_unknown_castle").await;

    let mut server = server
        .restart_with_saved_row_changed("UPDATE running_castle_sieges SET castle_id = 99")
        .await;

    server.assert_waits_for_the_next_siege();
    assert!(server.saved_sieges().await.is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn nothing_is_saved_while_no_siege_runs() {
    let mut server = Server::with_a_siege_due("siege_none").await;
    server.assert_waits_for_the_next_siege();
    assert!(server.saved_sieges().await.is_empty());
    let next_siege_date = server.siege_date();

    let mut server = server.restart().await;

    server.assert_waits_for_the_next_siege();
    assert_eq!(server.siege_date(), next_siege_date);
    start_siege(&mut server.world, GLUDIO);
    assert_eq!(server.saved_sieges().await.len(), 1);
    end_siege(&mut server.world, GLUDIO);
    assert!(server.saved_sieges().await.is_empty());
}
