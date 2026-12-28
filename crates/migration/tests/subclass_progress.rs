//! `m20261228_000001_subclass_progress`: the progress of a character saved on a
//! subclass moves to the subclass's row, and a slot keeps a single row. Runs on
//! PostgreSQL when `L2R_TEST_DATABASE_URL` is set.

mod common;

use commons::db::testing::TestDb;
use sea_orm_migration::MigratorTrait;
use sea_orm_migration::sea_orm::{ConnectionTrait, Statement};

#[tokio::test]
async fn subclass_rows_are_repaired() {
    let test_db = TestDb::new("subclass_rows").await;
    let db = commons::db::connect(&test_db.url, 1).await.unwrap();
    migration::Migrator::up(&db, None).await.unwrap();
    migration::Migrator::down(
        &db,
        Some(common::steps_back_through(
            "m20261228_000001_subclass_progress",
        )),
    )
    .await
    .unwrap();

    // Character 1 was saved on its subclass (class 5, transferred from 4) and
    // character 2 on its base class.
    db.execute_unprepared(
        r#"INSERT INTO characters
             (account_name, "charId", char_name, classid, base_class, level, exp, sp)
           VALUES ('a', 1, 'c1', 5, 90, 62, 6200, 620),
                  ('a', 2, 'c2', 90, 90, 78, 6200, 620)"#,
    )
    .await
    .unwrap();
    db.execute_unprepared(
        r#"INSERT INTO character_subclasses ("charId", class_id, exp, sp, level, class_index)
           VALUES (1, 4, 1, 1, 40, 1), (1, 5, 1, 1, 40, 1), (1, 12, 1, 1, 55, 2),
                  (2, 4, 1, 1, 40, 1), (2, 5, 1, 1, 45, 1)"#,
    )
    .await
    .unwrap();

    migration::Migrator::up(&db, None).await.unwrap();

    let rows: Vec<(i32, i32, i32, i64, i64)> = db
        .query_all_raw(Statement::from_string(
            db.get_database_backend(),
            r#"SELECT "charId", class_id, level, exp, sp FROM character_subclasses
               ORDER BY "charId", class_index, class_id"#,
        ))
        .await
        .unwrap()
        .iter()
        .map(|row| {
            (
                row.try_get("", "charId").unwrap(),
                row.try_get("", "class_id").unwrap(),
                row.try_get("", "level").unwrap(),
                row.try_get("", "exp").unwrap(),
                row.try_get("", "sp").unwrap(),
            )
        })
        .collect();
    assert_eq!(
        rows,
        vec![(1, 5, 62, 6200, 620), (1, 12, 55, 1, 1), (2, 5, 45, 1, 1),]
    );
    db.close().await.unwrap();
    test_db.remove().await;
}
