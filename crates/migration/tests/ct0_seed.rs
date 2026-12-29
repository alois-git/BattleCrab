//! CT_0 Interlude's static rows (`m20261218_000002_ct0_interlude_seed`): what a
//! fresh database holds, that re-applying the seed adds nothing, and that a
//! database already carrying Classic-era rows keeps every one of them.
//!
//! Expected counts are CT_0's `dist/db_installer/sql/game/*.sql` row counts
//! (comments excluded); representative rows are read off the same files.

mod common;

use sea_orm_migration::MigratorTrait;
use sea_orm_migration::sea_orm::{DatabaseConnection, SqlxSqliteConnector};
use sqlx::sqlite::SqlitePoolOptions;
use sqlx::{Row, SqlitePool};

/// Every seeded table and its CT_0 row count. Lilith and Anakim have left the
/// two `random_spawn` tables since.
const SEEDED: &[(&str, i64)] = &[
    ("castle", 9),
    ("clanhall", 38),
    ("castle_siege_guards", 3689),
    ("grandboss_data", 9),
    ("announcements", 2),
    ("forums", 4),
    ("mdt_bets", 8),
    ("siegable_clanhall", 6),
    ("seven_signs_status", 1),
    ("seven_signs_festival", 10),
    ("dimensional_rift", 56),
    ("clanhall_siege_guards", 729),
    ("random_spawn", 122),
    ("random_spawn_loc", 149),
    ("herb_droplist_groups", 101),
];

/// The migrations before the CT_0 pair — the Classic-era schema.
const CLASSIC_MIGRATIONS: u32 = 5;

async fn memory_db() -> (SqlitePool, DatabaseConnection) {
    // One connection: every extra connection to `:memory:` would get its own
    // empty database.
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap();
    let db = SqlxSqliteConnector::from_sqlx_sqlite_pool(pool.clone());
    (pool, db)
}

async fn count(pool: &SqlitePool, sql: &str) -> i64 {
    sqlx::query(sqlx::AssertSqlSafe(sql.to_string()))
        .fetch_one(pool)
        .await
        .unwrap()
        .get::<i64, _>(0)
}

async fn exec(pool: &SqlitePool, sql: &str) {
    sqlx::query(sqlx::AssertSqlSafe(sql.to_string()))
        .execute(pool)
        .await
        .unwrap();
}

async fn table_counts(pool: &SqlitePool) -> Vec<(&'static str, i64)> {
    let mut out = Vec::new();
    for (table, _) in SEEDED {
        out.push((
            *table,
            count(pool, &format!("SELECT COUNT(*) FROM \"{table}\"")).await,
        ));
    }
    out
}

