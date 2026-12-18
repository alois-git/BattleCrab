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
            // Java's `load` skips already-expired rows.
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

    // The id allocator must clear *every* persisted id, not just the still-active
    // ones — an expired row we filtered out above may still own the max id until
    // the operator purges it, and reusing that id would collide on INSERT.
    // `all` (not `rows`) on purpose: an expired row we filtered out still owns
    // its id.
    let loaded_max = all.iter().map(|row| row.id).max().unwrap_or(0);
    let next_id = (loaded_max + 1).max(1);
    (next_id, rows)
}
pub(crate) const BLOCK_RELATION: i32 = 1;
/// **Every** character's block list — Java `BlockList.loadList`, but read in
/// one pass at boot rather than per player, because the port keeps them in one
/// world-level map (see `World::block_lists`).
///
/// Java skips a row pointing at the owner (`friendId == objId`); kept, since a
/// self-block would make a player deaf to their own broadcast.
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
