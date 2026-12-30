//! Loot: the spoil looter pick and item/adena distribution.

use super::broadcast_to_party;
use super::members_within;
use crate::data::item_data::ADENA_ID;
use crate::game_loop::character::inventory;
use crate::game_loop::helpers::{client_for_player, player_name_or_empty};
use crate::game_loop::space::position::maybe_position;
use crate::model::components::commerce::GroundItem;
use crate::model::components::social::PartyRef;
use crate::network::server_packets;
use crate::network::server_packets::SmParam;
use crate::network::server_packets::sm_ids;
use crate::world::World;

pub(crate) fn spoil_looter(world: &mut World, sweeper: i32, corpse: (i32, i32)) -> i32 {
    let Some(party_id) = world
        .objects
        .get_component::<PartyRef>(&sweeper)
        .map(|r| r.0)
    else {
        return sweeper;
    };
    let Some((members, rule, last_loot)) = world
        .parties
        .get(&party_id)
        .map(|p| (p.members.clone(), p.distribution, p.item_last_loot))
    else {
        return sweeper;
    };
    if !rule.includes_spoil() {
        return sweeper;
    }
    let range = world.cfg.character.alt_party_range as f64;
    let in_range = members_within(world, &members, corpse, range);
    if in_range.is_empty() {
        return sweeper;
    }
    if rule.is_random() {
        in_range[world.roll(in_range.len() as i32) as usize]
    } else {
        // Take the next member in turn who is near enough.
        let mut cursor = last_loot;
        let mut picked = sweeper;
        for _ in 0..members.len() {
            cursor = (cursor + 1) % members.len();
            if in_range.contains(&members[cursor]) {
                picked = members[cursor];
                break;
            }
        }
        if let Some(party) = world.parties.get_mut(&party_id) {
            party.item_last_loot = cursor;
        }
        picked
    }
}

/// The members who are near enough to get a share of what lies at `place`.
fn members_near(world: &World, party_id: u32, place: (i32, i32)) -> Vec<i32> {
    let range = world.cfg.character.alt_party_range as f64;
    world
        .parties
        .get(&party_id)
        .map(|party| members_within(world, &party.members, place, range))
        .unwrap_or_default()
}

/// Who gets an item that `finder` found at `place`, by the loot rule of the party.
fn choose_looter(world: &mut World, party_id: u32, finder: i32, place: (i32, i32)) -> i32 {
    let in_range = members_near(world, party_id, place);
    let Some((members, rule, last_loot)) = world
        .parties
        .get(&party_id)
        .map(|p| (p.members.clone(), p.distribution, p.item_last_loot))
    else {
        return finder;
    };
    if in_range.is_empty() {
        return finder;
    }
    if rule.is_random() {
        return in_range[world.roll(in_range.len() as i32) as usize];
    }
    if !rule.is_by_turn() {
        return finder;
    }
    // Take the next member in turn who is near enough.
    let mut cursor = last_loot;
    let mut looter = finder;
    for _ in 0..members.len() {
        cursor = (cursor + 1) % members.len();
        if in_range.contains(&members[cursor]) {
            looter = members[cursor];
            break;
        }
    }
    if let Some(party) = world.parties.get_mut(&party_id) {
        party.item_last_loot = cursor;
    }
    looter
}

/// Gives a drop to the party. Only members near the corpse can get something.
pub(crate) fn distribute_item(
    world: &mut World,
    party_id: u32,
    killer: i32,
    item_id: i32,
    count: i64,
    corpse: (i32, i32),
) {
    if item_id == ADENA_ID {
        for (member, share) in adena_shares(world, party_id, count, corpse) {
            crate::game_loop::death::give_item(world, member, item_id, share);
        }
        return;
    }
    let looter = choose_looter(world, party_id, killer, corpse);
    crate::game_loop::death::give_item(world, looter, item_id, count);
    announce_looter(world, party_id, looter, item_id, count, 0);
}

/// Gives an item that a member, or the member's pet, picked up from the ground to the party.
/// Returns who should get it; adena is shared at once and nobody is returned.
pub(crate) fn looter_of_ground_item(
    world: &mut World,
    party_id: u32,
    finder: i32,
    item: &GroundItem,
) -> Option<i32> {
    let place = maybe_position(world, finder).map_or((0, 0), |at| (at.x, at.y));
    if item.item_id == ADENA_ID {
        for (member, share) in adena_shares(world, party_id, item.count, place) {
            if let Some(client_id) = client_for_player(world, member) {
                inventory::give_item_with_earned_message(world, client_id, member, ADENA_ID, share);
            }
        }
        return None;
    }
    let looter = choose_looter(world, party_id, finder, place);
    announce_looter(
        world,
        party_id,
        looter,
        item.item_id,
        item.count,
        item.enchant,
    );
    Some(looter)
}

/// Adena is shared equally among the members who are near enough.
fn adena_shares(world: &World, party_id: u32, adena: i64, place: (i32, i32)) -> Vec<(i32, i64)> {
    let in_range = members_near(world, party_id, place);
    let share = adena / in_range.len().max(1) as i64;
    if share == 0 {
        return Vec::new();
    }
    in_range.into_iter().map(|member| (member, share)).collect()
}

/// "C1 has obtained …" to the rest of the party.
fn announce_looter(
    world: &World,
    party_id: u32,
    looter: i32,
    item_id: i32,
    count: i64,
    enchant: i32,
) {
    let looter_name = player_name_or_empty(world, looter);
    let sm = if count > 1 {
        server_packets::system_message_with(
            sm_ids::S1_HAS_OBTAINED_S3_S2,
            &[
                SmParam::Text(looter_name),
                SmParam::ItemName(item_id),
                SmParam::Long(count),
            ],
        )
    } else if enchant > 0 {
        server_packets::system_message_with(
            sm_ids::S1_HAS_OBTAINED_S2_S3,
            &[
                SmParam::Text(looter_name),
                SmParam::Int(enchant),
                SmParam::ItemName(item_id),
            ],
        )
    } else {
        server_packets::system_message_with(
            sm_ids::S1_HAS_OBTAINED_S2,
            &[SmParam::Text(looter_name), SmParam::ItemName(item_id)],
        )
    };
    broadcast_to_party(world, party_id, &sm, Some(looter));
}
