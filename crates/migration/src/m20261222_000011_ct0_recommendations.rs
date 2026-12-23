//! Pure Interlude: CT_0 keeps the recommendation counters on `characters`
//! (`last_recom_date`, `rec_have`, `rec_left`, CT_0 `characters.sql`) and
//! the day's recommended characters in `character_recommends`. Classic's
//! `character_reco_bonus` goes: its `rec_have`/`rec_left` move to
//! `characters`, `last_recom_date` starts at 0 (the next login restarts the
//! day, as CT_0 does for an old date).
//!
//! Idempotent: only acts while the columns are missing. `down` drops them
//! and recreates the empty Classic table.

use sea_orm_migration::prelude::*;
use sea_orm_migration::sea_orm::ConnectionTrait;

use crate::dialect::{dflt, ty};

#[derive(DeriveMigrationName)]
pub struct Migration;

/// `(column, declared type)`, CT_0 order.
const COLUMNS: [(&str, &str); 3] = [
    ("last_recom_date", "BIGINT"),
    ("rec_have", "TINYINT"),
    ("rec_left", "TINYINT"),
];

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        if !manager.has_table("characters").await?
            || manager.has_column("characters", "rec_have").await?
        {
            return Ok(());
        }
        for (name, declared) in COLUMNS {
            manager
                .alter_table(
                    Table::alter()
                        .table(Alias::new("characters"))
                        .add_column(
                            ColumnDef::new(Alias::new(name))
                                .custom(ty(manager, declared))
                                .not_null()
                                .default(dflt(manager, "0")),
                        )
                        .to_owned(),
                )
                .await?;
        }
        if manager.has_table("character_reco_bonus").await? {
            manager
                .get_connection()
                .execute_unprepared(
                    "UPDATE characters SET \
                     rec_have = (SELECT r.rec_have FROM character_reco_bonus r WHERE r.\"charId\" = characters.\"charId\"), \
                     rec_left = (SELECT r.rec_left FROM character_reco_bonus r WHERE r.\"charId\" = characters.\"charId\") \
                     WHERE \"charId\" IN (SELECT \"charId\" FROM character_reco_bonus)",
                )
                .await?;
            manager
                .drop_table(
                    Table::drop()
                        .table(Alias::new("character_reco_bonus"))
                        .to_owned(),
                )
                .await?;
        }
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        for (name, _) in COLUMNS {
            if manager.has_column("characters", name).await? {
                manager
                    .alter_table(
                        Table::alter()
                            .table(Alias::new("characters"))
                            .drop_column(Alias::new(name))
                            .to_owned(),
                    )
                    .await?;
            }
        }
        manager
            .create_table(
                Table::create()
                    .table(Alias::new("character_reco_bonus"))
                    .if_not_exists()
                    .col(
                        ColumnDef::new(Alias::new("charId"))
                            .custom(ty(manager, "INT"))
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(Alias::new("rec_have"))
                            .custom(ty(manager, "TINYINT"))
                            .not_null()
                            .default(dflt(manager, "0")),
                    )
                    .col(
                        ColumnDef::new(Alias::new("rec_left"))
                            .custom(ty(manager, "TINYINT"))
                            .not_null()
                            .default(dflt(manager, "0")),
                    )
                    .col(
                        ColumnDef::new(Alias::new("time_left"))
                            .custom(ty(manager, "BIGINT"))
                            .not_null()
                            .default(dflt(manager, "0")),
                    )
                    .primary_key(Index::create().col(Alias::new("charId")))
                    .to_owned(),
            )
            .await
    }
}
