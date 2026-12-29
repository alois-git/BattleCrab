//! The chat: all channels, the commands that start with a dot, and links to items.

use crate::enums::ChatType;
use crate::game_loop::character::inventory;
use crate::game_loop::clans::clan_of_or_zero;
use crate::game_loop::helpers;
use crate::model::Player;
use crate::model::components::space::{Position, RegionCell};
use crate::model::inventory::Inventory;
use crate::network::client_packets as cp;
use crate::network::server_packets::{self, sm_ids};
use crate::session::ClientSession;
use crate::world::{World, regions_adjacent};
use commons::audit;
use serde_json::json;
use tracing::warn;

pub mod block_list;

/// The most characters in one message.
const MAX_CHAT_LENGTH: usize = 105;

/// The limit for a message with a link to an item, because the link itself is long.
const MAX_CHAT_LENGTH_WITH_ITEM_LINK: usize = 500;

/// The client puts this character before and after a link to an item. A link looks like
/// `\x08\tType=1\tID=268501230\tColor=0\tUnderline=0\tTitle=Squire's Sword\x08`.
const ITEM_LINK_MARKER: char = '\u{8}';

/// `ChatGeneral`'s `forEachVisibleObjectInRange` radius.
const GENERAL_CHAT_RANGE: f64 = 1250.0;

