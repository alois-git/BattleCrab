//! The session lifecycle: network events (connect/receive/disconnect),
//! restart/logout, the login-link handshake, character-list load and kick.

use super::LiveClassRows;
use super::banked_class_rows;
use super::henna_rows;
use super::packets_handled;
use super::reuses_to_save;
use super::store_and_remove_player;
use crate::db;
use crate::game_loop::character::inventory;
use crate::game_loop::client::dispatch::on_packet;
use crate::game_loop::helpers::send_to_client;
use crate::loginlink::LoginLinkCommand;
use crate::loginlink::LoginLinkEvent;
use crate::network::NetEvent;
use crate::network::server_packets;
use crate::network::server_packets::sm_ids;
use crate::session::ClientSession;
use crate::session::Session;
use crate::world::World;
use tracing::debug;
use tracing::error;
use tracing::info;
use tracing::warn;
/// One network event: connect, inbound packet (dispatched under the
/// per-packet panic guard), or disconnect.
pub(crate) fn handle_net_event(world: &mut World, event: NetEvent) {
    match event {
        NetEvent::Connected {
            client_id,
            out,
            addr,
        } => {
            world.clients.insert(
                client_id,
                ClientSession::Connecting(Session::new(client_id, out, addr)),
            );
            super::auth_guard::arm(world, client_id);
            debug!(
                "GameLoop: client {client_id} connected from {addr} ({} online).",
                world.clients.len()
            );
        }
        // `_permit` limits how many packets wait. It must live until this packet is
        // handled.
        NetEvent::Received {
            client_id,
            data,
            permit: _permit,
        } => {
            // An error in one handler must not stop the whole server. The state of that
            // client may be broken now, so it is disconnected and saved, and everyone else
            // plays on.
            let opcode = data.first().copied();
            packets_handled().incr();
            // Every log line written while this packet is handled gets these fields, so all
            // that happened to a player can be found again. Only numbers are used, because
            // this runs for every packet and a text would have to be copied.
            let span = tracing::info_span!(
                "packet",
                client_id,
                oid = world.player_oid(client_id),
                opcode = opcode
            );
            let _entered = span.enter();
            if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                on_packet(world, client_id, data);
            }))
            .is_err()
            {
                error!(
                    "GameLoop: panic while handling packet {:#04x?} from client {client_id}; disconnecting that client.",
                    opcode.unwrap_or(0)
                );
                // If the save path trips over the same corrupted state,
                // fall back to dropping the raw session (closes the
                // socket, skips the store).
                if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    on_disconnect(world, client_id);
                }))
                .is_err()
                {
                    error!(
                        "GameLoop: panic in the disconnect path for client {client_id}; dropping the session unsaved."
                    );
                    world.clients.remove(&client_id);
                }
            }
        }
        NetEvent::ProtocolVersion { client_id, version } => {
            world.protocol_versions.insert(client_id, version);
        }
        NetEvent::Disconnected { client_id } => {
            on_disconnect(world, client_id);
        }
    }
}

/// Whether the player may log out: not while enchanting an item, and not in a fight, where
/// `fighting_message` tells the player why. With `GMRestartFighting` game masters may leave
/// a fight.
fn can_logout(world: &World, object_id: i32, fighting_message: i16) -> bool {
    if crate::game_loop::items::enchant::has_active_enchant(world, object_id) {
        return false;
    }
    let fighting = crate::game_loop::combat::has_attack_stance(world, object_id)
        && !(world.cfg.general.gm_restart_fighting
            && crate::game_loop::helpers::is_gm(world, object_id));
    if fighting {
        crate::game_loop::helpers::send_sm_bare_to_player(world, object_id, fighting_message);
    }
    !fighting
}

/// `RequestRestart`: saves the character and goes back to the character selection.
pub(crate) fn handle_request_restart(world: &mut World, client_id: u32) {
    let Some(ClientSession::InGame(s)) = world.clients.get(&client_id) else {
        return;
    };
    let player = s.player_object_id();
    if !can_logout(world, player, sm_ids::YOU_CANNOT_RESTART_WHILE_IN_COMBAT) {
        s.send(server_packets::restart_response(false));
        s.send(server_packets::action_failed());
        return;
    }
    // A player with an open store may stay in the world as an offline shop.
    if crate::game_loop::commerce::offline_trade::enter_offline_mode(world, client_id) {
        return;
    }
    let Some(ClientSession::InGame(s)) = world.clients.remove(&client_id) else {
        unreachable!("checked above");
    };
    store_and_remove_player(world, s.player_object_id());
    info!(
        "GameLoop: '{}' logged out to character selection.",
        s.account()
    );

    // The client gets a fresh character list. It is loaded after the character was saved,
    // so it shows the current values.
    let s = s.into_authenticated();
    s.send(server_packets::restart_response(true));
    let account = s.account().to_string();
    world
        .clients
        .insert(client_id, ClientSession::Authenticated(s));
    let _ = world
        .db
        .send(db::DbCommand::LoadCharacters { client_id, account });
}

