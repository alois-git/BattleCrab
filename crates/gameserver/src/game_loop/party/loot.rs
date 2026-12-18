//! Loot: the spoil looter pick and item/adena distribution.

use super::broadcast_to_party;
use super::members_within;
use crate::game_loop::helpers::player_name_or_empty;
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
        // `getCheckedNextLooter`: advance the cursor over the member list,
        // skipping out-of-range members.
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

/// `Party.distributeItem`/`distributeAdena` for an auto-looted drop. The
/// corpse position gates the in-range member set (`ALT_PARTY_RANGE`).
pub(crate) fn distribute_item(
    world: &mut World,
    party_id: u32,
    killer: i32,
    item_id: i32,
    count: i64,
    corpse: (i32, i32),
) {
    const ADENA_ID: i32 = crate::data::item_data::ADENA_ID;
    let range = world.cfg.character.alt_party_range as f64;
    let Some((members, rule, last_loot)) = world
        .parties
        .get(&party_id)
        .map(|p| (p.members.clone(), p.distribution, p.item_last_loot))
    else {
        crate::game_loop::death::give_item(world, killer, item_id, count);
        return;
    };
    let in_range = members_within(world, &members, corpse, range);

    if item_id == ADENA_ID {
        // `distributeAdena` — an even split over the in-range members.
        if in_range.is_empty() {
            return;
        }
        let share = count / in_range.len() as i64;
        if share > 0 {
            for m in in_range {
                crate::game_loop::death::give_item(world, m, item_id, share);
            }
        }
        return;
    }

    let looter = if rule.is_random() {
        if in_range.is_empty() {
            killer
        } else {
            in_range[world.roll(in_range.len() as i32) as usize]
        }
    } else if rule.is_by_turn() {
        // `getCheckedNextLooter`: advance the cursor over the member list,
        // skipping out-of-range members.
        let mut cursor = last_loot;
        let mut picked = None;
        for _ in 0..members.len() {
            cursor = (cursor + 1) % members.len();
            if in_range.contains(&members[cursor]) {
                picked = Some(members[cursor]);
                break;
            }
        }
        if let Some(party) = world.parties.get_mut(&party_id) {
            party.item_last_loot = cursor;
        }
        picked.unwrap_or(killer)
    } else {
        killer // FINDERS_KEEPERS
    };

    crate::game_loop::death::give_item(world, looter, item_id, count);

    // "C1 has obtained …" to the rest of the party.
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
    } else {
        server_packets::system_message_with(
            sm_ids::S1_HAS_OBTAINED_S2,
            &[SmParam::Text(looter_name), SmParam::ItemName(item_id)],
        )
    };
    broadcast_to_party(world, party_id, &sm, Some(looter));
}
