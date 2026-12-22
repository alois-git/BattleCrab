//! The Seven Signs dungeons: the necropolises (Seal of Avarice) and the
//! catacombs (Seal of Gnosis). CT_0 `DungeonGatekeeper`, the
//! `_isIn7sDungeon` checks of `Player`, `SevenSigns.teleLosingCabalFromDungeons`
//! and the summon check of `SummonRequestHolder`.

use crate::game_loop::helpers;
use crate::game_loop::npc::teleporter;
use crate::model::Player;
use crate::model::npc::Npc;
use crate::model::seven_signs::{Cabal, Period, Seal};
use crate::network::server_packets;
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

/// `DungeonGatekeeper.onBypassFeedback`: `necro <n>` and `cata <n>` enter,
/// `exit <n>` leaves, `goto <n>` moves inside; `<n>` is a location of the
/// gatekeeper's `OTHER` teleport list. Returns false for anything else.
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
    // Java's `Integer.parseInt` throws on a bad location: nothing happens.
    let Some(location) = location else {
        return true;
    };
    teleport(world, client_id, player, npc, location);
    if let Some(inside) = inside {
        set_in_dungeon(world, player, inside);
    }
    true
}

/// `DungeonGatekeeper.canEnter`: during the competition, any signed player;
/// afterwards, a signed player whose side holds the seal, or anyone signed
/// while nobody holds it; during the recruitment, everyone.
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
    helpers::send_to_client(
        world,
        client_id,
        server_packets::npc_html_message(npc, &html),
    );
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

/// `Player.onPlayerEnter`'s Seven Signs check.
pub(crate) fn on_enter_world(world: &mut World, player: i32) {
    if let Some(message) = must_leave(world, player) {
        send_to_town(world, player, message);
    }
}

/// `SevenSigns.teleLosingCabalFromDungeons`, at every period change.
///
/// Kept from CT_0: outside the results and the seal validation it sends out
/// the players who *have* signed up, the opposite of the login check (Java
/// tests the side for not being empty), with the "not signed" message. A
/// player with no row at all is sent out too.
pub(crate) fn send_losers_out(world: &mut World) {
    let players = super::online_players(world);
    let state = &world.seven_signs;
    let after_competition = state.is_seal_validation() || state.is_results();
    let winner = state.leading_cabal();
    let leaving: Vec<(i32, &'static str)> = players
        .into_iter()
        .filter(|&player| !helpers::is_gm(world, player) && is_in_dungeon(world, player))
        .filter_map(|player| {
            let row = world.seven_signs.players.get(&player);
            if after_competition {
                let on_winning_side = row.is_some_and(|r| r.cabal == winner);
                (!on_winning_side).then_some((player, SENT_OUT_FOR_VALIDATION))
            } else {
                let signed = row.is_some_and(|r| r.cabal != Cabal::None);
                (row.is_none() || signed).then_some((player, SENT_OUT_UNSIGNED))
            }
        })
        .collect();
    for (player, message) in leaving {
        send_to_town(world, player, message);
    }
}

/// `SummonRequestHolder.checkSummonTargetStatus`'s Seven Signs part: from
/// inside a dungeon, a player may only summon someone who could be there.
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
