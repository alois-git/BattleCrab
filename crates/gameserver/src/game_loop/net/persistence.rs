//! Saving players: when they leave, regularly and at shutdown.

use crate::db;
use crate::game_loop::clans::clan_of_or_zero;
use crate::world::World;
use std::collections::HashMap;
use tracing::info;
/// Saves a player and removes the character from the world.
pub(crate) fn store_and_remove_player(world: &mut World, player_object_id: i32) {
    crate::game_loop::space::no_restart::remember_logout(world, player_object_id);
    // If `RestorePlayerInstance` is on, the player comes back into the same instance at the
    // next login. Otherwise the character is moved to the exit of the instance.
    crate::game_loop::space::instances::on_player_logout(world, player_object_id);
    // The player leaves the party, and open invitations end.
    crate::game_loop::party::on_player_leave_world(world, player_object_id);
    crate::game_loop::commerce::trade::cancel_open_trade(world, player_object_id);
    crate::game_loop::olympiad::remove_disconnected_competitor(world, player_object_id);
    crate::game_loop::party::rooms::on_player_leave_world(world, player_object_id);
    crate::game_loop::social::friends::on_leave_world(world, player_object_id);
    // The links to the player's items in the chat stop working.
    crate::game_loop::social::chat::on_player_leave_world(world, player_object_id);
    // The servitor leaves with its owner. Its state is saved first, and it comes back at
    // the next login if `RestoreServitorOnReconnect` is on.
    crate::game_loop::servitor::on_owner_leave_world(world, player_object_id);
    // Cubics do not outlive their owner; nothing persists them.
    crate::game_loop::skills::cubic::on_owner_leave_world(world, player_object_id);
    {
        let clan_id = clan_of_or_zero(world, player_object_id);
        crate::game_loop::clans::on_leave_world(world, player_object_id, clan_id);
    }
    crate::game_loop::space::visibility::on_leave_world(world, player_object_id);
    // Auto potions must be switched on again after a login.
    crate::game_loop::automation::potions::remove(world, player_object_id);
    crate::game_loop::automation::play::remove(world, player_object_id);
    // Otherwise the player could not open an ordinary store after the next login.
    crate::game_loop::commerce::sell_buffs::clear(world, player_object_id);
    // Stop tracking the player for the periodic autosave; the logout flush below
    // is the final save.
    world.player_autosave_due.remove(&player_object_id);
    // A teleport that is still running ends here.
    world.teleport_watchdog_due.remove(&player_object_id);
    // The object id of an item is the same after the next login. Without this the item
    // would never lose mana again. It needs the bag, so it must run before the character is
    // removed.
    crate::game_loop::items::item_mana::on_player_leave_world(world, player_object_id);
    // Collect everything to save before the character is removed.
    crate::game_loop::seven_signs::save_player(world, player_object_id);
    if let Some(save) = build_save_data(world, player_object_id) {
        // This must come right before the character is removed, because the region is read
        // from the character.
        world.unindex_player(player_object_id);
        world.objects.despawn(&player_object_id);
        let _ = world.db.send(db::DbCommand::StorePlayer {
            save: Box::new(save),
        });
        let _ = world.db.send(db::DbCommand::SetCharacterOnline {
            char_id: player_object_id,
            is_online: false,
        });
    }
}