pub(crate) fn handle_say2(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(sender_oid) = world.player_oid(client_id) else {
        return;
    };
    let Some(mut pkt) = cp::social::Say2::read(body) else {
        return;
    };

    // A message with an unknown channel or without text is ignored.
    let Some(chat_type) = ChatType::from_client_id(pkt.chat_type) else {
        warn!(
            "Say2: invalid chat type {} from object {sender_oid}.",
            pkt.chat_type
        );
        return;
    };
    if pkt.text.is_empty() {
        warn!("Say2: empty text from object {sender_oid}.");
        return;
    }
    // Game masters have no limit.
    let has_item_link = pkt.text.contains(ITEM_LINK_MARKER);
    let limit = if has_item_link {
        MAX_CHAT_LENGTH_WITH_ITEM_LINK
    } else {
        MAX_CHAT_LENGTH
    };
    let is_gm = world
        .objects
        .get_component::<Player>(&sender_oid)
        .is_some_and(|p| p.is_gm(&world.data));
    if !is_gm && pkt.text.chars().count() > limit {
        helpers::send_sm_bare_to_client(world, client_id, sm_ids::WHEN_A_USER_S_KEYBOARD_INPUT_EXCEEDS_A_CERTAIN_CUMULATIVE_SCORE_A_CHAT_BAN_WILL_BE_APPLIED_THIS_IS_DONE_TO_DISCOURAGE_SPAMMING_PLEASE_AVOID_POSTING_THE_SAME_MESSAGE_MULTIPLE_TIMES_DURING_A_SHORT_PERIOD);
        return;
    }

    // With `L2WalkerProtection` a whisper that starts with a command of the L2Walker bot is
    // punished.
    if world.cfg.custom_misc.walker_protection
        && chat_type == ChatType::Whisper
        && crate::config::custom_misc::WALKER_COMMAND_LIST
            .iter()
            .any(|c| pkt.text.starts_with(c))
    {
        super::super::moderation::punishment::illegal_action(
            world,
            sender_oid,
            &format!("Client Emulator Detect: player {sender_oid} using L2Walker."),
        );
        return;
    }

    // The holder of a cursed weapon cannot shout or use the trade channel.
    if matches!(chat_type, ChatType::Trade | ChatType::Shout)
        && world
            .objects
            .get_component::<Player>(&sender_oid)
            .is_some_and(|p| p.cursed_weapon_equipped_id != 0)
    {
        helpers::send_message(
            world,
            client_id,
            "Shout and trade chatting cannot be used while possessing a cursed weapon.",
        );
        return;
    }

    // A chat-banned player can only use `.` commands. They are told so on the channels of
    // `BanChatChannels`; on any other channel the line is dropped silently.
    if !pkt.text.starts_with('.')
        && super::super::moderation::punishment::is_chat_banned(world, sender_oid)
    {
        if world.cfg.chat_filter.ban_chat_channels.contains(&chat_type) {
            helpers::send_sm_bare_to_client(
                world,
                client_id,
                sm_ids::CHATTING_IS_CURRENTLY_PROHIBITED,
            );
        }
        return;
    }

    // `MinimumChatLevel` applies to the general channel and to shouting, but not to
    // whispers.
    if let Some(label) = match chat_type {
        ChatType::General => Some("use general chat"),
        ChatType::Shout => Some("Shout"),
        _ => None,
    } && let Some(p) = world.objects.get_component::<Player>(&sender_oid)
        && p.level < world.cfg.general.minimum_chat_level
        && !p.is_gm(&world.data)
    {
        let line = format!(
            "Players can {label} after Lv. {}.",
            world.cfg.general.minimum_chat_level
        );
        helpers::send_message(world, client_id, &line);
        return;
    }

    // With `JailDisableChat` a jailed player cannot whisper, shout, trade or use the hero
    // channel.
    if world.cfg.general.jail_disable_chat
        && matches!(
            chat_type,
            ChatType::Whisper | ChatType::Shout | ChatType::Trade | ChatType::HeroVoice
        )
        && world
            .objects
            .get_component::<Player>(&sender_oid)
            .is_some_and(|p| p.jailed)
    {
        helpers::send_message(
            world,
            client_id,
            "You can not chat with players outside of the jail.",
        );
        return;
    }

    // A message in a petition only goes to the two who take part in it.
    if matches!(chat_type, ChatType::PetitionPlayer | ChatType::PetitionGm) {
        super::super::moderation::petition::send_active_petition_message(
            world, sender_oid, &pkt.text,
        );
        return;
    }

    let Some(p) = world.objects.get_component::<Player>(&sender_oid) else {
        return;
    };
    let sender_name = p.name.clone();

    // The log contains what was really said, so this comes after all checks.
    if world.cfg.general.log_chat {
        audit::record(
            audit::Category::Chat,
            json!({
                "chat_type": format!("{chat_type:?}"),
                "char_name": sender_name,
                "oid": sender_oid,
                "target": pkt.target,
                "text": pkt.text,
            }),
        );
    }

    // Game masters who listen to this player see the message too.
    broadcast_snoop(world, sender_oid, chat_type, &sender_name, &pkt.text);

    // A message that starts with a dot can be a command. It is not shown to others then. If
    // the command is switched off in the settings, the message is said like any other.
    if chat_type == ChatType::General
        && let Some(rest) = pkt.text.strip_prefix('.')
    {
        let command = rest.split_whitespace().next().unwrap_or("");
        match command {
            "offline" => {
                super::super::commerce::offline_trade::handle_voiced_offline(world, client_id);
                return;
            }
            "premium" if world.cfg.premium.enabled => {
                super::super::admin::premium::show_premium_panel(world, client_id, sender_oid);
                return;
            }
            "online" if world.cfg.custom_misc.online_command => {
                handle_voiced_online(world, client_id);
                return;
            }
            "bank" | "deposit" | "withdraw" if world.cfg.banking.enabled => {
                handle_voiced_banking(world, client_id, sender_oid, command);
                return;
            }
            "play" | "playskills" | "playitems" | "playpotion" if world.cfg.auto_play.enabled => {
                let args: Vec<&str> = rest.split_whitespace().skip(1).collect();
                super::super::automation::play::handle_voiced(
                    world, client_id, sender_oid, command, &args,
                );
                return;
            }
            "apon" | "apoff" | "potionon" | "potionoff" if world.cfg.auto_potions.enabled => {
                super::super::automation::potions::handle_voiced(
                    world, client_id, sender_oid, command,
                );
                return;
            }
            "sellbuff" | "sellbuffs" if world.cfg.sell_buffs.enabled => {
                super::super::commerce::sell_buffs::send_sell_menu(world, client_id, sender_oid);
                return;
            }
            "banchat" | "chatban" | "unbanchat" | "chatunban"
                if world.cfg.custom_npc.chat_admin =>
            {
                handle_voiced_chat_admin(world, client_id, sender_oid, command, rest);
                return;
            }
            _ => {}
        }
    }

    // A message with a link to an item that the player does not have is dropped.
    if has_item_link && !parse_and_publish_item(world, sender_oid, &pkt.text) {
        return;
    }

    // The filter comes last, so the links above are read from the original text.
    if let Some(filtered) = world.cfg.chat_filter.filter(&pkt.text) {
        pkt.text = filtered;
    }

    match chat_type {
        ChatType::General => {
            // ChatGeneral: everyone within 1250 units + the speaker.
            let say = server_packets::creature_say(sender_oid, chat_type, &sender_name, &pkt.text);
            let Some(&from_pos) = world.objects.get_component::<Position>(&sender_oid) else {
                return;
            };
            let Some(&RegionCell(from_region)) =
                world.objects.get_component::<RegionCell>(&sender_oid)
            else {
                return;
            };
            for cs in world.clients.values() {
                let ClientSession::InGame(s) = cs else {
                    continue;
                };
                let other_oid = s.player_object_id();
                if other_oid == sender_oid {
                    cs.send(say.clone());
                    continue;
                }
                // Only the listener's list counts.
                if block_list::is_blocked(world, other_oid, sender_oid) {
                    continue;
                }
                let Some(&RegionCell(other_region)) =
                    world.objects.get_component::<RegionCell>(&other_oid)
                else {
                    continue;
                };
                if !regions_adjacent(from_region, other_region) {
                    continue;
                }
                let Some(other_pos) = world.objects.get_component::<Position>(&other_oid) else {
                    continue;
                };
                if from_pos.distance_2d(other_pos) <= GENERAL_CHAT_RANGE {
                    cs.send(say.clone());
                }
            }
        }
        ChatType::Shout | ChatType::Trade => {
            // The trade channel has a fixed minimum level.
            if chat_type == ChatType::Trade
                && world
                    .objects
                    .get_component::<Player>(&sender_oid)
                    .is_some_and(|p| p.level < TRADE_CHAT_MIN_LEVEL)
            {
                helpers::send_message(world, client_id, "Players can use Trade chat after Lv. 20.");
                return;
            }
            // `GlobalChat` and `TradeChat` decide who hears the message: the region, the
            // whole server or nobody. With `gm` only game masters can use the channel, and
            // only in their region.
            let scope = if chat_type == ChatType::Trade {
                world.cfg.general.trade_chat
            } else {
                world.cfg.general.global_chat
            };
            let overrides = world
                .objects
                .get_component::<Player>(&sender_oid)
                .is_some_and(|p| p.can_override_cond(CHAT_CONDITIONS_ORDINAL));
            let region_scoped = match scope {
                crate::config::general::ChatScope::Region => true,
                crate::config::general::ChatScope::GmOnly => overrides,
                _ => false,
            };
            let server_wide = !region_scoped && scope == crate::config::general::ChatScope::Global;
            if !region_scoped && !server_wide {
                return;
            }
            // Players hear it if they are in the same region of the map. All places without
            // a region count as one.
            let say = server_packets::creature_say(sender_oid, chat_type, &sender_name, &pkt.text);
            let Some(from_pos) = world.objects.get_component::<Position>(&sender_oid) else {
                return;
            };
            let from_region = world
                .data
                .map_region
                .region_at(from_pos.x, from_pos.y)
                .map(|r| r.name.clone());
            for cs in world.clients.values() {
                let ClientSession::InGame(s) = cs else {
                    continue;
                };
                let other_oid = s.player_object_id();
                // When shouting, a block in either direction counts. In the trade channel
                // only the listener's list counts.
                if block_list::is_blocked(world, other_oid, sender_oid)
                    || (chat_type == ChatType::Shout
                        && block_list::is_blocked(world, sender_oid, other_oid))
                {
                    continue;
                }
                let Some(other_pos) = world.objects.get_component::<Position>(&other_oid) else {
                    continue;
                };
                let other_region = world
                    .data
                    .map_region
                    .region_at(other_pos.x, other_pos.y)
                    .map(|r| r.name.clone());
                if server_wide || from_region == other_region {
                    cs.send(say.clone());
                }
            }
        }
        ChatType::Whisper => {
            whisper(
                world,
                client_id,
                sender_oid,
                &sender_name,
                pkt.target.as_deref(),
                &pkt.text,
            );
        }
        ChatType::Party => {
            // All members hear it, except those who block the speaker.
            let Some(members) = super::super::party::party_members(world, sender_oid) else {
                helpers::send_message(world, client_id, "You are not in a party.");
                return;
            };
            if jail_refuses(world, client_id, sender_oid) {
                return;
            }
            let say = server_packets::creature_say(sender_oid, chat_type, &sender_name, &pkt.text);
            send_unless_blocked(world, members, sender_oid, &say);
        }
        ChatType::PartyroomCommander | ChatType::PartyroomAll => {
            // ChatPartyRoomCommander (15): only the CC leader may speak;
            // ChatPartyRoomAll (16): any party leader in the channel. Silently
            // ignored otherwise; a channel under 5 parties is refused.
            let Some(party_id) =
                super::super::party::command_channel::party_id_of(world, sender_oid)
            else {
                return;
            };
            let Some(cc_id) = super::super::party::command_channel::cc_id_of_party(world, party_id)
            else {
                return;
            };
            let may_speak = if chat_type == ChatType::PartyroomCommander {
                world
                    .command_channels
                    .get(&cc_id)
                    .is_some_and(|cc| cc.is_leader(sender_oid))
            } else {
                world
                    .parties
                    .get(&party_id)
                    .is_some_and(|p| p.is_leader(sender_oid))
            };
            if !may_speak {
                return;
            }
            let parties = world
                .command_channels
                .get(&cc_id)
                .map_or(0, |cc| cc.parties.len());
            if parties < 5 {
                helpers::send_sm_bare_to_client(
                    world,
                    client_id,
                    sm_ids::THE_COMMAND_CHANNEL_IS_ACTIVATED_ONLY_WHEN_THERE_ARE_AT_LEAST_5_PARTIES_PARTICIPATING,
                );
                return;
            }
            if jail_refuses(world, client_id, sender_oid) {
                return;
            }
            let say = server_packets::creature_say(sender_oid, chat_type, &sender_name, &pkt.text);
            let members = super::super::party::command_channel::cc_members(world, cc_id);
            send_unless_blocked(world, members, sender_oid, &say);
        }
        ChatType::PartyMatchRoom => {
            // Everyone in the speaker's party room hears it.
            let Some(room_id) = world.matching_rooms.room_id_of(sender_oid) else {
                return;
            };
            if jail_refuses(world, client_id, sender_oid) {
                return;
            }
            let say = server_packets::creature_say(sender_oid, chat_type, &sender_name, &pkt.text);
            let members = world
                .matching_rooms
                .get(room_id)
                .map(|r| r.all_members())
                .unwrap_or_default();
            for oid in members {
                helpers::send_to_player(world, oid, say.clone());
            }
        }
        ChatType::Clan => {
            // All members online hear it, except those who block the speaker.
            let clan_id = clan_of_or_zero(world, sender_oid);
            let Some(clan) = world.clans.get(&clan_id) else {
                helpers::send_message(world, client_id, "You are not in a clan.");
                return;
            };
            let members: Vec<i32> = clan.members.iter().map(|m| m.char_id).collect();
            if jail_refuses(world, client_id, sender_oid) {
                return;
            }
            let say = server_packets::creature_say(sender_oid, chat_type, &sender_name, &pkt.text);
            send_unless_blocked(world, members, sender_oid, &say);
        }
        ChatType::Alliance => {
            // All members online of all clans in the alliance hear it, even if they block
            // the speaker.
            let ally_id = world
                .clans
                .get(&clan_of_or_zero(world, sender_oid))
                .map_or(0, |c| c.ally_id);
            if ally_id == 0 {
                helpers::send_message(world, client_id, "You are not in an alliance.");
                return;
            }
            if jail_refuses(world, client_id, sender_oid) {
                return;
            }
            let say = server_packets::creature_say(sender_oid, chat_type, &sender_name, &pkt.text);
            for clan_id in super::super::clans::ally_clan_ids(world, ally_id) {
                super::super::clans::broadcast_to_clan(world, clan_id, &say);
            }
        }
        ChatType::HeroVoice => hero_voice(world, client_id, sender_oid, &sender_name, &pkt.text),
        // Server-sent only (ferry announcements / event announcements) or handled
        // before the match (petition consultation chat); a client never
        // legitimately originates these here, so drop them.
        ChatType::Boat
        | ChatType::Announcement
        | ChatType::PetitionPlayer
        | ChatType::PetitionGm => {}
    }
}

