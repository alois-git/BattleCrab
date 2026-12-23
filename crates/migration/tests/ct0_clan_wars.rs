//! `m20261222_000002_ct0_clan_wars`: Classic's one-row-per-war `clan_wars`
//! becomes CT_0's one-row-per-declaration table.

mod common;

use sea_orm_migration::MigratorTrait;
use sea_orm_migration::sea_orm::SqlxSqliteConnector;
use sqlx::Row;
use sqlx::sqlite::SqlitePoolOptions;

/// Every migration before the clan-war one.
const BEFORE_CLAN_WARS: u32 = 10;

#[tokio::test]
async fn running_wars_become_declarations() {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap();
    let db = SqlxSqliteConnector::from_sqlx_sqlite_pool(pool.clone());
    migration::Migrator::up(&db, Some(BEFORE_CLAN_WARS))
        .await
        .unwrap();

    // (clan1, clan2, state, endTime): a blood declaration, a mutual war, a
    // mutual war stored with both rows, a surrendered war, a tie.
    for (a, b, state, end) in [
        ("1", "2", 1, 0),
        ("3", "4", 2, 0),
        ("5", "6", 2, 0),
        ("6", "5", 2, 0),
        ("7", "8", 2, 99),
        ("9", "10", 5, 0),
    ] {
        sqlx::query("INSERT INTO clan_wars (clan1, clan2, state, \"endTime\") VALUES (?, ?, ?, ?)")
            .bind(a)
            .bind(b)
            .bind(state)
            .bind(end)
            .execute(&pool)
            .await
            .unwrap();
    }

    migration::Migrator::up(&db, None).await.unwrap();

    let rows: Vec<(String, String, i32, i32)> = sqlx::query(
        "SELECT clan1, clan2, wantspeace1, wantspeace2 FROM clan_wars ORDER BY clan1, clan2",
    )
    .fetch_all(&pool)
    .await
    .unwrap()
    .iter()
    .map(|r| (r.get(0), r.get(1), r.get(2), r.get(3)))
    .collect();
    let pairs: Vec<(&str, &str)> = rows
        .iter()
        .map(|(a, b, _, _)| (a.as_str(), b.as_str()))
        .collect();
    assert_eq!(
        pairs,
        vec![("1", "2"), ("3", "4"), ("4", "3"), ("5", "6"), ("6", "5")]
    );
    assert!(rows.iter().all(|r| r.2 == 0 && r.3 == 0));
    let columns: Vec<String> = sqlx::query("PRAGMA table_info(clan_wars)")
        .fetch_all(&pool)
        .await
        .unwrap()
        .iter()
        .map(|r| r.get::<String, _>("name"))
        .collect();
    assert_eq!(columns, ["clan1", "clan2", "wantspeace1", "wantspeace2"]);

    // Down: both-way pairs become one MUTUAL row, one-way ones a blood
    // declaration; up again gives the same declarations back.
    migration::Migrator::down(&db, Some(common::steps_back_through("m20261222_000002_ct0_clan_wars")))
        .await
        .unwrap();
    let classic: Vec<(String, String, i32)> =
        sqlx::query("SELECT clan1, clan2, state FROM clan_wars ORDER BY clan1, clan2")
            .fetch_all(&pool)
            .await
            .unwrap()
            .iter()
            .map(|r| (r.get(0), r.get(1), r.get(2)))
            .collect();
    assert_eq!(
        classic,
        vec![
            ("1".into(), "2".into(), 1),
            ("3".into(), "4".into(), 2),
            ("5".into(), "6".into(), 2),
        ]
    );
    migration::Migrator::up(&db, None).await.unwrap();
    let count: i64 = sqlx::query("SELECT COUNT(*) FROM clan_wars")
        .fetch_one(&pool)
        .await
        .unwrap()
        .get(0);
    assert_eq!(count, 5);
}