/// Collects everything about a player that has to be saved. `None` if this is not a player
/// in the world. Changes during play only happen in memory, so one save covers everything
/// since the last one.
pub(crate) fn build_save_data(world: &World, object_id: i32) -> Option<db::PlayerSaveData> {
    use crate::model::components::player::{Macros, Shortcuts};
    use crate::model::components::skills::SkillBook;
    use crate::model::components::social::Quests;
    use crate::model::components::space::Position;
    use crate::model::components::stats::{PlayerVitals, Vitals};
    use crate::model::inventory::Inventory;

    let p = world
        .objects
        .get_component::<crate::model::Player>(&object_id)?;
    let pos = world.objects.get_component::<Position>(&object_id)?;
    let vitals = world.objects.get_component::<Vitals>(&object_id)?;
    let pvitals = world.objects.get_component::<PlayerVitals>(&object_id)?;
    let base = db::PlayerSnapshot::of(p, pos, vitals, pvitals);

    // The whole persisted item set = inventory + warehouse + freight (the save
    // deletes any `items` row not present, so every container must be included).
    let mut items = world
        .objects
        .get_component::<Inventory>(&object_id)
        .map(Inventory::to_rows)
        .unwrap_or_default();
    if let Some(wh) = world
        .objects
        .get_component::<crate::model::inventory::Warehouse>(&object_id)
    {
        items.extend(wh.to_rows());
    }
    if let Some(fr) = world
        .objects
        .get_component::<crate::model::inventory::Freight>(&object_id)
    {
        items.extend(fr.to_rows());
    }
    // The items of a pet are stored as items of the player.
    if let Some(pi) = world
        .objects
        .get_component::<crate::model::inventory::PetInventory>(&object_id)
    {
        items.extend(pi.to_rows());
    }
    let skill_enchants = world
        .objects
        .get_component::<crate::model::components::skills::SkillEnchants>(&object_id)
        .map(|e| e.0.clone())
        .unwrap_or_default();
    let skills = world
        .objects
        .get_component::<SkillBook>(&object_id)
        .map(|s| {
            s.0.iter()
                // Skills from worn gear are given again at login.
                .filter(|(id, _)| !world.data.is_skill_from_gear(**id))
                // The skills that game masters get from a setting must not be saved.
                // Otherwise they would keep them after the setting is switched off.
                .filter(|(id, _)| !world.data.skill_trees.is_gm_skill(**id))
                // The same goes for hero and noble skills. They are given again at each
                // login.
                .filter(|(id, _)| !world.data.skill_trees.is_hero_or_noble_skill(**id))
                .map(|(id, lvl)| (*id, *lvl, skill_enchants.get(id).copied().unwrap_or(0)))
                .collect()
        })
        .unwrap_or_default();
    let shortcuts = world
        .objects
        .get_component::<Shortcuts>(&object_id)
        .map(|s| s.0.values().cloned().collect())
        .unwrap_or_default();
    let macros = world
        .objects
        .get_component::<Macros>(&object_id)
        .map(|m| m.entries.clone())
        .unwrap_or_default();
    let quests = world
        .objects
        .get_component::<Quests>(&object_id)
        .map(|q| q.0.clone())
        .unwrap_or_default();

    let skill_reuses = reuses_to_save(
        world,
        world
            .objects
            .get_component::<crate::model::components::skills::Reuses>(&object_id),
    );
    let skill_buffs = buffs_to_save(
        world,
        world
            .objects
            .get_component::<crate::model::components::skills::Buffs>(&object_id),
        world
            .objects
            .get_component::<crate::model::components::skills::HiddenBuffs>(&object_id),
    );

    let hennas = world
        .objects
        .get_component::<crate::model::components::skills::HennaSlots>(&object_id)
        .map(henna_rows)
        .unwrap_or_default();

    // The recipes as `(list_id, is_dwarven)`.
    let recipe_book = world
        .objects
        .get_component::<crate::model::components::commerce::RecipeBook>(&object_id)
        .map(|rb| {
            rb.dwarven
                .iter()
                .map(|&id| (id, true))
                .chain(rb.common.iter().map(|&id| (id, false)))
                .collect()
        })
        .unwrap_or_default();

    // A live servitor's row is captured the same way the pet's is: by the
    // caller, before the summon leaves the world.
    let summons = world
        .objects
        .get_component::<crate::model::components::summons::PlayerSummons>(&object_id)
        .map(|s| s.0.clone())
        .unwrap_or_default();

    // `PlayerPets` is expected to already carry the live pet's state: callers
    // run `servitor::sync_pet_row` first (it needs `&mut World` for the store
    // sweep, which this read-only builder does not have).
    let pets = world
        .objects
        .get_component::<crate::model::components::summons::PlayerPets>(&object_id)
        .map(|p| p.0.values().cloned().collect())
        .unwrap_or_default();

    let variables = world
        .objects
        .get_component::<crate::model::components::player::PlayerVariables>(&object_id)
        .map(|v| {
            v.0.iter()
                .map(|(k, val)| (k.clone(), val.clone()))
                .collect()
        })
        .unwrap_or_default();

    let banked = world
        .objects
        .get_component::<crate::model::Player>(&object_id)
        .map(|p| {
            banked_class_rows(
                world,
                p,
                LiveClassRows {
                    skills: world.objects.has_component::<SkillBook>(&object_id),
                    hennas: world
                        .objects
                        .has_component::<crate::model::components::skills::HennaSlots>(&object_id),
                    shortcuts: world.objects.has_component::<Shortcuts>(&object_id),
                },
            )
        })
        .unwrap_or_default();

    Some(db::PlayerSaveData {
        // `UpdateItemsOnCharStore` decides whether the regular save includes the items.
        store_items: world.cfg.general.update_items_on_char_store,
        base,
        pets,
        summons,
        items,
        skills,
        skills_by_index: banked.skills_by_index,
        hennas_by_index: banked.hennas_by_index,
        shortcuts_by_index: banked.shortcuts_by_index,
        class_index: banked.class_index,
        hennas,
        recipe_book,
        variables,
        shortcuts,
        macros,
        quests,
        skill_reuses,
        skill_buffs,
    })
}

