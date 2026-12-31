//! The chat: all channels, the commands that start with a dot, and links to items.

use crate::enums::ChatType;
use crate::game_loop::character::inventory;
use crate::game_loop::helpers;
use crate::model::Player;
use crate::model::inventory::Inventory;
use crate::network::client_packets as cp;
use crate::network::server_packets::{self, sm_ids};
use crate::session::ClientSession;
use crate::world::World;
use commons::audit;
use serde_json::json;
use tracing::warn;

pub mod block_list;
mod channels;

use channels::ChatLine;

/// The most characters in one message.
const MAX_CHAT_LENGTH: usize = 105;

/// The limit for a message with a link to an item, because the link itself is long.
const MAX_CHAT_LENGTH_WITH_ITEM_LINK: usize = 500;

/// The client puts this character before and after a link to an item. A link looks like
/// `\x08\tType=1\tID=268501230\tColor=0\tUnderline=0\tTitle=Squire's Sword\x08`.
const ITEM_LINK_MARKER: char = '\u{8}';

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
    if length_limit_refuses(world, client_id, sender_oid, &pkt.text)
        || walker_protection_refuses(world, sender_oid, chat_type, &pkt.text)
        || cursed_weapon_refuses(world, client_id, sender_oid, chat_type)
        || chat_ban_refuses(world, client_id, sender_oid, chat_type, &pkt.text)
        || minimum_level_refuses(world, client_id, sender_oid, chat_type)
        || jail_refuses_public_chat(world, client_id, sender_oid, chat_type)
        || unseen_speaker_is_refused(world, client_id, sender_oid, chat_type)
    {
        return;
    }

    // A message in a petition only goes to the two who take part in it.
    if matches!(chat_type, ChatType::PetitionPlayer | ChatType::PetitionGm) {
        super::super::moderation::petition::send_active_petition_message(
            world, sender_oid, &pkt.text,
        );
        return;
    }

    let Some(sender_name) = helpers::player_name(world, sender_oid) else {
        return;
    };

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

    if chat_type == ChatType::General
        && let Some(command_line) = pkt.text.strip_prefix('.')
        && run_voiced_command(world, client_id, sender_oid, command_line)
    {
        return;
    }

    // A message with a link to an item that the player does not have is dropped.
    if has_item_link(&pkt.text) && !parse_and_publish_item(world, sender_oid, &pkt.text) {
        return;
    }

    // The filter comes last, so the links above are read from the original text.
    if let Some(filtered) = world.cfg.chat_filter.filter(&pkt.text) {
        pkt.text = filtered;
    }

    let line = ChatLine {
        client_id,
        sender_oid,
        sender_name: &sender_name,
        chat_type,
        text: &pkt.text,
    };
    channels::say(world, &line, pkt.target.as_deref());
}

fn has_item_link(text: &str) -> bool {
    text.contains(ITEM_LINK_MARKER)
}

/// Whether the message is too long. Game masters have no limit.
/// A spectator or a hidden game master cannot use the public channels. The spectator of an
/// Olympiad match can still talk and shout.
fn unseen_speaker_is_refused(
    world: &World,
    client_id: u32,
    speaker: i32,
    chat_type: ChatType,
) -> bool {
    let is_talk = matches!(chat_type, ChatType::General | ChatType::Shout);
    if !is_talk && !matches!(chat_type, ChatType::Trade | ChatType::HeroVoice) {
        return false;
    }
    let watches_olympiad = crate::game_loop::olympiad::is_observing(world, speaker);
    let message_id = if crate::game_loop::space::observation::is_observing(world, speaker) {
        sm_ids::YOU_CANNOT_CHAT_LOCALLY_WHILE_OBSERVING
    } else if (watches_olympiad && !is_talk)
        || crate::game_loop::combat::pvp::is_invisible_gm(world, speaker)
    {
        sm_ids::YOU_MAY_NOT_CHAT_WHILE_YOU_ARE_INVISIBLE
    } else {
        return false;
    };
    helpers::send_sm_bare_to_client(world, client_id, message_id);
    true
}

fn length_limit_refuses(world: &World, client_id: u32, sender_oid: i32, text: &str) -> bool {
    let limit = if has_item_link(text) {
        MAX_CHAT_LENGTH_WITH_ITEM_LINK
    } else {
        MAX_CHAT_LENGTH
    };
    let refused = text.chars().count() > limit && !helpers::is_gm(world, sender_oid);
    if refused {
        helpers::send_sm_bare_to_client(world, client_id, sm_ids::WHEN_A_USER_S_KEYBOARD_INPUT_EXCEEDS_A_CERTAIN_CUMULATIVE_SCORE_A_CHAT_BAN_WILL_BE_APPLIED_THIS_IS_DONE_TO_DISCOURAGE_SPAMMING_PLEASE_AVOID_POSTING_THE_SAME_MESSAGE_MULTIPLE_TIMES_DURING_A_SHORT_PERIOD);
    }
    refused
}

