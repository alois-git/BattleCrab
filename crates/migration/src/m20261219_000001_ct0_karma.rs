//! Pure Interlude: Classic's signed **reputation** becomes CT_0's **karma**.
//!
//! Classic stores `characters.reputation` (negative = PK) and
//! `cursed_weapons.playerReputation`; L2J Mobius CT_0 Interlude
//! (`characters.sql`, `cursed_weapons.sql`) stores `characters.karma` and
//! `cursed_weapons.playerKarma`, never negative, positive = PK. Each column is
//! renamed and its values converted: `karma = max(0, -reputation)` — a PK keeps
//! the same amount to work off, a clean or positive-reputation character ends
//! at 0 (Interlude has no positive side).
//!
//! Idempotent: a column is only touched while the Classic name is still there.
//! `down` renames back and negates (a karma of `k` becomes a reputation of
//! `-k`); the positive reputation dropped by `up` is not recoverable.

use sea_orm_migration::prelude::*;
use sea_orm_migration::sea_orm::ConnectionTrait;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// (table, Classic column, CT_0 column).
const RENAMES: &[(&str, &str, &str)] = &[
    ("characters", "reputation", "karma"),
    ("cursed_weapons", "playerReputation", "playerKarma"),
];

async fn rename(
    manager: &SchemaManager<'_>,
    table: &str,
    from: &str,
    to: &str,
) -> Result<bool, DbErr> {
    if !manager.has_table(table).await?
        || !manager.has_column(table, from).await?
        || manager.has_column(table, to).await?
    {
        return Ok(false);
    }
    manager
        .alter_table(
            Table::alter()
                .table(Alias::new(table))
                .rename_column(Alias::new(from), Alias::new(to))
                .to_owned(),
        )
        .await?;
    Ok(true)
}

/// Negate the column and clamp it to one side of 0 (NULL stays NULL): `up`
/// turns a reputation into `max(0, -reputation)`, `down` a karma into
/// `min(0, -karma)`.
async fn negate_clamped(
    manager: &SchemaManager<'_>,
    table: &str,
    col: &str,
    to_positive: bool,
) -> Result<(), DbErr> {
    let cmp = if to_positive { "<" } else { ">" };
    let sql = format!(
        "UPDATE \"{table}\" SET \"{col}\" = CASE WHEN \"{col}\" {cmp} 0 THEN -\"{col}\" ELSE 0 END \
         WHERE \"{col}\" IS NOT NULL"
    );
    manager.get_connection().execute_unprepared(&sql).await?;
    Ok(())
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        for (table, from, to) in RENAMES {
            if rename(manager, table, from, to).await? {
                negate_clamped(manager, table, to, true).await?;
            }
        }
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        for (table, from, to) in RENAMES {
            if rename(manager, table, to, from).await? {
                negate_clamped(manager, table, from, false).await?;
            }
        }
        Ok(())
    }
}
