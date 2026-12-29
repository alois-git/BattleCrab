//! Punishments: jail, bans, chat bans and party bans. They apply to a character, an
//! account, an address or a computer, for some time or forever.

use crate::game_loop::time::TICKS_PER_SECOND;
use tracing::info;

use crate::db::DbCommand;
use crate::model::Player;
use crate::model::punishment::{
    IllegalActionPunishment, Punishment, PunishmentAffect, PunishmentType,
};
use crate::network::server_packets::{SmParam, sm_ids};
use crate::scheduler::ScheduledTask;
use crate::session::ClientSession;
use crate::world::World;

use crate::game_loop::helpers::{client_for_player, send_sm_to_player};

const JAIL_IN_LOC: (i32, i32, i32) = (-114356, -249645, -2984);
const JAIL_OUT_LOC: (i32, i32, i32) = (17836, 170178, -3507);

/// Restores the punishments at boot, with the timers of those that end. A jailed player is
/// sent to jail at login ([`on_enter_world`]).
pub(crate) fn on_loaded(world: &mut World, next_id: i32, punishments: Vec<Punishment>) {
    world.punishments.next_id = next_id.max(1);
    let count = punishments.len();
    for task in punishments {
        arm_expiry(world, task.id, task.expiration);
        world.punishments.add(task);
    }
    info!("PunishmentManager: Loaded {count} active punishments.");
}

/// Schedules the end of a punishment. One that lasts forever (0) has no end.
fn arm_expiry(world: &mut World, punishment_id: i32, expiration: i64) {
    if expiration <= 0 {
        return;
    }
    let now = commons::util::now_millis();
    crate::game_loop::time::schedule_in_ms(
        world,
        expiration - now,
        ScheduledTask::PunishmentExpire { punishment_id },
    );
}

/// Ends a punishment when its time is over. Nothing happens if it was lifted before.
pub(crate) fn on_expire(world: &mut World, punishment_id: i32) {
    let Some(task) = world.punishments.remove_by_id(punishment_id) else {
        return;
    };
    let _ = world.db.send(DbCommand::DeletePunishment { id: task.id });
    end_effect(world, &task);
}

/// Punishes someone and saves it. `expiration` is a time in milliseconds since 1970, or 0
/// for forever. Returns false if the same punishment already exists.
pub(crate) fn start_punishment(
    world: &mut World,
    key: String,
    affect: PunishmentAffect,
    ptype: PunishmentType,
    expiration: i64,
    reason: String,
    punished_by: String,
) -> bool {
    if world.punishments.has_punishment(&key, affect, ptype) {
        return false;
    }
    let id = world.punishments.alloc_id();
    let task = Punishment {
        id,
        key: key.clone(),
        affect,
        ptype,
        expiration,
        reason: reason.clone(),
        punished_by: punished_by.clone(),
    };
    let _ = world.db.send(DbCommand::StorePunishment {
        id,
        key,
        affect: affect.as_str().to_string(),
        ptype: ptype.as_str().to_string(),
        expiration,
        reason,
        punished_by,
    });
    world.punishments.add(task.clone());
    arm_expiry(world, id, expiration);
    apply_effect(world, &task);
    true
}

/// Lifts a punishment. Returns false if there is no such punishment.
pub(crate) fn stop_punishment(
    world: &mut World,
    key: &str,
    affect: PunishmentAffect,
    ptype: PunishmentType,
) -> bool {
    let Some(task) = world.punishments.remove(key, affect, ptype) else {
        return false;
    };
    let _ = world.db.send(DbCommand::DeletePunishment { id: task.id });
    end_effect(world, &task);
    true
}

/// Applies a new punishment to the players who are online. A party ban does nothing here,
/// because it is only checked when someone joins a party.
fn apply_effect(world: &mut World, task: &Punishment) {
    for oid in players_matching(world, task) {
        match task.ptype {
            PunishmentType::Jail => apply_jail_to_player(world, oid, task.expiration),
            PunishmentType::Ban => disconnect_player(world, oid),
            PunishmentType::ChatBan => apply_chatban_to_player(world, oid, task.expiration),
            PunishmentType::PartyBan => {}
        }
    }
}

/// Undoes the effects of a punishment for the players who are online.
fn end_effect(world: &mut World, task: &Punishment) {
    for oid in players_matching(world, task) {
        match task.ptype {
            PunishmentType::Jail => remove_jail_from_player(world, oid),
            PunishmentType::ChatBan => remove_chatban_from_player(world, oid),
            PunishmentType::Ban | PunishmentType::PartyBan => {}
        }
    }
}