/// Which of the active class's skills, hennas and shortcuts the save carries
/// from a live component (and so must not also come from the banked copy).
pub(super) struct LiveClassRows {
    pub(super) skills: bool,
    pub(super) hennas: bool,
    pub(super) shortcuts: bool,
}

/// The per-class-index rows of a save: every subclass book banked on the
/// [`Player`](crate::model::Player), and the index being played.
#[derive(Default)]
pub(super) struct BankedClassRows {
    pub(super) skills_by_index: HashMap<i32, Vec<(i32, i32, i32)>>,
    pub(super) hennas_by_index: HashMap<i32, Vec<(i32, i32)>>,
    pub(super) shortcuts_by_index: HashMap<i32, Vec<crate::model::shortcut::Shortcut>>,
    pub(super) class_index: i32,
}

/// The skills, dyes and shortcuts of the subclasses. Saving a character deletes all these
/// rows and writes them anew, so anything missing here is lost.
///
/// The stored copy of the active class is as old as the last change of class or login. If
/// the save has the current values of that class, the old copy must be left out. Otherwise
/// things that the player lost would come back.
pub(super) fn banked_class_rows(
    world: &World,
    player: &crate::model::Player,
    live: LiveClassRows,
) -> BankedClassRows {
    let class_index = player.class_index;
    let mut skills_by_index = player.skills_by_index.clone();
    let mut hennas_by_index = player.hennas_by_index.clone();
    let mut shortcuts_by_index = player.shortcuts_by_index.clone();
    // Skills from worn gear are left out, as in the active book.
    for book in skills_by_index.values_mut() {
        book.retain(|&(id, _, _)| !world.data.is_skill_from_gear(id));
    }
    if live.skills {
        skills_by_index.remove(&class_index);
    }
    if live.hennas {
        hennas_by_index.remove(&class_index);
    }
    if live.shortcuts {
        shortcuts_by_index.remove(&class_index);
    }
    BankedClassRows {
        skills_by_index,
        hennas_by_index,
        shortcuts_by_index,
        class_index,
    }
}

/// The dyes as `(slot, dye id)`, with slots from 1 to 3.
pub(super) fn henna_rows(henna: &crate::model::components::skills::HennaSlots) -> Vec<(i32, i32)> {
    henna
        .0
        .iter()
        .enumerate()
        .filter_map(|(i, dye)| dye.map(|id| (i as i32 + 1, id)))
        .collect()
}

/// The cooldowns to save, if `StoreSkillCooltime` is on. Ticks start again at every boot,
/// so the end is saved as a real time. Cooldowns that are over are left out.
pub(super) fn reuses_to_save(
    world: &World,
    reuses: Option<&crate::model::components::skills::Reuses>,
) -> Vec<db::SkillReuseRow> {
    let Some(reuses) = reuses.filter(|_| world.cfg.character.store_skill_cooltime) else {
        return Vec::new();
    };
    let now_tick = world.tick;
    let now_ms = commons::util::now_millis();
    reuses
        .0
        .iter()
        .filter_map(|(&reuse_key, sr)| {
            let remaining_ticks = sr.until_tick.saturating_sub(now_tick);
            (remaining_ticks > 0).then_some(db::SkillReuseRow {
                reuse_key,
                skill_level: sr.skill_level,
                reuse_delay: sr.total_ms,
                systime_ms: now_ms + remaining_ticks as i64 * 100,
            })
        })
        .collect()
}

