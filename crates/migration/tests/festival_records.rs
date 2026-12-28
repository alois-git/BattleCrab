//! `m20261228_000020_festival_records`: the records already in the database get
//! their members' character ids and scores counted in offerings. Runs on
//! PostgreSQL when `L2R_TEST_DATABASE_URL` is set.

mod common;

use commons::db::testing::TestDb;
use sea_orm_migration::MigratorTrait;
use sea_orm_migration::sea_orm::{ConnectionTrait, DatabaseConnection, Statement};

const MIGRATION: &str = "m20261228_000020_festival_records";

async fn score_of(db: &DatabaseConnection, cabal: &str) -> i32 {
    db.query_one_raw(Statement::from_string(
        db.get_database_backend(),
        format!("SELECT score FROM seven_signs_festival WHERE cycle = 7 AND cabal = '{cabal}'"),
    ))
    .await
    .unwrap()
    .unwrap()
    .try_get("", "score")
    .unwrap()
}

#[tokio::test]
async fn old_records_get_member_ids_and_scores_counted_in_offerings() {
    let test_db = TestDb::new("festival_records").await;
    let db = commons::db::connect(&test_db.url, 1).await.unwrap();
    migration::Migrator::up(&db, None).await.unwrap();
    let steps = common::steps_back_through(MIGRATION);
    migration::Migrator::down(&db, Some(steps)).await.unwrap();
    db.execute_unprepared(
        r#"INSERT INTO characters (account_name, "charId", char_name, classid, base_class, level, exp, sp)
           VALUES ('a', 11, 'Ayla', 0, 0, 30, 0, 0), ('a', 12, 'Bram', 0, 0, 30, 0, 0)"#,
    )
    .await
    .unwrap();
    db.execute_unprepared(
        r#"INSERT INTO seven_signs_festival ("festivalId", cabal, cycle, date, score, members)
           VALUES (0, 'dawn', 7, 1000, 1505, 'Ayla,Deleted,Bram'), (0, 'dusk', 7, 0, 0, '')"#,
    )
    .await
    .unwrap();

    migration::Migrator::up(&db, None).await.unwrap();

    let row = db
        .query_one_raw(Statement::from_string(
            db.get_database_backend(),
            "SELECT score, date, members, member_ids, claimed_ids, elapsed_seconds
             FROM seven_signs_festival WHERE cycle = 7 AND cabal = 'dawn'",
        ))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(row.try_get::<i32>("", "score").unwrap(), 301);
    assert_eq!(row.try_get::<i64>("", "date").unwrap(), 1000);
    assert_eq!(row.try_get::<String>("", "members").unwrap(), "Ayla,Deleted,Bram");
    assert_eq!(row.try_get::<String>("", "member_ids").unwrap(), "11,0,12");
    assert_eq!(row.try_get::<String>("", "claimed_ids").unwrap(), "");
    assert_eq!(row.try_get::<i32>("", "elapsed_seconds").unwrap(), 0);
    assert_eq!(score_of(&db, "dusk").await, 0);

    migration::Migrator::down(&db, Some(steps)).await.unwrap();
    assert_eq!(score_of(&db, "dawn").await, 1505, "the old server counts 5 per offering");

    db.close().await.unwrap();
    test_db.remove().await;
}