/// `//jail <name> [minutes]` for an online character (CHARACTER/JAIL).
/// `minutes == 0` jails forever.
pub(crate) fn jail_character(
    world: &mut World,
    char_id: i32,
    minutes: i64,
    reason: String,
    punished_by: String,
) -> bool {
    start_punishment(
        world,
        char_id.to_string(),
        PunishmentAffect::Character,
        PunishmentType::Jail,
        expiration_from_minutes(minutes),
        reason,
        punished_by,
    )
}

/// `//unjail <name>`
pub(crate) fn unjail_character(world: &mut World, char_id: i32) -> bool {
    stop_punishment(
        world,
        &char_id.to_string(),
        PunishmentAffect::Character,
        PunishmentType::Jail,
    )
}

/// The time when a punishment ends, or 0 for forever.
pub(crate) fn expiration_from_minutes(minutes: i64) -> i64 {
    if minutes > 0 {
        commons::util::now_millis() + minutes * 60_000
    } else {
        0
    }
}

/// The online players a punishment applies to. An account or an address can have several.
fn players_matching(world: &World, task: &Punishment) -> Vec<i32> {
    match task.affect {
        PunishmentAffect::Character => task
            .key
            .parse::<i32>()
            .ok()
            .filter(|oid| world.objects.has_component::<Player>(oid))
            .into_iter()
            .collect(),
        PunishmentAffect::Account => world
            .in_game_player_oids()
            .filter(|oid| {
                world
                    .objects
                    .get_component::<Player>(oid)
                    .is_some_and(|p| p.account == task.key)
            })
            .collect(),
        PunishmentAffect::Ip => world
            .clients
            .values()
            .filter_map(|cs| match cs {
                ClientSession::InGame(s) if s.addr.ip().to_string() == task.key => {
                    Some(s.player_object_id())
                }
                _ => None,
            })
            .collect(),
        // The key is the MAC address of the player's computer.
        PunishmentAffect::Hwid => world
            .clients
            .values()
            .filter_map(|cs| match cs {
                ClientSession::InGame(s)
                    if world
                        .hwids
                        .get(&s.client_id)
                        .is_some_and(|h| h.mac_address == task.key) =>
                {
                    Some(s.player_object_id())
                }
                _ => None,
            })
            .collect(),
    }
}

/// The MAC address the player's client reported (`RequestHardWareInfo`), if any.
fn player_hwid(world: &World, object_id: i32) -> Option<String> {
    client_for_player(world, object_id)
        .and_then(|cid| world.hwids.get(&cid))
        .map(|h| h.mac_address.clone())
}

/// Sends a player to jail and says for how long.
fn apply_jail_to_player(world: &mut World, player_oid: i32, expiration: i64) {
    if let Some(p) = world.objects.get_component_mut::<Player>(&player_oid) {
        p.jailed = true;
    }
    // `JailZone`'s `new TeleportTask(player, JAIL_IN_LOC)` scatters, so a
    // mass jailing does not stack everyone on one tile.
    crate::game_loop::death::teleport_player_scattered(
        world,
        player_oid,
        JAIL_IN_LOC.0,
        JAIL_IN_LOC.1,
        JAIL_IN_LOC.2,
    );
    let now = commons::util::now_millis();
    let text = if expiration > 0 {
        let secs = (expiration - now) / 1000;
        if secs > 60 {
            format!("You've been jailed for {} minutes.", secs / 60)
        } else {
            format!("You've been jailed for {secs} seconds.")
        }
    } else {
        "You've been jailed forever.".to_string()
    };
    send_text(world, player_oid, &text);
}

/// Releases a player from jail.
fn remove_jail_from_player(world: &mut World, player_oid: i32) {
    if let Some(p) = world.objects.get_component_mut::<Player>(&player_oid) {
        p.jailed = false;
    }
    crate::game_loop::death::teleport_player(
        world,
        player_oid,
        JAIL_OUT_LOC.0,
        JAIL_OUT_LOC.1,
        JAIL_OUT_LOC.2,
    );
    send_text(
        world,
        player_oid,
        "You are free for now, respect server rules!",
    );
}

/// Disconnects the player. [`is_banned`] then refuses the next login.
fn disconnect_player(world: &mut World, target: i32) {
    let Some(tcid) = client_for_player(world, target) else {
        return;
    };
    if let Some(ClientSession::InGame(session)) = world.clients.remove(&tcid) {
        crate::game_loop::net::store_and_remove_player(world, target);
        session.send(crate::network::server_packets::leave_world());
    }
}

/// Tells the player and shows the icon for blocked chat.
fn apply_chatban_to_player(world: &mut World, player_oid: i32, expiration: i64) {
    let now = commons::util::now_millis();
    let text = if expiration > 0 {
        let secs = (expiration - now) / 1000;
        if secs > 60 {
            format!("You've been chat banned for {} minutes.", secs / 60)
        } else {
            format!("You've been chat banned for {secs} seconds.")
        }
    } else {
        "You've been chat banned forever.".to_string()
    };
    send_text(world, player_oid, &text);
    refresh_etc_status(world, player_oid);
}

