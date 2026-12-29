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

/// `GrandBossManager.init`: every `grandboss_data` row. The NPC-template
/// filter (`NpcData.getTemplate != null`) runs on the game thread, which owns
/// the datapack; here we just read the table.
/// `Olympiad.load` — the single `olympiad_data` row (defaults if absent: cycle
/// 1, no start yet) plus every `olympiad_nobles` record.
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
    // CT_0 reads each noble's name through a join on `characters`.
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
/// `Olympiad.getClassLeaderBoard`'s source table — the previous cycle's
/// snapshot, joined to `characters` for the display names exactly as Java's
/// `GET_EACH_CLASS_LEADER` does. Ranking happens in memory at read time.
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
            // Java's join drops a row whose character is gone; an empty name is
            // the same thing one step later, and keeps the count honest.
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
/// `Hero.init` — every `heroes` row (`GET_ALL_HEROES`); the crowned ones
/// (`GET_HEROES`) are those with `played = 1`.
pub(crate) async fn load_heroes(db: &DatabaseConnection) -> Vec<HeroRow> {
    // The name/clan half of the row lives on `characters`; Java reads it
    // through `CharInfoTable` for the same reason there is no FK to follow.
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
                // Java `Boolean.parseBoolean(rset.getString(CLAIMED))` — anything
                // but "true" reads false.
                claimed: h.claimed == "true",
                played: h.played == 1,
            }
        })
        .collect()
}
/// `Hero.loadDiary` and `Hero.loadFights` for some heroes, batched into one
/// query each: their diary entries oldest first, as `(charId, time, action,
/// param)`, and every `olympiad_fights` row they fought in, oldest first.
/// `loadFights` only keeps the fights from before the current month; the
/// game thread, which owns the clock, applies that cut.
pub(crate) async fn load_hero_records(
    db: &DatabaseConnection,
    char_ids: &[i32],
) -> (Vec<(i32, i64, i8, i32)>, Vec<entity::olympiad_fights::Model>) {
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
