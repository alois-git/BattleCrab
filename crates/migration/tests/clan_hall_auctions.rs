//! `m20261229_000020_clan_hall_auctions` on a database with an owned hall and an
//! auction under way. Runs on PostgreSQL when `L2R_TEST_DATABASE_URL` is set.

mod common;

use commons::db::testing::TestDb;
use sea_orm_migration::MigratorTrait;
use sea_orm_migration::sea_orm::{ConnectionTrait, DatabaseConnection, Statement};

async fn integers(db: &DatabaseConnection, query: &str) -> Vec<i32> {
    let statement = Statement::from_string(db.get_database_backend(), query);
    let rows = db.query_all_raw(statement).await.unwrap();
    rows.iter()
        .map(|row| row.try_get("", "n").unwrap())
        .collect()
}

#[tokio::test]
async fn only_the_held_bid_stays_and_owners_keep_their_day_of_grace() {
    let test_db = TestDb::new("clan_hall_auctions").await;
    let db = commons::db::connect(&test_db.url, 1).await.unwrap();
    migration::Migrator::up(&db, None).await.unwrap();
    let steps = common::steps_back_through("m20261229_000020_clan_hall_auctions");
    migration::Migrator::down(&db, Some(steps)).await.unwrap();
    db.execute_unprepared(r#"UPDATE clanhall SET "ownerId" = 500, "paidUntil" = 7 WHERE id = 22"#)
        .await
        .unwrap();
    db.execute_unprepared(
        r#"INSERT INTO clanhall_auctions_bidders ("clanHallId", "clanId", bid, "bidTime")
           VALUES (27, 1, 20000000, 1), (27, 2, 30000000, 2), (27, 3, 30000000, 3), (28, 4, 20000000, 1)"#,
    )
    .await
    .unwrap();

    migration::Migrator::up(&db, None).await.unwrap();

    let bidders = r#"SELECT "clanId" AS n FROM clanhall_auctions_bidders ORDER BY "clanId""#;
    assert_eq!(integers(&db, bidders).await, [3, 4]);
    let paid_halls = "SELECT id AS n FROM clanhall WHERE paid = 1";
    assert_eq!(integers(&db, paid_halls).await, [22]);
    let auctions = "SELECT hall_id AS n FROM clanhall_auctions";
    assert!(integers(&db, auctions).await.is_empty());

    db.close().await.unwrap();
    test_db.remove().await;
}
