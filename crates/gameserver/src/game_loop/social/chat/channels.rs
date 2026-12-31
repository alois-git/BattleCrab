//! Who hears a message, for each channel of the chat.

use super::block_list;
use crate::config::general::ChatScope;
use crate::enums::ChatType;
use crate::game_loop::clans::{self, clan_of_or_zero};
use crate::game_loop::helpers;
use crate::game_loop::party::{self, command_channel};
use crate::game_loop::{commerce::offline_trade, moderation::punishment};
use crate::model::Player;
use crate::model::components::player::AdminFlags;
use crate::model::components::space::{Position, RegionCell};
use crate::network::server_packets::{self, SmParam, sm_ids};
use crate::session::ClientSession;
use crate::world::{World, regions_adjacent};

const GENERAL_CHAT_RANGE: f64 = 1250.0;

/// The right of game masters to ignore the limits of the chat.
const CHAT_CONDITIONS_ORDINAL: u8 = 8;

const TRADE_CHAT_MIN_LEVEL: i32 = 20;

/// A message that has passed the general checks of the chat.
pub(super) struct ChatLine<'a> {
    pub client_id: u32,
    pub sender_oid: i32,
    pub sender_name: &'a str,
    pub chat_type: ChatType,
    pub text: &'a str,
}

impl ChatLine<'_> {
    fn packet(&self) -> Vec<u8> {
        server_packets::creature_say(self.sender_oid, self.chat_type, self.sender_name, self.text)
    }
}

pub(super) fn say(world: &mut World, line: &ChatLine<'_>, whisper_target: Option<&str>) {
    match line.chat_type {
        ChatType::General => say_nearby(world, line),
        ChatType::Shout | ChatType::Trade => shout_or_trade(world, line),
        ChatType::Whisper => whisper(world, line, whisper_target),
        ChatType::Party => say_to_party(world, line),
        ChatType::PartyroomCommander | ChatType::PartyroomAll => {
            say_to_command_channel(world, line)
        }
        ChatType::PartyMatchRoom => say_to_party_room(world, line),
        ChatType::Clan => say_to_clan(world, line),
        ChatType::Alliance => say_to_alliance(world, line),
        ChatType::HeroVoice => say_as_hero(world, line),
        // Server-sent only (ferry announcements / event announcements) or handled
        // before the match (petition consultation chat); a client never
        // legitimately originates these here, so drop them.
        ChatType::Boat
        | ChatType::Announcement
        | ChatType::CriticalAnnouncement
        | ChatType::PetitionPlayer
        | ChatType::PetitionGm => {}
    }
}

/// Everyone near the speaker hears it, and the speaker too.
fn say_nearby(world: &World, line: &ChatLine<'_>) {
    let say = line.packet();
    let Some(from_pos) = world.objects.get_component::<Position>(&line.sender_oid) else {
        return;
    };
    let Some(&RegionCell(from_region)) =
        world.objects.get_component::<RegionCell>(&line.sender_oid)
    else {
        return;
    };
    let is_near = |oid: i32| {
        world
            .objects
            .get_component::<RegionCell>(&oid)
            .is_some_and(|&RegionCell(region)| regions_adjacent(from_region, region))
            && world
                .objects
                .get_component::<Position>(&oid)
                .is_some_and(|pos| from_pos.distance_2d(pos) <= GENERAL_CHAT_RANGE)
    };
    for cs in world.clients.values() {
        let ClientSession::InGame(s) = cs else {
            continue;
        };
        let listener = s.player_object_id();
        // Only the listener's list counts.
        let hears = listener == line.sender_oid
            || (!block_list::is_blocked(world, listener, line.sender_oid) && is_near(listener));
        if hears {
            cs.send(say.clone());
        }
    }
}

