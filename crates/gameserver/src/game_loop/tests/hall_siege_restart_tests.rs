//! Clan-hall sieges across a server restart: what one run of the server saves
//! goes through the real database into the next run.

use super::*;

use crate::db::DbCommand;
use crate::game_loop::hall_siege::{self, flag_war, rainbow_springs};
use crate::model::hall_siege::{
    BANDIT_STRONGHOLD, DEVASTATED_CASTLE, HallSiege, HallSiegeStatus, HallSiegeStep,
    RAINBOW_SPRINGS,
};

const OWNER_CLAN: i32 = 10;
const OWNER_LEADER: i32 = 100;
const RED_CLAN: i32 = 20;
const RED_LEADER: i32 = 200;
const BLUE_CLAN: i32 = 30;
const BLUE_LEADER: i32 = 300;

const ADENA: i32 = 57;
const BERSERKER: i32 = 35428;
const SCOUT: i32 = 35429;
const GUARD_CAPTAIN: i32 = 35430;

const MINUTE_MS: i64 = 60_000;
const DAY_MS: i64 = 86_400_000;

struct Server {
    world: World,
    db: db::CmdRx,
    database: commons::db::testing::TestDb,
}

impl Server {
    async fn first_boot(tag: &str) -> Self {
        let database = migrated_db(tag).await;
        Self::boot(database).await
    }

    async fn boot(database: commons::db::testing::TestDb) -> Self {
        let (mut world, db, _link) = quest_test_world();
        world.data.npc_data = dist::npcs_owned();
        world.data.zone_data = crate::data::zone_data::ZoneData::load_from(crate::data::DIST_GAME);
        world.clan_halls = crate::data::clan_hall_data::load_clan_halls(crate::data::DIST_GAME);
        for (clan_id, leader) in [
            (OWNER_CLAN, OWNER_LEADER),
            (RED_CLAN, RED_LEADER),
            (BLUE_CLAN, BLUE_LEADER),
        ] {
            let clan = Clan {
                members: vec![clan_leader(leader)],
                level: 5,
                ..test_clan(clan_id, leader)
            };
            world.clans.insert(clan_id, clan);
            ingame_player(&mut world, leader as u32, leader, 83000, 148000, -3400);
            let player = world.objects.get_component_mut::<Player>(&leader).unwrap();
            player.clan_id = clan_id;
            player.clan_leader = true;
            give_item(&mut world, leader, leader * 10, ADENA, 200_000);
        }
        let connection = commons::db::connect(&database.url, 1).await.unwrap();
        let sieges = db::load_hall_sieges(&connection).await;
        connection.close().await.unwrap();
        handle_db_event(&mut world, sieges);
        Self {
            world,
            db,
            database,
        }
    }

    async fn restart(mut self) -> Self {
        let commands = drain_db(&mut self.db);
        save_all(&self.database.url, commands).await;
        Self::boot(self.database).await
    }

    fn give_hall(&mut self, hall_id: i32) {
        self.world.clan_halls.get_mut(&hall_id).unwrap().owner_id = OWNER_CLAN;
    }

    fn set_siege_in(&mut self, hall_id: i32, delay_ms: i64) {
        let date = commons::util::now_millis() + delay_ms;
        hall_siege::set_next_siege(&mut self.world, hall_id, date);
    }

    fn siege(&self, hall_id: i32) -> &HallSiege {
        &self.world.hall_sieges[&hall_id]
    }

    fn owner(&self, hall_id: i32) -> i32 {
        self.world.clan_halls[&hall_id].owner_id
    }

    fn run_next_step(&mut self, hall_id: i32) -> (HallSiegeStep, u64) {
        run_next_hall_step(&mut self.world, hall_id)
    }

    fn ask_bandit_messenger(&mut self, leader: i32, event: &str) {
        let clan_id = self
            .world
            .objects
            .get_component::<Player>(&leader)
            .unwrap()
            .clan_id;
        let asker = flag_war::Asker {
            client_id: leader as u32,
            player: leader,
            trophy_allowed: false,
            clan_id,
            is_leader: true,
            pages: &[],
        };
        flag_war::on_event(&mut self.world, BANDIT_STRONGHOLD, &asker, event);
    }

    fn register_at_bandit_stronghold(&mut self, leader: i32, warrior: i32) {
        self.ask_bandit_messenger(leader, "Register wFee");
        self.ask_bandit_messenger(leader, &format!("Select_NPC {warrior}"));
    }

