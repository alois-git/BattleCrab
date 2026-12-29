//! Mail, block lists and the moderation-row reads.

use commons::util::now_millis;
use models::entity;

use models::sea_orm::DatabaseConnection;
use models::sea_orm::{ColumnTrait, EntityTrait, QueryFilter};

pub(crate) async fn load_punishments(
    db: &DatabaseConnection,
) -> (i32, Vec<crate::model::punishment::Punishment>) {
    use crate::model::punishment::{Punishment, PunishmentAffect, PunishmentType};

    let now = now_millis();
    let all = entity::punishments::Entity::find()
        .all(db)
        .await
        .unwrap_or_default();
    let rows: Vec<Punishment> = all
        .iter()
        .filter_map(|row| {
            let affect = PunishmentAffect::from_name(&row.affect)?;
            let ptype = PunishmentType::from_name(&row.r#type)?;
            if row.expiration > 0 && now > row.expiration {
                return None;
            }
            Some(Punishment {
                id: row.id,
                key: row.key.clone(),
                affect,
                ptype,
                expiration: row.expiration,
                reason: row.reason.clone(),
                punished_by: row.punished_by.clone(),
            })
        })
        .collect();

    // The next id must also be higher than the ids of the expired rows dropped above,
    // because those rows still exist in the table.
    let loaded_max = all.iter().map(|row| row.id).max().unwrap_or(0);
    let next_id = (loaded_max + 1).max(1);
    (next_id, rows)
}
pub(crate) const BLOCK_RELATION: i32 = 1;
/// The block lists of all characters.
pub(crate) async fn load_all_block_lists(
    db: &DatabaseConnection,
) -> Vec<(i32, std::collections::HashSet<i32>)> {
    let mut out: std::collections::HashMap<i32, std::collections::HashSet<i32>> =
        std::collections::HashMap::new();
    for row in entity::character_friends::Entity::find()
        .filter(entity::character_friends::Column::Relation.eq(BLOCK_RELATION))
        .all(db)
        .await
        .unwrap_or_default()
    {
        if row.char_id != row.friend_id {
            out.entry(row.char_id).or_default().insert(row.friend_id);
        }
    }
    out.into_iter().collect()
}