/// The right of game masters to ignore the limits of the chat.
const CHAT_CONDITIONS_ORDINAL: u8 = 8;

const TRADE_CHAT_MIN_LEVEL: i32 = 20;

/// The hero channel (`%`): the whole server hears it, and a hero can use it once every ten
/// seconds.
fn hero_voice(world: &mut World, client_id: u32, sender_oid: i32, sender_name: &str, text: &str) {
    let may_speak = world
        .objects
        .get_component::<Player>(&sender_oid)
        .is_some_and(|p| p.is_hero || p.can_override_cond(CHAT_CONDITIONS_ORDINAL));
    if !may_speak {
        helpers::send_message(world, client_id, "Only Heroes can enter the Hero channel.");
        return;
    }
    if !super::super::client::flood::gate(
        world,
        client_id,
        crate::config::flood_protector::FloodAction::HeroVoice,
    ) {
        helpers::send_message(
            world,
            client_id,
            "Action failed. Heroes are only able to speak in the global channel once every 10 seconds.",
        );
        return;
    }
    // Only the listener's list counts.
    let say = server_packets::creature_say(sender_oid, ChatType::HeroVoice, sender_name, text);
    let listeners: Vec<u32> = world
        .clients
        .iter()
        .filter(|(_, cs)| {
            let ClientSession::InGame(s) = cs else {
                return false;
            };
            !block_list::is_blocked(world, s.player_object_id(), sender_oid)
        })
        .map(|(&cid, _)| cid)
        .collect();
    for cid in listeners {
        helpers::send_to_client(world, cid, say.clone());
    }
}

