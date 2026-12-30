//! Creates, saves and deletes characters.

use super::super::CreateResult;
use super::super::NewCharacter;
use super::super::PlayerSaveData;
use super::{insert_or_warn, item_row_model, store_item_augmentations, today};
use commons::util::now_millis;
use models::entity;

use models::sea_orm::ActiveValue::Set;
use models::sea_orm::ActiveValue::Unchanged;
use models::sea_orm::DatabaseConnection;
use models::sea_orm::DbErr;
use models::sea_orm::sea_query::OnConflict;
use models::sea_orm::sea_query::{Expr, ExprTrait, Func};
use models::sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseTransaction, EntityTrait, PaginatorTrait, QueryFilter,
    TransactionTrait,
};
use tracing::error;
use tracing::info;
use tracing::warn;

/// Saves one shortcut. A slot that is already used is overwritten. The caller runs the
/// statement, either on the pool or in a transaction.
fn shortcut_upsert(
    char_id: i32,
    class_index: i32,
    slot: i32,
    page: i32,
    kind: i32,
    shortcut_id: i32,
    level: i32,
) -> models::sea_orm::Insert<entity::character_shortcuts::ActiveModel> {
    entity::character_shortcuts::Entity::insert(entity::character_shortcuts::ActiveModel {
        char_id: Set(char_id),
        slot: Set(slot),
        page: Set(page),
        r#type: Set(Some(kind)),
        shortcut_id: Set(Some(shortcut_id.into())),
        level: Set(Some(level)),
        sub_level: Set(0),
        class_index: Set(class_index),
    })
    .on_conflict(
        OnConflict::columns([
            entity::character_shortcuts::Column::CharId,
            entity::character_shortcuts::Column::Slot,
            entity::character_shortcuts::Column::Page,
            entity::character_shortcuts::Column::ClassIndex,
        ])
        .update_columns([
            entity::character_shortcuts::Column::Type,
            entity::character_shortcuts::Column::ShortcutId,
            entity::character_shortcuts::Column::Level,
        ])
        .to_owned(),
    )
}
async fn upsert_shortcut(
    db: &DatabaseConnection,
    char_id: i32,
    slot: i32,
    page: i32,
    kind: i32,
    shortcut_id: i32,
    level: i32,
) {
    let res = shortcut_upsert(char_id, 0, slot, page, kind, shortcut_id, level)
        .exec(db)
        .await;
    if let Err(e) = res {
        warn!("DB thread: upsert_shortcut failed: {e}");
    }
}
/// One `character_macroses` row upsert, keyed by (char, macro id) so re-saving
/// a macro overwrites it. Left un-`exec`ed so callers can run it on the pool or
/// inside a save transaction, like [`shortcut_upsert`].
fn macro_upsert(
    char_id: i32,
    m: &crate::model::shortcut::Macro,
) -> models::sea_orm::Insert<entity::character_macroses::ActiveModel> {
    entity::character_macroses::Entity::insert(entity::character_macroses::ActiveModel {
        char_id: Set(char_id),
        id: Set(m.id),
        icon: Set(Some(m.icon)),
        name: Set(Some(m.name.clone())),
        descr: Set(Some(m.descr.clone())),
        acronym: Set(Some(m.acronym.clone())),
        commands: Set(Some(crate::model::shortcut::encode_commands(&m.commands))),
    })
    .on_conflict(
        OnConflict::columns([
            entity::character_macroses::Column::CharId,
            entity::character_macroses::Column::Id,
        ])
        .update_columns([
            entity::character_macroses::Column::Icon,
            entity::character_macroses::Column::Name,
            entity::character_macroses::Column::Descr,
            entity::character_macroses::Column::Acronym,
            entity::character_macroses::Column::Commands,
        ])
        .to_owned(),
    )
}
async fn upsert_macro(db: &DatabaseConnection, char_id: i32, m: &crate::model::shortcut::Macro) {
    let res = macro_upsert(char_id, m).exec(db).await;
    if let Err(e) = res {
        warn!("DB thread: upsert_macro failed: {e}");
    }
}
/// Whether a character has this name. Upper and lower case count as the same letter.
pub(crate) async fn name_exists(db: &DatabaseConnection, name: &str) -> bool {
    // Names that differ only in upper and lower case count as the same. `lower()` works in
    // both SQLite and PostgreSQL.
    entity::characters::Entity::find()
        .filter(
            Expr::expr(Func::lower(Expr::col(entity::characters::Column::CharName)))
                .eq(name.to_lowercase()),
        )
        .count(db)
        .await
        .unwrap_or(0)
        > 0
}
pub(crate) async fn create_character(
    db: &DatabaseConnection,
    next_id: &mut i64,
    max_characters: i32,
    data: &NewCharacter,
) -> CreateResult {
    if name_exists(db, &data.name).await {
        return CreateResult::NameExists;
    }
    let count = entity::characters::Entity::find()
        .filter(entity::characters::Column::AccountName.eq(&data.account))
        .count(db)
        .await
        .unwrap_or(0) as i64;
    if max_characters > 0 && count >= max_characters as i64 {
        return CreateResult::TooMany;
    }

    let char_id = *next_id;
    *next_id += 1;
    // Columns the template does not set keep their DDL defaults, exactly as the
    // old INSERT's column list did. `createDate` is SQLite's `date('now')`.
    let row = entity::characters::ActiveModel {
        account_name: Set(Some(data.account.clone())),
        char_id: Set(char_id as i32),
        char_name: Set(data.name.clone()),
        level: Set(Some(1)),
        max_hp: Set(Some(data.max_hp)),
        cur_hp: Set(Some(f64::from(data.max_hp).into())),
        max_cp: Set(Some(0)),
        cur_cp: Set(Some(0.0.into())),
        max_mp: Set(Some(data.max_mp)),
        cur_mp: Set(Some(f64::from(data.max_mp).into())),
        face: Set(Some(data.face)),
        hair_style: Set(Some(data.hair_style)),
        hair_color: Set(Some(data.hair_color)),
        sex: Set(Some(data.sex)),
        heading: Set(Some(0)),
        x: Set(Some(data.x)),
        y: Set(Some(data.y)),
        z: Set(Some(data.z)),
        exp: Set(Some(0)),
        sp: Set(0),
        karma: Set(Some(0)),
        race: Set(Some(data.race)),
        classid: Set(Some(data.class_id)),
        base_class: Set(data.class_id),
        deletetime: Set(0),
        title: Set(Some(String::new())),
        accesslevel: Set(Some(0)),
        online: Set(Some(0)),
        char_slot: Set(Some(count as i32)),
        last_access: Set(now_millis()),
        create_date: Set(today()),
        // Only the first character of an account is a newbie. `AltNewCharAlwaysIsNewbie` is
        // checked when the value is read.
        newbie: Set(i32::from(count == 0)),
        // A new character has to wait for the next 13:00 before it can recommend someone.
        last_recom_date: Set(now_millis()),
        ..Default::default()
    };
    if let Err(e) = entity::characters::Entity::insert(row).exec(db).await {
        error!("DB thread: character insert failed: {e}");
        return CreateResult::Fail;
    }

    // Initial skills (character_skills).
    for (skill_id, skill_level) in &data.skills {
        insert_or_warn(
            db,
            entity::character_skills::Entity::insert(entity::character_skills::ActiveModel {
                char_id: Set(char_id as i32),
                skill_id: Set(*skill_id),
                skill_level: Set(*skill_level),
                skill_sub_level: Set(0),
                class_index: Set(0),
            }),
        )
        .await;
    }

    // The map from item id to object id is needed for the item shortcuts below. If an item
    // occurs twice, the first one counts.
    let mut item_object_ids: std::collections::HashMap<i32, i64> = std::collections::HashMap::new();
    for item in &data.items {
        let item_object_id = *next_id;
        *next_id += 1;
        item_object_ids
            .entry(item.item_id)
            .or_insert(item_object_id);
        let (loc, loc_data) = match item.paperdoll_index {
            Some(slot) => ("PAPERDOLL", slot as i32),
            None => ("INVENTORY", 0),
        };
        insert_or_warn(
            db,
            entity::items::Entity::insert(entity::items::ActiveModel {
                owner_id: Set(Some(char_id as i32)),
                object_id: Set(item_object_id as i32),
                item_id: Set(Some(item.item_id)),
                count: Set(item.count),
                enchant_level: Set(Some(0)),
                loc: Set(Some(loc.to_string())),
                loc_data: Set(Some(loc_data)),
                custom_type1: Set(Some(0)),
                custom_type2: Set(Some(0)),
                mana_left: Set(-1),
                time: Set(0),
            }),
        )
        .await;
    }

    // The first shortcuts and macros of a new character.
    for sc in &data.shortcuts {
        let shortcut_id = if sc.kind == crate::model::shortcut::ShortcutType::Item {
            // Skip shortcuts to items that the new character did not get.
            match item_object_ids.get(&sc.id) {
                Some(&object_id) => object_id as i32,
                None => continue,
            }
        } else {
            sc.id
        };
        upsert_shortcut(
            db,
            char_id as i32,
            sc.slot,
            sc.page,
            sc.kind.ordinal(),
            shortcut_id,
            sc.level,
        )
        .await;
    }
    for m in &data.macros {
        upsert_macro(db, char_id as i32, m).await;
    }
    // A quest that starts with the character only gets its `<state>` row.
    for name in &data.started_quests {
        use crate::model::quest::{STATE_VAR, state};
        insert_or_warn(
            db,
            entity::character_quests::Entity::insert(entity::character_quests::ActiveModel {
                char_id: Set(char_id as i32),
                name: Set(name.to_string()),
                var: Set(STATE_VAR.to_string()),
                value: Set(Some(state::name(state::STARTED).to_string())),
            }),
        )
        .await;
    }
    info!(
        "Created character '{}' ({}) for account {} with {} initial skill(s), {} item(s).",
        data.name,
        char_id,
        data.account,
        data.skills.len(),
        data.items.len()
    );
    CreateResult::Ok
}
/// Saves everything a player owns in one transaction. No other code writes the state of an
/// online character.
///
/// The rows of the child tables (items, skills, shortcuts, macros, quests) are deleted and
/// written again, so whatever the player lost disappears from the database too. If anything
/// fails, the transaction is rolled back and the last good save stays.
pub(crate) async fn store_player(db: &DatabaseConnection, s: &PlayerSaveData) {
    if let Err(e) = store_player_tx(db, s).await {
        error!(
            "store_player: flush for char {} failed (rolled back): {e}",
            s.base.object_id
        );
    }
}
async fn store_player_tx(db: &DatabaseConnection, s: &PlayerSaveData) -> Result<(), DbErr> {
    let tx = db.begin().await?;
    write_player(&tx, s).await?;
    tx.commit().await
}

