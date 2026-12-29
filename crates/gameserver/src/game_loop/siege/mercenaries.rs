//! The mercenaries of a castle. Between sieges the owner's clan buys tickets and
//! puts them on the ground where it wants a defender to stand. The mercenary
//! takes the ticket's place when the siege starts, so every siege needs new
//! tickets.

use crate::data::mercenary_tickets::MercenaryTicket;
use crate::db::DbCommand;
use crate::game_loop::character::inventory;
use crate::game_loop::helpers::{send_sm_and_action_failed, send_to_client};
use crate::game_loop::items::ground_items::{self, DropSource};
use crate::game_loop::seven_signs::castles::refusal_of_mercenary_ticket;
use crate::game_loop::space::position;
use crate::model::Player;
use crate::model::siege::{Mercenary, SiegeSpawn};
use crate::network::server_packets::{self, SmParam, sm_ids};
use crate::world::World;

/// `ConfirmDlg.addTime(15000)` — the prompt auto-declines after 15 s.
const CONFIRM_TIMEOUT_MS: i32 = 15_000;

/// The mercenary appears a little above its ticket.
const SPAWN_HEIGHT: i32 = 20;

/// The player is asked to confirm. The ticket is used up only after a yes.
pub(crate) fn use_ticket(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    item_object_id: i32,
    item_id: i32,
) {
    let ticket = match postable_ticket(world, object_id, item_id) {
        Ok(ticket) => ticket,
        Err(message_id) => {
            send_sm_and_action_failed(world, client_id, message_id, &[]);
            return;
        }
    };

    // A second ticket used before the first is answered replaces it.
    if let Some(p) = world.objects.get_component_mut::<Player>(&object_id) {
        p.pending_mercenary_ticket = Some(item_object_id);
    }
    send_to_client(
        world,
        client_id,
        server_packets::confirm_dlg_with(
            sm_ids::PLACE_S1_IN_THE_CURRENT_LOCATION_AND_DIRECTION_DO_YOU_WISH_TO_CONTINUE as i32,
            &[SmParam::NpcName(ticket.npc_id)],
            CONFIRM_TIMEOUT_MS,
            0,
        ),
    );
}

/// `MercTicket.onPlayerDlgAnswer` — the confirmation came back.
///
/// Returns whether this handler claimed the answer, so the shared `DlgAnswer`
/// dispatch can fall through to its other claimants.
pub(crate) fn handle_confirm(world: &mut World, object_id: i32, accepted: bool) -> bool {
    let Some(item_object_id) = world
        .objects
        .get_component_mut::<Player>(&object_id)
        .and_then(|p| p.pending_mercenary_ticket.take())
    else {
        return false;
    };
    if !accepted {
        return true;
    }
    let Some(item_id) = inventory::item_id_of(world, object_id, item_object_id) else {
        return true;
    };
    // Much can change in the seconds before the answer: the siege may have
    // started, or somebody else may have posted a mercenary here.
    let ticket = match postable_ticket(world, object_id, item_id) {
        Ok(ticket) => ticket,
        Err(message_id) => {
            if let Some(client_id) = crate::game_loop::helpers::client_for_player(world, object_id)
            {
                send_sm_and_action_failed(world, client_id, message_id, &[]);
            }
            return true;
        }
    };
    let Some(pos) = position::maybe_position(world, object_id) else {
        return true;
    };
    let castle_id = ticket.castle_id;

    let spot = SiegeSpawn {
        npc_id: ticket.npc_id,
        x: pos.x,
        y: pos.y,
        z: pos.z,
        heading: pos.heading,
    };
    let _ = world.db.send(DbCommand::AddHiredSiegeGuard {
        castle_id,
        npc_id: spot.npc_id,
        x: spot.x,
        y: spot.y,
        z: spot.z,
        heading: spot.heading,
    });
    put_ticket_down(world, castle_id, item_id, spot);

    // `player.destroyItem("Consume", item.getObjectId(), 1, null, false)`.
    let changes = crate::game_loop::items::destroy_item_by_id(world, object_id, item_id, 1);
    if !changes.is_empty() {
        inventory::send_inventory_update(world, object_id, changes);
    }
    true
}

/// The ticket, if the player may post its mercenary where they stand. Otherwise
/// the message that says why not.
fn postable_ticket(world: &World, object_id: i32, item_id: i32) -> Result<MercenaryTicket, i16> {
    let pos = position::maybe_position(world, object_id)
        .ok_or(sm_ids::MERCENARIES_CANNOT_BE_POSITIONED_HERE)?;
    let castle_id = world
        .data
        .zone_data
        .siege_castle_at(pos.x, pos.y, pos.z)
        .filter(|&castle_id| may_post_mercenaries(world, object_id, castle_id))
        .ok_or(sm_ids::YOU_DO_NOT_HAVE_THE_AUTHORITY_TO_POSITION_MERCENARIES)?;
    let ticket = *world
        .data
        .mercenary_tickets
        .of_castle(castle_id, item_id)
        .ok_or(sm_ids::MERCENARIES_CANNOT_BE_POSITIONED_HERE)?;
    if world.sieges.get(&castle_id).is_some_and(|s| s.in_progress) {
        return Err(sm_ids::YOU_CANNOT_POSITION_MERCENARIES_DURING_A_SIEGE);
    }
    if let Some(message_id) = refusal_of_mercenary_ticket(world, &ticket) {
        return Err(message_id);
    }
    if has_all_posted(world, &ticket) {
        return Err(sm_ids::THIS_MERCENARY_CANNOT_BE_POSITIONED_ANYMORE);
    }
    if too_close_to_another_ticket(world, pos.x, pos.y, pos.z) {
        return Err(sm_ids::POSITIONING_CANNOT_BE_DONE_HERE_BECAUSE_THE_DISTANCE_BETWEEN_MERCENARIES_IS_TOO_SHORT);
    }
    Ok(ticket)
}

