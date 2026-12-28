//! `m20261228_000040_running_castle_sieges` adds an empty table and leaves the
//! castles and the registered clans alone. Runs on PostgreSQL when
//! `L2R_TEST_DATABASE_URL` is set.

mod common;

use commons::db::testing::TestDb;
use sea_orm_migration::MigratorTrait;
use sea_orm_migration::sea_orm::{ConnectionTrait, DatabaseConnection, Statement};

const MIGRATION: &str = "m20261228_000040_running_castle_sieges";

async fn count(db: &DatabaseConnection, table: &str) -> i64 {
    db.query_one_raw(Statement::from_string(
        db.get_database_backend(),
        format!("SELECT COUNT(*) AS n FROM {table}"),
    ))
    .await
    .unwrap()
    .unwrap()
    .try_get("", "n")
    .unwrap()
}

#[tokio::test]
async fn the_table_is_added_and_nothing_else_changes() {
    let test_db = TestDb::new("running_castle_sieges").await;
    let db = commons::db::connect(&test_db.url, 1).await.unwrap();
    migration::Migrator::up(&db, None).await.unwrap();
    let steps = common::steps_back_through(MIGRATION);
    migration::Migrator::down(&db, Some(steps)).await.unwrap();
    assert!(
        db.execute_unprepared("SELECT * FROM running_castle_sieges")
            .await
            .is_err()
    );
    db.execute_unprepared(
        r#"INSERT INTO siege_clans (castle_id, clan_id, type, castle_owner) VALUES (1, 500, 1, 0)"#,
    )
    .await
    .unwrap();
    let castles = count(&db, "castle").await;

    migration::Migrator::up(&db, None).await.unwrap();

    assert_eq!(count(&db, "running_castle_sieges").await, 0);
    assert_eq!(count(&db, "siege_clans").await, 1);
    assert_eq!(count(&db, "castle").await, castles);
    let insert = r#"INSERT INTO running_castle_sieges
        (castle_id, time_left_ms, first_owner_clan_id, captured, battlefield)
        VALUES (1, 7200000, 500, 0, '{}')"#;
    db.execute_unprepared(insert).await.unwrap();
    assert!(
        db.execute_unprepared(insert).await.is_err(),
        "one row per castle"
    );

    db.close().await.unwrap();
    test_db.remove().await;
}
