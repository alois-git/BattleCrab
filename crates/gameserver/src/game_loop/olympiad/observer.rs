//! Observer mode (spectating): the match list, enter/leave observer and the
//! spectator flags.

use super::matches::{STADIUMS, olympiad_user_info};
use crate::game_loop::helpers::send_to_client;
use crate::game_loop::helpers::{send_npc_html, send_sm_bare_to_client};
use crate::game_loop::party::LeaveType;
use crate::game_loop::space::position::pos_of;
use crate::model::components::player::{AdminFlags, OlympiadObserver};
use crate::model::components::social::PartyRef;
use crate::model::olympiad::OlympiadMatch;
use crate::network::server_packets::{self as sp, sm_ids};
use crate::world::World;
/// The ongoing match at arena `arena` (its index), if any.
fn arena_match(world: &World, arena: i32) -> Option<&OlympiadMatch> {
    world
        .olympiad
        .matches
        .iter()
        .find(|m| m.arena as i32 == arena)
}

/// CT_0 `Olympiad.sendMatchList` (`RequestOlympiadMatchList`): Interlude has
/// no match-list packet, so the arena picker is `olympiad_observe2.htm` with
/// each arena's `%stateN%` / `%playersN%` filled in.
pub(crate) fn send_match_list(world: &World, client_id: u32) {
    let Some(player) = world.player_oid(client_id) else {
        return;
    };
    let Some(mut html) = crate::data::htm_cache::read_htm_for(
        world,
        player,
        format!(
            "{}data/html/olympiad/olympiad_observe2.htm",
            world.data.root
        ),
    ) else {
        return;
    };
    for i in 0..STADIUMS.len() as i32 {
        let arena_id = i + 1;
        let (state, players) = match arena_match(world, i) {
            // `getMatchList` lists the matches whose fighters are in the
            // stadium; "Playing" once their fight is on.
            Some(m) if m.in_arena => (if m.started { "Playing" } else { "Standby" }, m.title()),
            _ => ("Initial State", "&nbsp;".to_string()),
        };
        html = html
            .replace(&format!("%state{arena_id}%"), state)
            .replace(&format!("%players{arena_id}%"), &players);
    }
    send_npc_html(world, client_id, 0, &html);
}

/// CT_0 `Olympiad.addSpectator` + `handleSpectatorEnter`: put the viewer in
/// the stadium as a hidden spectator, switching stadiums if already watching
/// one (`bypassChangeArena`).
pub(crate) fn enter_observer(world: &mut World, client_id: u32, player_oid: i32, arena: i32) {
    let Some(&(x, y, z)) = usize::try_from(arena).ok().and_then(|a| STADIUMS.get(a)) else {
        return;
    };
    if !world.olympiad.in_comp_period {
        send_sm_bare_to_client(
            world,
            client_id,
            sm_ids::THE_GRAND_OLYMPIAD_GAMES_ARE_NOT_CURRENTLY_IN_PROGRESS,
        );
        return;
    }
    if world.olympiad.is_registered(player_oid) || world.olympiad.is_in_competition(player_oid) {
        send_sm_bare_to_client(
            world,
            client_id,
            sm_ids::YOU_MAY_NOT_OBSERVE_A_GRAND_OLYMPIAD_GAMES_MATCH_WHILE_YOU_ARE_ON_THE_WAITING_LIST,
        );
        return;
    }
    if world
        .objects
        .get_component::<crate::model::Player>(&player_oid)
        .is_some_and(|p| p.registered_on_event)
    {
        send_sm_bare_to_client(
            world,
            client_id,
            sm_ids::YOU_HAVE_ALREADY_BEEN_REGISTERED_IN_A_WAITING_LIST_OF_AN_EVENT,
        );
        return;
    }
    // On first entry, remember where to return to (Java `setLastLocation`);
    // a switch tells the client the old stadium's match is over for it.
    let already = world.objects.has_component::<OlympiadObserver>(&player_oid);
    if !already {
        begin_observing(world, client_id, player_oid, arena, (x, y, z));
    } else {
        send_to_client(world, client_id, sp::ex_olympiad_match_end());
        if let Some(o) = world
            .objects
            .get_component_mut::<OlympiadObserver>(&player_oid)
        {
            o.arena = arena;
        }
    }
    crate::game_loop::death::teleport_player(world, player_oid, x, y, z);
    send_to_client(
        world,
        client_id,
        sp::ex_olympiad_mode(sp::olympiad_mode::SPECTATOR),
    );
    // The observer mode makes the spectator invulnerable and invisible.
    set_observer_flags(world, player_oid, (true, true));
    // `handleSpectatorEnter`: show both fighters if their fight is on.
    if let Some(m) = arena_match(world, arena).filter(|m| m.started).cloned() {
        for (oid, side) in [(m.player_a, 1), (m.player_b, 2)] {
            if let Some(pkt) = olympiad_user_info(world, oid, side) {
                send_to_client(world, client_id, pkt);
            }
        }
    }
}

