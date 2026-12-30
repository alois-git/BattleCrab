//! Entering a festival: the checks, the fee and the teleport into the hall.

use super::clock::{Registration, registration};
use super::memo::{self, Memo};
use super::rooms::{self, Room};
use crate::game_loop::character::inventory;
use crate::game_loop::combat::death::restart::teleport_player;
use crate::game_loop::helpers;
use crate::game_loop::party;
use crate::game_loop::quests::active_quest_count;
use crate::game_loop::servitor;
use crate::game_loop::stats::weight;
use crate::geo::distance::within_3d;
use crate::model::components::skills::SkillBook;
use crate::model::festival::RoomKey;
use crate::model::seven_signs::{
    BLUE_SEAL_STONE, BLUE_STONE_ANCIENT_ADENA, GREEN_SEAL_STONE, GREEN_STONE_ANCIENT_ADENA,
    RED_SEAL_STONE, RED_STONE_ANCIENT_ADENA,
};
use crate::network::server_packets::{self, sm_ids};
use crate::world::World;

/// A member farther from the leader than this stays behind.
const TELEPORT_RANGE: f64 = 300.0;
const BUFF_REMOVAL_RANGE: f64 = 2000.0;
const QUEST_LIMIT: usize = 26;

/// The entry fee of each level range in blue, green and red seal stones.
const FEES: [[i64; 3]; 5] = [
    [900, 540, 270],
    [1500, 900, 450],
    [3000, 1800, 900],
    [4500, 2700, 1350],
    [6000, 3600, 1800],
];

pub(super) fn fee_in_stones(festival_id: usize) -> [i64; 3] {
    FEES[festival_id]
}

