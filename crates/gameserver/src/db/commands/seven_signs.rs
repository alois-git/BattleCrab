//! Seven Signs rows.

use super::super::warn_err;
use models::entity;
use models::sea_orm::DatabaseConnection;
use models::sea_orm::{ActiveModelTrait, IntoActiveModel};
use models::sea_orm::sea_query::OnConflict;
use models::sea_orm::{ColumnTrait, EntityTrait, Iterable, QueryFilter};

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

/// `setPlayerInfo`'s insert: the row of a player signing up for the first
/// time. The only place a `seven_signs` row is created.
pub(super) async fn insert_player(db: &DatabaseConnection, player: entity::seven_signs::Model) {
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

/// `SevenSigns.saveSevenSignsData`: an UPDATE of each player's row. A row
/// that is gone (its character was deleted) stays gone.
pub(super) async fn save_players(
    db: &DatabaseConnection,
    players: Vec<entity::seven_signs::Model>,
) {
    use entity::seven_signs::Column;
    for player in players {
        let char_id = player.char_id;
        warn_err(
            entity::seven_signs::Entity::update_many()
                // `reset_all`: a converted model is all `Unchanged`, which
                // an UPDATE would leave out.
                .set(player.into_active_model().reset_all())
                .filter(Column::CharId.eq(char_id))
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
