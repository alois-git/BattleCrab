//! Pure Interlude: drop Classic's `item_variations` table.
//!
//! CT_0 keeps an item's augment in `item_augmentations` (one
//! `augAttributes` id, `Augmentation`), which the server already reads and
//! writes. Classic's two-option `item_variations` rows have no reader left.
//!
//! Idempotent: `DROP TABLE IF EXISTS`. `down` recreates the empty table.

use sea_orm_migration::prelude::*;

use crate::dialect::{dflt, ty};

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(
                Table::drop()
                    .table(Alias::new("item_variations"))
                    .if_exists()
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Alias::new("item_variations"))
                    .if_not_exists()
                    .col(
                        ColumnDef::new(Alias::new("itemId"))
                            .custom(ty(manager, "INT"))
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(Alias::new("mineralId"))
                            .custom(ty(manager, "INT"))
                            .not_null()
                            .default(dflt(manager, "0")),
                    )
                    .col(
                        ColumnDef::new(Alias::new("option1"))
                            .custom(ty(manager, "INT"))
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(Alias::new("option2"))
                            .custom(ty(manager, "INT"))
                            .not_null(),
                    )
                    .primary_key(Index::create().col(Alias::new("itemId")))
                    .to_owned(),
            )
            .await
    }
}
