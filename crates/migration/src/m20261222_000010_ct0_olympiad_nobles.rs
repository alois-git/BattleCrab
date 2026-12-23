//! Pure Interlude: `olympiad_nobles` takes CT_0's shape
//! (`olympiad_nobles.sql`), which has no `competitions_done_week`. Classic
//! counted the week's matches there for its weekly match cap; CT_0 has no
//! such cap and the column was only ever written as 0.
//!
//! Idempotent: `up` only drops the column while it is there, `down` only
//! adds it back while it is missing.

use sea_orm_migration::prelude::*;

use crate::dialect::{dflt, ty};

#[derive(DeriveMigrationName)]
pub struct Migration;

const TABLE: &str = "olympiad_nobles";
const COLUMN: &str = "competitions_done_week";

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        if !manager.has_table(TABLE).await? || !manager.has_column(TABLE, COLUMN).await? {
            return Ok(());
        }
        manager
            .alter_table(
                Table::alter()
                    .table(Alias::new(TABLE))
                    .drop_column(Alias::new(COLUMN))
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        if !manager.has_table(TABLE).await? || manager.has_column(TABLE, COLUMN).await? {
            return Ok(());
        }
        manager
            .alter_table(
                Table::alter()
                    .table(Alias::new(TABLE))
                    .add_column(
                        ColumnDef::new(Alias::new(COLUMN))
                            .custom(ty(manager, "tinyint"))
                            .not_null()
                            .default(dflt(manager, "0")),
                    )
                    .to_owned(),
            )
            .await
    }
}