fn remove_chatban_from_player(world: &mut World, player_oid: i32) {
    send_text(world, player_oid, "Your Chat ban has been lifted");
    refresh_etc_status(world, player_oid);
}

/// Drop a character-affect punishment of `ptype` (the `//un*` commands).
pub(crate) fn stop_character_punishment(
    world: &mut World,
    char_id: i32,
    ptype: PunishmentType,
) -> bool {
    stop_punishment(
        world,
        &char_id.to_string(),
        PunishmentAffect::Character,
        ptype,
    )
}

/// The address of the player's client, or an empty text if offline.
fn player_ip(world: &World, object_id: i32) -> String {
    client_for_player(world, object_id)
        .and_then(|cid| world.clients.get(&cid))
        .map(|cs| cs.addr().ip().to_string())
        .unwrap_or_default()
}

/// Whether the character, or its account, address or computer, is banned from chat.
pub(crate) fn is_chat_banned(world: &World, object_id: i32) -> bool {
    let account = world
        .objects
        .get_component::<Player>(&object_id)
        .map(|p| p.account.clone())
        .unwrap_or_default();
    world.punishments.player_has(
        PunishmentType::ChatBan,
        object_id,
        &account,
        &player_ip(world, object_id),
        player_hwid(world, object_id).as_deref(),
    )
}

/// A party ban only applies to a character, not to an account or an address.
pub(crate) fn is_party_banned(world: &World, object_id: i32) -> bool {
    world.punishments.has_punishment(
        &object_id.to_string(),
        PunishmentAffect::Character,
        PunishmentType::PartyBan,
    )
}

/// Whether the character, or its account, address or computer, is banned. Checked before it
/// enters the world.
pub(crate) fn is_banned(
    world: &World,
    char_id: i32,
    account: &str,
    ip: &str,
    hwid: Option<&str>,
) -> bool {
    world
        .punishments
        .player_has(PunishmentType::Ban, char_id, account, ip, hwid)
}

/// Whether the character, or its account, address or computer, is jailed.
fn is_jailed(world: &World, char_id: i32, account: &str, ip: &str, hwid: Option<&str>) -> bool {
    world
        .punishments
        .player_has(PunishmentType::Jail, char_id, account, ip, hwid)
}

/// Sends a jailed character to jail at login, or releases one whose time ended while it was
/// offline.
pub(crate) fn on_enter_world(world: &mut World, client_id: u32, object_id: i32) {
    let account = world
        .objects
        .get_component::<Player>(&object_id)
        .map(|p| p.account.clone())
        .unwrap_or_default();
    let ip = world
        .clients
        .get(&client_id)
        .map(|cs| cs.addr().ip().to_string())
        .unwrap_or_default();
    let hwid = player_hwid(world, object_id);
    let jailed = is_jailed(world, object_id, &account, &ip, hwid.as_deref());
    let in_zone = in_jail_zone(world, object_id);
    let is_gm = world
        .objects
        .get_component::<Player>(&object_id)
        .is_some_and(|p| p.is_gm(&world.data));

    if jailed {
        if let Some(p) = world.objects.get_component_mut::<Player>(&object_id) {
            p.jailed = true;
        }
        if !in_zone {
            let expiration = world
                .punishments
                .get(
                    &object_id.to_string(),
                    PunishmentAffect::Character,
                    PunishmentType::Jail,
                )
                .map(|t| t.expiration)
                .unwrap_or(0);
            apply_jail_to_player(world, object_id, expiration);
        }
    } else if in_zone && !is_gm {
        remove_jail_from_player(world, object_id);
    }

    // Shows the icon for blocked chat.
    if is_chat_banned(world, object_id) {
        refresh_etc_status(world, object_id);
    }
}

/// Whether the player is currently standing in a JailZone.
fn in_jail_zone(world: &World, object_id: i32) -> bool {
    world
        .objects
        .get_component::<crate::model::components::space::Position>(&object_id)
        .is_some_and(|pos| world.data.zone_data.in_jail_zone(pos.x, pos.y, pos.z))
}

/// Brings a jailed player back who has left the jail in any way. Game masters may leave.
pub(crate) fn enforce_jail_keep_in(world: &mut World, object_id: i32) {
    let jailed = world
        .objects
        .get_component::<Player>(&object_id)
        .is_some_and(|p| p.jailed);
    if !jailed {
        return;
    }
    let is_gm = world
        .objects
        .get_component::<Player>(&object_id)
        .is_some_and(|p| p.is_gm(&world.data));
    if is_gm || in_jail_zone(world, object_id) {
        return;
    }
    crate::game_loop::death::teleport_player(
        world,
        object_id,
        JAIL_IN_LOC.0,
        JAIL_IN_LOC.1,
        JAIL_IN_LOC.2,
    );
    send_text(
        world,
        object_id,
        "You cannot cheat your way out of here. You must wait until your jail time is over.",
    );
}