/// `GlobalChat` and `TradeChat` decide who hears the message: the region, the whole server
/// or nobody. With `gm` only game masters can use the channel, and only in their region.
///
/// Players are in the same region if they are in the same region of the map. All places
/// without a region count as one.
fn shout_or_trade(world: &World, line: &ChatLine<'_>) {
    let is_trade = line.chat_type == ChatType::Trade;
    let sender = helpers::player(world, line.sender_oid);
    if is_trade && sender.is_some_and(|p| p.level < TRADE_CHAT_MIN_LEVEL) {
        helpers::send_message(
            world,
            line.client_id,
            "Players can use Trade chat after Lv. 20.",
        );
        return;
    }
    let scope = if is_trade {
        world.cfg.general.trade_chat
    } else {
        world.cfg.general.global_chat
    };
    let is_server_wide = match scope {
        ChatScope::Global => true,
        ChatScope::Region => false,
        ChatScope::GmOnly
            if sender.is_some_and(|p| p.can_override_cond(CHAT_CONDITIONS_ORDINAL)) =>
        {
            false
        }
        ChatScope::GmOnly | ChatScope::Off => return,
    };

    let say = line.packet();
    let region_name_at = |pos: &Position| {
        world
            .data
            .map_region
            .region_at(pos.x, pos.y)
            .map(|r| r.name.as_str())
    };
    let Some(from_pos) = world.objects.get_component::<Position>(&line.sender_oid) else {
        return;
    };
    let from_region = region_name_at(from_pos);
    for cs in world.clients.values() {
        let ClientSession::InGame(s) = cs else {
            continue;
        };
        let listener = s.player_object_id();
        // When shouting, a block in either direction counts. In the trade channel
        // only the listener's list counts.
        if block_list::is_blocked(world, listener, line.sender_oid)
            || (!is_trade && block_list::is_blocked(world, line.sender_oid, listener))
        {
            continue;
        }
        let Some(listener_pos) = world.objects.get_component::<Position>(&listener) else {
            continue;
        };
        if is_server_wide || region_name_at(listener_pos) == from_region {
            cs.send(say.clone());
        }
    }
}

fn whisper(world: &World, line: &ChatLine<'_>, target: Option<&str>) {
    let &ChatLine {
        client_id,
        sender_oid,
        ..
    } = line;
    let Some(target) = target else {
        return;
    };
    let refuse = |message_id| helpers::send_sm_bare_to_client(world, client_id, message_id);

    if world
        .objects
        .get_component::<AdminFlags>(&sender_oid)
        .is_some_and(|f| f.silence)
    {
        refuse(sm_ids::WHILE_BLOCKING_EVERYTHING_WHISPERING_IS_NOT_POSSIBLE);
        return;
    }
    let Some((receiver_oid, receiver)) = whisper_receiver(world, target) else {
        refuse(sm_ids::THAT_PLAYER_IS_NOT_ONLINE);
        return;
    };
    if offline_trade::is_offline_trader(world, receiver_oid) {
        helpers::send_message(world, client_id, "Player is in offline mode.");
        return;
    }
    let refusal = if helpers::is_gm(world, sender_oid) {
        None
    } else if block_list::is_blocking_everyone(world, receiver_oid) {
        Some(sm_ids::S1_IS_BLOCKING_EVERYTHING)
    } else if block_list::is_in_block_list(world, receiver_oid, sender_oid) {
        Some(sm_ids::S1_HAS_PLACED_YOU_ON_HIS_HER_IGNORE_LIST_2)
    } else {
        None
    };
    if let Some(message_id) = refusal {
        let receiver_name = [SmParam::PlayerName(receiver.name.clone())];
        helpers::send_sm_to_client(world, client_id, message_id, &receiver_name);
    } else {
        helpers::send_to_player(world, receiver_oid, line.packet());
        let echo = ChatLine {
            sender_name: &format!("->{}", receiver.name),
            ..*line
        };
        helpers::send_to_client(world, client_id, echo.packet());
    }
    // The receiver can read the message, but not answer it.
    let is_in_silent_jail = world.cfg.general.jail_disable_chat && receiver.jailed;
    if is_in_silent_jail || punishment::is_chat_banned(world, receiver_oid) {
        refuse(sm_ids::THE_TARGET_IS_CURRENTLY_BANNED_FROM_CHATTING);
    }
}

/// The player with this name. Offline shops can also be found.
fn whisper_receiver<'a>(world: &'a World, name: &str) -> Option<(i32, &'a Player)> {
    let receiver_oid = party::find_player_by_name(world, name)
        .map(|(_, oid)| oid)
        .or_else(|| {
            crate::game_loop::social::char_names::char_id_by_name(world, name)
                .filter(|&oid| offline_trade::is_offline_trader(world, oid))
        })?;
    let receiver = helpers::player(world, receiver_oid)?;
    Some((receiver_oid, receiver))
}

/// All members hear it, except those who block the speaker.
fn say_to_party(world: &World, line: &ChatLine<'_>) {
    let Some(members) = party::party_members(world, line.sender_oid) else {
        helpers::send_message(world, line.client_id, "You are not in a party.");
        return;
    };
    if jail_refuses(world, line) {
        return;
    }
    send_unless_blocked(world, members, line);
}