    fn kill_bandit_warrior(&mut self, clan_id: i32) {
        let warrior = self.siege(BANDIT_STRONGHOLD).flag_war.clans[&clan_id]
            .warrior_oid
            .expect("the clan's warrior");
        flag_war::on_warrior_killed(&mut self.world, BANDIT_STRONGHOLD, warrior);
    }
}

async fn save_all(url: &str, commands: Vec<DbCommand>) {
    let (command_tx, command_rx) = tokio::sync::mpsc::unbounded_channel();
    let (event_tx, _event_rx) = std::sync::mpsc::channel();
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
}

/// Registration closed two hours before the siege, and the server restarts half
/// an hour before it: the siege is held on time and the owner has the hall
/// until then.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_restart_just_before_a_boss_hall_siege_does_not_move_it() {
    let mut server = Server::first_boot("hall_before_siege").await;
    server.give_hall(DEVASTATED_CASTLE);
    server.set_siege_in(DEVASTATED_CASTLE, 30 * MINUTE_MS);
    hall_siege::add_attacker(&mut server.world, DEVASTATED_CASTLE, RED_CLAN);
    server.run_next_step(DEVASTATED_CASTLE);

    let mut server = server.restart().await;

    assert_eq!(server.owner(DEVASTATED_CASTLE), OWNER_CLAN);
    let (step, waited_ms) = server.run_next_step(DEVASTATED_CASTLE);
    assert_eq!((step, waited_ms), (HallSiegeStep::PrepareOwner, 60_000));
    assert_eq!(
        server.siege(DEVASTATED_CASTLE).status,
        HallSiegeStatus::WaitingBattle
    );
    let (step, waited_ms) = server.run_next_step(DEVASTATED_CASTLE);
    assert_eq!(step, HallSiegeStep::Start);
    assert!((29 * 60_000..=30 * 60_000).contains(&waited_ms));
    assert!(server.siege(DEVASTATED_CASTLE).is_in_siege());
    assert!(server.siege(DEVASTATED_CASTLE).is_attacker(RED_CLAN));
}

/// The owner gave the hall up when the siege started. After a restart in the
/// middle the siege starts again with the same clans, the former owner included.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_restart_during_a_boss_hall_siege_starts_it_again() {
    let mut server = Server::first_boot("hall_during_siege").await;
    server.give_hall(DEVASTATED_CASTLE);
    server.set_siege_in(DEVASTATED_CASTLE, 7 * DAY_MS);
    hall_siege::add_attacker(&mut server.world, DEVASTATED_CASTLE, RED_CLAN);
    server.run_next_step(DEVASTATED_CASTLE);
    server.run_next_step(DEVASTATED_CASTLE);
    assert!(server.siege(DEVASTATED_CASTLE).is_in_siege());

    let mut server = server.restart().await;

    server.run_next_step(DEVASTATED_CASTLE);
    let (step, waited_ms) = server.run_next_step(DEVASTATED_CASTLE);
    assert_eq!((step, waited_ms), (HallSiegeStep::Start, 60_000));
    let siege = server.siege(DEVASTATED_CASTLE);
    assert!(siege.is_in_siege());
    assert!(siege.is_attacker(RED_CLAN) && siege.is_attacker(OWNER_CLAN));

    hall_siege::end_siege(&mut server.world, DEVASTATED_CASTLE);
    let server = server.restart().await;
    let next = server.siege(DEVASTATED_CASTLE).next_siege_ms;
    assert!(
        next > commons::util::now_millis() + 12 * DAY_MS,
        "a finished siege is not held again"
    );
}

