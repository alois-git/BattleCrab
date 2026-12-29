//! Unicast send and system-message helpers.

use super::client_for_player;
use crate::model;
use crate::model::Player;
use crate::network::server_packets;
use crate::session::ClientSession;
use crate::world::World;
/// Sends a packet to a client.
pub(crate) fn send_to_client(world: &World, client_id: u32, packet: Vec<u8>) {
    if let Some(&opcode) = packet.first() {
        crate::game_loop::client::dispatch::log_server_packet(world, opcode);
    }
    if let Some(cs) = world.clients.get(&client_id) {
        cs.send(packet);
    }
}

/// Sends a packet to a player, if online. Use [`send_to_client`] if you already have the
/// client id.
pub(crate) fn send_to_player(world: &World, player_object_id: i32, packet: Vec<u8>) {
    if let Some(cid) = client_for_player(world, player_object_id) {
        send_to_client(world, cid, packet);
    }
}
/// `SystemMessage` to a connected client. Pass `&[]` for a message with no
/// substitution parameters.
pub(crate) fn send_sm_to_client(
    world: &World,
    client_id: u32,
    message_id: i16,
    params: &[server_packets::SmParam],
) {
    send_to_client(
        world,
        client_id,
        server_packets::system_message_with(message_id, params),
    );
}

/// Sends a system message to a player, found by object id.
pub(crate) fn send_sm_to_player(
    world: &World,
    player_object_id: i32,
    message_id: i16,
    params: &[server_packets::SmParam],
) {
    send_to_player(
        world,
        player_object_id,
        server_packets::system_message_with(message_id, params),
    );
}

/// Sends a system message without parameters.
pub(crate) fn send_sm_bare_to_client(world: &World, client_id: u32, message_id: i16) {
    send_sm_to_client(world, client_id, message_id, &[]);
}

/// Sends a system message without parameters to a player, found by object id.
pub(crate) fn send_sm_bare_to_player(world: &World, player_object_id: i32, message_id: i16) {
    send_sm_to_player(world, player_object_id, message_id, &[]);
}

/// Sends free text, which appears as a system message in the chat window.
pub(crate) fn send_message(world: &World, client_id: u32, text: &str) {
    send_sm_to_client(
        world,
        client_id,
        server_packets::sm_ids::S1_2,
        &[server_packets::SmParam::Text(text.to_string())],
    );
}

/// [`send_message`] by the object id of the player.
pub(crate) fn send_message_to_player(world: &World, player_object_id: i32, text: &str) {
    send_sm_to_player(
        world,
        player_object_id,
        server_packets::sm_ids::S1_2,
        &[server_packets::SmParam::Text(text.to_string())],
    );
}

/// Shows an announcement to every player online.
pub(crate) fn announce_to_all_online(world: &World, text: &str) {
    let packet = server_packets::creature_say(0, crate::enums::ChatType::Announcement, "", text);
    world.broadcast_to_all_online(&packet);
}

/// Builds the list of all skills of a player, including those from the clan and from items.
/// `None` if this is not a player in the world.
pub(crate) fn skill_list_packet(world: &World, object_id: i32) -> Option<Vec<u8>> {
    use crate::model::components::skills::{ClanSkills, OptionSkills, SkillBook, SkillEnchants};
    let book = world.objects.get_component::<SkillBook>(&object_id)?;
    let empty = ClanSkills::default();
    let clan = world
        .objects
        .get_component::<ClanSkills>(&object_id)
        .unwrap_or(&empty);
    let mut options = world
        .objects
        .get_component::<OptionSkills>(&object_id)
        .cloned()
        .unwrap_or_default();
    if let Some(strife) = world
        .objects
        .get_component::<crate::model::components::skills::SealOfStrifeSkill>(&object_id)
    {
        options.0.entry(strife.0).or_insert(1);
    }
    let no_enchants = SkillEnchants::default();
    let enchants = world
        .objects
        .get_component::<SkillEnchants>(&object_id)
        .unwrap_or(&no_enchants);
    Some(crate::network::enter_world::skill_list(
        book,
        enchants,
        clan,
        &options,
        &world.data,
    ))
}

/// Updates the status icons of the player, such as the grade penalty and the blocked chat.
pub(crate) fn send_etc_status_update(world: &World, client_id: u32, object_id: i32) {
    use crate::model::components::player::AdminFlags;
    use crate::model::components::stats::ExpertisePenalty;
    let ep = world
        .objects
        .get_component::<ExpertisePenalty>(&object_id)
        .copied()
        .unwrap_or_default();
    // The icon for blocked chat appears if the player refuses messages, is banned from chat
    // or is silenced.
    let silence = world
        .objects
        .get_component::<AdminFlags>(&object_id)
        .is_some_and(|f| f.silence)
        || crate::game_loop::moderation::punishment::is_chat_banned(world, object_id);
    let charges = world
        .objects
        .get_component::<Player>(&object_id)
        .map_or(0, |p| p.charges);
    let wp = world
        .objects
        .get_component::<model::components::stats::WeightPenalty>(&object_id)
        .map_or(0, |w| w.level);
    let death_penalty = crate::game_loop::combat::death::death_penalty::level(world, object_id);
    if let Some(cs) = world.clients.get(&client_id) {
        cs.send(crate::network::enter_world::etc_status_update(
            charges,
            wp,
            ep.weapon,
            ep.armor,
            silence,
            crate::game_loop::combat::death::charm_of_courage::is_active(world, object_id),
            death_penalty,
        ));
    }
}

/// Saves the player, removes the character from the world and closes the connection.
pub(crate) fn disconnect_player(world: &mut World, target: i32) {
    let Some(tcid) = client_for_player(world, target) else {
        return;
    };
    if let Some(ClientSession::InGame(session)) = world.clients.remove(&tcid) {
        crate::game_loop::net::store_and_remove_player(world, target);
        session.send(server_packets::leave_world());
    }
}

/// Closes the connection of a client in any state. A character in the world is saved and
/// removed first.
pub(crate) fn kick_client(world: &mut World, client_id: u32) {
    match world.player_oid(client_id) {
        Some(oid) => disconnect_player(world, oid),
        None => {
            if let Some(session) = world.clients.remove(&client_id) {
                session.send(server_packets::leave_world());
            }
        }
    }
}
/// Tells the client that its action was refused.
///
/// Every handler that refuses an action must send this. The client waits for an answer
/// after each action, and until then the player cannot click anything else.
/// [`send_sm_and_action_failed`] also tells the reason.
pub(crate) fn send_action_failed(world: &World, client_id: u32) {
    send_to_client(world, client_id, server_packets::action_failed());
}

/// Tells a client that its request was refused.
pub(crate) fn send_sm_and_action_failed(
    world: &World,
    client_id: u32,
    message_id: i16,
    params: &[server_packets::SmParam],
) {
    if let Some(cs) = world.clients.get(&client_id) {
        cs.send(server_packets::system_message_with(message_id, params));
        cs.send(server_packets::action_failed());
    }
}
