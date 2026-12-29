//! Which players can see each other and the NPCs. The world is divided into regions, and
//! everything in a player's own region or the eight around it is visible. When something
//! comes into view, the client gets the packet that describes it, and `DeleteObject` when
//! it goes out of view.

use crate::game_loop::combat::pvp;
use crate::game_loop::helpers::send_to_client;
use crate::game_loop::space::position::maybe_position;
use crate::model::components::space::{Movement, Position, RegionCell};
use crate::network::server_packets;
use crate::session::ClientSession;
use crate::world::{World, region_of, regions_adjacent};

use crate::game_loop::helpers::client_for_player;
use crate::game_loop::items::ground_items;
use crate::game_loop::net::broadcast;
use crate::game_loop::npc::doors;
use crate::game_loop::space::position::region_cell_of;

/// Tells the observer that the creature is walking. Without this it would stand still on
/// the observer's screen until its next move.
fn describe_state(world: &World, observer: &ClientSession, object_id: i32) {
    if let Some(Movement(m)) = world.objects.get_component::<Movement>(&object_id)
        && let Some(pos) = world.objects.get_component::<Position>(&object_id)
    {
        observer.send(server_packets::move_to_location(
            object_id, m.dest_x, m.dest_y, m.dest_z, pos.x, pos.y, pos.z,
        ));
    }
}

/// Sends the player's `CharInfo` again to everyone who can see the player. Needed for
/// changes that no smaller packet can show, for example new cubics.
pub(crate) fn refresh_char_info(world: &World, player_id: i32) {
    use crate::model::components::space::RegionCell;
    let Some(from) = world
        .objects
        .get_component::<RegionCell>(&player_id)
        .copied()
    else {
        return;
    };
    let Some(packet) = char_info_bytes(world, player_id) else {
        return;
    };
    for other_id in world.in_game_players_visible_from(from.0) {
        if other_id == player_id {
            continue;
        }
        let Some(cs) = world.clients.session_of_player(other_id) else {
            continue;
        };
        send_char_info_with(world, cs, player_id, &packet);
    }
}

/// Describes one player to another. An invisible game master is left out.
fn send_char_info(world: &World, observer: &ClientSession, player_id: i32) {
    let Some(packet) = char_info_bytes(world, player_id) else {
        return;
    };
    send_char_info_with(world, observer, player_id, &packet);
}

/// The `CharInfo` packet of a player. It is the same for everyone, so build it once when
/// several players need it. What depends on the viewer is in [`send_char_info_with`].
fn char_info_bytes(world: &World, player_id: i32) -> Option<bytes::Bytes> {
    let v = crate::model::PlayerView::of_world(world, player_id)?;
    Some(bytes::Bytes::from(server_packets::char_info(
        &v,
        &crate::game_loop::character::player_info::char_info_state(world, player_id),
    )))
}

/// Deliver a prebuilt [`char_info_bytes`] to one observer, with the parts that
/// genuinely differ per observer.
fn send_char_info_with(
    world: &World,
    observer: &ClientSession,
    player_id: i32,
    packet: &bytes::Bytes,
) {
    if world
        .objects
        .get_component::<crate::model::components::player::AdminFlags>(&player_id)
        .is_some_and(|f| f.hidden)
    {
        // Game masters with the right to see all players also see hidden ones.
        let sees_all = match observer {
            ClientSession::InGame(s) => world
                .objects
                .get_component::<crate::model::Player>(&s.player_object_id())
                .is_some_and(|p| {
                    p.can_override_cond(crate::game_loop::admin::SEE_ALL_PLAYERS_ORDINAL)
                }),
            _ => false,
        };
        if !sees_all {
            return;
        }
    }
    observer.send(packet.clone());
    // The player is on a boat.
    if let Some(v) = world
        .objects
        .get_component::<crate::model::boat::InVehicle>(&player_id)
    {
        observer.send(server_packets::get_on_vehicle(
            player_id,
            v.boat_object_id,
            v.seat_x,
            v.seat_y,
            v.seat_z,
        ));
    }
    // The player sits on a throne.
    if let Some(seat) = world
        .objects
        .get_component::<crate::model::components::player::ThroneSeat>(&player_id)
        && crate::game_loop::character::sit_stand::is_sitting(world, player_id)
    {
        observer.send(server_packets::chair_sit(player_id, seat.0));
    }
    // `CharInfo` does not say who is a clan leader. Without this packet the crown would be
    // missing.
    if let ClientSession::InGame(s) = observer {
        observer.send(pvp::sendinfo_relation_changed(
            world,
            player_id,
            s.player_object_id(),
        ));
    }
    describe_state(world, observer, player_id);
}

