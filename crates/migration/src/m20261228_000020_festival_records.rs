//! Lets a festival record pay its party: the character ids of the members,
//! which of them have taken their share, and how long the festival took.
//!
//! The members of the old records are looked up by name. A name nobody has
//! any more becomes 0, so it still counts when the pool is divided. Every
//! Blood Offering used to count for 5 points and now counts for 1, so the old
//! scores are divided by 5.

use sea_orm_migration::prelude::*;
use sea_orm_migration::sea_orm::{ConnectionTrait, Statement};

use crate::dialect::{dflt, ty};

#[derive(DeriveMigrationName)]
pub struct Migration;

const TABLE: &str = "seven_signs_festival";
const NEW_COLUMNS: [(&str, &str, &str); 3] = [
    ("member_ids", "varchar(255)", "''"),
    ("claimed_ids", "varchar(255)", "''"),
    ("elapsed_seconds", "INT", "0"),
];

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        if manager.has_column(TABLE, "member_ids").await? {
            return Ok(());
        }
        for (name, declared_type, default) in NEW_COLUMNS {
            manager
                .alter_table(
                    Table::alter()
                        .table(Alias::new(TABLE))
                        .add_column(
                            ColumnDef::new(Alias::new(name))
                                .custom(ty(manager, declared_type))
                                .not_null()
                                .default(dflt(manager, default)),
                        )
                        .to_owned(),
                )
                .await?;
        }
        manager
            .get_connection()
            .execute_unprepared("UPDATE seven_signs_festival SET score = score / 5")
            .await?;
        fill_in_member_ids(manager).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        if !manager.has_column(TABLE, "member_ids").await? {
            return Ok(());
        }
        manager
            .get_connection()
            .execute_unprepared("UPDATE seven_signs_festival SET score = score * 5")
            .await?;
        for (name, _, _) in NEW_COLUMNS {
            manager
                .alter_table(
                    Table::alter()
                        .table(Alias::new(TABLE))
                        .drop_column(Alias::new(name))
                        .to_owned(),
                )
                .await?;
        }
        Ok(())
    }
}

async fn fill_in_member_ids(manager: &SchemaManager<'_>) -> Result<(), DbErr> {
    let db = manager.get_connection();
    let backend = manager.get_database_backend();
    let lists = db
        .query_all_raw(Statement::from_string(
            backend,
            "SELECT DISTINCT members FROM seven_signs_festival WHERE members <> ''",
        ))
        .await?;
    for list in lists {
        let names: String = list.try_get("", "members")?;
        let mut member_ids = Vec::new();
        for name in names.split(',') {
            let character = db
                .query_one_raw(Statement::from_sql_and_values(
                    backend,
                    r#"SELECT "charId" FROM characters WHERE char_name = $1"#,
                    [name.into()],
                ))
                .await?;
            let id: i32 = match character {
                Some(row) => row.try_get("", "charId")?,
                None => 0,
            };
            member_ids.push(id.to_string());
        }
        db.execute_raw(Statement::from_sql_and_values(
            backend,
            "UPDATE seven_signs_festival SET member_ids = $1 WHERE members = $2",
            [member_ids.join(",").into(), names.into()],
        ))
        .await?;
    }
    Ok(())
}