/// `Logout`: saves the character and closes the connection. Refused under the same
/// conditions as a restart. It also works at the character selection.
pub(crate) fn handle_logout(world: &mut World, client_id: u32) {
    match world.clients.get(&client_id) {
        Some(ClientSession::InGame(s)) => {
            if !can_logout(
                world,
                s.player_object_id(),
                sm_ids::YOU_CANNOT_EXIT_WHILE_IN_COMBAT,
            ) {
                s.send(server_packets::action_failed());
                return;
            }
            // A player with an open store may stay in the world as an offline shop.
            if crate::game_loop::commerce::offline_trade::enter_offline_mode(world, client_id) {
                return;
            }
            let Some(ClientSession::InGame(s)) = world.clients.remove(&client_id) else {
                unreachable!("checked above");
            };
            store_and_remove_player(world, s.player_object_id());
            info!("GameLoop: '{}' logged out.", s.account());
            // Dropping the session closes the socket after the queued packet
            // is flushed; the resulting `Disconnected` event runs the login
            // notify in `on_disconnect`.
            s.send(server_packets::leave_world());
        }
        Some(_) => {
            world.clients.remove(&client_id);
        }
        None => {}
    }
}

/// Clean up a disconnected client and inform the login server.
pub(crate) fn on_disconnect(world: &mut World, client_id: u32) {
    // Log the items this player has just lost. After the character is removed they cannot
    // be found any more.
    inventory::drain_item_audit(world);

    // Who connected and when is always logged. This must happen first, while account and
    // character are still known.
    {
        let (account, char_name) = match world.clients.get(&client_id) {
            Some(ClientSession::InGame(s)) => (
                Some(s.account().to_string()),
                world
                    .objects
                    .get_component::<crate::model::Player>(&s.player_object_id())
                    .map(|p| p.name.clone()),
            ),
            Some(ClientSession::Entering(s)) => (Some(s.account().to_string()), None),
            _ => (None, None),
        };
        commons::audit::record(
            commons::audit::Category::Accounting,
            serde_json::json!({
                "event": "disconnect",
                "account": account,
                "char_name": char_name,
                "client_id": client_id,
            }),
        );
    }

    // Save the character if one is loaded. While it is still entering, the session has it
    // and not the world.
    match world.clients.get(&client_id) {
        Some(ClientSession::InGame(s)) => {
            let oid = s.player_object_id();
            // An offline shop stays in the world.
            if !crate::game_loop::commerce::offline_trade::is_offline_trader(world, oid) {
                store_and_remove_player(world, oid);
            }
        }
        Some(ClientSession::Entering(s)) => {
            // The character is not in the world yet, so it is saved from the loaded data.
            // All lists must be complete, because everything that is missing is deleted
            // from the database.
            let b = s.player();
            // The skill book, henna slots and shortcuts below are the active
            // class's, loaded with the character.
            let banked = banked_class_rows(
                world,
                &b.player,
                LiveClassRows {
                    skills: true,
                    hennas: true,
                    shortcuts: true,
                },
            );
            let _ = world.db.send(db::DbCommand::StorePlayer {
                save: Box::new(db::PlayerSaveData {
                    // The items must always be saved here, whatever
                    // `UpdateItemsOnCharStore` says.
                    store_items: true,
                    base: db::PlayerSnapshot::of(
                        &b.player,
                        &b.position,
                        &b.vitals,
                        &b.player_vitals,
                    ),
                    // No pet can be out before entering the world, so the loaded rows are
                    // still right. They must be saved, because everything that is missing
                    // is deleted.
                    pets: b.pets.0.values().cloned().collect(),
                    summons: b.summons.0.clone(),
                    items: b
                        .inventory
                        .to_rows()
                        .into_iter()
                        .chain(b.warehouse.to_rows())
                        .chain(b.freight.to_rows())
                        .chain(b.pet_inventory.to_rows())
                        .collect(),
                    skills: b
                        .skills
                        .0
                        .iter()
                        .map(|(id, lvl)| {
                            (*id, *lvl, b.skill_enchants.0.get(id).copied().unwrap_or(0))
                        })
                        .collect(),
                    skills_by_index: banked.skills_by_index,
                    hennas_by_index: banked.hennas_by_index,
                    shortcuts_by_index: banked.shortcuts_by_index,
                    class_index: banked.class_index,
                    hennas: henna_rows(&b.henna),
                    recipe_book: b
                        .recipe_book
                        .dwarven
                        .iter()
                        .map(|&id| (id, true))
                        .chain(b.recipe_book.common.iter().map(|&id| (id, false)))
                        .collect(),
                    variables: b
                        .variables
                        .0
                        .iter()
                        .map(|(k, v)| (k.clone(), v.clone()))
                        .collect(),
                    shortcuts: b.shortcuts.0.values().cloned().collect(),
                    macros: b.macros.entries.clone(),
                    quests: b.quests.0.clone(),
                    skill_reuses: reuses_to_save(world, Some(&b.reuses)),
                    // The buffs were not applied yet, so the loaded rows are saved as they
                    // are. Otherwise they would be lost if the player leaves before
                    // entering the world.
                    skill_buffs: b.pending_buffs.clone(),
                }),
            });
        }
        _ => {}
    }
    world.clients.remove(&client_id);
    world.hwids.remove(&client_id);
    world.protocol_versions.remove(&client_id); // same lifetime — it is the connection's, not the character's.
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
            .send(LoginLinkCommand::PlayerLogout { account });
    }
    debug!(
        "GameLoop: client {client_id} disconnected ({} online).",
        world.clients.len()
    );
}

