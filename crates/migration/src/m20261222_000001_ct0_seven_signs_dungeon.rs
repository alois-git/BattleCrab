//! Pure Interlude: CT_0's `characters.isin7sdungeon` flag (`characters.sql`).
//!
//! `Player._isIn7sDungeon`: set when a dungeon gatekeeper or the Oracle sends
//! a player into a necropolis or catacomb, cleared on the way out. A player
//! logging in inside a dungeon they may no longer use is sent to town.
//!
//! Idempotent: only acts while the column is missing. `down` drops it.

use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        if !manager.has_table("characters").await?
            || manager.has_column("characters", "isin7sdungeon").await?
        {
            return Ok(());
        }
        manager
            .alter_table(
                Table::alter()
                    .table(Alias::new("characters"))
                    .add_column(
                        ColumnDef::new(Alias::new("isin7sdungeon"))
                            .integer()
                            .not_null()
                            .default(0),
                    )
                    .to_owned(),
            )
            .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        if manager.has_column("characters", "isin7sdungeon").await? {
            manager
                .alter_table(
                    Table::alter()
                        .table(Alias::new("characters"))
                        .drop_column(Alias::new("isin7sdungeon"))
                        .to_owned(),
                )
                .await?;
        }
        Ok(())
    }
}
