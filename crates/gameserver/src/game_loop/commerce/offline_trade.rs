//! Offline shops: a character whose player has left stays in the world with an open private
//! store and keeps trading.
//!
//! Such a character has no session, so packets to it go nowhere. Because players are
//! usually found through their sessions, these characters are listed in
//! `World::offline_traders`.
//!
//! The shops are stored in the database, after every sale if `StoreOfflineTradeInRealtime`
//! is on, and [`restore_offline_traders`] opens them again at boot.

use crate::game_loop::helpers::player_name_or_empty;
use tracing::info;

use crate::db;
use crate::model::Player;
use crate::model::components::commerce::{ManufactureStore, PrivateBuyStore, PrivateStore};
use crate::network::server_packets as sp;
use crate::session::ClientSession;
use crate::world::World;

/// The type of a private store, as the packets about a player send it.
pub(crate) const STORE_NONE: u8 = 0;
pub(crate) const STORE_SELL: u8 = 1;
pub(crate) const STORE_BUY: u8 = 3;
pub(crate) const STORE_MANUFACTURE: u8 = 5;
pub(crate) const STORE_PACKAGE_SELL: u8 = 8;

/// A character with a shop but without a player.
#[derive(Debug, Clone, Copy)]
pub struct OfflineTrader {
    /// When the player left. A restart keeps it, because `OfflineMaxDays` counts from then.
    pub start_time_millis: i64,
}

pub(crate) fn now_millis() -> i64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

pub(crate) fn is_offline_trader(world: &World, object_id: i32) -> bool {
    world.offline_traders.contains_key(&object_id)
}

/// The player's store type byte, or `STORE_NONE`.
fn store_type(world: &World, object_id: i32) -> u8 {
    world
        .objects
        .get_component::<Player>(&object_id)
        .map(|p| p.store_type)
        .unwrap_or(STORE_NONE)
}

/// Whether the player may leave the shop open and go offline.
///
/// `OfflineCraftEnable` decides for workshops, and `OfflineTradeEnable` for all other shops.
pub(crate) fn can_enter_offline_mode(world: &World, object_id: i32) -> bool {
    let cfg = &world.cfg.offline_trade;
    let in_olympiad = world.olympiad.is_registered(object_id)
        || world
            .olympiad
            .matches
            .iter()
            .any(|m| m.player_a == object_id || m.player_b == object_id)
        || crate::game_loop::olympiad::is_observing(world, object_id);
    let on_event = crate::game_loop::events::is_on_event(world, object_id);
    let jailed = world
        .objects
        .get_component::<Player>(&object_id)
        .is_some_and(|p| p.jailed);
    if in_olympiad || on_event || jailed {
        return false;
    }
    let mut can_set_shop = match store_type(world, object_id) {
        STORE_SELL | STORE_PACKAGE_SELL | STORE_BUY => cfg.trade_enable,
        STORE_MANUFACTURE => cfg.craft_enable,
        // Without a store, a player who is in the middle of a craft may stay.
        _ => super::crafting::is_crafting(world, object_id),
    };
    if cfg.mode_in_peace_zone
        && !crate::game_loop::space::zones::has_zone_flag(
            world,
            object_id,
            crate::data::zone_data::ZoneKind::Peace,
        )
    {
        can_set_shop = false;
    }
    can_set_shop
}

/// Closes the session but leaves the character and its shop in the world. Returns false if
/// that is not allowed, and then the caller logs the player out.
pub(crate) fn enter_offline_mode(world: &mut World, client_id: u32) -> bool {
    let Some(ClientSession::InGame(s)) = world.clients.get(&client_id) else {
        return false;
    };
    let object_id = s.player_object_id();
    if !can_enter_offline_mode(world, object_id) {
        return false;
    }

    // Dropping the session sends what is still queued and closes the connection.
    if let Some(ClientSession::InGame(s)) = world.clients.remove(&client_id) {
        s.send(sp::leave_world());
    }
    // The login server must know that the account is free again.
    release_account(world, client_id);

    // The character leaves its party and the Olympiad list.
    crate::game_loop::party::on_player_leave_world(world, object_id);
    crate::game_loop::olympiad::unregister(world, object_id);
    // Pets and servitors do not wait. They come back when the owner logs in.
    crate::game_loop::servitor::on_owner_leave_world(world, object_id);
    crate::game_loop::skills::cubic::on_owner_leave_world(world, object_id);
    // Friends and clan are not told, because the character still counts as online.

    if world.cfg.offline_trade.set_name_color
        && let Some(p) = world.objects.get_component_mut::<Player>(&object_id)
    {
        p.name_color = world.cfg.offline_trade.name_color;
    }
    // The character shows one of the configured effects, chosen at random. It has no buff
    // behind it.
    if !world.cfg.offline_trade.abnormal_effects.is_empty() {
        let n = world.cfg.offline_trade.abnormal_effects.len();
        let idx = world.roll(n as i32) as usize;
        let pick = world.cfg.offline_trade.abnormal_effects[idx];
        let mut visuals = world
            .objects
            .get_component::<crate::model::components::player::AdminVisuals>(&object_id)
            .cloned()
            .unwrap_or_default();
        visuals.0.push(pick);
        world.objects.add_components(&object_id, visuals);
    }
    // Everyone nearby re-renders the shop with its new name colour.
    crate::game_loop::space::visibility::refresh_char_info(world, object_id);

    crate::game_loop::character::sit_stand::sit_down(world, object_id);

    let start_time_millis = now_millis();
    world
        .offline_traders
        .insert(object_id, OfflineTrader { start_time_millis });

    // Without this setting the shop is only saved at shutdown.
    if world.cfg.offline_trade.store_in_realtime {
        store_trader(world, object_id);
    }
    crate::game_loop::net::store_player_now(world, object_id); // `player.storeMe()`

    let name = player_name_or_empty(world, object_id);
    info!("GameLoop: '{name}' entered offline shop mode.");
    true
}

