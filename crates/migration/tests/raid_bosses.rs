//! The raid boss migrations on a database that already has bosses. Runs on
//! PostgreSQL when `L2R_TEST_DATABASE_URL` is set.

mod common;

use commons::db::testing::TestDb;
use sea_orm_migration::MigratorTrait;
use sea_orm_migration::sea_orm::{ConnectionTrait, DatabaseConnection, Statement};

const FIRST_MIGRATION: &str = "m20261229_000030_necropolis_bosses";

async fn count(db: &DatabaseConnection, rows: &str) -> i64 {
    db.query_one_raw(Statement::from_string(
        db.get_database_backend(),
        format!("SELECT COUNT(*) AS n FROM {rows}"),
    ))
    .await
    .unwrap()
    .unwrap()
    .try_get("", "n")
    .unwrap()
}

#[tokio::test]
async fn old_spawns_go_and_changed_bosses_get_full_health() {
    let test_db = TestDb::new("raid_bosses").await;
    let db = commons::db::connect(&test_db.url, 1).await.unwrap();
    migration::Migrator::up(&db, None).await.unwrap();
    let steps = common::steps_back_through(FIRST_MIGRATION);
    migration::Migrator::down(&db, Some(steps)).await.unwrap();
    let old_spawns = r#"random_spawn WHERE "npcId" IN (25283, 25286)"#;
    assert_eq!(count(&db, old_spawns).await, 2);
    let timed_spawns = count(&db, "random_spawn").await;
    db.execute_unprepared(
        r#"UPDATE grandboss_data SET "currentHP" = 100000, "currentMP" = 500, status = 1"#,
    )
    .await
    .unwrap();
    let bosses = count(&db, "grandboss_data").await;

    migration::Migrator::up(&db, None).await.unwrap();

    assert_eq!(count(&db, old_spawns).await, 0);
    assert_eq!(count(&db, "random_spawn").await, timed_spawns - 2);
    let full = r#"grandboss_data WHERE "currentHP" = 0 AND "currentMP" = 0 AND status = 1"#;
    let changed = "boss_id IN (29006, 29019, 29020, 29028)";
    assert_eq!(count(&db, full).await, 4);
    assert_eq!(count(&db, &format!("{full} AND {changed}")).await, 4);
    let untouched = r#"grandboss_data WHERE "currentHP" = 100000 AND "currentMP" = 500"#;
    assert_eq!(count(&db, untouched).await, bosses - 4);

    db.close().await.unwrap();
    test_db.remove().await;
}
