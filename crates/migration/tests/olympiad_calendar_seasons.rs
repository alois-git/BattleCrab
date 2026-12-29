//! `m20261229_000040_olympiad_calendar_seasons`: what becomes of the season a
//! server has stored.

mod common;

use commons::util::{civil_from_millis, local_offset_millis, now_millis};
use sea_orm_migration::MigratorTrait;
use sea_orm_migration::sea_orm::{DatabaseConnection, SqlxSqliteConnector};
use sqlx::SqlitePool;
use sqlx::sqlite::SqlitePoolOptions;

const NAME: &str = "m20261229_000040_olympiad_calendar_seasons";
const MILLIS_PER_DAY: i64 = 86_400_000;

/// A database just before the migration, with this season and two nobles: 1 is a
/// leftover of last season, 2 has fought in this one.
async fn database_with_season(
    period: i32,
    olympiad_end_ms: i64,
) -> (SqlitePool, DatabaseConnection) {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap();
    let db = SqlxSqliteConnector::from_sqlx_sqlite_pool(pool.clone());
    let migrations = migration::Migrator::migrations().len() as u32;
    let before = migrations - common::steps_back_through(NAME);
    migration::Migrator::up(&db, Some(before)).await.unwrap();
    sqlx::query(
        "INSERT INTO olympiad_data (id, current_cycle, period, olympiad_end) VALUES (0, 5, ?, ?)",
    )
    .bind(period)
    .bind(olympiad_end_ms)
    .execute(&pool)
    .await
    .unwrap();
    for (table, id, done) in [
        ("olympiad_nobles", 1, 12),
        ("olympiad_nobles_eom", 1, 12),
        ("olympiad_nobles", 2, 7),
        ("olympiad_nobles_eom", 2, 12),
    ] {
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "INSERT INTO {table} (\"charId\", class_id, olympiad_points, competitions_done, \
             competitions_won, competitions_lost, competitions_drawn) VALUES ({id}, 88, 40, {done}, 6, 1, 0)"
        )))
        .execute(&pool)
        .await
        .unwrap();
    }
    (pool, db)
}

async fn season(pool: &SqlitePool) -> (i32, i64, i32) {
    sqlx::query_as("SELECT current_cycle, season_start, weekly_bonuses_given FROM olympiad_data")
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn points_and_matches(pool: &SqlitePool) -> Vec<(i32, i32)> {
    sqlx::query_as(
        "SELECT olympiad_points, competitions_done FROM olympiad_nobles ORDER BY \"charId\"",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

fn wall_clock(utc_ms: i64) -> (i64, i64, i64, i64, i64, i64) {
    civil_from_millis(utc_ms + local_offset_millis(utc_ms))
}

#[tokio::test]
async fn a_running_season_keeps_its_points_and_ends_on_the_first() {
    // The end the old server stored: 2027-01-01 12:00 UTC.
    let (pool, db) = database_with_season(0, 20_819 * MILLIS_PER_DAY + MILLIS_PER_DAY / 2).await;
    migration::Migrator::up(&db, None).await.unwrap();
    let (cycle, start_ms, _) = season(&pool).await;
    assert_eq!(cycle, 5);
    assert_eq!(wall_clock(start_ms), (2026, 12, 1, 0, 0, 0));
    assert_eq!(points_and_matches(&pool).await, [(18, 0), (40, 7)]);

    migration::Migrator::down(&db, Some(common::steps_back_through(NAME)))
        .await
        .unwrap();
    migration::Migrator::up(&db, None).await.unwrap();
    assert_eq!(points_and_matches(&pool).await, [(18, 0), (40, 7)]);
}

#[tokio::test]
async fn the_validation_day_becomes_the_next_season() {
    let (pool, db) = database_with_season(1, now_millis() - MILLIS_PER_DAY).await;
    migration::Migrator::up(&db, None).await.unwrap();
    let (cycle, start_ms, weekly_bonuses_given) = season(&pool).await;
    let (year, month, ..) = wall_clock(now_millis());
    assert_eq!((cycle, weekly_bonuses_given), (6, 0));
    assert_eq!(wall_clock(start_ms), (year, month, 1, 0, 0, 0));
    assert_eq!(points_and_matches(&pool).await, [(18, 0), (18, 0)]);
}
