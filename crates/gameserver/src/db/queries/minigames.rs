//! Lottery and Monster Derby Track reads.

use models::entity;

use models::sea_orm::DatabaseConnection;
use models::sea_orm::{ColumnTrait, EntityTrait, QueryFilter, QueryOrder};

/// The latest lottery round, or `None` if there is none yet.
pub(crate) async fn load_lottery(
    db: &DatabaseConnection,
) -> Option<crate::model::lottery::LotteryRow> {
    let row = entity::lottery::Entity::find()
        .filter(entity::lottery::Column::Id.eq(1))
        .order_by_desc(entity::lottery::Column::Idnr)
        .one(db)
        .await
        .ok()
        .flatten()?;
    Some(crate::model::lottery::LotteryRow {
        idnr: row.idnr,
        prize: row.prize,
        newprize: row.newprize,
        enddate: row.enddate,
        finished: row.finished == 1,
    })
}
/// All raid points as `(char_id, boss_id, points)`.
pub(crate) async fn load_raid_points(db: &DatabaseConnection) -> Vec<(i32, i32, i32)> {
    match entity::character_raid_points::Entity::find().all(db).await {
        Ok(rows) => rows
            .into_iter()
            .map(|r| (r.char_id, r.boss_id, r.points))
            .collect(),
        Err(e) => {
            tracing::warn!("RaidBossPointsManager: Could not load raid points: {e}");
            Vec::new()
        }
    }
}

/// All rows of the fishing championship as `(player_name, fish_length, rewarded)`.
pub(crate) async fn load_fishing_championship(db: &DatabaseConnection) -> Vec<(String, f64, i32)> {
    match entity::fishing_championship::Entity::find().all(db).await {
        Ok(rows) => rows
            .into_iter()
            .map(|r| (r.player_name, r.fish_length, r.rewarded))
            .collect(),
        Err(e) => {
            tracing::warn!(
                "FishingChampionshipManager: can't restore fishing championship info: {e}"
            );
            Vec::new()
        }
    }
}

/// The results of all finished lottery rounds.
pub(crate) async fn load_lottery_draws(
    db: &DatabaseConnection,
) -> Vec<(i32, crate::model::lottery::DrawnRound)> {
    entity::lottery::Entity::find()
        .filter(entity::lottery::Column::Id.eq(1))
        .filter(entity::lottery::Column::Finished.eq(1))
        .all(db)
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|row| {
            (
                row.idnr,
                crate::model::lottery::DrawnRound {
                    number1: row.number1,
                    number2: row.number2,
                    prize1: row.prize1,
                    prize2: row.prize2,
                    prize3: row.prize3,
                },
            )
        })
        .collect()
}
/// All Monster Race results, oldest first. Their number also gives the number of the next
/// race.
pub(crate) async fn load_mdt_history(
    db: &DatabaseConnection,
) -> Vec<crate::model::monster_race::HistoryInfo> {
    entity::mdt_history::Entity::find()
        .order_by_asc(entity::mdt_history::Column::RaceId)
        .all(db)
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|row| crate::model::monster_race::HistoryInfo {
            race_id: row.race_id,
            first: row.first.unwrap_or(0),
            second: row.second.unwrap_or(0),
            odd_rate: row.odd_rate.unwrap_or(0.0),
        })
        .collect()
}
/// The current bets as `(lane_id, bet)`.
pub(crate) async fn load_mdt_bets(db: &DatabaseConnection) -> Vec<(i32, i64)> {
    entity::mdt_bets::Entity::find()
        .all(db)
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|row| (row.lane_id, row.bet.unwrap_or(0)))
        .collect()
}
