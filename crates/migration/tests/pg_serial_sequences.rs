//! `m20261223_000001_pg_serial_sequences`: after the seed wrote the stationed
//! siege guards with explicit ids, a row inserted without an id (a hired
//! mercenary) must still get a free one. Only PostgreSQL had the problem; run
//! the suite with `L2R_TEST_DATABASE_URL` set to exercise it there.

mod common;

use commons::db::testing::TestDb;
use sea_orm_migration::MigratorTrait;
use sea_orm_migration::sea_orm::{ConnectionTrait, DatabaseConnection, Statement};

async fn post_mercenary(db: &DatabaseConnection) -> Result<(), sea_orm_migration::DbErr> {
    db.execute_unprepared(
        "INSERT INTO \"castle_siege_guards\" \
         (\"castleId\", \"npcId\", \"x\", \"y\", \"z\", \"heading\", \"respawnDelay\", \"isHired\") \
         VALUES (1, 35010, 100, 200, -300, 0, 0, 1)",
    )
    .await
    .map(|_| ())
}

async fn hired_ids(db: &DatabaseConnection) -> Vec<i64> {
    db.query_all_raw(Statement::from_string(
        db.get_database_backend(),
        "SELECT CAST(\"id\" AS BIGINT) AS id FROM \"castle_siege_guards\" \
         WHERE \"isHired\" = 1 ORDER BY \"id\"",
    ))
    .await
    .unwrap()
    .iter()
    .map(|row| row.try_get::<i64>("", "id").unwrap())
    .collect()
}

/// A database that ran the seed before this migration existed: once it is
/// applied, mercenaries are numbered after the seeded garrison.
#[tokio::test]
async fn a_hired_guard_is_numbered_after_the_seeded_garrison() {
    let test_db = TestDb::new("serials").await;
    let db = commons::db::connect(&test_db.url, 1).await.unwrap();
    migration::Migrator::up(&db, None).await.unwrap();
    // Back to the state of a database seeded before the fix.
    migration::Migrator::down(
        &db,
        Some(common::steps_back_through(
            "m20261223_000001_pg_serial_sequences",
        )),
    )
    .await
    .unwrap();
    migration::Migrator::up(&db, None).await.unwrap();

    post_mercenary(&db).await.unwrap();
    post_mercenary(&db).await.unwrap();

    assert_eq!(hired_ids(&db).await, vec![3690, 3691]);
    db.close().await.unwrap();
}
