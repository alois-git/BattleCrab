//! Friends, block lists, mail, and the moderation rows (punishments, bot
//! reports, petition feedback).

use super::super::BLOCK_RELATION;
use super::super::CustomMailRow;
use super::super::DbEvent;
use super::super::EventTx;
use super::super::warn_err;
use models::entity;
use models::sea_orm::ActiveValue::NotSet;
use models::sea_orm::ActiveValue::Set;
use models::sea_orm::Condition;
use models::sea_orm::DatabaseConnection;
use models::sea_orm::sea_query::OnConflict;
use models::sea_orm::{ColumnTrait, EntityTrait, QueryFilter};

pub(super) async fn insert_friend_pair(db: &DatabaseConnection, a: i32, b: i32) {
    // Both directions in one statement, as Java's two-row INSERT does.
    warn_err(
        entity::character_friends::Entity::insert_many([
            entity::character_friends::ActiveModel {
                char_id: Set(a),
                friend_id: Set(b),
                relation: Set(0),
                memo: NotSet,
            },
            entity::character_friends::ActiveModel {
                char_id: Set(b),
                friend_id: Set(a),
                relation: Set(0),
                memo: NotSet,
            },
        ])
        .on_conflict(
            OnConflict::columns([
                entity::character_friends::Column::CharId,
                entity::character_friends::Column::FriendId,
            ])
            .do_nothing()
            .to_owned(),
        )
        .exec_without_returning(db)
        .await,
    );
}

pub(super) async fn insert_block(db: &DatabaseConnection, owner: i32, target: i32) {
    // Java `BlockList.updateInDB(add)` — one row, one direction,
    // `relation = 1`. Unlike a friendship, blocking is not mutual.
    warn_err(
        entity::character_friends::Entity::insert(entity::character_friends::ActiveModel {
            char_id: Set(owner),
            friend_id: Set(target),
            relation: Set(BLOCK_RELATION),
            memo: NotSet,
        })
        .on_conflict(
            OnConflict::columns([
                entity::character_friends::Column::CharId,
                entity::character_friends::Column::FriendId,
            ])
            .do_nothing()
            .to_owned(),
        )
        .exec_without_returning(db)
        .await,
    );
}

pub(super) async fn delete_block(db: &DatabaseConnection, owner: i32, target: i32) {
    warn_err(
        entity::character_friends::Entity::delete_many()
            .filter(entity::character_friends::Column::CharId.eq(owner))
            .filter(entity::character_friends::Column::FriendId.eq(target))
            .filter(entity::character_friends::Column::Relation.eq(BLOCK_RELATION))
            .exec(db)
            .await,
    );
}

/// NOTE: this one is deliberately **not** filtered by `relation`,
/// matching Java's `RequestFriendDel`
/// (`DELETE ... WHERE (charId=? AND friendId=?) OR (...)`). So
/// removing a friendship also clears a block row for the same pair
/// in either direction — a real upstream quirk, reachable when one
/// side blocks and the other later befriends and unfriends. Ported
/// as behaviour rather than intent; the block commands above are
/// relation-scoped precisely so they cannot do the reverse.
pub(super) async fn delete_friend_pair(db: &DatabaseConnection, a: i32, b: i32) {
    warn_err(
        entity::character_friends::Entity::delete_many()
            .filter(
                Condition::any()
                    .add(
                        Condition::all()
                            .add(entity::character_friends::Column::CharId.eq(a))
                            .add(entity::character_friends::Column::FriendId.eq(b)),
                    )
                    .add(
                        Condition::all()
                            .add(entity::character_friends::Column::CharId.eq(b))
                            .add(entity::character_friends::Column::FriendId.eq(a)),
                    ),
            )
            .exec(db)
            .await,
    );
}

pub(super) async fn load_custom_mail(db: &DatabaseConnection, event_tx: &EventTx) {
    let rows = entity::custom_mail::Entity::find()
        .all(db)
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|r| CustomMailRow {
            date: r.date,
            receiver: r.receiver,
            subject: r.subject,
            message: r.message,
            items: r.items,
        })
        .collect();
    let _ = event_tx.send(DbEvent::CustomMailLoaded { rows });
}

pub(super) async fn delete_custom_mail(db: &DatabaseConnection, date: String, receiver: i32) {
    warn_err(
        entity::custom_mail::Entity::delete_many()
            .filter(entity::custom_mail::Column::Date.eq(date))
            .filter(entity::custom_mail::Column::Receiver.eq(receiver))
            .exec(db)
            .await,
    );
}

pub(super) async fn store_punishment(
    db: &DatabaseConnection,
    id: i32,
    key: String,
    affect: String,
    ptype: String,
    expiration: i64,
    reason: String,
    punished_by: String,
) {
    warn_err(
        entity::punishments::Entity::insert(entity::punishments::ActiveModel {
            id: Set(id),
            key: Set(key),
            affect: Set(affect),
            r#type: Set(ptype),
            expiration: Set(expiration),
            reason: Set(reason),
            punished_by: Set(punished_by),
        })
        .on_conflict(
            OnConflict::column(entity::punishments::Column::Id)
                .update_columns([
                    entity::punishments::Column::Key,
                    entity::punishments::Column::Affect,
                    entity::punishments::Column::Type,
                    entity::punishments::Column::Expiration,
                    entity::punishments::Column::Reason,
                    entity::punishments::Column::PunishedBy,
                ])
                .to_owned(),
        )
        .exec(db)
        .await,
    );
}

pub(super) async fn delete_punishment(db: &DatabaseConnection, id: i32) {
    warn_err(entity::punishments::Entity::delete_by_id(id).exec(db).await);
}

pub(super) async fn ban_ip(db: &DatabaseConnection, ip: &str, expires_at: i64, reason: &str) {
    let now = commons::util::now_millis();
    warn_err(
        models::repo::ip_bans::ban_at_least(db, ip, expires_at, reason, "game_server", now)
            .await
            .map(|_| ()),
    );
}

pub(super) async fn store_petition_feedback(
    db: &DatabaseConnection,
    char_name: String,
    gm_name: String,
    rate: i32,
    message: String,
    date: i64,
) {
    warn_err(
        entity::petition_feedback::Entity::insert(entity::petition_feedback::ActiveModel {
            char_name: Set(char_name),
            gm_name: Set(gm_name),
            rate: Set(rate),
            message: Set(message),
            date: Set(date),
        })
        .exec(db)
        .await,
    );
}
