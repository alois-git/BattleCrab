//! `m20261228_000010_unnamed_pets`: a pet saved under the name of its species
//! becomes an unnamed pet. Runs on PostgreSQL when `L2R_TEST_DATABASE_URL` is
//! set.

mod common;

use commons::db::testing::TestDb;
use sea_orm_migration::MigratorTrait;
use sea_orm_migration::sea_orm::{ConnectionTrait, Statement};

#[tokio::test]
async fn species_names_are_cleared_and_chosen_names_stay() {
    let test_db = TestDb::new("unnamed_pets").await;
    let db = commons::db::connect(&test_db.url, 1).await.unwrap();
    migration::Migrator::up(&db, None).await.unwrap();
    migration::Migrator::down(
        &db,
        Some(common::steps_back_through("m20261228_000010_unnamed_pets")),
    )
    .await
    .unwrap();
    db.execute_unprepared(
        r#"INSERT INTO pets (item_obj_id, name, level, "ownerId", restore)
           VALUES (1, 'Wolf', 15, 1, 'false'), (2, 'Rex', 15, 1, 'false')"#,
    )
    .await
    .unwrap();

    migration::Migrator::up(&db, None).await.unwrap();

    let names: Vec<Option<String>> = db
        .query_all_raw(Statement::from_string(
            db.get_database_backend(),
            "SELECT name FROM pets ORDER BY item_obj_id",
        ))
        .await
        .unwrap()
        .iter()
        .map(|row| row.try_get("", "name").unwrap())
        .collect();
    assert_eq!(names, vec![None, Some("Rex".to_owned())]);
    db.close().await.unwrap();
    test_db.remove().await;
}