/// The writes of [`store_player`], inside the caller's transaction.
pub(crate) async fn write_player(
    tx: &DatabaseTransaction,
    s: &PlayerSaveData,
) -> Result<(), DbErr> {
    let b = &s.base;
    let char_id = b.object_id;

    // Columns that are not set keep their stored value.
    entity::characters::ActiveModel {
        char_id: Unchanged(char_id),
        level: Set(Some(b.level)),
        max_hp: Set(Some(b.max_hp)),
        cur_hp: Set(Some(b.cur_hp.into())),
        max_cp: Set(Some(b.max_cp)),
        cur_cp: Set(Some(b.cur_cp.into())),
        max_mp: Set(Some(b.max_mp)),
        cur_mp: Set(Some(b.cur_mp.into())),
        face: Set(Some(b.face)),
        hair_style: Set(Some(b.hair_style)),
        hair_color: Set(Some(b.hair_color)),
        sex: Set(Some(b.sex)),
        heading: Set(Some(b.heading)),
        x: Set(Some(b.x)),
        y: Set(Some(b.y)),
        z: Set(Some(b.z)),
        exp: Set(Some(b.exp)),
        sp: Set(b.sp),
        karma: Set(Some(b.karma)),
        pvpkills: Set(Some(b.pvp_kills)),
        pkkills: Set(Some(b.pk_kills)),
        race: Set(Some(b.race)),
        classid: Set(Some(b.class_id)),
        base_class: Set(b.base_class_id),
        pccafe_points: Set(b.pccafe_points),
        exp_before_death: Set(Some(b.exp_before_death)),
        nobless: Set(if b.noble { 1 } else { 0 }),
        isin7sdungeon: Set(i32::from(b.in_seven_signs_dungeon)),
        last_recom_date: Set(b.last_recom_date),
        onlinetime: Set(Some(i32::try_from(b.online_seconds).unwrap_or(i32::MAX))),
        rec_have: Set(b.rec_have),
        rec_left: Set(b.rec_left),
        last_access: Set(now_millis()),
        ..Default::default()
    }
    .update(tx)
    .await?;

    for slot in &b.subclasses {
        super::store_subclass_slot(tx, char_id, slot).await?;
    }

    // With `UpdateItemsOnCharStore` off, the items are left as they are until something
    // writes them directly, such as a logout or a trade.
    if s.store_items {
        entity::items::Entity::delete_many()
            .filter(entity::items::Column::OwnerId.eq(char_id))
            .exec(tx)
            .await?;
        for it in &s.items {
            entity::items::Entity::insert(item_row_model(char_id, it, None))
                .exec(tx)
                .await?;
        }
    }

    store_item_augmentations(tx, &s.items).await?;

    entity::character_skills::Entity::delete_many()
        .filter(entity::character_skills::Column::CharId.eq(char_id))
        .exec(tx)
        .await?;

    entity::character_hennas::Entity::delete_many()
        .filter(entity::character_hennas::Column::CharId.eq(char_id))
        .exec(tx)
        .await?;
    let mut henna_idx: Vec<(i32, &Vec<(i32, i32)>)> =
        s.hennas_by_index.iter().map(|(i, v)| (*i, v)).collect();
    henna_idx.push((s.class_index, &s.hennas));
    for (class_index, hennas) in henna_idx {
        for (slot, symbol_id) in hennas {
            entity::character_hennas::Entity::insert(entity::character_hennas::ActiveModel {
                char_id: Set(char_id),
                symbol_id: Set(Some(*symbol_id)),
                slot: Set(*slot),
                class_index: Set(class_index),
            })
            .on_conflict(
                OnConflict::columns([
                    entity::character_hennas::Column::CharId,
                    entity::character_hennas::Column::Slot,
                    entity::character_hennas::Column::ClassIndex,
                ])
                .update_column(entity::character_hennas::Column::SymbolId)
                .to_owned(),
            )
            .exec(tx)
            .await?;
        }
    }
    let mut per_index: Vec<(i32, &Vec<(i32, i32, i32)>)> =
        s.skills_by_index.iter().map(|(i, v)| (*i, v)).collect();
    per_index.push((s.class_index, &s.skills));
    for (class_index, skills) in per_index {
        for (skill_id, level, sub_level) in skills {
            entity::character_skills::Entity::insert(entity::character_skills::ActiveModel {
                char_id: Set(char_id),
                skill_id: Set(*skill_id),
                skill_level: Set(*level),
                skill_sub_level: Set(*sub_level),
                class_index: Set(class_index),
            })
            .on_conflict(
                OnConflict::columns([
                    entity::character_skills::Column::CharId,
                    entity::character_skills::Column::SkillId,
                    entity::character_skills::Column::ClassIndex,
                ])
                .update_columns([
                    entity::character_skills::Column::SkillLevel,
                    entity::character_skills::Column::SkillSubLevel,
                ])
                .to_owned(),
            )
            .exec(tx)
            .await?;
        }
    }

    entity::character_recipebook::Entity::delete_many()
        .filter(entity::character_recipebook::Column::CharId.eq(char_id))
        .filter(entity::character_recipebook::Column::ClassIndex.eq(0))
        .exec(tx)
        .await?;
    for (list_id, is_dwarven) in &s.recipe_book {
        entity::character_recipebook::Entity::insert(entity::character_recipebook::ActiveModel {
            char_id: Set(char_id),
            id: Set((*list_id).into()),
            class_index: Set(0),
            r#type: Set(if *is_dwarven { 1 } else { 0 }),
        })
        .exec(tx)
        .await?;
    }

    entity::character_variables::Entity::delete_many()
        .filter(entity::character_variables::Column::CharId.eq(char_id))
        .exec(tx)
        .await?;
    for (var, val) in &s.variables {
        entity::character_variables::Entity::insert(entity::character_variables::ActiveModel {
            char_id: Set(char_id),
            var: Set(var.clone()),
            val: Set(val.clone()),
        })
        .exec(tx)
        .await?;
    }

    for pet in &s.pets {
        entity::pets::Entity::insert(entity::pets::ActiveModel {
            item_obj_id: Set(pet.collar_object_id),
            name: Set((!pet.name.is_empty()).then(|| pet.name.clone())),
            level: Set(pet.level),
            cur_hp: Set(Some(pet.cur_hp.into())),
            cur_mp: Set(Some(pet.cur_mp.into())),
            exp: Set(Some(pet.exp)),
            sp: Set(Some(pet.sp)),
            fed: Set(Some(pet.fed)),
            owner_id: Set(char_id),
            restore: Set(if pet.restore { "true" } else { "false" }.to_string()),
        })
        .on_conflict(
            OnConflict::column(entity::pets::Column::ItemObjId)
                .update_columns([
                    entity::pets::Column::Name,
                    entity::pets::Column::Level,
                    entity::pets::Column::CurHp,
                    entity::pets::Column::CurMp,
                    entity::pets::Column::Exp,
                    entity::pets::Column::Sp,
                    entity::pets::Column::Fed,
                    entity::pets::Column::OwnerId,
                    entity::pets::Column::Restore,
                ])
                .to_owned(),
        )
        .exec(tx)
        .await?;
    }

    // Summons are best-effort, as they were before: a servitor that fails to
    // persist costs a resummon, and must not roll back the character save.
    let _ = entity::character_summons::Entity::delete_many()
        .filter(entity::character_summons::Column::OwnerId.eq(char_id))
        .exec(tx)
        .await;
    for summon in &s.summons {
        let _ = entity::character_summons::Entity::insert(entity::character_summons::ActiveModel {
            owner_id: Set(char_id),
            summon_id: Set(0),
            summon_skill_id: Set(summon.summon_skill_id),
            cur_hp: Set(Some(summon.cur_hp)),
            cur_mp: Set(Some(summon.cur_mp)),
            time: Set(summon.remaining_secs),
        })
        .exec(tx)
        .await;
        let _ = entity::character_summon_skills_save::Entity::delete_many()
            .filter(entity::character_summon_skills_save::Column::OwnerId.eq(char_id))
            .filter(entity::character_summon_skills_save::Column::OwnerClassIndex.eq(0))
            .filter(
                entity::character_summon_skills_save::Column::SummonSkillId
                    .eq(summon.summon_skill_id),
            )
            .exec(tx)
            .await;
        for (i, buff) in summon.buffs.iter().enumerate() {
            let _ = entity::character_summon_skills_save::Entity::insert(
                entity::character_summon_skills_save::ActiveModel {
                    owner_id: Set(char_id),
                    owner_class_index: Set(0),
                    summon_skill_id: Set(summon.summon_skill_id),
                    skill_id: Set(buff.skill_id),
                    skill_level: Set(buff.skill_level),
                    skill_sub_level: Set(0),
                    remaining_time: Set(buff.remaining_time_secs),
                    buff_index: Set(i as i32),
                },
            )
            .exec(tx)
            .await;
        }
    }

    entity::character_shortcuts::Entity::delete_many()
        .filter(entity::character_shortcuts::Column::CharId.eq(char_id))
        .exec(tx)
        .await?;
    let mut sc_idx: Vec<(i32, &Vec<crate::model::shortcut::Shortcut>)> =
        s.shortcuts_by_index.iter().map(|(i, v)| (*i, v)).collect();
    sc_idx.push((s.class_index, &s.shortcuts));
    for (class_index, shortcuts) in sc_idx {
        for sc in shortcuts {
            shortcut_upsert(
                char_id,
                class_index,
                sc.slot,
                sc.page,
                sc.kind.ordinal(),
                sc.id,
                sc.level,
            )
            .exec(tx)
            .await?;
        }
    }

    entity::character_macroses::Entity::delete_many()
        .filter(entity::character_macroses::Column::CharId.eq(char_id))
        .exec(tx)
        .await?;
    for m in &s.macros {
        macro_upsert(char_id, m).exec(tx).await?;
    }

    entity::character_quests::Entity::delete_many()
        .filter(entity::character_quests::Column::CharId.eq(char_id))
        .exec(tx)
        .await?;
    for (name, qs) in &s.quests {
        use crate::model::quest::{STATE_VAR, state};
        if qs.state == state::CREATED && qs.vars.is_empty() {
            continue;
        }
        entity::character_quests::Entity::insert(entity::character_quests::ActiveModel {
            char_id: Set(char_id),
            name: Set(name.clone()),
            var: Set(STATE_VAR.to_string()),
            value: Set(Some(state::name(qs.state).to_string())),
        })
        .exec(tx)
        .await?;
        for (var, value) in &qs.vars {
            entity::character_quests::Entity::insert(entity::character_quests::ActiveModel {
                char_id: Set(char_id),
                name: Set(name.clone()),
                var: Set(var.clone()),
                value: Set(Some(value.clone())),
            })
            .exec(tx)
            .await?;
        }
    }

    entity::character_skills_save::Entity::delete_many()
        .filter(entity::character_skills_save::Column::CharId.eq(char_id))
        .filter(entity::character_skills_save::Column::ClassIndex.eq(s.class_index))
        .exec(tx)
        .await?;
    // A skill can have a running buff and a running cooldown at once. Both go into one row,
    // because the skill and its level are the key of the table.
    let mut cooldowns_without_buff: Vec<_> = s.skill_reuses.iter().collect();
    for (i, b) in s.skill_buffs.iter().enumerate() {
        let cooldown = cooldowns_without_buff
            .iter()
            .position(|r| (r.reuse_key, r.skill_level) == (b.skill_id, b.skill_level))
            .map(|found| cooldowns_without_buff.swap_remove(found));
        entity::character_skills_save::Entity::insert(entity::character_skills_save::ActiveModel {
            char_id: Set(char_id),
            skill_id: Set(b.skill_id),
            skill_level: Set(b.skill_level),
            skill_sub_level: Set(0),
            remaining_time: Set(b.remaining_time_secs),
            reuse_delay: Set(cooldown.map_or(0, |r| r.reuse_delay)),
            systime: Set(cooldown.map_or(0, |r| r.systime_ms)),
            restore_type: Set(0),
            class_index: Set(s.class_index),
            buff_index: Set(i as i32 + 1),
        })
        .exec(tx)
        .await?;
    }
    let buff_rows = s.skill_buffs.len() as i32;
    for (i, r) in cooldowns_without_buff.iter().enumerate() {
        entity::character_skills_save::Entity::insert(entity::character_skills_save::ActiveModel {
            char_id: Set(char_id),
            skill_id: Set(r.reuse_key),
            skill_level: Set(r.skill_level),
            skill_sub_level: Set(0),
            remaining_time: Set(-1),
            reuse_delay: Set(r.reuse_delay),
            systime: Set(r.systime_ms),
            restore_type: Set(1),
            class_index: Set(s.class_index),
            buff_index: Set(buff_rows + i as i32 + 1),
        })
        .exec(tx)
        .await?;
    }

    Ok(())
}
/// The number of characters and the times of the pending deletions, for the server list of
/// the login server. Characters whose deletion is due are deleted first, so the number
/// matches the character selection.
pub(crate) async fn count_characters(db: &DatabaseConnection, account: &str) -> (u8, Vec<i64>) {
    let rows = entity::characters::Entity::find()
        .filter(entity::characters::Column::AccountName.eq(account))
        .all(db)
        .await
        .unwrap_or_default();
    let now = now_millis();
    let mut count: u8 = 0;
    let mut del_times = Vec::new();
    for row in &rows {
        if row.deletetime > 0 && now > row.deletetime {
            delete_char(db, row.char_id).await; // restoreChar: purge expired
            continue;
        }
        count += 1;
        if row.deletetime != 0 {
            del_times.push(row.deletetime); // still counting down toward deletion
        }
    }
    (count, del_times)
}
/// Deletes a character and its rows in all other tables, including its pets and the
/// augmentations of its items.
pub(crate) async fn delete_char(db: &DatabaseConnection, char_id: i32) {
    use models::sea_orm::{ConnectionTrait, Statement};
    let id = char_id;
    let statements = [
        format!(r#"DELETE FROM character_friends WHERE "charId" = {id} OR "friendId" = {id}"#),
        format!(r#"DELETE FROM character_hennas WHERE "charId" = {id}"#),
        format!(r#"DELETE FROM character_macroses WHERE "charId" = {id}"#),
        format!(r#"DELETE FROM character_quests WHERE "charId" = {id}"#),
        format!(r#"DELETE FROM character_recipebook WHERE "charId" = {id}"#),
        format!(r#"DELETE FROM character_shortcuts WHERE "charId" = {id}"#),
        format!(r#"DELETE FROM character_skills WHERE "charId" = {id}"#),
        format!(r#"DELETE FROM character_skills_save WHERE "charId" = {id}"#),
        format!(r#"DELETE FROM character_subclasses WHERE "charId" = {id}"#),
        format!(r#"DELETE FROM character_summons WHERE "ownerId" = {id}"#),
        format!(r#"DELETE FROM heroes WHERE "charId" = {id}"#),
        format!(r#"DELETE FROM olympiad_nobles WHERE "charId" = {id}"#),
        format!(r#"DELETE FROM seven_signs WHERE "charId" = {id}"#),
        format!(
            "DELETE FROM pets WHERE item_obj_id IN (SELECT object_id FROM items WHERE owner_id = {id})"
        ),
        format!(
            r#"DELETE FROM item_augmentations WHERE "itemId" IN (SELECT object_id FROM items WHERE owner_id = {id})"#
        ),
        format!("DELETE FROM items WHERE owner_id = {id}"),
        format!(r#"DELETE FROM character_raid_points WHERE "charId" = {id}"#),
        format!(r#"DELETE FROM character_recommends WHERE "charId" = {id} OR target_id = {id}"#),
        format!(r#"DELETE FROM character_variables WHERE "charId" = {id}"#),
    ];
    let backend = db.get_database_backend();
    for sql in statements {
        if let Err(e) = db.execute_raw(Statement::from_string(backend, sql)).await {
            warn!("DB thread: delete_char({char_id}) failed: {e}");
        }
    }
    if let Err(e) = entity::characters::Entity::delete_by_id(char_id)
        .exec(db)
        .await
    {
        warn!("DB thread: delete_char failed: {e}");
    }
}
