//! Interlude has no personal fame, so the unused `characters.fame` column goes.
//! `down` adds it back with 0 for everyone.

use sea_orm_migration::prelude::*;

use crate::dialect::{dflt, ty};

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        if !manager.has_column("characters", "fame").await? {
            return Ok(());
        }
        manager
            .alter_table(
                Table::alter()
                    .table(Alias::new("characters"))
                    .drop_column(Alias::new("fame"))
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        if !manager.has_table("characters").await?
            || manager.has_column("characters", "fame").await?
        {
            return Ok(());
        }
        manager
            .alter_table(
                Table::alter()
                    .table(Alias::new("characters"))
                    .add_column(
                        ColumnDef::new(Alias::new("fame"))
                            .custom(ty(manager, "MEDIUMINT"))
                            .not_null()
                            .default(dflt(manager, "0")),
                    )
                    .to_owned(),
            )
            .await
    }
}