/// Whether the player cannot use the channel because of being in jail (`JailDisableChat`).
/// Tells the player.
fn jail_refuses(world: &World, client_id: u32, sender_oid: i32) -> bool {
    let refused = world.cfg.general.jail_disable_chat
        && world
            .objects
            .get_component::<Player>(&sender_oid)
            .is_some_and(|p| p.jailed && !p.is_gm(&world.data));
    if refused {
        helpers::send_sm_bare_to_client(world, client_id, sm_ids::CHATTING_IS_CURRENTLY_PROHIBITED);
    }
    refused
}

fn send_unless_blocked(world: &World, listeners: Vec<i32>, sender_oid: i32, say: &[u8]) {
    for oid in listeners {
        if !block_list::is_blocked(world, oid, sender_oid) {
            helpers::send_to_player(world, oid, say.to_vec());
        }
    }
}

fn whisper(
    world: &World,
    client_id: u32,
    sender_oid: i32,
    sender_name: &str,
    target: Option<&str>,
    text: &str,
) {
    let Some(target) = target else {
        return;
    };
    if world
        .objects
        .get_component::<crate::model::components::player::AdminFlags>(&sender_oid)
        .is_some_and(|f| f.silence)
    {
        helpers::send_sm_bare_to_client(
            world,
            client_id,
            sm_ids::WHILE_BLOCKING_EVERYTHING_WHISPERING_IS_NOT_POSSIBLE,
        );
        return;
    }
    // Offline shops can also be found.
    let receiver = super::super::party::find_player_by_name(world, target)
        .map(|(_, oid)| oid)
        .or_else(|| {
            super::char_names::char_id_by_name(world, target)
                .filter(|&oid| super::super::commerce::offline_trade::is_offline_trader(world, oid))
        });
    let Some(receiver_oid) = receiver else {
        helpers::send_sm_bare_to_client(world, client_id, sm_ids::THAT_PLAYER_IS_NOT_ONLINE);
        return;
    };
    let Some(receiver_name) = world
        .objects
        .get_component::<Player>(&receiver_oid)
        .map(|p| p.name.clone())
    else {
        helpers::send_sm_bare_to_client(world, client_id, sm_ids::THAT_PLAYER_IS_NOT_ONLINE);
        return;
    };
    let sender_is_gm = world
        .objects
        .get_component::<Player>(&sender_oid)
        .is_some_and(|p| p.is_gm(&world.data));
    if world.cfg.general.jail_disable_chat
        && !sender_is_gm
        && world
            .objects
            .get_component::<Player>(&receiver_oid)
            .is_some_and(|p| p.jailed)
    {
        helpers::send_message(world, client_id, "Player is in jail.");
        return;
    }
    if super::super::moderation::punishment::is_chat_banned(world, receiver_oid) {
        helpers::send_sm_bare_to_client(
            world,
            client_id,
            sm_ids::THAT_PERSON_IS_IN_MESSAGE_REFUSAL_MODE,
        );
        return;
    }
    if super::super::commerce::offline_trade::is_offline_trader(world, receiver_oid) {
        helpers::send_message(world, client_id, "Player is in offline mode.");
        return;
    }
    if block_list::is_blocked(world, receiver_oid, sender_oid) {
        helpers::send_sm_bare_to_client(
            world,
            client_id,
            sm_ids::THAT_PERSON_IS_IN_MESSAGE_REFUSAL_MODE,
        );
        return;
    }
    helpers::send_to_player(
        world,
        receiver_oid,
        server_packets::creature_say(sender_oid, ChatType::Whisper, sender_name, text),
    );
    helpers::send_to_client(
        world,
        client_id,
        server_packets::creature_say(
            sender_oid,
            ChatType::Whisper,
            &format!("->{receiver_name}"),
            text,
        ),
    );
}