/// Describes a pet or servitor to a player. This packet also shows the name of the owner.
/// The owner is left out, because `PetInfo` was already sent.
fn send_summon_info(
    world: &World,
    session: &ClientSession,
    servitor_oid: i32,
    viewer_oid: i32,
) -> bool {
    use crate::model::components::summons::ServitorOf;
    let Some(link) = world
        .objects
        .get_component::<ServitorOf>(&servitor_oid)
        .copied()
    else {
        return false;
    };
    if link.owner_object_id == viewer_oid {
        return true; // the owner's view is the PetInfo one
    }
    if let Some(pkt) = crate::game_loop::servitor::lifetime::summon_info_packet(
        world,
        servitor_oid,
        viewer_oid,
        false,
        0,
    ) {
        session.send(pkt);
        describe_state(world, session, servitor_oid);
    }
    true
}

fn send_npc_info(world: &World, session: &ClientSession, npc_id: i32) {
    if let Some(pkt) = npc_info_bytes(world, npc_id) {
        session.send(pkt);
        describe_state(world, session, npc_id);
        if let Some(decoration) =
            crate::game_loop::npc::clan_hall::decoration_seen_with(world, npc_id)
        {
            session.send(decoration);
        }
    }
}

/// The `NpcInfo` packet of an NPC. It is the same for everyone, so build it once when
/// several players need it.
pub(crate) fn npc_info_bytes(world: &World, npc_id: i32) -> Option<bytes::Bytes> {
    let v = crate::model::npc::NpcView::of(&world.objects, npc_id)?;
    let t = v.npc.template(world)?;
    let live = npc_live_state(world, npc_id);
    Some(bytes::Bytes::from(server_packets::npc_info(
        &v,
        t,
        &world.cfg.npc,
        &world.cfg.champion,
        &live,
    )))
}

/// The changing part of the packet for an NPC, a pet or a servitor: visible effects,
/// fighting, dead, attack speeds, swimming and the clan crest.
pub(crate) fn npc_live_state(world: &World, object_id: i32) -> server_packets::NpcLiveState {
    let combat = world
        .objects
        .get_component::<crate::model::components::stats::CombatStats>(&object_id);
    let template = world
        .objects
        .get_component::<crate::model::npc::Npc>(&object_id)
        .and_then(|n| n.template(world));
    let (p_atk_spd, m_atk_spd) = match (combat, template) {
        (Some(c), _) => (c.p_atk_spd, c.m_atk_spd),
        (None, Some(t)) => (t.base_p_atk_spd, t.base_m_atk_spd),
        (None, None) => (0, 0),
    };
    let visuals = crate::game_loop::abnormal::visual_effects(world, object_id);
    server_packets::NpcLiveState {
        aves: crate::model::skill::abnormal::AveMasks::of(&visuals),
        clan: npc_clan_block(world, object_id)
            .map(|[clan, crest, _large, ally, ally_crest]| [clan, crest, ally, ally_crest]),
        in_combat: crate::game_loop::client::user_commands::in_combat(world, object_id),
        alike_dead: crate::game_loop::helpers::is_dead(world, object_id)
            || crate::game_loop::abnormal::flags_of(world, object_id)
                & crate::model::skill::effect_flag::FAKE_DEATH
                != 0,
        p_atk_spd,
        m_atk_spd,
        in_water: world
            .objects
            .get_component::<crate::model::components::stats::Speeds>(&object_id)
            .is_some_and(|s| s.swimming),
        invisible: false,
    }
}

