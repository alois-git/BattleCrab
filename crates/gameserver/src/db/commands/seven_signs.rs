//! Seven Signs rows.

use super::super::warn_err;
use models::entity;
use models::sea_orm::DatabaseConnection;
use models::sea_orm::IntoActiveModel;
use models::sea_orm::sea_query::OnConflict;
use models::sea_orm::{EntityTrait, Iterable};

/// `SevenSigns.saveSevenSignsStatus`: the single status row.
pub(super) async fn save_status(
    db: &DatabaseConnection,
    status: entity::seven_signs_status::Model,
) {
    warn_err(
        entity::seven_signs_status::Entity::insert(status.into_active_model())
            .on_conflict(
                OnConflict::column(entity::seven_signs_status::Column::Id)
                    .update_columns(entity::seven_signs_status::Column::iter())
                    .to_owned(),
            )
            .exec(db)
            .await,
    );
}

/// `SevenSigns.saveSevenSignsData` and `setPlayerInfo`'s insert: each
/// player's row, inserted the first time.
pub(super) async fn save_players(
    db: &DatabaseConnection,
    players: Vec<entity::seven_signs::Model>,
) {
    for player in players {
        warn_err(
            entity::seven_signs::Entity::insert(player.into_active_model())
                .on_conflict(
                    OnConflict::column(entity::seven_signs::Column::CharId)
                        .update_columns(entity::seven_signs::Column::iter())
                        .to_owned(),
                )
                .exec(db)
                .await,
        );
    }
}

/// `SevenSignsFestival.saveFestivalData`: each record, inserted the first
/// time.
pub(super) async fn save_festival(
    db: &DatabaseConnection,
    rows: Vec<entity::seven_signs_festival::Model>,
) {
    use entity::seven_signs_festival::Column;
    for row in rows {
        warn_err(
            entity::seven_signs_festival::Entity::insert(row.into_active_model())
                .on_conflict(
                    OnConflict::columns([Column::FestivalId, Column::Cabal, Column::Cycle])
                        .update_columns([Column::Date, Column::Score, Column::Members])
                        .to_owned(),
                )
                .exec(db)
                .await,
        );
    }
}
