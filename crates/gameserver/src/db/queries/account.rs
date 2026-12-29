//! Per-account and per-player settings: account variables, premium, buffer
//! schemes and community-board favorites.

use models::entity;

use models::sea_orm::DatabaseConnection;
use models::sea_orm::{EntityTrait, QueryOrder};

/// Reads one variable from `account_gsdata`. Returns `None` for a missing row and also on
/// an error.
pub(super) async fn load_account_var(
    db: &DatabaseConnection,
    account: &str,
    var: &str,
) -> Option<String> {
    entity::account_gsdata::Entity::find_by_id((account.to_string(), var.to_string()))
        .one(db)
        .await
        .ok()
        .flatten()
        .map(|row| row.value)
}
/// Loads all premium accounts, so that the `//premium_*` commands also work for accounts
/// that are offline.
pub(crate) async fn load_premium(db: &DatabaseConnection) -> Vec<(String, i64)> {
    entity::account_premium::Entity::find()
        .all(db)
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|row| (row.account_name.to_lowercase(), row.enddate))
        .collect()
}
/// Loads the community board favorites of all players, newest first.
pub(crate) async fn load_favorites(
    db: &DatabaseConnection,
) -> Vec<(i32, i32, String, String, String)> {
    entity::bbs_favorites::Entity::find()
        .order_by_desc(entity::bbs_favorites::Column::FavAddDate)
        .all(db)
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|row| {
            (
                row.player_id,
                row.fav_id,
                row.fav_title,
                row.fav_bypass,
                row.fav_add_date,
            )
        })
        .collect()
}
