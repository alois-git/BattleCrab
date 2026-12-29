//! Pure Interlude: the static rows L2J Mobius **CT_0 Interlude**'s installer
//! ships (`dist/db_installer/sql/game/*.sql`), so a fresh database holds what a
//! fresh CT_0 database holds. The rows are transcribed mechanically into
//! [`crate::ct0_seed_data`]; this migration only decides how each table takes
//! them without touching what a running server wrote.
//!
//! | table | rows | how |
//! |---|---|---|
//! | `castle` | 9 | insert-if-absent by `id`; an existing castle keeps its state |
//! | `clanhall` | 38 | upsert by `id` of the static columns only (`name`, `lease`, `desc`, `location`, `Grade`); `ownerId`/`paidUntil`/`paid` of an existing row are kept |
//! | `castle_siege_guards` | 3689 | the stationed garrison (`isHired = 0`), only when the table holds none — see [`seed_castle_siege_guards`] |
//! | `grandboss_data` | 9 | insert-if-absent by `boss_id`; a boss already tracked keeps its state |
//! | `announcements` | 2 | only into an empty table (no natural key) |
//! | `forums` | 4 | insert-if-absent by `forum_id` |
//! | `mdt_bets` | 8 | insert-if-absent by `lane_id` |
//! | `siegable_clanhall` | 6 | insert-if-absent by `clanHallId` |
//! | `seven_signs_status` | 1 | insert-if-absent by `id` |
//! | `seven_signs_festival` | 10 | insert-if-absent by key |
//! | `dimensional_rift` | 56 | insert-if-absent by key |
//! | `clanhall_siege_guards` | 729 | only into an empty table (CT_0 gives it no key) |
//! | `random_spawn` | 124 | insert-if-absent by `groupId` |
//! | `random_spawn_loc` | 151 | insert-if-absent by key |
//! | `herb_droplist_groups` | 101 | insert-if-absent by key |
//!
//! Insert-if-absent is `ON CONFLICT DO NOTHING`, which SQLite (3.24+) and
//! PostgreSQL both read; identifiers are double-quoted for the same reason.
//! Nothing is deleted. `down` removes nothing either: the rows are static data
//! the previous schema can hold, and deleting them could take rows an operator
//! wrote with the same keys.

use sea_orm_migration::prelude::*;
use sea_orm_migration::sea_orm::{ConnectionTrait, Statement};

use crate::ct0_seed_data::{self as seed, SeedTable};

#[derive(DeriveMigrationName)]
pub struct Migration;

/// Rows per `INSERT`: well inside every backend's statement limits.
const CHUNK: usize = 200;

