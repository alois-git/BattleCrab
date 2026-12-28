//! Adds `running_castle_sieges`, which lets a castle siege continue after a
//! server restart. A castle has a row only while its siege runs.

use sea_orm_migration::prelude::*;

use crate::dialect::ty;

#[derive(DeriveMigrationName)]
pub struct Migration;

const TABLE: &str = "running_castle_sieges";
const COLUMNS: [(&str, &str); 5] = [
    ("castle_id", "INT"),
    ("time_left_ms", "BIGINT"),
    ("first_owner_clan_id", "INT"),
    ("captured", "TINYINT"),
    ("battlefield", "TEXT"),
];

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let mut table = Table::create();
        table.table(Alias::new(TABLE)).if_not_exists();
        for (name, declared_type) in COLUMNS {
            table.col(
                ColumnDef::new(Alias::new(name))
                    .custom(ty(manager, declared_type))
                    .not_null(),
            );
        }
        table.primary_key(Index::create().col(Alias::new("castle_id")));
        manager.create_table(table).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(
                Table::drop()
                    .table(Alias::new(TABLE))
                    .if_exists()
                    .to_owned(),
            )
            .await
    }
}
