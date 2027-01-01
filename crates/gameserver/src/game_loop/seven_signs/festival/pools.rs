//! The entry fees. They are shared out to the best parties of the side that
//! wins the competition.

use super::records;
use crate::game_loop::character::inventory;
use crate::model::festival::{FESTIVAL_COUNT, RoomKey, record_index};
use crate::model::seven_signs::{ANCIENT_ADENA, Cabal};
use crate::world::World;

/// How the fees of the lost level ranges are divided among the won ones.
const SHARE_WEIGHTS: [i64; FESTIVAL_COUNT] = [3, 5, 10, 15, 20];

/// At the end of the competition the fees of the level ranges the winner did
/// not win move to those it won.
pub(crate) fn move_fees_to_won_ranges(world: &mut World, winner: Cabal) {
    if winner == Cabal::None {
        return;
    }
    let is_won: Vec<bool> = (0..FESTIVAL_COUNT)
        .map(|id| records::leading_side(world, id) == winner)
        .collect();
    let pools = &mut world.seven_signs.festival_accumulated_bonus;
    let weight_sum: i64 = (0..FESTIVAL_COUNT)
        .filter(|&id| is_won[id])
        .map(|id| SHARE_WEIGHTS[id])
        .sum();
    let moved: i64 = (0..FESTIVAL_COUNT)
        .filter(|&id| !is_won[id])
        .map(|id| i64::from(pools[id]))
        .sum();
    if weight_sum == 0 || moved == 0 {
        return;
    }
    for id in 0..FESTIVAL_COUNT {
        if is_won[id] {
            pools[id] += (moved * SHARE_WEIGHTS[id] / weight_sum) as i32;
        } else {
            pools[id] = 0;
        }
    }
}

/// Pays a member of the winning party once, and returns the page to show.
pub(super) fn claim(world: &mut World, key: RoomKey, client_id: u32, player: i32) -> &'static str {
    if !world.seven_signs.is_seal_validation() {
        return "bonus_only_in_seal_validation";
    }
    if world.seven_signs.player_cabal(player) != key.side {
        return "wrong_side";
    }
    if world.seven_signs.previous_winner != key.side {
        return "bonus_only_for_the_winner";
    }
    let pool = i64::from(world.seven_signs.festival_accumulated_bonus[key.festival_id]);
    let cycle = world.festival.signs_cycle;
    let record = world
        .festival
        .records
        .get(&cycle)
        .and_then(|records| records.get(&record_index(key.side, key.festival_id)))
        .filter(|record| record.member_ids.contains(&player));
    let Some(record) = record else {
        return "no_bonus";
    };
    if record.claimed_ids.contains(&player) {
        return "bonus_already_paid";
    }
    let share = pool / record.member_ids.len() as i64;
    if share == 0 {
        return "no_bonus";
    }
    let count_before = inventory::count_of(world, player, ANCIENT_ADENA);
    if inventory::overflows_stack(world, player, ANCIENT_ADENA, share) {
        return "bonus_does_not_fit";
    }
    inventory::give_item_with_earned_message(world, client_id, player, ANCIENT_ADENA, share);
    if inventory::count_of(world, player, ANCIENT_ADENA) == count_before {
        return "bonus_does_not_fit";
    }
    let records = world.festival.records.get_mut(&cycle).expect("found above");
    let record = records
        .get_mut(&record_index(key.side, key.festival_id))
        .expect("found above");
    record.claimed_ids.push(player);
    super::store_players_with_festival(world, &[player], &[key]);
    "bonus_paid"
}
