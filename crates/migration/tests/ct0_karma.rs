//! `m20261219_000001_ct0_karma`: Classic's signed reputation columns become
//! CT_0's karma columns, `karma = max(0, -reputation)`.

use sea_orm_migration::MigratorTrait;
use sea_orm_migration::sea_orm::SqlxSqliteConnector;
use sqlx::Row;
use sqlx::sqlite::SqlitePoolOptions;

/// Every migration before the karma one.
const BEFORE_KARMA: u32 = 7;

#[tokio::test]
async fn reputation_becomes_karma() {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap();
    let db = SqlxSqliteConnector::from_sqlx_sqlite_pool(pool.clone());
    migration::Migrator::up(&db, Some(BEFORE_KARMA))
        .await
        .unwrap();

    for (id, rep) in [(1, Some(-1500)), (2, Some(0)), (3, Some(250)), (4, None)] {
        sqlx::query(
            "INSERT INTO characters (account_name, charId, char_name, reputation) VALUES ('a', ?, ?, ?)",
        )
        .bind(id)
        .bind(format!("c{id}"))
        .bind(rep)
        .execute(&pool)
        .await
        .unwrap();
    }
    sqlx::query("INSERT INTO cursed_weapons (itemId, charId, playerReputation, playerPkKills, nbKills, endTime) VALUES (8190, 1, -77, 3, 0, 0)")
        .execute(&pool)
        .await
        .unwrap();

    migration::Migrator::up(&db, None).await.unwrap();

    let karma: Vec<(i32, Option<i32>)> =
        sqlx::query("SELECT charId, karma FROM characters ORDER BY charId")
            .fetch_all(&pool)
            .await
            .unwrap()
            .iter()
            .map(|r| (r.get("charId"), r.get("karma")))
            .collect();
    assert_eq!(
        karma,
        vec![(1, Some(1500)), (2, Some(0)), (3, Some(0)), (4, None)]
    );
    let cw: i32 = sqlx::query("SELECT playerKarma FROM cursed_weapons")
        .fetch_one(&pool)
        .await
        .unwrap()
        .get(0);
    assert_eq!(cw, 77);

    // Down and up again round-trips a PK's karma.
    // Step back over the later migrations (newbie, Seven Signs dungeon, clan
    // wars, item_variations, recommendations) and the karma one.
    migration::Migrator::down(&db, Some(6)).await.unwrap();
    let rep: i32 = sqlx::query("SELECT reputation FROM characters WHERE charId = 1")
        .fetch_one(&pool)
        .await
        .unwrap()
        .get(0);
    assert_eq!(rep, -1500);
    migration::Migrator::up(&db, None).await.unwrap();
    let k: i32 = sqlx::query("SELECT karma FROM characters WHERE charId = 1")
        .fetch_one(&pool)
        .await
        .unwrap()
        .get(0);
    assert_eq!(k, 1500);
}