/// Why a party may not enter, as the page that says so.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Refusal {
    Page(&'static str),
    PageAbout(&'static str, i32),
    TooHeavy,
}

/// Whether the guide shows the fee.
pub(super) fn check_time(world: &World) -> Result<(), Refusal> {
    if !world.seven_signs.is_competition() {
        return Err(Refusal::Page("no_competition"));
    }
    if registration(world) != Registration::Open {
        return Err(Refusal::Page("not_registration_time"));
    }
    Ok(())
}

/// The checks when a stone is chosen, before the teleport is offered.
pub(super) fn check_party(world: &World, key: RoomKey, player: i32) -> Result<(), Refusal> {
    let members = party::party_members(world, player).unwrap_or_else(|| vec![player]);
    for &member in &members {
        check_side(world, key, member)?;
        check_level(world, key, member)?;
    }
    if !world.seven_signs.is_competition() {
        return Err(Refusal::Page("no_competition"));
    }
    if members[0] != player {
        return Err(Refusal::Page("only_the_leader_applies"));
    }
    Ok(())
}

fn check_side(world: &World, key: RoomKey, member: i32) -> Result<(), Refusal> {
    if world.seven_signs.player_cabal(member) != key.side {
        return Err(Refusal::PageAbout("member_of_another_side", member));
    }
    Ok(())
}

fn check_level(world: &World, key: RoomKey, member: i32) -> Result<(), Refusal> {
    let level = helpers::level_of(world, member).unwrap_or(0);
    if super::level_limit(key.festival_id).is_some_and(|limit| level > limit) {
        return Err(Refusal::PageAbout("level_too_high", member));
    }
    Ok(())
}

/// Takes the fee and brings the party into the hall. The leader, the time and the size of
/// the party are checked before anyone loses their offerings, so that a member cannot
/// destroy them by asking.
pub(super) fn enter(
    world: &mut World,
    key: RoomKey,
    client_id: u32,
    player: i32,
    stone_id: i32,
) -> Result<(), Refusal> {
    if !weight::is_inventory_under_80(world, player) {
        return Err(Refusal::TooHeavy);
    }
    check_time(world)?;
    let members = party::party_members(world, player).unwrap_or_else(|| vec![player]);
    if members[0] != player {
        return Err(Refusal::Page("only_the_leader_applies"));
    }
    let party_id = party::command_channel::party_id_of(world, player);
    let (Some(party_id), true) = (
        party_id,
        members.len() as i32 >= world.cfg.feature.festival_min_players,
    ) else {
        return Err(Refusal::Page("party_too_small"));
    };
    for &member in &members {
        super::remove_offerings(world, member);
        check_member(world, key, member)?;
    }
    if active_quest_count(world, player) >= QUEST_LIMIT {
        return Err(Refusal::PageAbout("too_many_quests", player));
    }
    let Some((stone_index, points_per_stone)) = stone_index_and_points(stone_id) else {
        return Err(Refusal::Page("not_enough_stones"));
    };
    let stone_count = FEES[key.festival_id][stone_index];
    if inventory::count_of(world, player, stone_id) < stone_count {
        return Err(Refusal::Page("not_enough_stones"));
    }
    let room = rooms::room(&world.data.npc_data, key);
    let (Some(room), false, false) = (
        room,
        world.festival.parties.contains_key(&key),
        world.festival.runs.contains_key(&key),
    ) else {
        return Err(Refusal::Page("hall_is_taken"));
    };
    if !inventory::take_exactly(world, client_id, player, stone_id, stone_count) {
        return Err(Refusal::Page("not_enough_stones"));
    }
    super::send_disappeared(world, player, stone_id, stone_count);
    let fee = (stone_count * points_per_stone) as i32;
    world.seven_signs.festival_accumulated_bonus[key.festival_id] += fee;
    world.festival.parties.insert(key, party_id);
    let entered_at_ms = world.now_millis();
    for &member in &members {
        let room = (member == player).then_some(key);
        memo::write(
            world,
            member,
            Memo {
                entered_at_ms,
                room,
            },
        );
        memo::remove_rift_offer(world, member);
    }
    super::store_players_with_festival(world, &members, &[]);
    bring_into_the_hall(world, &room, player, &members);
    Ok(())
}

fn check_member(world: &World, key: RoomKey, member: i32) -> Result<(), Refusal> {
    check_side(world, key, member)?;
    check_level(world, key, member)?;
    let learned_level = highest_learned_magic_level(world, member);
    if super::level_limit(key.festival_id).is_some_and(|limit| learned_level > limit) {
        return Err(Refusal::PageAbout("skills_too_strong", member));
    }
    if active_quest_count(world, member) > QUEST_LIMIT {
        return Err(Refusal::PageAbout("too_many_quests", member));
    }
    let has_summon =
        servitor::servitor_of(world, member).is_some() || servitor::pet_of(world, member).is_some();
    if has_summon {
        return Err(Refusal::Page("no_pets"));
    }
    Ok(())
}

fn stone_index_and_points(stone_id: i32) -> Option<(usize, i64)> {
    match stone_id {
        BLUE_SEAL_STONE => Some((0, BLUE_STONE_ANCIENT_ADENA)),
        GREEN_SEAL_STONE => Some((1, GREEN_STONE_ANCIENT_ADENA)),
        RED_SEAL_STONE => Some((2, RED_STONE_ANCIENT_ADENA)),
        _ => None,
    }
}

fn bring_into_the_hall(world: &mut World, room: &Room, leader: i32, members: &[i32]) {
    for &member in members {
        if within_3d(world, leader, member, BUFF_REMOVAL_RANGE) {
            remove_buffs(world, member);
        }
    }
    let (x, y, z) = room.witch;
    let travellers: Vec<i32> = members
        .iter()
        .copied()
        .filter(|&member| member == leader || within_3d(world, leader, member, TELEPORT_RANGE))
        .collect();
    for traveller in travellers {
        teleport_player(world, traveller, x, y, z);
    }
    let sound = server_packets::play_sound("ItemSound.quest_accept");
    helpers::send_to_player(world, leader, sound);
}

fn remove_buffs(world: &mut World, player: i32) {
    crate::game_loop::skills::effects::expire_buffs_where(world, player, |world, buff| {
        !buff.passive
            && !world
                .data
                .skill_data
                .get(buff.skill_id, buff.skill_level)
                .is_some_and(|skill| skill.stay_after_death)
    });
}

/// A class skill above the player's level gives a character away that lost
/// levels to enter an easier festival.
fn highest_learned_magic_level(world: &World, player: i32) -> i32 {
    let Some(class_id) = helpers::player(world, player).map(|p| p.class_id) else {
        return 0;
    };
    let Some(book) = world.objects.get_component::<SkillBook>(&player) else {
        return 0;
    };
    let class_skills = book.0.iter().filter(|&(&id, &level)| {
        world
            .data
            .skill_trees
            .skill_learn(class_id, id, level)
            .is_some()
    });
    class_skills
        .filter_map(|(&id, &level)| world.data.skill_data.get(id, level))
        .map(|skill| skill.magic_level)
        .max()
        .unwrap_or(0)
}

pub(super) fn send_too_heavy(world: &World, player: i32) {
    helpers::send_sm_bare_to_player(
        world,
        player,
        sm_ids::PROGRESS_IN_A_QUEST_IS_POSSIBLE_ONLY_WHEN_YOUR_INVENTORY_S_WEIGHT_AND_VOLUME_ARE_LESS_THAN_80_PERCENT_OF_CAPACITY,
    );
}
