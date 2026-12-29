//! The dungeons of the Seven Signs: the necropolises (Seal of Avarice) and the catacombs
//! (Seal of Gnosis), and who may be in them.

use crate::game_loop::helpers;
use crate::game_loop::helpers::send_npc_html;
use crate::game_loop::npc::teleporter;
use crate::model::Player;
use crate::model::npc::Npc;
use crate::model::seven_signs::{Cabal, Period, Seal};
use crate::world::World;

const SENT_OUT_FOR_VALIDATION: &str = "You have been teleported to the nearest town due to the beginning of the Seal Validation period.";
const SENT_OUT_UNSIGNED: &str =
    "You have been teleported to the nearest town because you have not signed for any cabal.";

pub(crate) fn is_in_dungeon(world: &World, player: i32) -> bool {
    world
        .objects
        .get_component::<Player>(&player)
        .is_some_and(|p| p.in_seven_signs_dungeon)
}

pub(crate) fn set_in_dungeon(world: &mut World, player: i32, inside: bool) {
    if let Some(p) = world.objects.get_component_mut::<Player>(&player) {
        p.in_seven_signs_dungeon = inside;
    }
}

fn is_gatekeeper(world: &World, npc: i32) -> bool {
    world
        .objects
        .get_component::<Npc>(&npc)
        .and_then(|n| n.template(world))
        .is_some_and(|t| t.type_name == "DungeonGatekeeper")
}

/// Handles the links of a gatekeeper: `necro <n>` and `cata <n>` to enter, `exit <n>` to
/// leave and `goto <n>` to move inside. The number is a place on its teleport list. Returns
/// false for anything else.
pub(crate) fn npc_bypass(
    world: &mut World,
    client_id: u32,
    player: i32,
    npc: i32,
    command: &str,
) -> bool {
    if !is_gatekeeper(world, npc) {
        return false;
    }
    let mut tokens = command.split_whitespace();
    let verb = tokens.next().unwrap_or("");
    let location = tokens.next().and_then(|t| t.parse::<usize>().ok());
    let feature = &world.cfg.feature;
    let entrance = if verb.starts_with("necro") {
        Some((
            Seal::Avarice,
            feature.seven_signs_open_necropolises,
            "necro_no.htm",
        ))
    } else if verb.starts_with("cata") {
        Some((
            Seal::Gnosis,
            feature.seven_signs_open_catacombs,
            "cata_no.htm",
        ))
    } else {
        None
    };
    helpers::send_action_failed(world, client_id);
    if let Some((seal, always_open, refusal)) = entrance {
        if !always_open && !can_enter(world, player, seal) {
            send_refusal(world, client_id, player, npc, refusal);
        } else if let Some(location) = location {
            teleport(world, client_id, player, npc, location);
            set_in_dungeon(world, player, true);
        }
        return true;
    }
    let inside = match verb {
        v if v.starts_with("exit") => Some(false),
        v if v.starts_with("goto") => None,
        _ => return false,
    };
    let Some(location) = location else {
        return true;
    };
    teleport(world, client_id, player, npc, location);
    if let Some(inside) = inside {
        set_in_dungeon(world, player, inside);
    }
    true
}

/// Who may enter. During the competition this is everyone who has signed up. Afterwards it
/// is the side that holds the seal, or everyone who signed up if nobody holds it. While
/// players sign up, everyone may enter.
pub(crate) fn can_enter(world: &World, player: i32, seal: Seal) -> bool {
    let state = &world.seven_signs;
    let player_cabal = state.player_cabal(player);
    match state.period {
        Period::Competition => player_cabal != Cabal::None,
        Period::Results | Period::SealValidation => {
            let owner = state.seal_owner(seal);
            player_cabal != Cabal::None && (owner == Cabal::None || player_cabal == owner)
        }
        Period::Recruiting => true,
    }
}

fn teleport(world: &mut World, client_id: u32, player: i32, npc: i32, location: usize) {
    teleporter::do_teleport(world, client_id, player, npc, "OTHER", Some(location));
    helpers::send_action_failed(world, client_id);
}

fn send_refusal(world: &World, client_id: u32, player: i32, npc: i32, file: &str) {
    let path = format!("{}data/html/seven_signs/{file}", world.data.root);
    let html = crate::data::htm_cache::read_htm_for(world, player, path).unwrap_or_default();
    send_npc_html(world, client_id, npc, &html);
}

/// Whether a player inside a dungeon has to leave it now: after the
/// competition, anyone not on the winning side; before, anyone unsigned.
fn must_leave(world: &World, player: i32) -> Option<&'static str> {
    if helpers::is_gm(world, player) || !is_in_dungeon(world, player) {
        return None;
    }
    let state = &world.seven_signs;
    let player_cabal = state.player_cabal(player);
    if state.is_seal_validation() || state.is_results() {
        (player_cabal != state.leading_cabal()).then_some(SENT_OUT_FOR_VALIDATION)
    } else {
        (player_cabal == Cabal::None).then_some(SENT_OUT_UNSIGNED)
    }
}

fn send_to_town(world: &mut World, player: i32, message: &str) {
    crate::game_loop::npc::bosses::common::send_to_town(world, player);
    set_in_dungeon(world, player, false);
    helpers::send_message_to_player(world, player, message);
}

pub(crate) fn on_enter_world(world: &mut World, player: i32) {
    if let Some(message) = must_leave(world, player) {
        send_to_town(world, player, message);
    }
}

/// Sends out the players who may not be in a dungeon, at every change of the period.
pub(crate) fn send_losers_out(world: &mut World) {
    for player in super::online_players(world) {
        if let Some(message) = must_leave(world, player) {
            send_to_town(world, player, message);
        }
    }
}

/// Whether a player in a dungeon cannot summon the target, because the target may not be
/// there.
pub(crate) fn blocks_summon(world: &World, summoner: i32, target: i32) -> bool {
    if !is_in_dungeon(world, summoner) {
        return false;
    }
    let state = &world.seven_signs;
    let target_cabal = state.player_cabal(target);
    if state.is_seal_validation() {
        target_cabal != state.leading_cabal()
    } else {
        target_cabal == Cabal::None
    }
}