/// `SnoopQuit` (0xB4): a game master closes the window that shows another player's chat.
pub(crate) fn handle_snoop_quit(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(gm) = world.player_oid(client_id) else {
        return;
    };
    let mut r = commons::network::PacketReader::new(body);
    let Some(snooped) = r.read_i32() else {
        return;
    };
    if !world.objects.has_component::<Player>(&snooped) {
        return;
    }
    if let Some(target) = world.objects.get_component_mut::<Player>(&snooped) {
        target.snoop_listeners.retain(|&oid| oid != gm);
    }
    if let Some(p) = world.objects.get_component_mut::<Player>(&gm) {
        p.snooped.retain(|&oid| oid != snooped);
    }
}

/// Sends the message to all game masters who listen to this player (`//snoop`).
fn broadcast_snoop(
    world: &World,
    speaker: i32,
    chat_type: ChatType,
    speaker_name: &str,
    text: &str,
) {
    let listeners = match world.objects.get_component::<Player>(&speaker) {
        Some(p) if !p.snoop_listeners.is_empty() => p.snoop_listeners.clone(),
        _ => return,
    };
    let snoop = server_packets::snoop(speaker, speaker_name, chat_type, speaker_name, text);
    for gm in listeners {
        helpers::send_to_player(world, gm, snoop.clone());
    }
}

