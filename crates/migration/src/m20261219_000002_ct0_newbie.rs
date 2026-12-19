//! Pure Interlude: CT_0's `characters.newbie` flag (`characters.sql`).
//!
//! `Player.create` sets it to 1 for the first character created on an account
//! (`accountCharNumber(account) == 0`); `isNewbie()` gates the beginner-shot
//! rewards of the starting quests and the newbie buffer. Existing characters
//! get 0 except the oldest character of each account, which is what CT_0
//! would have recorded for them.
//!
//! Idempotent: only acts while the column is missing. `down` drops it.

use sea_orm_migration::prelude::*;
use sea_orm_migration::sea_orm::ConnectionTrait;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        if !manager.has_table("characters").await?
            || manager.has_column("characters", "newbie").await?
        {
            return Ok(());
        }
        manager
            .alter_table(
                Table::alter()
                    .table(Alias::new("characters"))
                    .add_column(
                        ColumnDef::new(Alias::new("newbie"))
                            .integer()
                            .not_null()
                            .default(0),
                    )
                    .to_owned(),
            )
            .await?;
        // The first character of each account (lowest charId) is its newbie.
        manager
            .get_connection()
            .execute_unprepared(
                "UPDATE characters SET newbie = 1 WHERE \"charId\" IN \
                 (SELECT MIN(\"charId\") FROM characters GROUP BY account_name)",
            )
            .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        if manager.has_column("characters", "newbie").await? {
            manager
                .alter_table(
                    Table::alter()
                        .table(Alias::new("characters"))
                        .drop_column(Alias::new("newbie"))
                        .to_owned(),
                )
                .await?;
        }
        Ok(())
    }
}
