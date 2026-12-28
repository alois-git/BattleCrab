//! Repairs the subclass rows written before subclass progress was saved properly.
//!
//! Two bugs are cleaned up after:
//!
//! - A class transfer on a subclass added a row under the new class id and left
//!   the old one behind, so one slot had two rows. The row of the class being
//!   played is kept. For a slot that is not being played, the highest class id
//!   is kept, because a transfer always leads to a higher id.
//! - The level, exp and SP of a character saved on a subclass were written to
//!   `characters` only. They are copied to the subclass's own row.
//!
//! The base class's progress in `characters` is left alone. If it was already
//! overwritten by a subclass, the original value is no longer in the database.
//!
//! `down` does nothing: the old server reads the repaired rows as they are.

use sea_orm_migration::prelude::*;
use sea_orm_migration::sea_orm::ConnectionTrait;

#[derive(DeriveMigrationName)]
pub struct Migration;

const DELETE_ROWS_LEFT_BY_CLASS_TRANSFERS: &str = r#"
DELETE FROM character_subclasses
WHERE NOT EXISTS (
    SELECT 1 FROM characters c
    WHERE c."charId" = character_subclasses."charId"
      AND c.classid = character_subclasses.class_id
) AND EXISTS (
    SELECT 1 FROM character_subclasses other
    LEFT JOIN characters c
      ON c."charId" = other."charId" AND c.classid = other.class_id
    WHERE other."charId" = character_subclasses."charId"
      AND other.class_index = character_subclasses.class_index
      AND other.class_id <> character_subclasses.class_id
      AND (c."charId" IS NOT NULL OR other.class_id > character_subclasses.class_id)
)"#;

const COPY_PROGRESS_OF_THE_SUBCLASS_BEING_PLAYED: &str = r#"
UPDATE character_subclasses SET
    level = (SELECT c.level FROM characters c WHERE c."charId" = character_subclasses."charId"),
    exp = (SELECT c.exp FROM characters c WHERE c."charId" = character_subclasses."charId"),
    sp = (SELECT c.sp FROM characters c WHERE c."charId" = character_subclasses."charId")
WHERE EXISTS (
    SELECT 1 FROM characters c
    WHERE c."charId" = character_subclasses."charId"
      AND c.classid = character_subclasses.class_id
      AND c.classid <> c.base_class
      AND c.level IS NOT NULL
      AND c.exp IS NOT NULL
)"#;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();
        db.execute_unprepared(DELETE_ROWS_LEFT_BY_CLASS_TRANSFERS)
            .await?;
        db.execute_unprepared(COPY_PROGRESS_OF_THE_SUBCLASS_BEING_PLAYED)
            .await?;
        Ok(())
    }

    async fn down(&self, _manager: &SchemaManager) -> Result<(), DbErr> {
        Ok(())
    }
}
