//! The blood offerings a kill is worth. They go to the party's leader.

use super::memo;
use crate::game_loop::character::inventory;
use crate::game_loop::helpers;
use crate::game_loop::party;
use crate::geo::distance::within_3d;
use crate::model::festival::{BLOOD_OFFERING, FestivalMonster, MonsterKind};
use crate::network::server_packets::{self, SmParam, sm_ids};
use crate::world::World;

const NEAR_CORPSE_RANGE: f64 = 80.0;
const WIZARD_NEAR_CORPSE_RANGE: f64 = 40.0;

/// The value of a kill, before the bonuses.
fn base_offerings(monster: &FestivalMonster) -> i64 {
    let (normal, spoiled) = match (monster.kind, monster.is_strong) {
        (MonsterKind::CornerLeader, _) => (15, 3),
        (MonsterKind::Private, _) => (8, 3),
        (MonsterKind::CornerArcher, _) => (3, 3),
        (MonsterKind::MiddleArcher, _) => (6, 2),
        (MonsterKind::Heavy, false) => (10, 3),
        (MonsterKind::Heavy, true) => (15, 3),
        (MonsterKind::Light, false) => (7, 1),
        (MonsterKind::Light, true) => (8, 2),
        (MonsterKind::Supporter, false) => (3, 2),
        (MonsterKind::Supporter, true) => (6, 2),
        (MonsterKind::Chest | MonsterKind::Flame, _) => (30, 3),
        (MonsterKind::EvokedSpirit, _) => (0, 0),
    };
    if monster.is_spoiled { spoiled } else { normal }
}

/// Every step drops the fraction.
pub(crate) fn offerings_for(
    monster: &FestivalMonster,
    is_wizard: bool,
    is_near_corpse: bool,
    is_lucky: bool,
) -> i64 {
    let mut count = base_offerings(monster);
    count += count * 25 / 100;
    if is_near_corpse {
        count += count * 30 / 100;
    }
    match (is_lucky, is_wizard) {
        (true, false) => count += count * 15 / 100,
        (true, true) => count += count * 7 / 100,
        (false, false) => count -= count * 7 / 100,
        (false, true) => count -= count * 15 / 100,
    }
    count
}

pub(super) fn give_for_kill(
    world: &mut World,
    corpse: i32,
    monster: &FestivalMonster,
    killer: i32,
) {
    let killer_party = party::command_channel::party_id_of(world, killer);
    if killer_party.is_none() || killer_party != world.festival.parties.get(&monster.room).copied()
    {
        return;
    }
    let Some(members) = party::party_members(world, killer) else {
        return;
    };
    let leader = members[0];
    if memo::read(world, leader).is_none() {
        return;
    }
    let class_id = helpers::player(world, leader).map_or(0, |player| player.class_id);
    let is_wizard = world.data.categories.contains("WIZARD_GROUP", class_id);
    let range = if is_wizard {
        WIZARD_NEAR_CORPSE_RANGE
    } else {
        NEAR_CORPSE_RANGE
    };
    let is_near_corpse = within_3d(world, leader, corpse, range);
    let is_lucky = world.roll(2) == 0;
    let count = offerings_for(monster, is_wizard, is_near_corpse, is_lucky);
    if count == 0 {
        return;
    }
    let Some(changes) = inventory::add_inventory_item_changes(world, leader, BLOOD_OFFERING, count)
    else {
        return;
    };
    inventory::send_inventory_update(world, leader, changes);
    for member in members {
        helpers::send_to_player(
            world,
            member,
            server_packets::system_message_with(
                sm_ids::THE_PARTY_LEADER_HAS_OBTAINED_S2_OF_S1,
                &[SmParam::ItemName(BLOOD_OFFERING), SmParam::Long(count)],
            ),
        );
    }
}
