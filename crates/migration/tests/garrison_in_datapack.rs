//! `m20261229_000010_garrison_in_datapack` on a database that already has
//! players' mercenaries in it.

mod common;

use commons::db::testing::TestDb;
use sea_orm_migration::MigratorTrait;
use sea_orm_migration::sea_orm::{ConnectionTrait, DatabaseConnection, Statement};

async fn guards(db: &DatabaseConnection, is_hired: i32) -> i64 {
    db.query_one_raw(Statement::from_string(
        db.get_database_backend(),
        format!(
            "SELECT CAST(COUNT(*) AS BIGINT) AS guards FROM \"castle_siege_guards\" \
             WHERE \"isHired\" = {is_hired}"
        ),
    ))
    .await
    .unwrap()
    .unwrap()
    .try_get("", "guards")
    .unwrap()
}

#[tokio::test]
async fn only_the_garrison_leaves_the_table() {
    let test_db = TestDb::new("garrison").await;
    let db = commons::db::connect(&test_db.url, 1).await.unwrap();
    migration::Migrator::up(&db, None).await.unwrap();
    let steps = common::steps_back_through("m20261229_000010_garrison_in_datapack");
    migration::Migrator::down(&db, Some(steps)).await.unwrap();
    assert_eq!(guards(&db, 0).await, 3689);
    db.execute_unprepared(
        "INSERT INTO \"castle_siege_guards\" \
         (\"castleId\", \"npcId\", \"x\", \"y\", \"z\", \"heading\", \"respawnDelay\", \"isHired\") \
         VALUES (1, 35010, 100, 200, -300, 0, 0, 1)",
    )
    .await
    .unwrap();

    migration::Migrator::up(&db, None).await.unwrap();

    assert_eq!(guards(&db, 0).await, 0);
    assert_eq!(guards(&db, 1).await, 1);
}
