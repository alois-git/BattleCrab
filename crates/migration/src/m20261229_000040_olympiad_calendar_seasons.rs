//! An Olympiad season is now a calendar month of the server's clock, and the
//! next one starts at once. `olympiad_data` keeps when the season started and how
//! many times its weekly points were given.
//!
//! - A season that was running goes on. It now ends when the old one would have
//!   ended, but at midnight and not at noon. Points and matches are kept, and the
//!   weekly points of the days before are not given again.
//! - Some nobles of an earlier season came back after a restart with their old
//!   matches. Those rows are still equal to the last snapshot, and start again.
//! - A server in its validation day has already chosen its heroes. Its next season
//!   starts at once and all nobles start again.

use sea_orm_migration::prelude::*;
use sea_orm_migration::sea_orm::ConnectionTrait;

use crate::dialect::{dflt, ty};

#[derive(DeriveMigrationName)]
pub struct Migration;

const TABLE: &str = "olympiad_data";
const NEW_COLUMNS: [(&str, &str); 2] =
    [("season_start", "bigint"), ("weekly_bonuses_given", "INT")];
const OLD_COLUMNS: [(&str, &str); 4] = [
    ("period", "MEDIUMINT"),
    ("olympiad_end", "bigint"),
    ("validation_end", "bigint"),
    ("next_weekly_change", "bigint"),
];

const MILLIS_PER_DAY: i64 = 86_400_000;
const MILLIS_PER_WEEK: i64 = 7 * MILLIS_PER_DAY;

const RESET_ALL_NOBLES: &str = "UPDATE olympiad_nobles SET olympiad_points = 18, \
     competitions_done = 0, competitions_won = 0, competitions_lost = 0, competitions_drawn = 0";
const ONLY_NOBLES_OF_LAST_SEASON: &str = r#" WHERE competitions_done > 0 AND EXISTS (
     SELECT 1 FROM olympiad_nobles_eom e WHERE e."charId" = olympiad_nobles."charId"
     AND e.competitions_done = olympiad_nobles.competitions_done
     AND e.competitions_won = olympiad_nobles.competitions_won
     AND e.competitions_lost = olympiad_nobles.competitions_lost
     AND e.competitions_drawn = olympiad_nobles.competitions_drawn)"#;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        if manager.has_column(TABLE, "season_start").await? {
            return Ok(());
        }
        add_columns(manager, &NEW_COLUMNS).await?;
        convert_stored_season(manager, commons::util::now_millis()).await?;
        drop_columns(manager, &OLD_COLUMNS).await
    }

    /// The old server chooses a new end by itself when it finds none.
    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        if !manager.has_column(TABLE, "season_start").await? {
            return Ok(());
        }
        add_columns(manager, &OLD_COLUMNS).await?;
        drop_columns(manager, &NEW_COLUMNS).await
    }
}

async fn add_columns(manager: &SchemaManager<'_>, columns: &[(&str, &str)]) -> Result<(), DbErr> {
    for (name, declared_type) in columns {
        let column = ColumnDef::new(Alias::new(*name))
            .custom(ty(manager, declared_type))
            .not_null()
            .default(dflt(manager, "0"))
            .to_owned();
        manager
            .alter_table(
                Table::alter()
                    .table(Alias::new(TABLE))
                    .add_column(column)
                    .to_owned(),
            )
            .await?;
    }
    Ok(())
}

async fn drop_columns(manager: &SchemaManager<'_>, columns: &[(&str, &str)]) -> Result<(), DbErr> {
    for (name, _) in columns {
        manager
            .alter_table(
                Table::alter()
                    .table(Alias::new(TABLE))
                    .drop_column(Alias::new(*name))
                    .to_owned(),
            )
            .await?;
    }
    Ok(())
}

async fn convert_stored_season(manager: &SchemaManager<'_>, now_ms: i64) -> Result<(), DbErr> {
    let db = manager.get_connection();
    let stored = db
        .query_one_raw(sea_orm_migration::sea_orm::Statement::from_string(
            manager.get_database_backend(),
            "SELECT period, olympiad_end FROM olympiad_data WHERE id = 0",
        ))
        .await?;
    let Some(row) = stored else {
        return Ok(());
    };
    let period: i32 = row.try_get("", "period")?;
    let end_ms: i64 = row.try_get("", "olympiad_end")?;
    let is_validation_day = period != 0;
    let (start_ms, next_season_ms) = if is_validation_day {
        (first_of_month_ms(now_ms, 0), first_of_month_ms(now_ms, 1))
    } else if end_ms == 0 {
        return Ok(());
    } else {
        (first_of_month_ms(end_ms, -1), first_of_month_ms(end_ms, 0))
    };
    let weekly_bonuses_given = if is_validation_day {
        0
    } else {
        std::cmp::max(std::cmp::min(now_ms, next_season_ms) - start_ms, 0) / MILLIS_PER_WEEK
    };
    db.execute_unprepared(&format!(
        "UPDATE olympiad_data SET season_start = {start_ms}, \
         weekly_bonuses_given = {weekly_bonuses_given}, \
         current_cycle = current_cycle + {} WHERE id = 0",
        i32::from(is_validation_day)
    ))
    .await?;
    if is_validation_day {
        db.execute_unprepared(RESET_ALL_NOBLES).await?;
    } else {
        db.execute_unprepared(&format!("{RESET_ALL_NOBLES}{ONLY_NOBLES_OF_LAST_SEASON}"))
            .await?;
    }
    Ok(())
}

/// Midnight on the 1st, on the server's clock, `months_later` after the month of `utc_ms`.
fn first_of_month_ms(utc_ms: i64, months_later: i64) -> i64 {
    use commons::util::{civil_from_days, local_offset_millis};
    let today = (utc_ms + local_offset_millis(utc_ms)).div_euclid(MILLIS_PER_DAY);
    let (year, month, day_of_month) = civil_from_days(today);
    let mut first_day = today - day_of_month + 1;
    let target = year * 12 + month + months_later;
    loop {
        let (year, month, _) = civil_from_days(first_day);
        let reached = year * 12 + month;
        if reached == target {
            break;
        }
        // The 1st plus 31 days is always in the next month.
        let other_day = if reached < target {
            first_day + 31
        } else {
            first_day - 1
        };
        first_day = other_day - civil_from_days(other_day).2 + 1;
    }
    let wall_ms = first_day * MILLIS_PER_DAY;
    let guess = wall_ms - local_offset_millis(wall_ms);
    wall_ms - local_offset_millis(guess)
}