/// Red won the first round before the restart, so Blue is out for good and Red
/// meets the owner, with the same warriors.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_restart_during_the_final_round_leads_back_to_it() {
    let mut server = Server::first_boot("hall_final_round").await;
    server.give_hall(BANDIT_STRONGHOLD);
    server.set_siege_in(BANDIT_STRONGHOLD, 7 * DAY_MS);
    server.run_next_step(BANDIT_STRONGHOLD);
    server.register_at_bandit_stronghold(BLUE_LEADER, SCOUT);
    server.register_at_bandit_stronghold(RED_LEADER, BERSERKER);
    server.ask_bandit_messenger(OWNER_LEADER, &format!("Select_NPC {GUARD_CAPTAIN}"));
    for _ in 0..2 {
        server.run_next_step(BANDIT_STRONGHOLD);
    }
    server.kill_bandit_warrior(BLUE_CLAN);
    assert_eq!(
        server.run_next_step(BANDIT_STRONGHOLD).0,
        HallSiegeStep::FinalRound
    );

    let mut server = server.restart().await;

    assert_eq!(server.owner(BANDIT_STRONGHOLD), OWNER_CLAN);
    let steps: Vec<HallSiegeStep> = (0..4)
        .map(|_| server.run_next_step(BANDIT_STRONGHOLD).0)
        .collect();
    assert_eq!(
        steps,
        [
            HallSiegeStep::PrepareOwner,
            HallSiegeStep::Start,
            HallSiegeStep::Engage,
            HallSiegeStep::FinalRound
        ]
    );
    let clans = &server.siege(BANDIT_STRONGHOLD).flag_war.clans;
    assert_eq!(
        clans.keys().copied().collect::<Vec<_>>(),
        [OWNER_CLAN, RED_CLAN]
    );
    assert_eq!(clans[&OWNER_CLAN].npc, GUARD_CAPTAIN);
    assert_eq!(clans[&RED_CLAN].npc, BERSERKER);

    server.kill_bandit_warrior(OWNER_CLAN);
    let server = server.restart().await;
    assert_eq!(server.owner(BANDIT_STRONGHOLD), RED_CLAN);
    let clans = &server.siege(BANDIT_STRONGHOLD).flag_war.clans;
    assert_eq!(clans.len(), 1, "only the new owner stays on the list");
    assert_eq!(clans[&RED_CLAN].npc, BERSERKER);
    assert_eq!(clans[&RED_CLAN].players, [RED_LEADER]);
}

/// The hall changed hands outside a siege, so the warrior that the former owner
/// left on the list must not come back with the wrong clan.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_former_owner_leaves_the_saved_list_at_boot() {
    let mut server = Server::first_boot("hall_former_owner").await;
    server.give_hall(BANDIT_STRONGHOLD);
    server.set_siege_in(BANDIT_STRONGHOLD, 7 * DAY_MS);
    server.run_next_step(BANDIT_STRONGHOLD);
    server.ask_bandit_messenger(OWNER_LEADER, &format!("Select_NPC {GUARD_CAPTAIN}"));
    server
        .world
        .clan_halls
        .get_mut(&BANDIT_STRONGHOLD)
        .unwrap()
        .owner_id = RED_CLAN;
    server.set_siege_in(BANDIT_STRONGHOLD, 7 * DAY_MS);

    let mut server = server.restart().await;
    server.run_next_step(BANDIT_STRONGHOLD);
    server.ask_bandit_messenger(RED_LEADER, &format!("Select_NPC {BERSERKER}"));

    let server = server.restart().await;
    let clans = &server.siege(BANDIT_STRONGHOLD).flag_war.clans;
    assert_eq!(clans.keys().copied().collect::<Vec<_>>(), [RED_CLAN]);
    assert_eq!(clans[&RED_CLAN].npc, BERSERKER);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn nobody_joins_a_siege_that_a_restart_delayed() {
    let mut server = Server::first_boot("hall_late_registration").await;
    server.give_hall(BANDIT_STRONGHOLD);
    server.set_siege_in(BANDIT_STRONGHOLD, 7 * DAY_MS);
    server.run_next_step(BANDIT_STRONGHOLD);
    server.register_at_bandit_stronghold(RED_LEADER, BERSERKER);
    server.run_next_step(BANDIT_STRONGHOLD);

    let mut server = server.restart().await;
    server.run_next_step(BANDIT_STRONGHOLD);
    server.register_at_bandit_stronghold(BLUE_LEADER, SCOUT);

    assert!(!server.siege(BANDIT_STRONGHOLD).is_attacker(BLUE_CLAN));
}

/// Rainbow Springs restarts its game with the same clans, the former owner
/// included.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_restart_during_the_rainbow_springs_game_starts_it_again() {
    let mut server = Server::first_boot("hall_rainbow_springs").await;
    server.give_hall(RAINBOW_SPRINGS);
    server.set_siege_in(RAINBOW_SPRINGS, 7 * DAY_MS);
    rainbow_springs::register_with_decrees(&mut server.world, RED_CLAN, 7);
    server.run_next_step(RAINBOW_SPRINGS);
    server.run_next_step(RAINBOW_SPRINGS);

    let mut server = server.restart().await;

    assert_eq!(server.owner(RAINBOW_SPRINGS), 0, "lost when the game began");
    server.run_next_step(RAINBOW_SPRINGS);
    let (step, waited_ms) = server.run_next_step(RAINBOW_SPRINGS);
    assert_eq!((step, waited_ms), (HallSiegeStep::Start, 60_000));
    assert_eq!(
        rainbow_springs::accepted(&server.world),
        [RED_CLAN, OWNER_CLAN]
    );
    let (_, step) = pending_hall_step(&server.world, RAINBOW_SPRINGS).unwrap();
    assert_eq!(step, HallSiegeStep::FinishGame);
}