/// Reports a forged request and punishes the player as set by `DefaultPunish`. Use
/// [`handle_illegal_player_action`] for another punishment.
pub(crate) fn illegal_action(world: &mut World, object_id: i32, message: &str) {
    let punishment = world.cfg.general.default_punish;
    handle_illegal_player_action(world, object_id, message, punishment);
}

/// Warns a player who sent a forged request, and punishes five seconds later. Only
/// `KICKBAN` changes the access level at once.
pub(crate) fn handle_illegal_player_action(
    world: &mut World,
    object_id: i32,
    message: &str,
    punishment: IllegalActionPunishment,
) {
    let is_gm = world
        .objects
        .get_component::<Player>(&object_id)
        .is_some_and(|p| p.is_gm(&world.data));
    match punishment {
        IllegalActionPunishment::Kick => {
            send_text(
                world,
                object_id,
                "You will be kicked for illegal action, GM informed.",
            );
        }
        IllegalActionPunishment::KickBan => {
            if !is_gm {
                let account = world
                    .objects
                    .get_component_mut::<Player>(&object_id)
                    .map(|p| {
                        p.access_level = -1;
                        p.account.clone()
                    });
                let _ = world.db.send(DbCommand::SetAccessLevel {
                    char_id: object_id,
                    level: -1,
                });
                if let Some(account) = account {
                    let _ = world.login.link.send(
                        crate::loginlink::LoginLinkCommand::SetAccountAccessLevel {
                            account,
                            level: -1,
                        },
                    );
                }
            }
            send_text(
                world,
                object_id,
                "You are banned for illegal action, GM informed.",
            );
        }
        IllegalActionPunishment::Jail => {
            send_text(world, object_id, "Illegal action performed!");
            send_text(
                world,
                object_id,
                "You will be teleported to GM Consultation Service area and jailed.",
            );
        }
        IllegalActionPunishment::None | IllegalActionPunishment::Broadcast => {}
    }
    world.scheduler.schedule(
        world.tick + 5 * TICKS_PER_SECOND,
        ScheduledTask::IllegalActionPunish {
            object_id,
            message: message.to_string(),
            punishment,
        },
    );
}

/// Logs the forged request and applies the punishment. Game masters are only logged. The
/// player may have left by now: a ban or jail still counts, only the kick does nothing.
pub(crate) fn on_illegal_action_punish(
    world: &mut World,
    object_id: i32,
    message: &str,
    punishment: IllegalActionPunishment,
) {
    let (char_name, account, is_gm) = world
        .objects
        .get_component::<Player>(&object_id)
        .map(|p| (p.name.clone(), p.account.clone(), p.is_gm(&world.data)))
        .unwrap_or_default();
    commons::audit::record(
        commons::audit::Category::Illegal,
        serde_json::json!({
            "char_name": char_name,
            "oid": object_id,
            "account": account,
            "message": message,
            "punishment": punishment.as_str(),
        }),
    );
    if is_gm {
        return;
    }
    let expiration =
        commons::util::now_millis() + world.cfg.general.default_punish_param.max(1) * 1000;
    match punishment {
        IllegalActionPunishment::None => {}
        IllegalActionPunishment::Broadcast => {
            let gms: Vec<i32> = world
                .in_game_player_oids()
                .filter(|oid| {
                    world
                        .objects
                        .get_component::<Player>(oid)
                        .is_some_and(|p| p.is_gm(&world.data))
                })
                .collect();
            for gm in gms {
                send_text(world, gm, message);
            }
        }
        IllegalActionPunishment::Kick => disconnect_player(world, object_id),
        IllegalActionPunishment::KickBan => {
            start_punishment(
                world,
                object_id.to_string(),
                PunishmentAffect::Character,
                PunishmentType::Ban,
                expiration,
                message.to_string(),
                "IllegalPlayerActionTask".to_string(),
            );
            disconnect_player(world, object_id);
        }
        IllegalActionPunishment::Jail => {
            start_punishment(
                world,
                object_id.to_string(),
                PunishmentAffect::Character,
                PunishmentType::Jail,
                expiration,
                message.to_string(),
                "IllegalPlayerActionTask".to_string(),
            );
        }
    }
}

fn send_text(world: &World, player_oid: i32, text: &str) {
    send_sm_to_player(
        world,
        player_oid,
        sm_ids::S1_2,
        &[SmParam::Text(text.to_string())],
    );
}

fn refresh_etc_status(world: &World, player_oid: i32) {
    if let Some(cid) = client_for_player(world, player_oid) {
        crate::game_loop::helpers::send_etc_status_update(world, cid, player_oid);
    }
}