/// Tells the login server that the account has left, and forgets the client.
fn release_account(world: &mut World, client_id: u32) {
    world.hwids.remove(&client_id);
    let account = world
        .login
        .accounts_in_gameserver
        .iter()
        .find(|(_, id)| **id == client_id)
        .map(|(a, _)| a.clone());
    if let Some(account) = account {
        world.login.accounts_in_gameserver.remove(&account);
        world.login.waiting.remove(&account);
        let _ = world
            .login
            .link
            .send(crate::loginlink::LoginLinkCommand::PlayerLogout { account });
    }
}

/// Removes an offline shop for good: it sold everything, or its owner came back. If the
/// character is not an offline shop, only old rows are deleted.
pub(crate) fn remove_trader(world: &mut World, object_id: i32) {
    let was_offline = world.offline_traders.remove(&object_id).is_some();
    let _ = world
        .db
        .send(db::DbCommand::ClearOfflineTrader { char_id: object_id });
    if was_offline {
        crate::game_loop::net::store_and_remove_player(world, object_id);
    }
}

/// An offline shop that has just closed, for example because everything was sold, leaves
/// the world. Must be called wherever a store closes.
pub(crate) fn on_store_type_cleared(world: &mut World, object_id: i32) {
    if !is_offline_trader(world, object_id) {
        return;
    }
    if world.cfg.offline_trade.disconnect_finished {
        remove_trader(world, object_id);
    } else if world.cfg.offline_trade.store_in_realtime {
        // The character has no store any more, so its rows are deleted.
        let _ = world
            .db
            .send(db::DbCommand::ClearOfflineTrader { char_id: object_id });
    }
}

/// Saves an offline shop as it is now.
pub(crate) fn store_trader(world: &World, object_id: i32) {
    let Some(&OfflineTrader { start_time_millis }) = world.offline_traders.get(&object_id) else {
        return;
    };
    let store_type = store_type(world, object_id);
    let (title, items) = match store_type {
        STORE_SELL | STORE_PACKAGE_SELL => {
            let Some(store) = world.objects.get_component::<PrivateStore>(&object_id) else {
                return;
            };
            (
                store.title.clone(),
                // For a sell store the row has the object id, because one certain item is
                // for sale.
                store
                    .items
                    .iter()
                    .map(|i| (i.object_id, i.count, i.price))
                    .collect(),
            )
        }
        STORE_BUY => {
            let Some(store) = world.objects.get_component::<PrivateBuyStore>(&object_id) else {
                return;
            };
            (
                store.title.clone(),
                // For a buy store the row has the item id, because there is no item yet. It
                // has no enchantment, so enchanted items are not wanted after a restart.
                store
                    .items
                    .iter()
                    .filter(|i| i.enchant == 0)
                    .map(|i| (i.item_id, i.count, i.price))
                    .collect(),
            )
        }
        STORE_MANUFACTURE => {
            let Some(store) = world.objects.get_component::<ManufactureStore>(&object_id) else {
                return;
            };
            (
                store.title.clone(),
                // For a workshop the row has the recipe id and the price. The count is
                // always 0.
                store
                    .items
                    .iter()
                    .map(|&(recipe_id, cost)| (recipe_id, 0, cost))
                    .collect(),
            )
        }
        _ => return,
    };
    let _ = world.db.send(db::DbCommand::StoreOfflineTrader {
        char_id: object_id,
        time: start_time_millis,
        store_type: store_type as i32,
        title,
        items,
    });
}

