//! The base version of the database. Runs on PostgreSQL when `L2R_TEST_DATABASE_URL`
//! is set.

use std::collections::BTreeMap;

use commons::db::testing::TestDb;
use migration::{Migrator, MigratorTrait};
use sea_orm_migration::sea_orm::{ConnectionTrait, DatabaseConnection, Statement};

async fn new_database(tag: &str) -> (TestDb, DatabaseConnection) {
    let test_db = TestDb::new(tag).await;
    let db = commons::db::connect(&test_db.url, 1).await.unwrap();
    Migrator::up(&db, None).await.unwrap();
    (test_db, db)
}

async fn number(db: &DatabaseConnection, sql: &str) -> i64 {
    let query = Statement::from_string(db.get_database_backend(), sql);
    let row = db.query_one_raw(query).await.unwrap().unwrap();
    row.try_get_by_index(0).unwrap()
}

#[tokio::test]
async fn a_new_database_has_its_starting_rows() {
    let (_test_db, db) = new_database("base_rows").await;
    for (table, rows) in [
        ("castle", 9),
        ("clanhall", 38),
        ("grandboss_data", 9),
        ("siegable_clanhall", 6),
        ("dimensional_rift", 56),
        ("random_spawn_loc", 149),
        ("characters", 0),
    ] {
        let count = number(&db, &format!("SELECT COUNT(*) FROM {table}")).await;
        assert_eq!(count, rows, "{table}");
    }
}

#[tokio::test]
async fn a_second_update_changes_nothing() {
    let (_test_db, db) = new_database("base_twice").await;
    Migrator::up(&db, None).await.unwrap();
    assert_eq!(number(&db, "SELECT COUNT(*) FROM castle").await, 9);
}

#[tokio::test]
async fn new_rows_are_numbered_after_the_starting_rows() {
    let (_test_db, db) = new_database("base_numbers").await;
    db.execute_unprepared(
        "INSERT INTO announcements (type, author, content) VALUES (0, 'GM', 'Welcome')",
    )
    .await
    .unwrap();
    let id = number(
        &db,
        "SELECT CAST(id AS BIGINT) FROM announcements WHERE author = 'GM'",
    )
    .await;
    assert_eq!(id, 3);
}

/// The table names of a schema file with their columns.
fn columns_by_table(schema: &str) -> BTreeMap<&str, Vec<&str>> {
    let mut tables = BTreeMap::new();
    let mut table = "";
    for line in schema.lines() {
        let quoted_name = || line.split('"').nth(1).unwrap();
        if line.starts_with("CREATE TABLE") {
            table = quoted_name();
        } else if line.starts_with("    \"") {
            tables
                .entry(table)
                .or_insert_with(Vec::new)
                .push(quoted_name());
        }
    }
    tables
}

#[test]
fn both_databases_have_the_same_tables_and_columns() {
    let sqlite = columns_by_table(include_str!("../src/base/schema_sqlite.sql"));
    let mut postgres = columns_by_table(include_str!("../src/base/schema_postgres.sql"));
    // SQLite has this column in every table without naming it.
    postgres
        .get_mut("accounts")
        .unwrap()
        .retain(|column| *column != "rowid");
    assert_eq!(sqlite, postgres);
}
