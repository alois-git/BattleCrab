//! The clans registered for a castle's siege, through the real DB thread.

use std::time::Duration;

use gameserver::db::{self, DbCommand, DbEvent};
use gameserver::events::GameEvent;

const GLUDIO: i32 = 1;
const DION: i32 = 2;
const ATTACKER: i32 = 1;

async fn migrate(url: &str) {
    use migration::MigratorTrait;
    let db = commons::db::connect(url, 1).await.unwrap();
    migration::Migrator::up(&db, None).await.unwrap();
    db.close().await.unwrap();
}

/// Starts the server's DB thread, runs `commands`, and stops it. Returns the
/// (castle, clan, side) rows that were loaded at the start.
async fn run_server(url: &str, commands: Vec<DbCommand>) -> Vec<(i32, i32, i32)> {
    let (cmd_tx, cmd_rx) = tokio::sync::mpsc::unbounded_channel();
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
        cmd_rx,
        db::EventTx(event_tx),
    );
    let mut loaded_clans = loop {
        let GameEvent::Db(event) = event_rx
            .recv_timeout(Duration::from_secs(5))
            .expect("db event")
        else {
            unreachable!("the DB thread only sends DB events");
        };
        if let DbEvent::SiegesLoaded { rows, .. } = event {
            break rows
                .iter()
                .map(|r| (r.castle_id, r.clan_id, r.kind))
                .collect::<Vec<_>>();
        }
    };
    for command in commands {
        cmd_tx.send(command).unwrap();
    }
    cmd_tx.send(DbCommand::Shutdown).unwrap();
    tokio::task::spawn_blocking(move || handle.join())
        .await
        .unwrap()
        .unwrap();
    loaded_clans.sort_unstable();
    loaded_clans
}

fn register_attacker(castle_id: i32, clan_id: i32) -> DbCommand {
    DbCommand::SaveSiegeClan {
        castle_id,
        clan_id,
        kind: ATTACKER,
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_finished_siege_leaves_no_registration_after_a_restart() {
    let test_db = commons::db::testing::TestDb::new("siegeclans").await;
    migrate(&test_db.url).await;
    let registrations = vec![
        register_attacker(GLUDIO, 500),
        register_attacker(GLUDIO, 600),
        register_attacker(DION, 700),
    ];

    assert!(run_server(&test_db.url, registrations).await.is_empty());
    let end_of_the_gludio_siege = vec![DbCommand::ClearSiegeClans { castle_id: GLUDIO }];
    assert_eq!(
        run_server(&test_db.url, end_of_the_gludio_siege).await,
        [
            (GLUDIO, 500, ATTACKER),
            (GLUDIO, 600, ATTACKER),
            (DION, 700, ATTACKER)
        ],
    );
    assert_eq!(
        run_server(&test_db.url, Vec::new()).await,
        [(DION, 700, ATTACKER)],
        "only the other castle's registration is left"
    );
    test_db.remove().await;
}