/// Reads the links to items in a message and remembers the items, so that others can open
/// them. Returns false if a link is broken or the player does not have the item.
fn parse_and_publish_item(world: &mut World, sender_oid: i32, text: &str) -> bool {
    let chars: Vec<char> = text.chars().collect();
    let Some(owned) = world
        .objects
        .get_component::<Inventory>(&sender_oid)
        .map(|inv| inv.items().iter().map(|i| i.object_id).collect::<Vec<_>>())
    else {
        return false;
    };

    let mut publish = Vec::new();
    let mut cursor = 0;
    while let Some(open) = find_char(&chars, ITEM_LINK_MARKER, cursor) {
        // Only the object id matters. The rest of the link is for the client.
        let Some(id_at) = find_str(&chars, "ID=", open) else {
            return false;
        };
        let digits_at = id_at + 3;
        let mut pos = digits_at;
        while pos < chars.len() && chars[pos].is_ascii_digit() {
            pos += 1;
        }
        let Ok(object_id) = chars[digits_at..pos]
            .iter()
            .collect::<String>()
            .parse::<i32>()
        else {
            return false;
        };
        if !owned.contains(&object_id) {
            warn!("Say2: object {sender_oid} tried to publish item {object_id} it does not own.");
            return false;
        }
        publish.push(object_id);

        let Some(close) = find_char(&chars, ITEM_LINK_MARKER, pos) else {
            warn!("Say2: object {sender_oid} sent an item link with no closing marker.");
            return false;
        };
        cursor = close + 1;
    }

    for object_id in publish {
        world.published_items.insert(object_id, sender_oid);
    }
    true
}