/// Remember the spectator's place and flags, and leave everything behind that
/// could take part in the match.
fn begin_observing(
    world: &mut World,
    client_id: u32,
    player_oid: i32,
    arena: i32,
    stadium: (i32, i32, i32),
) {
    let return_pos = pos_of(world, player_oid).unwrap_or(stadium);
    let flags = world
        .objects
        .get_component::<AdminFlags>(&player_oid)
        .copied()
        .unwrap_or_default();
    let summons = [
        crate::game_loop::servitor::servitor_of(world, player_oid),
        crate::game_loop::servitor::pet_of(world, player_oid),
    ];
    for summon in summons.into_iter().flatten() {
        crate::game_loop::servitor::unsummon_summon(world, player_oid, summon);
    }
    if let Some(party) = world
        .objects
        .get_component::<PartyRef>(&player_oid)
        .map(|r| r.0)
    {
        crate::game_loop::party::remove_party_member(world, party, player_oid, LeaveType::Left);
    }
    crate::game_loop::character::sit_stand::stand_up(world, player_oid);
    crate::game_loop::combat::target::set_target(world, client_id, player_oid, None);
    world.objects.add_components(
        &player_oid,
        OlympiadObserver {
            return_pos,
            arena,
            was_invul: flags.invul,
            was_hidden: flags.hidden,
        },
    );
}

fn set_observer_flags(world: &mut World, player_oid: i32, (is_invul, is_hidden): (bool, bool)) {
    crate::game_loop::helpers::update_admin_flags(world, player_oid, |f| {
        f.invul = is_invul;
        f.hidden = is_hidden;
    });
}

/// Java `RequestOlympiadObserverEnd` → `Player.leaveOlympiadObserverMode`:
/// teleport the spectator back and drop the observer state.
pub(crate) fn leave_observer(world: &mut World, client_id: u32, player_oid: i32) {
    let Some(observer) = world
        .objects
        .get_component::<OlympiadObserver>(&player_oid)
        .copied()
    else {
        return;
    };
    world
        .objects
        .remove_component::<OlympiadObserver>(&player_oid);
    set_observer_flags(world, player_oid, (observer.was_invul, observer.was_hidden));
    send_to_client(
        world,
        client_id,
        sp::ex_olympiad_mode(sp::olympiad_mode::NONE),
    );
    let (x, y, z) = observer.return_pos;
    // `exitOlympiadObserverMode` → `teleToLocation(_lastLoc, true)`: the
    // return is one of Java's four scattering teleports.
    crate::game_loop::death::teleport_player_scattered(world, player_oid, x, y, z);
}

/// Whether the player is currently spectating a match.
pub(crate) fn is_observing(world: &World, player_oid: i32) -> bool {
    world.objects.has_component::<OlympiadObserver>(&player_oid)
}
