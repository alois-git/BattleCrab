//! Loads characters: the list for the selection screen, and everything that belongs to one
//! character.

use super::super::CharData;
use super::super::DbEvent;
use super::super::EventTx;
use super::super::FriendInfo;
use super::super::ItemRow;
use super::super::PetRow;
use super::super::SkillBuffRow;
use super::super::SkillReuseRow;
use super::super::SummonRow;
use super::account::load_account_var;
use super::character_store::delete_char;
use commons::util::now_millis;
use models::entity;

use models::sea_orm::DatabaseConnection;
use models::sea_orm::{ColumnTrait, EntityTrait, QueryFilter, QueryOrder};
use tracing::warn;

pub(crate) async fn reload(
    db: &DatabaseConnection,
    event_tx: &EventTx,
    client_id: u32,
    account: String,
    send_list: bool,
) {
    let chars = load_characters(db, &account).await;
    let _ = event_tx.send(DbEvent::CharactersLoaded {
        client_id,
        account,
        chars,
        send_list,
    });
}
/// All character names with their ids. Mail needs them, because it can be sent to
/// characters who are offline.
pub(crate) async fn load_char_ids_by_name(db: &DatabaseConnection) -> Vec<(String, i32)> {
    entity::characters::Entity::find()
        .all(db)
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|row| (row.char_name.to_lowercase(), row.char_id))
        .collect()
}
async fn load_subclasses(db: &DatabaseConnection, char_id: i32) -> Vec<crate::model::SubClass> {
    entity::character_subclasses::Entity::find()
        .filter(entity::character_subclasses::Column::CharId.eq(char_id))
        .order_by_asc(entity::character_subclasses::Column::ClassIndex)
        .all(db)
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|row| crate::model::SubClass {
            class_id: row.class_id,
            class_index: row.class_index,
            level: row.level,
            exp: row.exp,
            sp: row.sp,
        })
        .collect()
}
/// `loadCharacterSelectInfo`: rows for an account, expired deletions purged.
async fn load_characters(db: &DatabaseConnection, account: &str) -> Vec<CharData> {
    let rows = match entity::characters::Entity::find()
        .filter(entity::characters::Column::AccountName.eq(account))
        .order_by_asc(entity::characters::Column::CreateDate)
        .all(db)
        .await
    {
        Ok(r) => r,
        Err(e) => {
            warn!("DB thread: load_characters failed: {e}");
            return Vec::new();
        }
    };

    // Prime points belong to the account, so all its characters share them.
    let prime_points = load_account_var(db, account, "PRIME_POINTS")
        .await
        .and_then(|v| v.parse::<i32>().ok())
        .unwrap_or(0);

    let now = now_millis();
    let mut out = Vec::new();
    for (slot, row) in rows.iter().enumerate() {
        let delete_time = row.deletetime;
        let object_id = row.char_id;
        if delete_time > 0 && now > delete_time {
            delete_char(db, object_id).await; // restoreChar: purge expired
            continue;
        }
        out.push(char_data_of(db, row, slot as i32, prime_points).await);
    }
    // Characters marked for deletion are listed last in the lobby; the stable
    // sort keeps createDate order within each group. Slots are the list
    // positions the client will send back, so renumber after sorting.
    out.sort_by_key(|c| c.delete_time > 0);
    for (slot, c) in out.iter_mut().enumerate() {
        c.char_slot = slot as i32;
    }
    out
}
/// Everything hanging off one `characters` row, as the `CharData` the lobby and
/// the offline-shop restore both consume. Split out of `load_characters` so a
/// single character can be loaded by id without going through an account.
async fn char_data_of(
    db: &DatabaseConnection,
    row: &entity::characters::Model,
    slot: i32,
    prime_points: i32,
) -> CharData {
    {
        let object_id = row.char_id;
        let delete_time = row.deletetime;
        let items = load_items(db, object_id).await;
        let skills_by_index = load_skills(db, object_id).await;
        let subclasses = load_subclasses(db, object_id).await;
        let class_id_now = row.classid.unwrap_or(0);
        // `characters.classid` holds the active class. The class index is the subclass slot
        // with that class, or 0 for the base class.
        let active_subclass = subclasses
            .iter()
            .find(|s| s.class_id == class_id_now)
            .copied();
        let active_index = active_subclass.map_or(0, |s| s.class_index);
        // The `characters` row holds the base class's progress.
        let (base_level, base_exp, base_sp) =
            (row.level.unwrap_or(0), row.exp.unwrap_or(0), row.sp);
        let (level, exp, sp) =
            active_subclass.map_or((base_level, base_exp, base_sp), |s| (s.level, s.exp, s.sp));
        let hennas_by_index = load_hennas(db, object_id).await;
        let recipe_book = load_recipe_book(db, object_id).await;
        let variables = load_variables(db, object_id).await;
        let pets = load_pets(db, object_id).await;
        let summons = load_summons(db, object_id).await;
        let shortcuts_by_index = load_shortcuts(db, object_id).await;
        let macros = load_macros(db, object_id).await;
        let friends = load_friends(db, object_id).await;
        let quests = load_quests(db, object_id).await;
        let skill_reuses = load_skill_reuses(db, object_id, active_index).await;
        let skill_buffs = load_skill_buffs(db, object_id, active_index).await;
        let recommended = load_recommended(db, object_id).await;
        CharData {
            object_id,
            name: row.char_name.clone(),
            account_name: row.account_name.clone().unwrap_or_default(),
            level,
            base_level,
            base_exp,
            base_sp,
            max_hp: row.max_hp.unwrap_or(0),
            cur_hp: row.cur_hp.map(f64::from).unwrap_or(0.0),
            max_mp: row.max_mp.unwrap_or(0),
            cur_mp: row.cur_mp.map(f64::from).unwrap_or(0.0),
            cur_cp: row.cur_cp.map(f64::from).unwrap_or(0.0),
            face: row.face.unwrap_or(0),
            hair_style: row.hair_style.unwrap_or(0),
            hair_color: row.hair_color.unwrap_or(0),
            sex: row.sex.unwrap_or(0),
            x: row.x.unwrap_or(0),
            y: row.y.unwrap_or(0),
            z: row.z.unwrap_or(0),
            exp,
            sp,
            karma: row.karma.unwrap_or(0),
            pk_kills: row.pkkills.unwrap_or(0),
            pvp_kills: row.pvpkills.unwrap_or(0),
            rec_have: row.rec_have,
            rec_left: row.rec_left,
            last_recom_date: row.last_recom_date,
            online_seconds: row.onlinetime.unwrap_or(0).into(),
            recommended,
            clan_id: row.clanid.unwrap_or(0),
            clan_privs: row.clan_privs.unwrap_or(0),
            clan_create_expiry_time: row.clan_create_expiry_time,
            clan_join_expiry_time: row.clan_join_expiry_time,
            create_date: row.create_date.clone(),
            power_grade: row.power_grade.unwrap_or(0),
            pledge_type: row.subpledge,
            lvl_joined_academy: row.lvl_joined_academy,
            apprentice: row.apprentice,
            sponsor: row.sponsor,
            race: row.race.unwrap_or(0),
            class_id: class_id_now,
            base_class_id: row.base_class,
            delete_time,
            last_access: row.last_access,
            pccafe_points: row.pccafe_points,
            newbie: row.newbie != 0,
            in_seven_signs_dungeon: row.isin7sdungeon != 0,
            // The column holds the total experience before the death. The player keeps only
            // the part that was lost.
            lost_exp_on_death: (row.exp_before_death.unwrap_or(0) - exp).max(0),
            prime_points,
            access_level: row.accesslevel.unwrap_or(0),
            noble: row.nobless == 1,
            subclasses,
            char_slot: slot,
            items,
            // The active class is the one in `characters.classid`. If no subclass has it,
            // it is the base class.
            skills: skills_by_index
                .get(&active_index)
                .cloned()
                .unwrap_or_default(),
            skills_by_index,
            hennas: hennas_by_index
                .get(&active_index)
                .cloned()
                .unwrap_or_default(),
            hennas_by_index,
            recipe_book,
            variables,
            pets,
            summons,
            shortcuts: shortcuts_by_index
                .get(&active_index)
                .cloned()
                .unwrap_or_default(),
            shortcuts_by_index,
            macros,
            friends,
            quests,
            skill_reuses,
            skill_buffs,
        }
    }
}
/// Loads one character completely by its id. Offline shops need this, because they are not
/// loaded through an account.
pub(super) async fn load_character(db: &DatabaseConnection, char_id: i32) -> Option<CharData> {
    let row = entity::characters::Entity::find_by_id(char_id)
        .one(db)
        .await
        .ok()??;
    let prime_points = match row.account_name.as_deref() {
        Some(account) => load_account_var(db, account, "PRIME_POINTS")
            .await
            .and_then(|v| v.parse::<i32>().ok())
            .unwrap_or(0),
        None => 0,
    };
    Some(char_data_of(db, &row, 0, prime_points).await)
}
async fn load_skills(
    db: &DatabaseConnection,
    owner_id: i32,
) -> std::collections::HashMap<i32, Vec<(i32, i32, i32)>> {
    let rows = entity::character_skills::Entity::find()
        .filter(entity::character_skills::Column::CharId.eq(owner_id))
        .all(db)
        .await
        .unwrap_or_default();
    let mut out: std::collections::HashMap<i32, Vec<(i32, i32, i32)>> =
        std::collections::HashMap::new();
    for row in rows {
        out.entry(row.class_index).or_default().push((
            row.skill_id,
            row.skill_level,
            row.skill_sub_level,
        ));
    }
    out
}
/// The dyes of a character as `(slot, symbol_id)`.
async fn load_hennas(
    db: &DatabaseConnection,
    owner_id: i32,
) -> std::collections::HashMap<i32, Vec<(i32, i32)>> {
    let rows = entity::character_hennas::Entity::find()
        .filter(entity::character_hennas::Column::CharId.eq(owner_id))
        .all(db)
        .await
        .unwrap_or_default();
    let mut out: std::collections::HashMap<i32, Vec<(i32, i32)>> = std::collections::HashMap::new();
    for row in rows {
        let (slot, sym) = (row.slot, row.symbol_id.unwrap_or(0));
        if (1..=3).contains(&slot) && sym != 0 {
            out.entry(row.class_index).or_default().push((slot, sym));
        }
    }
    out
}
/// The ids of the recipes a character knows. The game thread sorts them into dwarven and
/// common ones.
async fn load_recipe_book(db: &DatabaseConnection, owner_id: i32) -> Vec<i32> {
    entity::character_recipebook::Entity::find()
        .filter(entity::character_recipebook::Column::CharId.eq(owner_id))
        .filter(entity::character_recipebook::Column::ClassIndex.eq(0))
        .all(db)
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|row| row.id as i32)
        .collect()
}
/// The variables of a character as `(var, val)` pairs. The values stay text and are parsed
/// when they are read.
async fn load_variables(db: &DatabaseConnection, owner_id: i32) -> Vec<(String, String)> {
    entity::character_variables::Entity::find()
        .filter(entity::character_variables::Column::CharId.eq(owner_id))
        .all(db)
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|row| (row.var, row.val))
        .collect()
}
/// The servitor that was out when its owner logged off.
async fn load_summons(db: &DatabaseConnection, owner_id: i32) -> Vec<SummonRow> {
    let rows = entity::character_summons::Entity::find()
        .filter(entity::character_summons::Column::OwnerId.eq(owner_id))
        .all(db)
        .await
        .unwrap_or_default();
    let mut out = Vec::new();
    for row in rows {
        out.push(SummonRow {
            summon_skill_id: row.summon_skill_id,
            cur_hp: row.cur_hp.unwrap_or(0),
            cur_mp: row.cur_mp.unwrap_or(0),
            remaining_secs: row.time,
            buffs: load_summon_buffs(db, owner_id, row.summon_skill_id).await,
        });
    }
    out
}
/// The buffs of a saved servitor, in the order in which they were applied. The order
/// matters when the number of buffs is limited.
async fn load_summon_buffs(
    db: &DatabaseConnection,
    owner_id: i32,
    summon_skill_id: i32,
) -> Vec<SkillBuffRow> {
    entity::character_summon_skills_save::Entity::find()
        .filter(entity::character_summon_skills_save::Column::OwnerId.eq(owner_id))
        .filter(entity::character_summon_skills_save::Column::OwnerClassIndex.eq(0))
        .filter(entity::character_summon_skills_save::Column::SummonSkillId.eq(summon_skill_id))
        .order_by_asc(entity::character_summon_skills_save::Column::BuffIndex)
        .all(db)
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|row| SkillBuffRow {
            skill_id: row.skill_id,
            skill_level: row.skill_level,
            remaining_time_secs: row.remaining_time,
        })
        .collect()
}
async fn load_pets(db: &DatabaseConnection, owner_id: i32) -> Vec<PetRow> {
    entity::pets::Entity::find()
        .filter(entity::pets::Column::OwnerId.eq(owner_id))
        .all(db)
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|row| PetRow {
            collar_object_id: row.item_obj_id,
            name: row.name.unwrap_or_default(),
            level: row.level,
            cur_hp: row.cur_hp.map(f64::from).unwrap_or(0.0),
            cur_mp: row.cur_mp.map(f64::from).unwrap_or(0.0),
            exp: row.exp.unwrap_or(0),
            sp: row.sp.unwrap_or(0),
            fed: row.fed.unwrap_or(0),
            restore: row.restore == "true",
        })
        .collect()
}
/// The skills of the active class that are still on cooldown. The rows hold the time when
/// the cooldown ends, so it also runs while the character is offline.
async fn load_skill_reuses(
    db: &DatabaseConnection,
    owner_id: i32,
    class_index: i32,
) -> Vec<SkillReuseRow> {
    let now = now_millis();
    entity::character_skills_save::Entity::find()
        .filter(entity::character_skills_save::Column::CharId.eq(owner_id))
        .filter(entity::character_skills_save::Column::ClassIndex.eq(class_index))
        .filter(entity::character_skills_save::Column::RestoreType.eq(1))
        .all(db)
        .await
        .unwrap_or_default()
        .into_iter()
        .filter_map(|row| {
            (row.systime > now).then_some(SkillReuseRow {
                reuse_key: row.skill_id,
                skill_level: row.skill_level,
                reuse_delay: row.reuse_delay,
                systime_ms: row.systime,
            })
        })
        .collect()
}
/// The saved buffs of the active class, in the order of the buff bar. The rows hold the
/// remaining time, which does not run while the character is offline.
async fn load_skill_buffs(
    db: &DatabaseConnection,
    owner_id: i32,
    class_index: i32,
) -> Vec<SkillBuffRow> {
    entity::character_skills_save::Entity::find()
        .filter(entity::character_skills_save::Column::CharId.eq(owner_id))
        .filter(entity::character_skills_save::Column::ClassIndex.eq(class_index))
        .filter(entity::character_skills_save::Column::RestoreType.eq(0))
        .order_by_asc(entity::character_skills_save::Column::BuffIndex)
        .all(db)
        .await
        .unwrap_or_default()
        .into_iter()
        .filter_map(|row| {
            (row.remaining_time > 0).then_some(SkillBuffRow {
                skill_id: row.skill_id,
                skill_level: row.skill_level,
                remaining_time_secs: row.remaining_time,
            })
        })
        .collect()
}
/// The characters that this one recommended today.
async fn load_recommended(db: &DatabaseConnection, owner_id: i32) -> Vec<i32> {
    entity::character_recommends::Entity::find()
        .filter(entity::character_recommends::Column::CharId.eq(owner_id))
        .all(db)
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|row| row.target_id)
        .collect()
}
/// The shortcuts of a character. `Player::from_char` later drops shortcuts to items that
/// are gone and fills in `shared_reuse_group`.
async fn load_shortcuts(
    db: &DatabaseConnection,
    owner_id: i32,
) -> std::collections::HashMap<i32, Vec<crate::model::shortcut::Shortcut>> {
    let rows = entity::character_shortcuts::Entity::find()
        .filter(entity::character_shortcuts::Column::CharId.eq(owner_id))
        .all(db)
        .await
        .unwrap_or_default();
    let mut out: std::collections::HashMap<i32, Vec<crate::model::shortcut::Shortcut>> =
        std::collections::HashMap::new();
    for row in rows {
        out.entry(row.class_index)
            .or_default()
            .push(crate::model::shortcut::Shortcut {
                slot: row.slot,
                page: row.page,
                kind: crate::model::shortcut::ShortcutType::from_ordinal(row.r#type.unwrap_or(0)),
                id: row.shortcut_id.unwrap_or(0) as i32,
                level: row.level.unwrap_or(0),
                character_type: 1,
                shared_reuse_group: -1,
            });
    }
    out
}
/// `character_friends` holds two lists: friends have the relation 0, blocked characters
/// have 1.
pub(crate) const FRIEND_RELATION: i32 = 0;
/// The friends of a character with their name, level and class. Without the filter on
/// `relation`, blocked characters would show up as friends.
async fn load_friends(db: &DatabaseConnection, owner_id: i32) -> Vec<FriendInfo> {
    // Two queries, because the table has no foreign key that a join could use.
    let ids: Vec<i32> = entity::character_friends::Entity::find()
        .filter(entity::character_friends::Column::CharId.eq(owner_id))
        .filter(entity::character_friends::Column::Relation.eq(FRIEND_RELATION))
        .all(db)
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|row| row.friend_id)
        .collect();
    if ids.is_empty() {
        return Vec::new();
    }
    characters_by_id(db, ids)
        .await
        .into_iter()
        .map(|row| FriendInfo {
            char_id: row.char_id,
            name: row.char_name,
            level: row.level.unwrap_or(0),
            class_id: row.classid.unwrap_or(0),
        })
        .collect()
}
/// The quests of a character. A quest exists if it has a `<state>` row. The other rows are
/// its variables, and variables of a quest without a state are dropped.
async fn load_quests(
    db: &DatabaseConnection,
    owner_id: i32,
) -> std::collections::HashMap<String, crate::model::quest::QuestState> {
    use crate::model::quest::{QuestState, STATE_VAR, state};
    let rows = entity::character_quests::Entity::find()
        .filter(entity::character_quests::Column::CharId.eq(owner_id))
        .all(db)
        .await
        .unwrap_or_default();
    let mut out: std::collections::HashMap<String, QuestState> = std::collections::HashMap::new();
    for row in rows.iter().filter(|r| r.var == STATE_VAR) {
        out.insert(
            row.name.clone(),
            QuestState {
                state: state::from_name(row.value.as_deref().unwrap_or_default()),
                ..Default::default()
            },
        );
    }
    for row in rows.iter().filter(|r| r.var != STATE_VAR) {
        if let Some(qs) = out.get_mut(&row.name) {
            qs.vars
                .insert(row.var.clone(), row.value.clone().unwrap_or_default());
        }
    }
    out
}
/// The `characters` rows for a set of ids. A deleted character has no row, and the callers
/// then use empty values.
///
/// Do not call it with an empty set: the query would run for nothing.
pub(super) async fn characters_by_id(
    db: &DatabaseConnection,
    ids: impl IntoIterator<Item = i32>,
) -> Vec<entity::characters::Model> {
    entity::characters::Entity::find()
        .filter(entity::characters::Column::CharId.is_in(ids))
        .all(db)
        .await
        .unwrap_or_default()
}
/// The macros of a character. The commands are stored in one column as
/// `type,d1,d2[,cmd];…`.
async fn load_macros(db: &DatabaseConnection, owner_id: i32) -> Vec<crate::model::shortcut::Macro> {
    entity::character_macroses::Entity::find()
        .filter(entity::character_macroses::Column::CharId.eq(owner_id))
        .all(db)
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|r| crate::model::shortcut::Macro {
            id: r.id,
            icon: r.icon.unwrap_or(0),
            name: r.name.unwrap_or_default(),
            descr: r.descr.unwrap_or_default(),
            acronym: r.acronym.unwrap_or_default(),
            commands: crate::model::shortcut::decode_commands(
                r.commands.as_deref().unwrap_or_default(),
            ),
        })
        .collect()
}
pub(super) async fn load_items(db: &DatabaseConnection, owner_id: i32) -> Vec<ItemRow> {
    // The order of `loc_data` is the order in which the player arranged the inventory.
    let rows = entity::items::Entity::find()
        .filter(entity::items::Column::OwnerId.eq(owner_id))
        .order_by_asc(entity::items::Column::LocData)
        .all(db)
        .await
        .unwrap_or_default();
    // Object id to `augAttributes`. The value -1 means that the item has no augmentation.
    let augmentations: std::collections::HashMap<i32, i32> =
        entity::item_augmentations::Entity::find()
            .filter(
                entity::item_augmentations::Column::ItemId.is_in(rows.iter().map(|r| r.object_id)),
            )
            .all(db)
            .await
            .unwrap_or_default()
            .into_iter()
            .filter(|r| r.aug_attributes != -1)
            .map(|r| (r.item_id, r.aug_attributes))
            .collect();
    rows.into_iter()
        .map(|r| {
            let augmentation_id = augmentations.get(&r.object_id).copied().unwrap_or(0);
            ItemRow {
                object_id: r.object_id,
                item_id: r.item_id.unwrap_or(0),
                count: r.count,
                enchant_level: r.enchant_level.unwrap_or(0),
                loc: r.loc.unwrap_or_default(),
                loc_data: r.loc_data.unwrap_or(0),
                custom_type1: r.custom_type1.unwrap_or(0),
                custom_type2: r.custom_type2.unwrap_or(0),
                mana_left: r.mana_left,
                time: r.time as i32,
                augmentation_id,
            }
        })
        .collect()
}