/// With `L2WalkerProtection` a whisper that starts with a command of the L2Walker bot is
/// punished.
fn walker_protection_refuses(
    world: &mut World,
    sender_oid: i32,
    chat_type: ChatType,
    text: &str,
) -> bool {
    let refused = world.cfg.custom_misc.walker_protection
        && chat_type == ChatType::Whisper
        && crate::config::custom_misc::WALKER_COMMAND_LIST
            .iter()
            .any(|c| text.starts_with(c));
    if refused {
        super::super::moderation::punishment::illegal_action(
            world,
            sender_oid,
            &format!("Client Emulator Detect: player {sender_oid} using L2Walker."),
        );
    }
    refused
}

/// The holder of a cursed weapon cannot shout or use the trade channel.
fn cursed_weapon_refuses(
    world: &World,
    client_id: u32,
    sender_oid: i32,
    chat_type: ChatType,
) -> bool {
    let refused = matches!(chat_type, ChatType::Trade | ChatType::Shout)
        && helpers::player(world, sender_oid).is_some_and(|p| p.cursed_weapon_equipped_id != 0);
    if refused {
        helpers::send_message(
            world,
            client_id,
            "Shout and trade chatting cannot be used while possessing a cursed weapon.",
        );
    }
    refused
}

/// A chat-banned player can only use `.` commands. They are told so on the channels of
/// `BanChatChannels`; on any other channel the line is dropped silently.
fn chat_ban_refuses(
    world: &World,
    client_id: u32,
    sender_oid: i32,
    chat_type: ChatType,
    text: &str,
) -> bool {
    let refused = !text.starts_with('.')
        && super::super::moderation::punishment::is_chat_banned(world, sender_oid);
    if refused && world.cfg.chat_filter.ban_chat_channels.contains(&chat_type) {
        helpers::send_sm_bare_to_client(world, client_id, sm_ids::CHATTING_IS_CURRENTLY_PROHIBITED);
    }
    refused
}

/// `MinimumChatLevel` applies to the general channel and to shouting, but not to whispers.
fn minimum_level_refuses(
    world: &World,
    client_id: u32,
    sender_oid: i32,
    chat_type: ChatType,
) -> bool {
    let label = match chat_type {
        ChatType::General => "use general chat",
        ChatType::Shout => "Shout",
        _ => return false,
    };
    let minimum_level = world.cfg.general.minimum_chat_level;
    let refused = helpers::player(world, sender_oid)
        .is_some_and(|p| p.level < minimum_level && !p.is_gm(&world.data));
    if refused {
        let line = format!("Players can {label} after Lv. {minimum_level}.");
        helpers::send_message(world, client_id, &line);
    }
    refused
}

/// With `JailDisableChat` a jailed player cannot whisper, shout, trade or use the hero
/// channel. The channels of groups check the jail themselves.
fn jail_refuses_public_chat(
    world: &World,
    client_id: u32,
    sender_oid: i32,
    chat_type: ChatType,
) -> bool {
    let refused = world.cfg.general.jail_disable_chat
        && matches!(
            chat_type,
            ChatType::Whisper | ChatType::Shout | ChatType::Trade | ChatType::HeroVoice
        )
        && helpers::player(world, sender_oid).is_some_and(|p| p.jailed);
    if refused {
        helpers::send_message(
            world,
            client_id,
            "You can not chat with players outside of the jail.",
        );
    }
    refused
}

/// Runs a command that starts with a dot, which others do not see. Returns false for text
/// that is no command, or whose command is switched off in the settings. It is then said
/// like any other message.
fn run_voiced_command(
    world: &mut World,
    client_id: u32,
    sender_oid: i32,
    command_line: &str,
) -> bool {
    use super::super::{automation, commerce};

    let mut words = command_line.split_whitespace();
    let command = words.next().unwrap_or("");
    match command {
        "offline" => commerce::offline_trade::handle_voiced_offline(world, client_id),
        "online" if world.cfg.custom_misc.online_command => handle_voiced_online(world, client_id),
        "bank" | "deposit" | "withdraw" if world.cfg.banking.enabled => {
            handle_voiced_banking(world, client_id, sender_oid, command);
        }
        "play" | "playskills" | "playitems" | "playpotion" if world.cfg.auto_play.enabled => {
            let args: Vec<&str> = words.collect();
            automation::play::handle_voiced(world, client_id, sender_oid, command, &args);
        }
        "apon" | "apoff" | "potionon" | "potionoff" if world.cfg.auto_potions.enabled => {
            automation::potions::handle_voiced(world, client_id, sender_oid, command);
        }
        "sellbuff" | "sellbuffs" if world.cfg.sell_buffs.enabled => {
            commerce::sell_buffs::send_sell_menu(world, client_id, sender_oid);
        }
        "banchat" | "chatban" | "unbanchat" | "chatunban" if world.cfg.custom_npc.chat_admin => {
            handle_voiced_chat_admin(world, client_id, sender_oid, command, command_line);
        }
        _ => return false,
    }
    true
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