/// Only the leader of the command channel may use the commander chat, which everyone in the
/// channel hears. The other chat is for the party leaders among themselves.
fn say_to_command_channel(world: &World, line: &ChatLine<'_>) {
    let speaker = line.sender_oid;
    let refuse = |message_id| helpers::send_sm_bare_to_client(world, line.client_id, message_id);
    let party_id = command_channel::party_id_of(world, speaker);
    let party = party_id.and_then(|id| world.parties.get(&id));
    let leads_party = party.is_some_and(|p| p.is_leader(speaker));
    let channel_id = party_id.and_then(|id| command_channel::cc_id_of_party(world, id));
    let channel = channel_id.and_then(|id| world.command_channels.get(&id));

    let is_command = line.chat_type == ChatType::PartyroomCommander;
    if is_command && !channel.is_some_and(|c| c.is_leader(speaker)) {
        refuse(if leads_party {
            sm_ids::ONLY_THE_CREATOR_OF_A_CHANNEL_CAN_ISSUE_A_GLOBAL_COMMAND
        } else {
            sm_ids::YOU_DO_NOT_HAVE_THE_AUTHORITY_TO_USE_THE_COMMAND_CHANNEL
        });
        return;
    }
    if !leads_party {
        refuse(sm_ids::YOU_DO_NOT_HAVE_THE_AUTHORITY_TO_USE_THE_COMMAND_CHANNEL);
        return;
    }
    let Some(channel) = channel else {
        return;
    };
    if jail_refuses(world, line) {
        return;
    }
    let mut listeners: Vec<i32> = Vec::new();
    for party in channel
        .parties
        .iter()
        .filter_map(|id| world.parties.get(id))
    {
        if is_command {
            listeners.extend(&party.members);
        } else {
            listeners.push(party.leader());
        }
    }
    send_unless_blocked(world, listeners, line);
}

/// Everyone in the speaker's party room hears it.
fn say_to_party_room(world: &World, line: &ChatLine<'_>) {
    let Some(room_id) = world.matching_rooms.room_id_of(line.sender_oid) else {
        return;
    };
    if jail_refuses(world, line) {
        return;
    }
    let say = line.packet();
    let members = world
        .matching_rooms
        .get(room_id)
        .map(|r| r.all_members())
        .unwrap_or_default();
    for oid in members {
        helpers::send_to_player(world, oid, say.clone());
    }
}

/// All members online hear it, except those who block the speaker.
fn say_to_clan(world: &World, line: &ChatLine<'_>) {
    let Some(clan) = world.clans.get(&clan_of_or_zero(world, line.sender_oid)) else {
        helpers::send_message(world, line.client_id, "You are not in a clan.");
        return;
    };
    if jail_refuses(world, line) {
        return;
    }
    let members = clan.members.iter().map(|m| m.char_id).collect();
    send_unless_blocked(world, members, line);
}

/// All members online of all clans in the alliance hear it, even if they block the speaker.
fn say_to_alliance(world: &World, line: &ChatLine<'_>) {
    let ally_id = world
        .clans
        .get(&clan_of_or_zero(world, line.sender_oid))
        .map_or(0, |c| c.ally_id);
    if ally_id == 0 {
        helpers::send_message(world, line.client_id, "You are not in an alliance.");
        return;
    }
    if jail_refuses(world, line) {
        return;
    }
    let say = line.packet();
    for clan_id in clans::ally_clan_ids(world, ally_id) {
        clans::broadcast_to_clan(world, clan_id, &say);
    }
}

/// The hero channel (`%`): the whole server hears it, and a hero can use it once every ten
/// seconds.
fn say_as_hero(world: &mut World, line: &ChatLine<'_>) {
    let &ChatLine {
        client_id,
        sender_oid,
        ..
    } = line;
    let may_speak = world
        .objects
        .get_component::<Player>(&sender_oid)
        .is_some_and(|p| p.is_hero || p.can_override_cond(CHAT_CONDITIONS_ORDINAL));
    if !may_speak {
        helpers::send_message(world, client_id, "Only Heroes can enter the Hero channel.");
        return;
    }
    if !crate::game_loop::client::flood::gate(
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
    let say = line.packet();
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
fn jail_refuses(world: &World, line: &ChatLine<'_>) -> bool {
    let refused = world.cfg.general.jail_disable_chat
        && helpers::player(world, line.sender_oid)
            .is_some_and(|p| p.jailed && !p.is_gm(&world.data));
    if refused {
        helpers::send_sm_bare_to_client(
            world,
            line.client_id,
            sm_ids::CHATTING_IS_CURRENTLY_PROHIBITED,
        );
    }
    refused
}

fn send_unless_blocked(world: &World, listeners: Vec<i32>, line: &ChatLine<'_>) {
    let say = line.packet();
    for oid in listeners {
        if !block_list::is_blocked(world, oid, line.sender_oid) {
            helpers::send_to_player(world, oid, say.clone());
        }
    }
}
