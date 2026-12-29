//! Olympiad and hero reads.

use super::super::DbEvent;
use super::super::HeroRow;
use super::super::OlympiadEomRow;
use super::super::OlympiadNobleRow;
use super::super::SavedOlympiadSeason;
use super::character_load::characters_by_id;
use models::entity;

use models::sea_orm::DatabaseConnection;
use models::sea_orm::{ColumnTrait, Condition, EntityTrait, QueryFilter, QueryOrder};

/// The state of the Olympiad and all nobles. Without a saved row, the Olympiad starts with
/// the first cycle.
pub(crate) async fn load_olympiad(db: &DatabaseConnection) -> DbEvent {
    let data = entity::olympiad_data::Entity::find()
        .filter(entity::olympiad_data::Column::Id.eq(0))
        .one(db)
        .await
        .ok()
        .flatten();
    let season = data.map_or(
        SavedOlympiadSeason {
            cycle: 1,
            start_ms: 0,
            weekly_bonuses_given: 0,
        },
        |r| SavedOlympiadSeason {
            cycle: r.current_cycle,
            start_ms: r.season_start,
            weekly_bonuses_given: r.weekly_bonuses_given,
        },
    );
    let noble_rows = entity::olympiad_nobles::Entity::find()
        .all(db)
        .await
        .unwrap_or_default();
    let chars = characters_by_id(db, noble_rows.iter().map(|r| r.char_id)).await;
    let nobles = noble_rows
        .into_iter()
        // Nobles stay from season to season, but a deleted character must not
        // become a hero.
        .filter_map(|r| {
            let character = chars.iter().find(|c| c.char_id == r.char_id)?;
            Some(OlympiadNobleRow {
                char_id: r.char_id,
                name: character.char_name.clone(),
                class_id: r.class_id,
                points: r.olympiad_points,
                comp_done: r.competitions_done,
                comp_won: r.competitions_won,
                comp_lost: r.competitions_lost,
                comp_drawn: r.competitions_drawn,
            })
        })
        .collect();
    DbEvent::OlympiadLoaded {
        season,
        nobles,
        eom: load_olympiad_eom(db).await,
    }
}
/// The nobles as they were at the end of the last cycle, for the leaderboard of each class.
async fn load_olympiad_eom(db: &DatabaseConnection) -> Vec<OlympiadEomRow> {
    let rows = entity::olympiad_nobles_eom::Entity::find()
        .all(db)
        .await
        .unwrap_or_default();
    if rows.is_empty() {
        return Vec::new();
    }
    let chars = characters_by_id(db, rows.iter().map(|r| r.char_id)).await;
    rows.into_iter()
        .map(|r| OlympiadEomRow {
            class_id: r.class_id,
            // A deleted character has an empty name here.
            name: chars
                .iter()
                .find(|c| c.char_id == r.char_id)
                .map(|c| c.char_name.clone())
                .unwrap_or_default(),
            points: r.olympiad_points,
            comp_done: r.competitions_done,
            comp_won: r.competitions_won,
        })
        .collect()
}
/// Everyone who was ever a hero. The current heroes have `played = 1`.
pub(crate) async fn load_heroes(db: &DatabaseConnection) -> Vec<HeroRow> {
    let heroes = entity::heroes::Entity::find()
        .all(db)
        .await
        .unwrap_or_default();
    if heroes.is_empty() {
        return Vec::new();
    }
    let chars = characters_by_id(db, heroes.iter().map(|h| h.char_id)).await;
    heroes
        .into_iter()
        .map(|h| {
            let c = chars.iter().find(|c| c.char_id == h.char_id);
            HeroRow {
                char_id: h.char_id,
                class_id: h.class_id,
                count: h.count,
                name: c.map(|c| c.char_name.clone()).unwrap_or_default(),
                clan_id: c.and_then(|c| c.clanid).unwrap_or(0),
                message: h.message,
                claimed: h.claimed == "true",
                played: h.played == 1,
            }
        })
        .collect()
}
/// The diary entries of the heroes as `(charId, time, action, param)` and their fights,
/// both oldest first. The game thread later drops the fights of the current month.
pub(crate) async fn load_hero_records(
    db: &DatabaseConnection,
    char_ids: &[i32],
) -> (
    Vec<(i32, i64, i8, i32)>,
    Vec<entity::olympiad_fights::Model>,
) {
    if char_ids.is_empty() {
        return (Vec::new(), Vec::new());
    }
    let diary = entity::heroes_diary::Entity::find()
        .filter(entity::heroes_diary::Column::CharId.is_in(char_ids.iter().copied()))
        .order_by_asc(entity::heroes_diary::Column::Time)
        .all(db)
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|r| (r.char_id, r.time, r.action as i8, r.param))
        .collect();
    let fights = entity::olympiad_fights::Entity::find()
        .filter(
            Condition::any()
                .add(entity::olympiad_fights::Column::CharOneId.is_in(char_ids.iter().copied()))
                .add(entity::olympiad_fights::Column::CharTwoId.is_in(char_ids.iter().copied())),
        )
        .order_by_asc(entity::olympiad_fights::Column::Start)
        .all(db)
        .await
        .unwrap_or_default();
    (diary, fights)
}