/// Saves an offline shop after a sale, or deletes its rows if it is empty. Does nothing if
/// the owner is online.
pub(crate) fn on_transaction(world: &mut World, object_id: i32) {
    if !is_offline_trader(world, object_id) || !world.cfg.offline_trade.store_in_realtime {
        return;
    }
    if store_type(world, object_id) == STORE_NONE {
        // The store closed itself; `on_store_type_cleared` already ran.
        return;
    }
    store_trader(world, object_id);
}

/// A character who logs in has no offline shop any more, so its rows are deleted.
pub(crate) fn on_enter_world(world: &mut World, object_id: i32) {
    if !world.cfg.offline_trade.any_enabled() {
        return;
    }
    let _ = world
        .db
        .send(db::DbCommand::ClearOfflineTrader { char_id: object_id });
}

/// If `OfflineDisconnectSameAccount` is on, opening the character list closes the offline
/// shops of the account.
pub(crate) fn on_character_list(world: &mut World, char_ids: &[i32]) {
    if !world.cfg.offline_trade.disconnect_same_account {
        return;
    }
    for &char_id in char_ids {
        if is_offline_trader(world, char_id) {
            remove_trader(world, char_id);
        }
    }
}

/// Saves all offline shops at shutdown. Not needed if they are saved after every sale.
pub(crate) fn store_offliners(world: &World) {
    let cfg = &world.cfg.offline_trade;
    if !cfg.any_enabled() || !cfg.restore_offliners || cfg.store_in_realtime {
        return;
    }
    let ids: Vec<i32> = world.offline_traders.keys().copied().collect();
    for id in &ids {
        store_trader(world, *id);
    }
    if !ids.is_empty() {
        info!("GameLoop: stored {} offline shop(s).", ids.len());
    }
}

/// `.offline`: asks the player for confirmation. The answer arrives in
/// [`handle_exit_game_answer`].
pub(crate) fn handle_voiced_offline(world: &mut World, client_id: u32) {
    let cfg = &world.cfg.offline_trade;
    if !cfg.enable_offline_command || !cfg.any_enabled() {
        return;
    }
    let Some(ClientSession::InGame(s)) = world.clients.get(&client_id) else {
        return;
    };
    let object_id = s.player_object_id();
    if store_type(world, object_id) == STORE_NONE {
        s.send(sp::system_message_with(
            sp::sm_ids::PRIVATE_STORE_ALREADY_CLOSED,
            &[],
        ));
        s.send(sp::action_failed());
        return;
    }
    if crate::game_loop::helpers::instance_of(world, object_id) != 0
        || crate::game_loop::space::boats::is_in_boat(world, object_id)
        || crate::game_loop::combat::has_attack_stance(world, object_id)
    {
        s.send(sp::action_failed());
        return;
    }
    s.send(sp::confirm_dlg(
        sp::sm_ids::DO_YOU_WISH_TO_EXIT_THE_GAME as i32,
    ));
}

/// The answer to `.offline`. On "yes" everything is checked again, and a player who may no
/// longer leave a shop is logged out instead. Returns true if the answer belonged to this
/// question.
pub(crate) fn handle_exit_game_answer(world: &mut World, client_id: u32, yes: bool) -> bool {
    let cfg = &world.cfg.offline_trade;
    if !cfg.enable_offline_command || !cfg.any_enabled() {
        return false;
    }
    if !yes {
        return true;
    }
    let Some(ClientSession::InGame(s)) = world.clients.get(&client_id) else {
        return true;
    };
    let object_id = s.player_object_id();
    if store_type(world, object_id) == STORE_NONE {
        s.send(sp::system_message_with(
            sp::sm_ids::PRIVATE_STORE_ALREADY_CLOSED,
            &[],
        ));
        return true;
    }
    if crate::game_loop::helpers::instance_of(world, object_id) != 0
        || crate::game_loop::space::boats::is_in_boat(world, object_id)
        || crate::game_loop::combat::has_attack_stance(world, object_id)
    {
        return true;
    }
    crate::game_loop::olympiad::unregister(world, object_id);
    if !enter_offline_mode(world, client_id) {
        crate::game_loop::net::handle_logout(world, client_id);
    }
    true
}

