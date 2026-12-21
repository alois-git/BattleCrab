//! CT_0 `entity/actor/instance/Doorman` and `CastleDoorman`: gate keepers whose
//! pages (`html/doorman/`) open and close doors and carry the owner through a
//! gate.

use super::{npc_template, teleporter};
use crate::data::htm_cache::read_htm_for_client;
use crate::game_loop::clans;
use crate::game_loop::helpers::{send_action_failed, send_to_client};
use crate::game_loop::npc::doors::set_door_by_id;
use crate::game_loop::siege;
use crate::game_loop::space::position::maybe_position;
use crate::model::clan::CS_OPEN_DOOR;
use crate::network::server_packets;
use crate::world::World;

/// The castle doormen that guard a siegable clan hall.
/// TODO(clanhall-siege): the hall's owner may use them; until the halls can be
/// won nobody owns one.
const HALL_DOORMEN: [i32; 10] = [
    35417, 35418, 35433, 35434, 35435, 35436, 35601, 35602, 35641, 35642,
];

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Plain,
    Castle,
}

fn kind_of(world: &World, npc: i32) -> Option<Kind> {
    match npc_template(world, npc)?.type_name.as_str() {
        "Doorman" => Some(Kind::Plain),
        "CastleDoorman" => Some(Kind::Castle),
        _ => None,
    }
}

pub(crate) fn is_doorman(world: &World, npc: i32) -> bool {
    kind_of(world, npc).is_some()
}

fn castle_of(world: &World, npc: i32) -> Option<i32> {
    let pos = maybe_position(world, npc)?;
    world.data.zone_data.nearest_castle_at(pos.x, pos.y, pos.z)
}

/// `isOwnerClan`: anyone for a plain doorman; for a castle doorman, a member of
/// the owning clan with the right to open its gates.
fn obeys(world: &World, npc: i32, player: i32) -> bool {
    match kind_of(world, npc) {
        Some(Kind::Plain) => true,
        Some(Kind::Castle) => {
            let guards_hall =
                npc_template(world, npc).is_some_and(|t| HALL_DOORMEN.contains(&t.id));
            let owner = castle_of(world, npc).and_then(|id| siege::owner_clan_id_opt(world, id));
            !guards_hall
                && clans::clan_and_privs(world, player).is_some_and(|(clan_id, privs)| {
                    owner == Some(clan_id)
                        && world
                            .clans
                            .get(&clan_id)
                            .is_some_and(|c| c.has_privilege(player, privs, CS_OPEN_DOOR))
                })
        }
        None => false,
    }
}

fn is_under_siege(world: &World, npc: i32) -> bool {
    kind_of(world, npc) == Some(Kind::Castle)
        && castle_of(world, npc)
            .and_then(|id| world.sieges.get(&id))
            .is_some_and(|s| s.in_progress)
}

fn page(world: &World, client_id: u32, npc: i32, suffix: &str) -> Option<String> {
    let npc_id = npc_template(world, npc)?.id;
    let path = format!("{}data/html/doorman/{npc_id}{suffix}.htm", world.data.root);
    read_htm_for_client(world, client_id, path)
}

fn send_page(world: &World, client_id: u32, npc: i32, suffix: &str) {
    send_action_failed(world, client_id);
    let html = page(world, client_id, npc, suffix)
        .unwrap_or_else(|| "<html><body>My Text is missing:<br></body></html>".to_string())
        .replace("%objectId%", &npc.to_string());
    send_to_client(world, client_id, server_packets::npc_html_message(npc, &html));
}

/// `showChatWindow(player)`, whatever page number is asked for.
pub(crate) fn show_chat_window(world: &World, client_id: u32, player: i32, npc: i32) {
    let suffix = if obeys(world, npc, player) { "" } else { "-no" };
    send_page(world, client_id, npc, suffix);
}

/// `onBypassFeedback`: `open_doors <group>, <door>, …`, `close_doors …` and
/// `tele <location>`.
///
/// Only a command on the doorman's own page is obeyed. CT_0 gets this from
/// accepting only links it has sent, which this port does not check; without
/// it a forged packet could open any door.
pub(crate) fn handle_bypass(
    world: &mut World,
    client_id: u32,
    player: i32,
    npc: i32,
    command: &str,
) {
    let link = format!("npc_%objectId%_{command}\"");
    let is_offered = page(world, client_id, npc, "").is_some_and(|html| html.contains(&link));
    if !is_offered || !obeys(world, npc, player) {
        return;
    }
    let (verb, args) = command.split_once(' ').unwrap_or((command, ""));
    match verb {
        "tele" => {
            let location = args.trim().parse().ok();
            teleporter::do_teleport(world, client_id, player, npc, "OTHER", location);
        }
        "open_doors" | "close_doors" if is_under_siege(world, npc) => {
            send_page(world, client_id, npc, "-busy");
        }
        "open_doors" | "close_doors" => {
            let doors = args.split([',', ' ']).filter(|t| !t.is_empty()).skip(1);
            for door_id in doors.filter_map(|t| t.parse().ok()) {
                if guards_door(world, npc, door_id) {
                    set_door_by_id(world, door_id, verb == "open_doors");
                }
            }
        }
        _ => {}
    }
}

/// `Castle.openCloseDoor` only moves the castle's own doors.
fn guards_door(world: &World, npc: i32, door_id: i32) -> bool {
    kind_of(world, npc) == Some(Kind::Plain)
        || world.data.door_data.get(door_id).is_some_and(|d| {
            let castle = world.data.zone_data.nearest_castle_at(d.x, d.y, d.z);
            castle.is_some() && castle == castle_of(world, npc)
        })
}
