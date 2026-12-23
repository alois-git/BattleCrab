//! `m20261222_000010_ct0_olympiad_nobles`: `olympiad_nobles` loses Classic's
//! `competitions_done_week` and keeps its rows.

mod common;

use sea_orm_migration::MigratorTrait;
use sea_orm_migration::sea_orm::SqlxSqliteConnector;
use sqlx::Row;
use sqlx::sqlite::SqlitePoolOptions;

/// Every migration before the olympiad-nobles one.
const BEFORE_OLYMPIAD_NOBLES: u32 = 11;

async fn columns(pool: &sqlx::SqlitePool) -> Vec<String> {
    sqlx::query("PRAGMA table_info(olympiad_nobles)")
        .fetch_all(pool)
        .await
        .unwrap()
        .iter()
        .map(|r| r.get("name"))
        .collect()
}

#[tokio::test]
async fn the_weekly_match_count_is_dropped() {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap();
    let db = SqlxSqliteConnector::from_sqlx_sqlite_pool(pool.clone());
    migration::Migrator::up(&db, Some(BEFORE_OLYMPIAD_NOBLES))
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO olympiad_nobles (charId, class_id, olympiad_points, competitions_done_week) \
         VALUES (7, 88, 42, 3)",
    )
    .execute(&pool)
    .await
    .unwrap();

    migration::Migrator::up(&db, None).await.unwrap();
    assert!(
        !columns(&pool)
            .await
            .contains(&"competitions_done_week".to_string())
    );
    let points: i32 = sqlx::query("SELECT olympiad_points FROM olympiad_nobles WHERE charId = 7")
        .fetch_one(&pool)
        .await
        .unwrap()
        .get(0);
    assert_eq!(points, 42);

    migration::Migrator::down(
        &db,
        Some(common::steps_back_through("m20261222_000010_ct0_olympiad_nobles")),
    )
    .await
    .unwrap();
    assert!(
        columns(&pool)
            .await
            .contains(&"competitions_done_week".to_string())
    );
    migration::Migrator::up(&db, None).await.unwrap();
    assert!(
        !columns(&pool)
            .await
            .contains(&"competitions_done_week".to_string())
    );
}
