//! The guards that defend a castle now come from `data/CastleGarrisons.xml`, so
//! their rows leave `castle_siege_guards`. The mercenaries that castle owners
//! have posted stay there. `down` puts the guards back.

use sea_orm_migration::prelude::*;

use crate::m20261218_000002_ct0_interlude_seed::seed_castle_siege_guards;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let delete_guards = Query::delete()
            .from_table(Alias::new("castle_siege_guards"))
            .and_where(Expr::col(Alias::new("isHired")).eq(0))
            .to_owned();
        manager.execute(delete_guards).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        seed_castle_siege_guards(manager).await
    }
}