/// `"a", "b"` — double-quoted, so mixed-case names survive PostgreSQL.
fn column_list(columns: &[&str]) -> String {
    columns
        .iter()
        .map(|c| format!("\"{c}\""))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Insert `rows` (tuple literals in `columns` order), each statement ending
/// in `tail` (an `ON CONFLICT …` clause, or nothing).
async fn insert(
    manager: &SchemaManager<'_>,
    table: &str,
    columns: &[&str],
    rows: &[&str],
    tail: &str,
) -> Result<(), DbErr> {
    let db = manager.get_connection();
    for chunk in rows.chunks(CHUNK) {
        db.execute_unprepared(&format!(
            "INSERT INTO \"{table}\" ({}) VALUES {} {tail}",
            column_list(columns),
            chunk.join(", "),
        ))
        .await?;
    }
    Ok(())
}

async fn insert_if_absent(manager: &SchemaManager<'_>, t: &SeedTable) -> Result<(), DbErr> {
    insert(
        manager,
        t.table,
        t.columns,
        t.rows,
        "ON CONFLICT DO NOTHING",
    )
    .await
}

async fn count(manager: &SchemaManager<'_>, sql: &str) -> Result<i64, DbErr> {
    let db = manager.get_connection();
    let row = db
        .query_one_raw(Statement::from_string(db.get_database_backend(), sql))
        .await?
        .ok_or_else(|| DbErr::Custom(format!("no row from {sql}")))?;
    row.try_get_by_index::<i64>(0)
}

/// Only into an empty table: for the tables with no key to conflict on.
async fn insert_if_empty(manager: &SchemaManager<'_>, t: &SeedTable) -> Result<(), DbErr> {
    if count(manager, &format!("SELECT COUNT(*) FROM \"{}\"", t.table)).await? == 0 {
        insert(manager, t.table, t.columns, t.rows, "").await?;
    }
    Ok(())
}

/// `castle_siege_guards` mixes the static garrison (`isHired = 0`, the 3689
/// rows CT_0 ships — identical to the Classic installer's) with the
/// mercenaries a castle owner hires at runtime (`isHired = 1`, autoincrement
/// ids). So:
///
/// * a garrison is already there (a Java-installed database) → nothing;
/// * no garrison, and none of ids 1..=3689 taken → CT_0's rows with CT_0's ids;
/// * no garrison, but a hired mercenary holds one of those ids → the garrison
///   without its ids, numbered after it. The loader ignores the id; a hired
///   row is never overwritten.
pub(crate) async fn seed_castle_siege_guards(manager: &SchemaManager<'_>) -> Result<(), DbErr> {
    let t = &seed::CASTLE_SIEGE_GUARDS;
    let garrison = count(
        manager,
        "SELECT COUNT(*) FROM \"castle_siege_guards\" WHERE \"isHired\" = 0",
    )
    .await?;
    if garrison > 0 {
        return Ok(());
    }
    let taken = count(
        manager,
        &format!(
            "SELECT COUNT(*) FROM \"castle_siege_guards\" WHERE \"id\" <= {}",
            t.rows.len()
        ),
    )
    .await?;
    if taken == 0 {
        return insert(manager, t.table, t.columns, t.rows, "").await;
    }
    // Drop the `id` column (second in CT_0's order) from every tuple.
    let id_at = t
        .columns
        .iter()
        .position(|c| *c == "id")
        .expect("id column");
    let columns: Vec<&str> = t
        .columns
        .iter()
        .enumerate()
        .filter(|&(i, _)| i != id_at)
        .map(|(_, c)| *c)
        .collect();
    let rows: Vec<String> = t
        .rows
        .iter()
        .map(|r| {
            let inner = &r[1..r.len() - 1];
            let kept: Vec<&str> = inner
                .split(',')
                .enumerate()
                .filter(|&(i, _)| i != id_at)
                .map(|(_, v)| v)
                .collect();
            format!("({})", kept.join(","))
        })
        .collect();
    let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
    insert(manager, t.table, &columns, &rows, "").await
}

/// `clanhall`: CT_0's `ClanHallTable` reads the hall's static description off
/// the row. An existing row (an owned hall) gets the description filled in;
/// who owns it and what they paid is left alone.
async fn seed_clanhall(manager: &SchemaManager<'_>) -> Result<(), DbErr> {
    let t = &seed::CLANHALL;
    insert(
        manager,
        t.table,
        t.columns,
        t.rows,
        "ON CONFLICT (\"id\") DO UPDATE SET \"name\" = excluded.\"name\", \
         \"lease\" = excluded.\"lease\", \"desc\" = excluded.\"desc\", \
         \"location\" = excluded.\"location\", \"Grade\" = excluded.\"Grade\"",
    )
    .await
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        insert_if_absent(manager, &seed::CASTLE).await?;
        seed_clanhall(manager).await?;
        seed_castle_siege_guards(manager).await?;
        insert_if_absent(manager, &seed::GRANDBOSS_DATA).await?;
        insert_if_empty(manager, &seed::ANNOUNCEMENTS).await?;
        insert_if_absent(manager, &seed::FORUMS).await?;
        insert_if_absent(manager, &seed::MDT_BETS).await?;
        insert_if_absent(manager, &seed::SIEGABLE_CLANHALL).await?;
        insert_if_absent(manager, &seed::SEVEN_SIGNS_STATUS).await?;
        insert_if_absent(manager, &seed::SEVEN_SIGNS_FESTIVAL).await?;
        insert_if_absent(manager, &seed::DIMENSIONAL_RIFT).await?;
        insert_if_empty(manager, &seed::CLANHALL_SIEGE_GUARDS).await?;
        insert_if_absent(manager, &seed::RANDOM_SPAWN).await?;
        insert_if_absent(manager, &seed::RANDOM_SPAWN_LOC).await?;
        insert_if_absent(manager, &seed::HERB_DROPLIST_GROUPS).await?;
        Ok(())
    }

    async fn down(&self, _manager: &SchemaManager) -> Result<(), DbErr> {
        Ok(())
    }
}
