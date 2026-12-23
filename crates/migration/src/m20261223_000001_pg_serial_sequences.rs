//! PostgreSQL: move a `SERIAL` sequence past the ids the seed wrote by hand.
//!
//! `m20261218_000002_ct0_interlude_seed` inserts CT_0's 3689 stationed siege
//! guards into `castle_siege_guards` with their CT_0 ids. An explicit id does
//! not advance PostgreSQL's sequence, so the next row inserted without one (a
//! mercenary a castle owner posts) was handed id 1 again and failed on the
//! duplicate key. This sets each such sequence to the table's highest id.
//!
//! `castle_siege_guards` is the only seeded table with an auto-increment id
//! that the seed fills with explicit ids (`announcements` is seeded without
//! its ids). SQLite picks the next rowid from the table itself, so there this
//! is a no-op, as is `down`.

use sea_orm_migration::prelude::*;
use sea_orm_migration::sea_orm::{ConnectionTrait, DatabaseBackend};

#[derive(DeriveMigrationName)]
pub struct Migration;

/// `(table, serial column)` pairs seeded with explicit ids.
const SEEDED_SERIALS: [(&str, &str); 1] = [("castle_siege_guards", "id")];

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        if manager.get_database_backend() != DatabaseBackend::Postgres {
            return Ok(());
        }
        for (table, column) in SEEDED_SERIALS {
            if !manager.has_table(table).await? {
                continue;
            }
            // `is_called = false`: the next `nextval` returns exactly
            // `MAX + 1` (or 1 for an empty table).
            manager
                .get_connection()
                .execute_unprepared(&format!(
                    "SELECT setval(pg_get_serial_sequence('{table}', '{column}'), \
                     COALESCE((SELECT MAX(\"{column}\") FROM \"{table}\"), 0) + 1, false)"
                ))
                .await?;
        }
        Ok(())
    }

    async fn down(&self, _manager: &SchemaManager) -> Result<(), DbErr> {
        Ok(())
    }
}