/// One login-link event: registration, auth response, kick, char-count ask.
pub(crate) fn handle_login_link_event(world: &mut World, event: LoginLinkEvent) {
    match event {
        LoginLinkEvent::Registered {
            server_id,
            server_name,
        } => {
            info!("GameLoop: registered as Server {server_id}: {server_name}.");
            world.login.server_id = Some(server_id);
            world.login.server_name = Some(server_name);
        }
        LoginLinkEvent::PlayerAuthResponse { account, authed } => {
            handle_player_auth_response(world, account, authed);
        }
        LoginLinkEvent::KickPlayer { account } => handle_kick(world, account),
        LoginLinkEvent::RequestCharacters { account } => {
            // Ask the DB thread; reply on the CharCount event.
            let _ = world.db.send(db::DbCommand::CountCharacters { account });
        }
        LoginLinkEvent::Failed { reason } => {
            warn!("GameLoop: login-server registration failed (reason {reason}).");
        }
    }
}

/// The login server has answered whether the session key is valid.
pub(crate) fn handle_player_auth_response(world: &mut World, account: String, authed: bool) {
    let Some(waiting) = world.login.waiting.remove(&account) else {
        return;
    };
    let client_id = waiting.client_id;
    if authed {
        let _ = world.login.link.send(LoginLinkCommand::PlayerInGame {
            accounts: vec![account.clone()],
        });
        if let Some(ClientSession::Connecting(s)) = world.clients.remove(&client_id) {
            // The client gets no other answer than the character list.
            let s = s.into_authenticated(account.clone(), waiting.session_key);
            info!(
                "GameLoop: client {} authenticated as '{}'.",
                s.client_id,
                s.account()
            );
            world
                .clients
                .insert(client_id, ClientSession::Authenticated(s));
            // Load the character list; CharSelectionInfo is sent on the result.
            let _ = world
                .db
                .send(db::DbCommand::LoadCharacters { client_id, account });
        }
    } else {
        warn!("GameLoop: session key incorrect, closing connection for account {account}.");
        send_to_client(world, client_id, server_packets::login_fail(1)); // SYSTEM_ERROR_LOGIN_LATER
        world.login.accounts_in_gameserver.remove(&account);
        world.clients.remove(&client_id); // disconnect after the queued packet
        let _ = world
            .login
            .link
            .send(LoginLinkCommand::PlayerLogout { account });
    }
}

/// The character list has been loaded. It is always kept in the session, to find a
/// character by its slot. The client only gets it if `send_list` is set, which it is not
/// after creating a character.
pub(crate) fn on_characters_loaded(
    world: &mut World,
    client_id: u32,
    account: String,
    chars: Vec<crate::db::CharData>,
    send_list: bool,
) {
    // A new character also arrives here, because the list is loaded again after it was
    // created.
    for c in &chars {
        crate::game_loop::social::char_names::on_character_created(world, &c.name, c.object_id);
    }
    let ids: Vec<i32> = chars.iter().map(|c| c.object_id).collect();
    crate::game_loop::commerce::offline_trade::on_character_list(world, &ids);
    let s = match world.clients.remove(&client_id) {
        Some(ClientSession::Authenticated(s)) => s.into_lobby(chars),
        Some(ClientSession::InLobby(mut s)) => {
            s.set_chars(chars);
            s
        }
        other => {
            // Client vanished mid-load; put back whatever was there.
            if let Some(cs) = other {
                world.clients.insert(client_id, cs);
            }
            return;
        }
    };
    if send_list {
        let body = server_packets::char_selection_info(
            &account,
            s.play_ok1(),
            &s.state.chars,
            -1,
            world.max_characters_per_account,
            &world.data.experience,
            &world.cursed_weapons,
        );
        s.send(body);
    }
    world.clients.insert(client_id, ClientSession::InLobby(s));
}

/// Someone logged in to an account that is already playing here. The character is saved and
/// removed first, so that the new client loads its current state.
pub(crate) fn handle_kick(world: &mut World, account: String) {
    if let Some(&client_id) = world.login.accounts_in_gameserver.get(&account) {
        crate::game_loop::helpers::send_sm_bare_to_client(
            world,
            client_id,
            server_packets::sm_ids::ANOTHER_PERSON_HAS_LOGGED_IN_WITH_THE_SAME_ACCOUNT,
        );
        info!("GameLoop: '{account}' kicked by login (second login).");
        // Saves and removes the character, drops the session and the
        // account entry, and sends `PlayerLogout`.
        on_disconnect(world, client_id);
        return;
    }
    world.login.waiting.remove(&account);
    let _ = world
        .login
        .link
        .send(LoginLinkCommand::PlayerLogout { account });
}
