//! Gives every clan hall auction its own end and keeps it over a restart.
//!
//! * Adds `clanhall_auctions`: one row for each hall that is up for auction.
//! * Deletes the outbid rows of `clanhall_auctions_bidders`. The old server had
//!   already given that adena back, and the new one gives 90 % back at the end.
//! * Marks the rent of every owned hall as paid. The old server never wrote
//!   `clanhall.paid`, and an owner with an unpaid rent has no day of grace left.

use sea_orm_migration::prelude::*;
use sea_orm_migration::sea_orm::{ConnectionTrait, Statement};

use crate::dialect::ty;

#[derive(DeriveMigrationName)]
pub struct Migration;

const TABLE: &str = "clanhall_auctions";
const COLUMNS: [(&str, &str); 4] = [
    ("hall_id", "INT"),
    ("end_ms", "BIGINT"),
    ("seller_clan_id", "INT"),
    ("seller_min_bid", "BIGINT"),
];

const MARK_RENTS_AS_PAID: &str = r#"UPDATE clanhall SET paid = 1 WHERE "ownerId" <> 0"#;

/// The newest of equal bids is the one whose adena the old server held.
const BIDS_HIGHEST_FIRST: &str = r#"SELECT "clanHallId" AS hall_id, "clanId" AS clan_id
    FROM clanhall_auctions_bidders ORDER BY "clanHallId", bid DESC, "bidTime" DESC"#;

async fn delete_outbid_rows(manager: &SchemaManager<'_>) -> Result<(), DbErr> {
    let db = manager.get_connection();
    let query = Statement::from_string(manager.get_database_backend(), BIDS_HIGHEST_FIRST);
    let mut previous_hall = None;
    for row in db.query_all_raw(query).await? {
        let hall_id: i32 = row.try_get("", "hall_id")?;
        let clan_id: i32 = row.try_get("", "clan_id")?;
        let is_outbid = previous_hall.replace(hall_id) == Some(hall_id);
        if is_outbid {
            db.execute_unprepared(&format!(
                r#"DELETE FROM clanhall_auctions_bidders
                   WHERE "clanHallId" = {hall_id} AND "clanId" = {clan_id}"#
            ))
            .await?;
        }
    }
    Ok(())
}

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
        table.primary_key(Index::create().col(Alias::new("hall_id")));
        manager.create_table(table).await?;

        delete_outbid_rows(manager).await?;
        manager
            .get_connection()
            .execute_unprepared(MARK_RENTS_AS_PAID)
            .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let mut table = Table::drop();
        table.table(Alias::new(TABLE)).if_exists();
        manager.drop_table(table).await
    }
}
