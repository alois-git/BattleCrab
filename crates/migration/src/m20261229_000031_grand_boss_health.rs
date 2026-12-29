//! Core, Antharas, Baium and Valakas have another maximum of HP and MP now, so
//! what was stored for them no longer fits: Core would return with 40 % of his
//! health. A stored 0 means that the boss appears with full HP and MP.

use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

const CORE: i32 = 29006;
const ANTHARAS: i32 = 29019;
const BAIUM: i32 = 29020;
const VALAKAS: i32 = 29028;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let bosses = [CORE, ANTHARAS, BAIUM, VALAKAS];
        manager
            .exec_stmt(
                Query::update()
                    .table(Alias::new("grandboss_data"))
                    .value(Alias::new("currentHP"), 0)
                    .value(Alias::new("currentMP"), 0)
                    .and_where(Expr::col(Alias::new("boss_id")).is_in(bosses))
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, _manager: &SchemaManager) -> Result<(), DbErr> {
        Ok(())
    }
}
