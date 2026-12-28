//! `m20261228_000002_drop_fame` removes the column and keeps the characters.
//! Runs on PostgreSQL when `L2R_TEST_DATABASE_URL` is set.

mod common;

use commons::db::testing::TestDb;
use sea_orm_migration::sea_orm::{ConnectionTrait, Statement};
use sea_orm_migration::{MigratorTrait, SchemaManager};

#[tokio::test]
async fn the_fame_column_goes_and_characters_stay() {
    let test_db = TestDb::new("drop_fame").await;
    let db = commons::db::connect(&test_db.url, 1).await.unwrap();
    migration::Migrator::up(&db, None).await.unwrap();
    let steps = common::steps_back_through("m20261228_000002_drop_fame");
    migration::Migrator::down(&db, Some(steps)).await.unwrap();

    let schema = SchemaManager::new(&db);
    assert!(schema.has_column("characters", "fame").await.unwrap());
    db.execute_unprepared(
        r#"INSERT INTO characters (account_name, "charId", char_name, level, fame)
           VALUES ('a', 1, 'c1', 62, 125)"#,
    )
    .await
    .unwrap();

    migration::Migrator::up(&db, None).await.unwrap();
    assert!(!schema.has_column("characters", "fame").await.unwrap());
    let row = db
        .query_one_raw(Statement::from_string(
            db.get_database_backend(),
            r#"SELECT char_name FROM characters WHERE "charId" = 1"#,
        ))
        .await
        .unwrap()
        .expect("the character is still there");
    assert_eq!(row.try_get::<String>("", "char_name").unwrap(), "c1");
}