/// Opens all stored shops again after a restart. If the feature is switched off, their rows
/// are deleted.
pub(crate) fn restore_offline_traders(world: &mut World, traders: Vec<db::OfflineTraderRow>) {
    let cfg = world.cfg.offline_trade.clone();
    if !cfg.any_enabled() || !cfg.restore_offliners {
        return;
    }
    let now = now_millis();
    let mut restored = 0usize;
    for row in traders {
        // A shop older than `OfflineMaxDays` does not come back. 0 means no limit.
        if cfg.max_days > 0 && row.time + (cfg.max_days as i64) * 86_400_000 <= now {
            let _ = world.db.send(db::DbCommand::ClearOfflineTrader {
                char_id: row.char.object_id,
            });
            continue;
        }
        let store_type = row.store_type as u8;
        if store_type == STORE_NONE {
            continue;
        }
        if restore_one(world, row, store_type) {
            restored += 1;
        }
    }
    if restored > 0 {
        info!("GameLoop: restored {restored} offline shop(s).");
    }
}

/// Brings one shop back. Returns false if the character cannot be loaded.
fn restore_one(world: &mut World, row: db::OfflineTraderRow, store_type: u8) -> bool {
    use crate::game_loop::skills::expertise;
    use crate::model::components::commerce::StoreItem;
    use crate::model::inventory::Inventory;

    let object_id = row.char.object_id;
    if world.objects.get_component::<Player>(&object_id).is_some() {
        return false; // already in the world (shouldn't happen at boot)
    }

    // Load the character as at a login.
    let mut bundle = Player::from_char(&world.data, &row.char);
    bundle.restore_reuses(&row.char, world.tick, now_millis());
    bundle.restore_buffs(&row.char);
    bundle.player.store_type = store_type;
    bundle.player.sitting = true;
    if world.cfg.offline_trade.set_name_color {
        bundle.player.name_color = world.cfg.offline_trade.name_color;
    }
    let pending_buffs = std::mem::take(&mut bundle.pending_buffs);
    let saved_points = bundle.saved_points;
    bundle.spawn_into(world);

    // As when a player enters the world, but without anything that needs a client. The
    // stats must be computed here too.
    expertise::refresh_expertise_penalty(world, object_id);
    crate::game_loop::stats::weight::refresh_weight_penalty(world, object_id);
    crate::game_loop::combat::death::death_penalty::restore(world, object_id);
    crate::game_loop::stats::passive_skills::refresh_conditioned_passives(world, object_id);
    crate::game_loop::skills::effects::restore_persisted_buffs(world, object_id, &pending_buffs);
    crate::game_loop::skills::effects::restore_saved_points(world, object_id, saved_points);
    crate::game_loop::space::zones::revalidate_zone(world, object_id, true);

    // Re-open the store from the stored lines.
    match store_type {
        STORE_SELL | STORE_PACKAGE_SELL => {
            // The item must still be in the seller's bag.
            let items: Vec<StoreItem> = row
                .items
                .iter()
                .filter_map(|&(object_id_of_line, count, price)| {
                    let inv = world.objects.get_component::<Inventory>(&object_id)?;
                    let it = inv.by_object_id(object_id_of_line)?;
                    Some(StoreItem {
                        object_id: it.object_id,
                        item_id: it.item_id,
                        count: count.min(it.count),
                        price,
                        enchant: it.enchant_level,
                    })
                })
                .collect();
            world.objects.add_components(
                &object_id,
                PrivateStore {
                    items,
                    title: row.title,
                    packaged: store_type == STORE_PACKAGE_SELL,
                },
            );
        }
        STORE_BUY => {
            let items = row
                .items
                .iter()
                .map(
                    |&(item_id, count, price)| crate::model::components::commerce::WantedItem {
                        item_id,
                        enchant: 0,
                        count,
                        price,
                    },
                )
                .collect();
            world.objects.add_components(
                &object_id,
                PrivateBuyStore {
                    items,
                    title: row.title,
                },
            );
        }
        STORE_MANUFACTURE => {
            let items = row
                .items
                .iter()
                .map(|&(recipe_id, _, cost)| (recipe_id, cost))
                .collect();
            world.objects.add_components(
                &object_id,
                ManufactureStore {
                    items,
                    title: row.title,
                    ..Default::default()
                },
            );
        }
        _ => return false,
    }

    world.offline_traders.insert(
        object_id,
        OfflineTrader {
            start_time_millis: row.time,
        },
    );
    // Offline shops are saved regularly like any other player.
    let due = world.tick + world.cfg.character.character_data_store_interval_ticks;
    world.player_autosave_due.insert(object_id, due);
    true
}

/// Whether `OfflineModeNoDamage` protects this shop.
pub(crate) fn is_damage_immune(world: &World, object_id: i32) -> bool {
    let cfg = &world.cfg.offline_trade;
    if !cfg.mode_no_damage || !is_offline_trader(world, object_id) {
        return false;
    }
    match store_type(world, object_id) {
        STORE_SELL | STORE_PACKAGE_SELL | STORE_BUY => cfg.trade_enable,
        STORE_MANUFACTURE => cfg.craft_enable,
        _ => false,
    }
}