/// The crest of the clan that owns the castle. Only shown by NPCs that are not monsters and
/// stand in a peace zone.
pub(crate) fn npc_clan_block(world: &World, npc_oid: i32) -> Option<[i32; 5]> {
    let npc = world
        .objects
        .get_component::<crate::model::npc::Npc>(&npc_oid)?;
    if npc.crest_clan_id == 0 {
        return None;
    }
    let t = npc.template(world)?;
    if t.is_monster() {
        return None;
    }
    // The stored zone flags only exist for players.
    let pos = world.objects.get_component::<Position>(&npc_oid)?;
    let in_peace = world
        .data
        .zone_data
        .zones_at(pos.x, pos.y, pos.z)
        .any(|z| z.kind == crate::data::zone_data::ZoneKind::Peace);
    if !in_peace {
        return None;
    }
    let clan = world.clans.get(&npc.crest_clan_id)?;
    Some([
        npc.crest_clan_id,
        clan.crest_id,
        clan.crest_large_id,
        clan.ally_id,
        clan.ally_crest_id,
    ])
}

/// The region cell a player is registered in (`None` once they're gone).
fn player_region(world: &World, object_id: i32) -> Option<(i32, i32)> {
    region_cell_of(world, object_id)
}

/// A player enters the world. The players nearby and the new one see each other, and the
/// new one sees the NPCs.
pub(crate) fn on_enter_world(world: &World, client_id: u32, object_id: i32) {
    let Some(my_region) = player_region(world, object_id) else {
        return;
    };
    let Some(my_session) = world.clients.get(&client_id) else {
        return;
    };
    let my_instance = crate::game_loop::helpers::instance_of(world, object_id);
    for cs in world.clients.values() {
        if let ClientSession::InGame(s) = cs {
            let other_id = s.player_object_id();
            if other_id == object_id {
                continue;
            }
            let Some(other_region) = player_region(world, other_id) else {
                continue;
            };
            if regions_adjacent(my_region, other_region)
                && crate::game_loop::helpers::instance_of(world, object_id)
                    == crate::game_loop::helpers::instance_of(world, other_id)
            {
                send_char_info(world, cs, object_id);
                send_char_info(world, my_session, other_id);
            }
        }
    }
    send_surroundings(world, my_session, object_id, my_region, my_instance);
}

/// `RequestRecordInfo`: the client wants the description of everything it can see again.
pub(crate) fn resend_visible_info(world: &World, client_id: u32, object_id: i32) {
    crate::game_loop::character::player_info::send_user_info(world, object_id);
    let Some(my_region) = player_region(world, object_id) else {
        return;
    };
    let Some(my_session) = world.clients.get(&client_id) else {
        return;
    };
    let my_instance = crate::game_loop::helpers::instance_of(world, object_id);
    for cs in world.clients.values() {
        if let ClientSession::InGame(s) = cs {
            let other_id = s.player_object_id();
            if other_id == object_id {
                continue;
            }
            if player_region(world, other_id).is_some_and(|r| regions_adjacent(my_region, r))
                && crate::game_loop::helpers::instance_of(world, other_id) == my_instance
            {
                send_char_info(world, my_session, other_id);
            }
        }
    }
    send_surroundings(world, my_session, object_id, my_region, my_instance);
}