/// The next position of a character, counted in characters and not in bytes, because names
/// can have other letters than English ones.
fn find_char(chars: &[char], needle: char, from: usize) -> Option<usize> {
    chars[from.min(chars.len())..]
        .iter()
        .position(|&c| c == needle)
        .map(|i| i + from)
}

fn find_str(chars: &[char], needle: &str, from: usize) -> Option<usize> {
    let needle: Vec<char> = needle.chars().collect();
    if needle.is_empty() || chars.len() < needle.len() {
        return None;
    }
    (from..=chars.len() - needle.len()).find(|&i| chars[i..i + needle.len()] == needle[..])
}

/// The links to the items of a player stop working when the player leaves.
pub(crate) fn on_player_leave_world(world: &mut World, player_object_id: i32) {
    world
        .published_items
        .retain(|_, publisher| *publisher != player_object_id);
}

/// The item that `.deposit` gives and `.withdraw` takes.
const GOLDBAR_ITEM_ID: i32 = 3470;
/// Adena.
const ADENA_ITEM_ID: i32 = 57;

/// `.online`: tells how many players are online. Offline shops count too.
fn handle_voiced_online(world: &World, client_id: u32) {
    let count = world
        .clients
        .values()
        .filter(|cs| matches!(cs, ClientSession::InGame(_)))
        .count()
        + world.offline_traders.len();
    let text = if count > 1 {
        format!("There are {count} players online!")
    } else {
        "There is 1 player online!".to_string()
    };
    helpers::send_message(world, client_id, &text);
}

/// `.bank` explains the rate, `.deposit` turns adena into gold bars and `.withdraw` turns
/// them back.
fn handle_voiced_banking(world: &mut World, client_id: u32, player_oid: i32, command: &str) {
    let (adena, goldbars) = (world.cfg.banking.adena, world.cfg.banking.goldbars);
    match command {
        "bank" => {
            let text = format!(
                ".deposit ({adena} Adena = {goldbars} Goldbar) / \
                 .withdraw ({goldbars} Goldbar = {adena} Adena)"
            );
            helpers::send_message(world, client_id, &text);
        }
        "deposit" => {
            if inventory::count_of(world, player_oid, ADENA_ITEM_ID) < adena {
                let text = format!(
                    "You do not have enough Adena to convert to Goldbar(s), \
                     you need {adena} Adena."
                );
                helpers::send_message(world, client_id, &text);
                return;
            }
            inventory::take_items(world, client_id, player_oid, ADENA_ITEM_ID, adena);
            inventory::add_inventory_item(world, player_oid, GOLDBAR_ITEM_ID, goldbars);
            let text =
                format!("Thank you, you now have {goldbars} Goldbar(s), and {adena} less adena.");
            helpers::send_message(world, client_id, &text);
        }
        "withdraw" => {
            if inventory::count_of(world, player_oid, GOLDBAR_ITEM_ID) < goldbars {
                let text = format!("You do not have any Goldbars to turn into {adena} Adena.");
                helpers::send_message(world, client_id, &text);
                return;
            }
            inventory::take_items(world, client_id, player_oid, GOLDBAR_ITEM_ID, goldbars);
            inventory::add_inventory_item(world, player_oid, ADENA_ITEM_ID, adena);
            let text =
                format!("Thank you, you now have {adena} Adena, and {goldbars} less Goldbar(s).");
            helpers::send_message(world, client_id, &text);
        }
        _ => {}
    }
}

/// `.banchat`, `.unbanchat` and their other names. Only for those who may use the same
/// command with `//`. For everyone else nothing happens.
fn handle_voiced_chat_admin(
    world: &mut World,
    client_id: u32,
    sender_oid: i32,
    command: &str,
    rest: &str,
) {
    let access_level = world
        .objects
        .get_component::<Player>(&sender_oid)
        .map_or(0, |p| p.access_level);
    // The command `.banchat` needs the access right `admin_banchat`.
    if !world
        .data
        .admin
        .has_access(&format!("admin_{command}"), access_level)
    {
        return;
    }
    let args: Vec<&str> = rest.split_whitespace().skip(1).collect();
    match command {
        "banchat" | "chatban" => {
            super::super::admin::moderation::admin_ban_chat(world, client_id, sender_oid, &args)
        }
        _ => super::super::admin::moderation::admin_unban_chat(world, client_id, &args),
    }
}
