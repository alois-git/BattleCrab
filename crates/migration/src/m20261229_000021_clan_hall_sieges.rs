//! The clan halls won in a siege.
//!
//! At Beast Farm the first round lasts 20 minutes instead of an hour, as at Bandit
//! Stronghold. At Fortress of Resistance the battle lasts two hours instead of one,
//! and Nurka 35368 defends the hall. Its guard list had the other Nurka, 35375, who
//! attacks an owned hall and is spawned by the siege itself. It also had the messenger
//! 35382 and the manager 35383, who always stand there anyway.

use sea_orm_migration::prelude::*;
use sea_orm_migration::sea_orm::ConnectionTrait;

#[derive(DeriveMigrationName)]
pub struct Migration;

const CHANGES: [&str; 4] = [
    r#"DELETE FROM clanhall_siege_guards
       WHERE "clanHallId" = 21 AND "npcId" IN (35368, 35375, 35382, 35383)"#,
    r#"INSERT INTO clanhall_siege_guards
       ("clanHallId", "npcId", x, y, z, heading, "respawnDelay", "isSiegeBoss")
       VALUES (21, 35368, 44525, 108867, -2020, 0, 10800, 'true')"#,
    r#"UPDATE siegable_clanhall SET "siegeLength" = 7200000 WHERE "clanHallId" = 21"#,
    r#"UPDATE siegable_clanhall SET "siegeLength" = 1200000 WHERE "clanHallId" = 63"#,
];

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        for change in CHANGES {
            manager.get_connection().execute_unprepared(change).await?;
        }
        Ok(())
    }

    async fn down(&self, _manager: &SchemaManager) -> Result<(), DbErr> {
        Ok(())
    }
}