/// Shows a player everything around except the other players who are online: offline shops,
/// NPCs, doors, static objects and items on the ground.
fn send_surroundings(
    world: &World,
    my_session: &ClientSession,
    object_id: i32,
    my_region: (i32, i32),
    my_instance: i32,
) {
    // Offline shops have no session, so the loop above misses them.
    for &trader_id in world.offline_traders.keys() {
        if trader_id == object_id {
            continue;
        }
        let Some(trader_region) = player_region(world, trader_id) else {
            continue;
        };
        if regions_adjacent(my_region, trader_region)
            && crate::game_loop::helpers::instance_of(world, trader_id) == my_instance
        {
            send_char_info(world, my_session, trader_id);
        }
    }
    for npc_id in world.npcs_visible_from(my_region) {
        // Only content sharing the player's instance is visible.
        if crate::game_loop::helpers::instance_of(world, npc_id) != my_instance {
            continue;
        }
        // A servitor takes the summon packet; everything else the NPC one.
        if send_summon_info(world, my_session, npc_id, object_id) {
            continue;
        }
        send_npc_info(world, my_session, npc_id);
    }
    for door_id in world.doors_visible_from(my_region) {
        if crate::game_loop::helpers::instance_of(world, door_id) != my_instance {
            continue;
        }
        doors::send_door_info(world, my_session, door_id);
    }
    for so_id in world.statics_visible_from(my_region) {
        if crate::game_loop::helpers::instance_of(world, so_id) != my_instance {
            continue;
        }
        send_static_object_info(world, my_session, so_id);
    }
    if my_instance == 0 {
        crate::game_loop::space::boats::send_boats_in_view(world, my_session, my_region);
    }
    for item_id in world.ground_items_visible_from(my_region) {
        if crate::game_loop::helpers::instance_of(world, item_id) != my_instance {
            continue;
        }
        if let Some(view) = ground_items::ground_item_view(world, item_id) {
            my_session.send(server_packets::spawn_item(&view));
        }
    }
}

fn send_static_object_info(world: &World, session: &ClientSession, object_id: i32) {
    if let Some(so) = world
        .objects
        .get_component::<crate::model::static_object::StaticObj>(&object_id)
    {
        session.send(server_packets::static_object_info(
            so.static_id,
            so.object_id,
        ));
    }
}