fn may_post_mercenaries(world: &World, object_id: i32, castle_id: i32) -> bool {
    let clan_id = crate::game_loop::clans::clan_of_or_zero(world, object_id);
    clan_id != 0
        && super::owner_clan_id_opt(world, castle_id) == Some(clan_id)
        && crate::game_loop::clans::has_clan_privilege(
            world,
            object_id,
            crate::model::clan::CS_MERCENARIES,
        )
}

/// The tickets of the saved postings lie on the ground again after a restart.
pub(crate) fn restore_postings(world: &mut World, postings: Vec<(i32, SiegeSpawn)>) {
    for (castle_id, spot) in postings {
        let ticket = world
            .data
            .mercenary_tickets
            .posting_npc(castle_id, spot.npc_id)
            .copied();
        match ticket {
            Some(ticket) => put_ticket_down(world, castle_id, ticket.item_id, spot),
            None => tracing::warn!(
                "No ticket of castle {castle_id} posts the mercenary {}.",
                spot.npc_id
            ),
        }
    }
}

fn put_ticket_down(world: &mut World, castle_id: i32, item_id: i32, spot: SiegeSpawn) {
    let ticket_oid = ground_items::spawn_ground_item(
        world,
        item_id,
        1,
        0,
        spot.x,
        spot.y,
        spot.z,
        0,
        DropSource::PostedMercenary,
    );
    world
        .mercenaries
        .entry(castle_id)
        .or_default()
        .push(Mercenary {
            item_id,
            spot,
            ticket_oid,
        });
}

fn too_close_to_another_ticket(world: &World, x: i32, y: i32, z: i32) -> bool {
    world.mercenaries.values().flatten().any(|posted| {
        let spacing = world.data.mercenary_tickets.spacing_of(posted.item_id);
        let (dx, dy, dz) = (
            f64::from(posted.spot.x - x),
            f64::from(posted.spot.y - y),
            f64::from(posted.spot.z - z),
        );
        (dx * dx + dy * dy + dz * dz).sqrt() < f64::from(spacing)
    })
}

fn has_all_posted(world: &World, ticket: &MercenaryTicket) -> bool {
    let posted = world
        .mercenaries
        .get(&ticket.castle_id)
        .into_iter()
        .flatten()
        .filter(|m| m.item_id == ticket.item_id)
        .count();
    posted >= ticket.max_posted as usize
}

/// Whoever picks the ticket up takes the mercenary back.
pub(crate) fn cancel_posting(world: &mut World, ticket_oid: i32) {
    for postings in world.mercenaries.values_mut() {
        let Some(index) = postings.iter().position(|m| m.ticket_oid == ticket_oid) else {
            continue;
        };
        let spot = postings.remove(index).spot;
        let _ = world.db.send(DbCommand::RemoveHiredSiegeGuard {
            npc_id: spot.npc_id,
            x: spot.x,
            y: spot.y,
            z: spot.z,
        });
        return;
    }
}

pub(crate) fn is_posted_ticket(world: &World, item_oid: i32) -> bool {
    world
        .mercenaries
        .values()
        .flatten()
        .any(|m| m.ticket_oid == item_oid)
}

/// The siege starts: the tickets disappear and the mercenaries stand up. The
/// siege remembers them, because they must survive a restart.
pub(super) fn use_up_tickets(world: &mut World, castle_id: i32) {
    let mercenaries = remove_tickets_from_ground(world, castle_id)
        .into_iter()
        .map(|posted| SiegeSpawn {
            z: posted.spot.z + SPAWN_HEIGHT,
            ..posted.spot
        })
        .collect();
    if let Some(siege) = world.sieges.get_mut(&castle_id) {
        siege.mercenaries = mercenaries;
    }
}

/// So that a posting is never lost in a crash, this comes after the siege has
/// saved its mercenaries.
pub(super) fn forget_used_tickets(world: &World, castle_id: i32) {
    let _ = world
        .db
        .send(DbCommand::ClearHiredSiegeGuards { castle_id });
}

/// The former owner's mercenaries do not work for the new one.
pub(crate) fn clear_castle(world: &mut World, castle_id: i32) {
    if !remove_tickets_from_ground(world, castle_id).is_empty() {
        forget_used_tickets(world, castle_id);
    }
}

fn remove_tickets_from_ground(world: &mut World, castle_id: i32) -> Vec<Mercenary> {
    let postings = world.mercenaries.remove(&castle_id).unwrap_or_default();
    for posted in &postings {
        if let Some(region) = position::region_cell_of(world, posted.ticket_oid) {
            ground_items::despawn_ground_item(world, posted.ticket_oid, region);
        }
    }
    postings
}