#[tokio::test]
async fn a_fresh_database_holds_ct0s_static_rows() {
    let (pool, db) = memory_db().await;
    migration::Migrator::up(&db, None).await.unwrap();

    assert_eq!(table_counts(&pool).await, SEEDED.to_vec());

    // castle.sql: every castle starts at tax 0; `side` is the Classic column
    // CT_0 lacks, left at its default.
    let gludio =
        sqlx::query("SELECT name, \"taxPercent\", side, \"regTimeOver\" FROM castle WHERE id = 1")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(gludio.get::<String, _>(0), "Gludio");
    assert_eq!(gludio.get::<i64, _>(1), 0);
    assert_eq!(gludio.get::<String, _>(2), "NEUTRAL");
    assert_eq!(gludio.get::<String, _>(3), "true");

    // clanhall.sql: ('27','Onyx Hall','0','500000','Clan hall located in
    // Gludin Village','Gludin','0','2','0').
    let onyx = sqlx::query(
        "SELECT name, \"ownerId\", lease, \"desc\", location, \"paidUntil\", \"Grade\", paid \
         FROM clanhall WHERE id = 27",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(onyx.get::<String, _>(0), "Onyx Hall");
    assert_eq!(onyx.get::<i64, _>(1), 0);
    assert_eq!(onyx.get::<i64, _>(2), 500_000);
    assert_eq!(
        onyx.get::<String, _>(3),
        "Clan hall located in Gludin Village"
    );
    assert_eq!(onyx.get::<String, _>(4), "Gludin");
    assert_eq!(onyx.get::<i64, _>(6), 2);

    // castle_siege_guards.sql: CT_0's ids 1..=3689, all stationed garrison.
    assert_eq!(
        count(
            &pool,
            "SELECT COUNT(*) FROM castle_siege_guards WHERE \"isHired\" = 0"
        )
        .await,
        3689
    );
    let last = sqlx::query(
        "SELECT \"castleId\", \"npcId\", x, y, z, heading, \"respawnDelay\" \
         FROM castle_siege_guards WHERE id = 3689",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        (0..7).map(|i| last.get::<i64, _>(i)).collect::<Vec<_>>(),
        vec![8, 35477, 8505, -49355, 1252, 63418, 10800]
    );

    // grandboss_data.sql: Antharas 29019 (Classic shipped 29068 instead),
    // Zaken at CT_0's spot, and Dr. Chaos from the second INSERT.
    let antharas = sqlx::query(
        "SELECT loc_x, loc_y, loc_z, heading, \"currentHP\", status FROM grandboss_data \
         WHERE boss_id = 29019",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(antharas.get::<i64, _>(0), 185_708);
    assert_eq!(antharas.get::<f64, _>(4), 0.0, "0 stands for full health");
    assert_eq!(antharas.get::<i64, _>(5), 0);
    assert_eq!(
        count(
            &pool,
            "SELECT loc_x FROM grandboss_data WHERE boss_id = 29022"
        )
        .await,
        55_312
    );
    assert_eq!(
        count(
            &pool,
            "SELECT COUNT(*) FROM grandboss_data WHERE boss_id IN (25512, 29068)"
        )
        .await,
        1,
        "Dr. Chaos is seeded, Classic's Antharas Strong is not"
    );

    // seven_signs_status.sql / seven_signs_festival.sql.
    assert_eq!(
        count(&pool, "SELECT current_cycle + festival_cycle + active_period + date FROM seven_signs_status WHERE id = 0").await,
        4
    );
    assert_eq!(
        count(
            &pool,
            "SELECT COUNT(*) FROM seven_signs_festival WHERE cabal = 'dusk' AND cycle = 1"
        )
        .await,
        5
    );

    // dimensional_rift.sql: Divine area (6) room 9 is the boss room.
    let boss_room = sqlx::query(
        "SELECT \"xMin\", \"xT\", boss FROM dimensional_rift WHERE type = 6 AND room_id = 9",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(boss_room.get::<i64, _>(0), -115_248);
    assert_eq!(boss_room.get::<i64, _>(1), -114_800);
    assert_eq!(boss_room.get::<i64, _>(2), 1);

    // siegable_clanhall.sql: Bandit Stronghold's 20-minute siege.
    assert_eq!(
        count(
            &pool,
            "SELECT \"siegeLength\" FROM siegable_clanhall WHERE \"clanHallId\" = 35"
        )
        .await,
        1_200_000
    );

    // clanhall_siege_guards.sql: the first Devastated Castle guard.
    assert_eq!(
        count(
            &pool,
            "SELECT COUNT(*) FROM clanhall_siege_guards WHERE \"clanHallId\" = 34 \
                      AND \"npcId\" = 35408 AND x = 178306 AND \"isSiegeBoss\" = 'false'"
        )
        .await,
        1
    );

    // random_spawn(.sql/_loc.sql): Merchant of Mammon in 8 necropolises.
    let mammon = sqlx::query(
        "SELECT \"npcId\", \"broadcastSpawn\", \"randomSpawn\" FROM random_spawn WHERE \"groupId\" = 11",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(mammon.get::<i64, _>(0), 31113);
    assert_eq!(mammon.get::<String, _>(1), "true");
    assert_eq!(
        count(
            &pool,
            "SELECT COUNT(*) FROM random_spawn_loc WHERE \"groupId\" = 11"
        )
        .await,
        8
    );

    // herb_droplist_groups.sql: the Vitality Replenishing Herb of group 1.
    assert_eq!(
        count(&pool, "SELECT chance FROM herb_droplist_groups WHERE \"groupId\" = 1 AND \"itemId\" = 13028 AND category = 0").await,
        20_000
    );

    // announcements / forums / mdt_bets.
    assert_eq!(
        count(
            &pool,
            "SELECT COUNT(*) FROM announcements WHERE author = 'L2jMobius'"
        )
        .await,
        2
    );
    assert_eq!(
        count(
            &pool,
            "SELECT forum_perm FROM forums WHERE forum_name = 'NormalRoot'"
        )
        .await,
        1
    );
    assert_eq!(count(&pool, "SELECT SUM(lane_id) FROM mdt_bets").await, 36);
}

#[tokio::test]
async fn reapplying_the_seed_adds_nothing() {
    let (pool, db) = memory_db().await;
    migration::Migrator::up(&db, None).await.unwrap();
    let before = table_counts(&pool).await;

    // Roll the seed (it removes nothing) and every later migration back, and
    // run them again over the rows.
    migration::Migrator::down(
        &db,
        Some(common::steps_back_through("m20261218_000002_ct0_interlude_seed")),
    )
    .await
    .unwrap();
    migration::Migrator::up(&db, None).await.unwrap();

    assert_eq!(table_counts(&pool).await, before);
}

/// A database the Classic-era migrations built and a server then wrote to:
/// the CT_0 pair must fill in what is missing and leave every written row as
/// it was.
#[tokio::test]
async fn a_classic_database_keeps_its_rows() {
    let (pool, db) = memory_db().await;
    migration::Migrator::up(&db, Some(CLASSIC_MIGRATIONS))
        .await
        .unwrap();

    // Castles as the Classic installer and a running server left them.
    exec(
        &pool,
        "INSERT INTO castle (id, name, side, treasury) VALUES \
         (1, 'Gludio', 'LIGHT', 123456), (5, 'Aden', 'DARK', 0)",
    )
    .await;
    // A hall a clan owns (Classic kept only owned halls here).
    exec(
        &pool,
        "INSERT INTO clanhall (id, \"ownerId\", \"paidUntil\") VALUES (22, 268480000, 1800000000000)",
    )
    .await;
    // Zaken killed on Classic's spot, and Classic's Antharas variant.
    exec(
        &pool,
        "INSERT INTO grandboss_data VALUES \
         (29022, 52207, 217230, -3341, 0, 1800000000000, 0, 0, 3), \
         (29068, 185708, 114298, -8221, 32768, 0, 62802301, 1998000, 0)",
    )
    .await;
    // A hired mercenary on id 5 and no garrison (a database built by these
    // migrations rather than the Java installer).
    exec(
        &pool,
        "INSERT INTO castle_siege_guards (\"castleId\", id, \"npcId\", x, y, z, heading, \
         \"respawnDelay\", \"isHired\") VALUES (3, 5, 35010, 1, 2, 3, 0, 0, 1)",
    )
    .await;
    exec(
        &pool,
        "INSERT INTO announcements (type, author, content) VALUES (0, 'GM', 'Welcome')",
    )
    .await;

    migration::Migrator::up(&db, None).await.unwrap();

    // Castle state kept; the new column takes CT_0's seeded 0; missing
    // castles added.
    let gludio = sqlx::query("SELECT side, treasury, \"taxPercent\" FROM castle WHERE id = 1")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(gludio.get::<String, _>(0), "LIGHT");
    assert_eq!(gludio.get::<i64, _>(1), 123_456);
    assert_eq!(gludio.get::<i64, _>(2), 0);
    assert_eq!(count(&pool, "SELECT COUNT(*) FROM castle").await, 9);

    // The owned hall keeps its owner and lease date, and gains its
    // description; the other 37 arrive unowned.
    let moonstone = sqlx::query(
        "SELECT \"ownerId\", \"paidUntil\", name, lease, \"Grade\" FROM clanhall WHERE id = 22",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(moonstone.get::<i64, _>(0), 268_480_000);
    assert_eq!(moonstone.get::<i64, _>(1), 1_800_000_000_000);
    assert_eq!(moonstone.get::<String, _>(2), "Moonstone Hall");
    assert_eq!(moonstone.get::<i64, _>(3), 500_000);
    assert_eq!(moonstone.get::<i64, _>(4), 2);
    assert_eq!(count(&pool, "SELECT COUNT(*) FROM clanhall").await, 38);

    // Boss state is the server's: Zaken stays dead where Classic put him,
    // 29068 stays, and CT_0's missing bosses are added.
    let zaken =
        sqlx::query("SELECT loc_x, respawn_time, status FROM grandboss_data WHERE boss_id = 29022")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(zaken.get::<i64, _>(0), 52_207);
    assert_eq!(zaken.get::<i64, _>(1), 1_800_000_000_000);
    assert_eq!(zaken.get::<i64, _>(2), 3);
    assert_eq!(
        count(&pool, "SELECT COUNT(*) FROM grandboss_data").await,
        10
    );

    // The mercenary keeps id 5; the garrison arrives in full around it.
    assert_eq!(
        count(
            &pool,
            "SELECT \"isHired\" FROM castle_siege_guards WHERE id = 5"
        )
        .await,
        1
    );
    assert_eq!(
        count(
            &pool,
            "SELECT COUNT(*) FROM castle_siege_guards WHERE \"isHired\" = 0"
        )
        .await,
        3689
    );

    // An operator's announcement is not joined by CT_0's two.
    assert_eq!(count(&pool, "SELECT COUNT(*) FROM announcements").await, 1);
    assert_eq!(count(&pool, "SELECT COUNT(*) FROM forums").await, 4);
}