/// Updates the region of a player who has moved. If it changed, players who came into view
/// are shown to each other, and those who went out of view are removed. Must be called
/// after every change of the position.
pub(crate) fn update_region(world: &mut World, object_id: i32) {
    let Some(pos) = maybe_position(world, object_id) else {
        return;
    };
    let new = region_of(pos.x, pos.y);
    // `None` means that the region did not change.
    let Some(old) = world.set_player_region(object_id, new) else {
        return;
    };

    // Visibility deltas vs every other in-game player (client id included so
    // the send phase needs no per-player session scan).
    let mut deltas: Vec<(i32, u32, bool)> = Vec::new(); // (other_id, client_id, appeared)
    // Only players in the old or the new area can be affected.
    let mut seen: std::collections::HashSet<i32> = std::collections::HashSet::new();
    for other_id in world
        .in_game_players_visible_from(old)
        .chain(world.in_game_players_visible_from(new))
        .collect::<Vec<_>>()
    {
        if other_id == object_id || !seen.insert(other_id) {
            continue;
        }
        let Some(cid) = world.clients.client_of_player(other_id) else {
            continue;
        };
        let Some(other_region) = player_region(world, other_id) else {
            continue;
        };
        // Different instances never see each other, so the only delta a
        // region change can produce across instances is "still hidden".
        let same_instance = crate::game_loop::helpers::instance_of(world, object_id)
            == crate::game_loop::helpers::instance_of(world, other_id);
        let was = regions_adjacent(old, other_region) && same_instance;
        let now = regions_adjacent(new, other_region) && same_instance;
        if was != now {
            deltas.push((other_id, cid, now));
        }
    }
    // Drop the target first. Otherwise the client keeps it selected and marks it again when
    // it comes back.
    if let Some(target) = crate::game_loop::combat::target::current(world, object_id) {
        let target_region = region_cell_of(world, target);
        if target_region.is_some_and(|r| !regions_adjacent(new, r)) {
            crate::game_loop::combat::target::drop_target_notify(world, object_id);
        }
    }

    // Monsters that the player has left behind forget the player. If nobody else is on
    // their list, they calm down for about 25 seconds.
    let departed: Vec<i32> = world
        .npcs_visible_from(old)
        .into_iter()
        .filter(|npc_id| {
            world
                .objects
                .get_component::<RegionCell>(npc_id)
                .is_some_and(|r| !regions_adjacent(new, r.0))
        })
        .collect();
    for npc_oid in departed {
        crate::game_loop::npc::ai::on_forget_object(world, npc_oid, object_id);
    }

    // NPC deltas: NpcInfo for NPCs entering the 3×3 block, DeleteObject for
    // NPCs leaving it. The npc_regions index makes this a walk over the (at
    // most) 12 cells whose adjacency changed.
    let my_client = client_for_player(world, object_id);
    // The mover's instance is constant across a region change (instance moves go
    // through teleport, not here); so only its own instance's content appears.
    let my_instance = crate::game_loop::helpers::instance_of(world, object_id);
    if let Some(cs) = my_client.and_then(|cid| world.clients.get(&cid)) {
        for npc_id in world.npcs_visible_from(new) {
            let Some(npc_region) = world.objects.get_component::<RegionCell>(&npc_id) else {
                continue;
            };
            if !regions_adjacent(old, npc_region.0)
                && crate::game_loop::helpers::instance_of(world, npc_id) == my_instance
                && !send_summon_info(world, cs, npc_id, object_id)
            {
                send_npc_info(world, cs, npc_id);
            }
        }
        for npc_id in world.npcs_visible_from(old) {
            let Some(npc_region) = world.objects.get_component::<RegionCell>(&npc_id) else {
                continue;
            };
            if !regions_adjacent(new, npc_region.0) {
                cs.send(server_packets::delete_object(npc_id));
            }
        }
        // Door/static-object deltas, same shape as the NPC ones.
        for door_id in world.doors_visible_from(new) {
            let Some(door_region) = world.objects.get_component::<RegionCell>(&door_id) else {
                continue;
            };
            if !regions_adjacent(old, door_region.0)
                && crate::game_loop::helpers::instance_of(world, door_id) == my_instance
            {
                doors::send_door_info(world, cs, door_id);
            }
        }
        for door_id in world.doors_visible_from(old) {
            let Some(door_region) = world.objects.get_component::<RegionCell>(&door_id) else {
                continue;
            };
            if !regions_adjacent(new, door_region.0) {
                cs.send(server_packets::delete_object(door_id));
            }
        }
        for so_id in world.statics_visible_from(new) {
            let Some(so_region) = world.objects.get_component::<RegionCell>(&so_id) else {
                continue;
            };
            if !regions_adjacent(old, so_region.0)
                && crate::game_loop::helpers::instance_of(world, so_id) == my_instance
            {
                send_static_object_info(world, cs, so_id);
            }
        }
        for so_id in world.statics_visible_from(old) {
            let Some(so_region) = world.objects.get_component::<RegionCell>(&so_id) else {
                continue;
            };
            if !regions_adjacent(new, so_region.0) {
                cs.send(server_packets::delete_object(so_id));
            }
        }
        if my_instance == 0 {
            crate::game_loop::space::boats::send_boat_view_deltas(world, cs, old, new);
        }
        // Ground-item deltas, same shape (SpawnItem in / DeleteObject out).
        for item_id in world.ground_items_visible_from(new) {
            let Some(r) = world.objects.get_component::<RegionCell>(&item_id) else {
                continue;
            };
            if !regions_adjacent(old, r.0)
                && crate::game_loop::helpers::instance_of(world, item_id) == my_instance
                && let Some(view) = ground_items::ground_item_view(world, item_id)
            {
                cs.send(server_packets::spawn_item(&view));
            }
        }
        for item_id in world.ground_items_visible_from(old) {
            let Some(r) = world.objects.get_component::<RegionCell>(&item_id) else {
                continue;
            };
            if !regions_adjacent(new, r.0) {
                cs.send(server_packets::delete_object(item_id));
            }
        }
        // Offline shops have no session, so the loop above misses them. They never move, so
        // only this player's screen changes.
        for trader_id in world.players_visible_from(old) {
            if trader_id == object_id || !world.offline_traders.contains_key(&trader_id) {
                continue;
            }
            let Some(r) = world.objects.get_component::<RegionCell>(&trader_id) else {
                continue;
            };
            if !regions_adjacent(new, r.0) {
                cs.send(server_packets::delete_object(trader_id));
            }
        }
        for trader_id in world.players_visible_from(new) {
            if trader_id == object_id || !world.offline_traders.contains_key(&trader_id) {
                continue;
            }
            let Some(r) = world.objects.get_component::<RegionCell>(&trader_id) else {
                continue;
            };
            if !regions_adjacent(old, r.0)
                && crate::game_loop::helpers::instance_of(world, trader_id) == my_instance
            {
                send_char_info(world, cs, trader_id);
            }
        }
    }
    // The description of the player is the same for everyone, so it is built once, and only
    // if someone needs it.
    let mut mover_info: Option<bytes::Bytes> = None;
    for (other_id, other_client, appeared) in deltas {
        if appeared {
            if let Some(cs) = world.clients.get(&other_client) {
                let packet = match &mover_info {
                    Some(p) => Some(p),
                    None => {
                        mover_info = char_info_bytes(world, object_id);
                        mover_info.as_ref()
                    }
                };
                if let Some(packet) = packet {
                    send_char_info_with(world, cs, object_id, packet);
                }
            }
            if let Some(cs) = my_client.and_then(|cid| world.clients.get(&cid)) {
                send_char_info(world, cs, other_id);
            }
        } else {
            // The target must be dropped before `DeleteObject` is sent.
            drop_target_if_pointing_at(world, other_id, object_id);
            drop_target_if_pointing_at(world, object_id, other_id);
            send_to_client(
                world,
                other_client,
                server_packets::delete_object(object_id),
            );
            if let Some(cid) = my_client {
                send_to_client(world, cid, server_packets::delete_object(other_id));
            }
        }
    }
}

