//! Clears the pet names that no player chose.
//!
//! The server used to save the species as the name of every pet ("Wolf"),
//! because pets could not be named. Such a pet now looks named and could never
//! be renamed. `down` does nothing: the old server reads an empty name too.

use sea_orm_migration::prelude::*;
use sea_orm_migration::sea_orm::ConnectionTrait;

#[derive(DeriveMigrationName)]
pub struct Migration;

const CLEAR_SPECIES_NAMES: &str = "
UPDATE pets SET name = NULL WHERE name IN (
    'Wolf', 'Hatchling of the Wind', 'Hatchling of the Stars', 'Hatchling of Twilight',
    'Wind Strider', 'Star Strider', 'Twilight Strider', 'Sin Eater', 'Wyvern',
    'Baby Buffalo', 'Baby Kookaburra', 'Baby Cougar'
)";

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(CLEAR_SPECIES_NAMES)
            .await?;
        Ok(())
    }

    async fn down(&self, _manager: &SchemaManager) -> Result<(), DbErr> {
        Ok(())
    }
}