/// The buffs to save, if `StoreSkillCooltime` is on. A buff does not run while the player
/// is offline, so the remaining seconds are saved. A cooldown does run.
///
/// These are not saved:
///
/// - dances and songs, unless `AltStoreDances` is on
/// - toggles and everything else without an end
/// - healing over time from herbs
/// - the penalty for items above the character's grade, which is computed again at login
fn buffs_to_save(
    world: &World,
    buffs: Option<&crate::model::components::skills::Buffs>,
    hidden_buffs: Option<&crate::model::components::skills::HiddenBuffs>,
) -> Vec<db::SkillBuffRow> {
    use crate::model::skill::BuffSlot;
    let Some(buffs) = buffs.filter(|_| world.cfg.character.store_skill_cooltime) else {
        return Vec::new();
    };
    let now_tick = world.tick;
    let mut seen = std::collections::HashSet::new();
    // Hidden buffs come first. At login the herb is applied after them and hides them
    // again.
    let hidden_rows = hidden_buffs
        .into_iter()
        .flat_map(|hidden| &hidden.0)
        .filter(|buff| buff.expires_at_tick >= now_tick + 10)
        .map(|buff| db::SkillBuffRow {
            skill_id: buff.skill_id,
            skill_level: buff.skill_level,
            remaining_time_secs: ((buff.expires_at_tick - now_tick) / 10) as i32,
        });
    let rows = buffs
        .0
        .iter()
        .filter(|b| !b.passive)
        .filter(|b| b.slot != BuffSlot::Dance || world.cfg.character.alt_store_dances)
        .filter(|b| b.abnormal_type != "LIFE_FORCE_OTHERS")
        .filter_map(|b| {
            // `u64::MAX` is the no-expiry sentinel (toggle / 0-`abnormalTime`);
            // `saturating_sub` keeps it enormous, and the `> 0` seconds check
            // below can't reject it, so screen it out explicitly.
            if b.expires_at_tick == u64::MAX {
                return None;
            }
            let remaining_time_secs = (b.expires_at_tick.saturating_sub(now_tick) / 10) as i32;
            if remaining_time_secs <= 0 || !seen.insert(b.skill_id) {
                return None;
            }
            Some(db::SkillBuffRow {
                skill_id: b.skill_id,
                skill_level: b.skill_level,
                remaining_time_secs,
            })
        });
    // The same skill and level can be hidden and active. It is the key of the table, so it is
    // saved once.
    let mut saved = std::collections::HashSet::new();
    hidden_rows
        .chain(rows)
        .filter(|row| saved.insert((row.skill_id, row.skill_level)))
        .collect()
}

/// Saves a player who stays in the world.
pub(crate) fn store_player_now(world: &mut World, player_object_id: i32) {
    // Fold the live pet's state into `PlayerPets` before the snapshot, or the
    // autosave persists the row as it was at summon time and discards
    // everything the pet did this session.
    crate::game_loop::servitor::sync_pet_row(world, player_object_id);
    crate::game_loop::seven_signs::save_player(world, player_object_id);
    if let Some(save) = build_save_data(world, player_object_id) {
        let _ = world.db.send(db::DbCommand::StorePlayer {
            save: Box::new(save),
        });
    }
}

/// The full save of a player, items included whatever the autosave settings
/// say. For changes that must reach the database together with something else.
pub(crate) fn player_save_with_items(
    world: &mut World,
    player_object_id: i32,
) -> Option<db::PlayerSaveData> {
    crate::game_loop::servitor::sync_pet_row(world, player_object_id);
    let save = build_save_data(world, player_object_id)?;
    Some(db::PlayerSaveData {
        store_items: true,
        ..save
    })
}

/// Saves every player online when the server stops. Until then the changes since the last
/// regular save are only in memory. The database thread ends after this one, so it still
/// writes everything.
pub(crate) fn save_all_players(world: &mut World) {
    let mut ids = Vec::new();
    world
        .objects
        .for_each_mut::<&crate::model::Player>(|p| ids.push(p.object_id));
    let count = ids.len();
    for oid in ids {
        store_player_now(world, oid);
    }
    if count > 0 {
        info!("GameLoop: saved {count} online player(s) on shutdown.");
    }
}

/// Saves at most one player whose time has come, so that the database never gets too much
/// work at once. Each player's next save is one `CharacterDataStoreInterval` later.
pub(crate) fn autosave_tick(world: &mut World) {
    let interval = world.cfg.character.character_data_store_interval_ticks;
    // The single due player this sweep (lowest object id = deterministic).
    let due = world
        .player_autosave_due
        .iter()
        .filter(|&(_, &due)| world.tick >= due)
        .map(|(&oid, _)| oid)
        .min();
    if let Some(oid) = due {
        world.player_autosave_due.insert(oid, world.tick + interval);
        store_player_now(world, oid);
    }
}