/// A player leaves the world and disappears for everyone nearby. Must be called before the
/// player is removed from `world.objects`.
pub(crate) fn on_leave_world(world: &mut World, object_id: i32) {
    let Some(region) = player_region(world, object_id) else {
        return;
    };
    let mut observers: Vec<(u32, i32)> = Vec::new();
    for (&cid, cs) in &world.clients {
        if let ClientSession::InGame(s) = cs {
            let other_id = s.player_object_id();
            if other_id == object_id {
                continue;
            }
            let Some(other_region) = player_region(world, other_id) else {
                continue;
            };
            if regions_adjacent(region, other_region) {
                observers.push((cid, other_id));
            }
        }
    }
    for (cid, other_id) in observers {
        drop_target_if_pointing_at(world, other_id, object_id);
        send_to_client(world, cid, server_packets::delete_object(object_id));
    }

    // The monsters nearby forget a player who leaves.
    for npc_oid in world.npcs_visible_from(region) {
        crate::game_loop::npc::ai::on_forget_object(world, npc_oid, object_id);
    }
}

/// Updates the region of an NPC that has moved, and shows or removes it for the players
/// nearby.
pub(crate) fn update_npc_region(world: &mut World, npc_object_id: i32) {
    let Some((new, old)) = world
        .objects
        .get_many_mut::<(&Position, &mut RegionCell)>(&npc_object_id)
        .map(|(pos, mut region)| {
            let new = region_of(pos.x, pos.y);
            let old = region.0;
            if new != old {
                region.0 = new;
            }
            (new, old)
        })
    else {
        return;
    };
    if new == old {
        return;
    }
    if let Some(ids) = world.npc_regions.get_mut(&old) {
        ids.retain(|&id| id != npc_object_id);
    }
    world
        .npc_regions
        .entry(new)
        .or_default()
        .push(npc_object_id);

    let npc_instance = crate::game_loop::helpers::instance_of(world, npc_object_id);
    let mut deltas: Vec<(u32, i32, bool)> = Vec::new(); // (client_id, player_id, appeared)
    // Only players in the old or the new area can be affected.
    let mut seen: std::collections::HashSet<i32> = std::collections::HashSet::new();
    for player_id in world
        .in_game_players_visible_from(old)
        .chain(world.in_game_players_visible_from(new))
    {
        if !seen.insert(player_id) {
            continue;
        }
        let Some(cid) = world.clients.client_of_player(player_id) else {
            continue;
        };
        let Some(player_region) = player_region(world, player_id) else {
            continue;
        };
        // A player only sees the NPC while sharing its instance.
        let same_instance =
            crate::game_loop::helpers::instance_of(world, player_id) == npc_instance;
        let was = regions_adjacent(old, player_region) && same_instance;
        let now = regions_adjacent(new, player_region) && same_instance;
        if was != now {
            deltas.push((cid, player_id, now));
        }
    }
    // The description is the same for everyone, so it is built once.
    let info: Option<bytes::Bytes> = deltas
        .iter()
        .any(|&(_, _, appeared)| appeared)
        .then(|| npc_info_bytes(world, npc_object_id))
        .flatten();
    for (cid, player_id, appeared) in deltas {
        if appeared {
            if let (Some(cs), Some(pkt)) = (world.clients.get(&cid), info.as_ref()) {
                cs.send(pkt.clone());
                describe_state(world, cs, npc_object_id);
            }
        } else {
            drop_target_if_pointing_at(world, player_id, npc_object_id);
            send_to_client(world, cid, server_packets::delete_object(npc_object_id));
        }
    }
}

