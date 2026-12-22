//! Pure Interlude: `clan_wars` takes CT_0's shape (`clan_wars.sql`).
//!
//! Classic keeps one row per war with its state, kill counts, winner and
//! dates. CT_0 keeps one row per **declaration**: `clan1` has declared war on
//! `clan2`, plus two `wantspeace` flags Java always writes as 0. A war is
//! fought both ways when the reverse row exists too.
//!
//! `up`:
//! - deletes the ended Classic wars (`endTime` set, or a WIN/LOSS/TIE state);
//! - adds the reverse row of each MUTUAL war, so it stays a two-way war;
//! - drops `clan1Kill`, `clan2Kill`, `winnerClan`, `startTime`, `endTime`,
//!   `state`;
//! - adds `wantspeace1`, `wantspeace2` (`decimal(1,0) NOT NULL DEFAULT 0`).
//!
//! The key stays `(clan1, clan2)`. Idempotent: only acts while `state` is
//! still there. `down` puts the Classic columns back: a pair declared both
//! ways becomes one MUTUAL row, a one-way declaration a BLOOD_DECLARATION.

use sea_orm_migration::prelude::*;
use sea_orm_migration::sea_orm::ConnectionTrait;

use crate::dialect::{dflt, ty};

#[derive(DeriveMigrationName)]
pub struct Migration;

const TABLE: &str = "clan_wars";

/// The Classic columns: (name, declared type, default).
const CLASSIC_COLUMNS: &[(&str, &str, &str)] = &[
    ("clan1Kill", "INT", "0"),
    ("clan2Kill", "INT", "0"),
    ("winnerClan", "varchar(35)", "'0'"),
    ("startTime", "bigint", "0"),
    ("endTime", "bigint", "0"),
    ("state", "tinyint", "0"),
];

const CT0_COLUMNS: &[&str] = &["wantspeace1", "wantspeace2"];

async fn execute(manager: &SchemaManager<'_>, sql: &str) -> Result<(), DbErr> {
    manager.get_connection().execute_unprepared(sql).await?;
    Ok(())
}

async fn drop_column(manager: &SchemaManager<'_>, column: &str) -> Result<(), DbErr> {
    manager
        .alter_table(
            Table::alter()
                .table(Alias::new(TABLE))
                .drop_column(Alias::new(column))
                .to_owned(),
        )
        .await
}

async fn add_column(
    manager: &SchemaManager<'_>,
    column: &str,
    declared: &str,
    default: &'static str,
) -> Result<(), DbErr> {
    manager
        .alter_table(
            Table::alter()
                .table(Alias::new(TABLE))
                .add_column(
                    ColumnDef::new(Alias::new(column))
                        .custom(ty(manager, declared))
                        .not_null()
                        .default(dflt(manager, default)),
                )
                .to_owned(),
        )
        .await
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        if !manager.has_table(TABLE).await? || !manager.has_column(TABLE, "state").await? {
            return Ok(());
        }
        // Classic states: 0 DECLARATION, 1 BLOOD_DECLARATION, 2 MUTUAL,
        // 3 WIN, 4 LOSS, 5 TIE.
        execute(
            manager,
            "DELETE FROM clan_wars WHERE \"endTime\" <> 0 OR state NOT IN (0, 1, 2)",
        )
        .await?;
        execute(
            manager,
            "INSERT INTO clan_wars (clan1, clan2) SELECT w.clan2, w.clan1 FROM clan_wars w \
             WHERE w.state = 2 AND NOT EXISTS (SELECT 1 FROM clan_wars r \
             WHERE r.clan1 = w.clan2 AND r.clan2 = w.clan1)",
        )
        .await?;
        for (column, _, _) in CLASSIC_COLUMNS {
            drop_column(manager, column).await?;
        }
        for column in CT0_COLUMNS {
            add_column(manager, column, "decimal(1,0)", "0").await?;
        }
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        if !manager.has_table(TABLE).await? || manager.has_column(TABLE, "state").await? {
            return Ok(());
        }
        for (column, declared, default) in CLASSIC_COLUMNS {
            add_column(manager, column, declared, default).await?;
        }
        execute(
            manager,
            "UPDATE clan_wars SET state = CASE WHEN EXISTS (SELECT 1 FROM clan_wars r \
             WHERE r.clan1 = clan_wars.clan2 AND r.clan2 = clan_wars.clan1) THEN 2 ELSE 1 END",
        )
        .await?;
        execute(
            manager,
            "DELETE FROM clan_wars WHERE state = 2 AND clan1 > clan2",
        )
        .await?;
        for column in CT0_COLUMNS {
            drop_column(manager, column).await?;
        }
        Ok(())
    }
}
