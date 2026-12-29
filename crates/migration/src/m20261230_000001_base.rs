//! The base version: all tables, and the rows that every new server starts with.

use sea_orm_migration::prelude::*;
use sea_orm_migration::sea_orm::{ConnectionTrait, DatabaseBackend};

#[derive(DeriveMigrationName)]
pub struct Migration;

const SCHEMA_SQLITE: &str = include_str!("base/schema_sqlite.sql");
const SCHEMA_POSTGRES: &str = include_str!("base/schema_postgres.sql");
const DATA: &str = include_str!("base/data.sql");

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let schema = match manager.get_database_backend() {
            DatabaseBackend::Postgres => SCHEMA_POSTGRES,
            _ => SCHEMA_SQLITE,
        };
        let db = manager.get_connection();
        db.execute_unprepared(schema).await?;
        db.execute_unprepared(DATA).await?;
        Ok(())
    }
}