/// Moves everything by one tick, then updates the regions of whatever has moved.
pub(crate) fn movement_tick(world: &mut World) {
    // Debug builds check here that every player is registered in the right region.
    #[cfg(debug_assertions)]
    world.debug_check_player_regions();

    let outcome = crate::model::movement::tick(world);
    // Everyone else is still in the same region.
    for id in &outcome.moved_players {
        update_region(world, *id);
        // This only does something after 100 units.
        crate::game_loop::space::zones::revalidate_zone(world, *id, false);
    }
    for id in outcome.moved_npcs {
        update_npc_region(world, id);
    }
    super::falling::add_descents(world, &outcome.player_descents);
    for id in outcome.stopped_by_door {
        crate::game_loop::skills::effects::end_walk(world, id);
    }
    // A creature that has arrived decides at once what to do next. A monster that has
    // reached its target can therefore attack without a delay.
    for id in &outcome.arrived {
        // The player pressed "sit" while walking.
        if world
            .objects
            .has_component::<crate::model::components::player::SitOnArrival>(id)
        {
            crate::game_loop::character::sit_stand::on_player_arrived(world, *id);
            continue;
        }
        let Some(ai) = world
            .objects
            .get_component_mut::<crate::model::npc::NpcAi>(id)
        else {
            continue; // players run their own AI, not `AttackableAI`
        };
        if ai.intention == crate::model::npc::NpcIntention::MoveTo {
            ai.intention = crate::model::npc::NpcIntention::Active;
        }
        // A creature that is casting does nothing here.
        let casting = world
            .objects
            .has_component::<crate::model::components::combat::Casting>(id);
        crate::game_loop::npc::ai::on_npc_arrived(world, *id);
        if !casting {
            crate::game_loop::quests::notify_move_finished(world, *id);
        }
    }
    // The client only knows the next point of the way, so every new part must be sent.
    for id in outcome.route_advanced {
        let Some(Movement(m)) = world.objects.get_component::<Movement>(&id) else {
            continue;
        };
        let pkt = server_packets::move_to_location(
            id, m.dest_x, m.dest_y, m.dest_z, m.start_x, m.start_y, m.start_z,
        );
        broadcast::broadcast_including_self(world, id, &pkt);
    }
}

/// Drops the player's target if it is this object. Otherwise the client would keep
/// something selected that it cannot see.
fn drop_target_if_pointing_at(world: &mut World, viewer: i32, object_id: i32) {
    if crate::game_loop::combat::target::current(world, viewer) == Some(object_id) {
        crate::game_loop::combat::target::drop_target_notify(world, viewer);
    }
}

// Moved from helpers.
/// All living players and NPCs in the same region or one of the eight around it, without
/// the origin itself. Neither the distance nor the line of sight is checked.
pub(crate) fn visible_creatures(world: &mut World, origin_object_id: i32) -> Vec<i32> {
    use crate::model::components::stats::Vitals;
    let Some(origin) = region_cell_of(world, origin_object_id) else {
        return Vec::new();
    };
    let mut out: Vec<i32> = world
        .players_visible_from(origin)
        .chain(world.npcs_visible_from(origin))
        .filter(|&oid| {
            oid != origin_object_id
                && world
                    .objects
                    .get_component::<Vitals>(&oid)
                    .is_some_and(|v| !v.dead)
        })
        .collect();
    // Sorted, so that tests with a fixed roll always choose the same creature.
    out.sort_unstable();
    out
}
