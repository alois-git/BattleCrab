//! Registering a score, and what a high score brings: the side's festival
//! points and an invitation to the Dimensional Rift.

use super::memo::{self, Memo};
use crate::game_loop::character::inventory;
use crate::game_loop::combat::death::restart::teleport_player;
use crate::game_loop::helpers;
use crate::game_loop::npc;
use crate::game_loop::party;
use crate::game_loop::quests::QuestCtx;
use crate::geo::distance::within_3d;
use crate::model::festival::{BLOOD_OFFERING, FESTIVAL_COUNT, LEVEL_SCORES, RoomKey, record_index};
use crate::model::rift::DIMENSIONAL_FRAGMENT;
use crate::model::seven_signs::Cabal;
use crate::network::server_packets::{self, sm_ids};
use crate::world::World;

const REGISTRATION_TIMEOUT_MS: i64 = 40 * 60_000;
/// The offerings a party needs to be invited to the Rift, per level range.
const RIFT_INVITATION_SCORES: [i64; FESTIVAL_COUNT] = [3000, 3000, 3500, 3000, 3000];
const RIFT_QUEST: &str = "Q00635_IntoTheDimensionalRift";
const RIFT_POST: (i32, i32, i32) = (-114_796, -179_334, -6752);
const RIFT_TELEPORT_RANGE: f64 = 1000.0;
const GIFT_FRAGMENT_COUNT: i64 = 20;

/// Registers the score of the speaker's party and returns the page to show.
pub(super) fn register(
    world: &mut World,
    key: RoomKey,
    guide: i32,
    speaker: i32,
) -> Option<&'static str> {
    let Some(own_memo) = memo::read(world, speaker) else {
        return Some("never_participated");
    };
    if world.seven_signs.player_cabal(speaker) != key.side {
        return Some("wrong_side");
    }
    if !world.seven_signs.is_competition() {
        return Some("no_competition");
    }
    let Some(members) = party::party_members(world, speaker).filter(|m| m[0] == speaker) else {
        return Some("only_the_leader_registers");
    };
    if members
        .iter()
        .any(|&member| !shares_festival(world, member, own_memo))
    {
        return Some("not_everybody_participated");
    }
    if members
        .iter()
        .any(|&member| world.seven_signs.player_cabal(member) != key.side)
    {
        helpers::send_sm_bare_to_player(
            world,
            speaker,
            sm_ids::ONLY_MEMBERS_OF_THE_GROUP_ARE_ALLOWED_TO_ADD_RECORDS,
        );
        return None;
    }
    let elapsed_ms = world.now_millis() - own_memo.entered_at_ms;
    if elapsed_ms > REGISTRATION_TIMEOUT_MS {
        return Some("too_late");
    }
    match own_memo.room {
        None => return Some("another_leader_entered"),
        Some(room) if room != key => return Some("wrong_guide"),
        Some(_) => {}
    }

    let score = inventory::count_of(world, speaker, BLOOD_OFFERING);
    for &member in &members {
        super::remove_offerings(world, member);
        memo::remove(world, member);
    }
    let is_record = score
        > world
            .festival
            .highest_record(key.side, key.festival_id)
            .score;
    if is_record {
        write_record(world, key, &members, score, (elapsed_ms / 1000) as i32);
        recompute_side_points(world);
        let sound = server_packets::play_sound("SkillSound2.jewel.celebrate");
        helpers::send_to_player(world, speaker, sound);
    }
    let is_invited = score >= RIFT_INVITATION_SCORES[key.festival_id];
    if is_invited {
        memo::write_rift_offer(world, speaker, &members);
    }
    let changed_records: &[RoomKey] = if is_record { &[key] } else { &[] };
    super::store_players_with_festival(world, &members, changed_records);
    shout_result(world, key, guide, speaker, score);
    Some(match (is_record, is_invited) {
        (true, true) => "new_record_and_rift",
        (true, false) => "new_record",
        (false, true) => "not_a_record_and_rift",
        (false, false) => "not_a_record",
    })
}

fn shares_festival(world: &World, member: i32, own_memo: Memo) -> bool {
    memo::read(world, member).is_some_and(|m| m.entered_at_ms == own_memo.entered_at_ms)
}

fn write_record(
    world: &mut World,
    key: RoomKey,
    members: &[i32],
    score: i64,
    elapsed_seconds: i32,
) {
    let names: Vec<String> = members
        .iter()
        .map(|&member| helpers::player_name_or_empty(world, member))
        .collect();
    let date_ms = world.now_millis();
    let cycle = world.festival.signs_cycle;
    let records = world.festival.records.entry(cycle).or_default();
    let record = records
        .entry(record_index(key.side, key.festival_id))
        .or_default();
    record.festival_id = key.festival_id;
    record.cabal = key.side;
    record.cycle = cycle;
    record.date_ms = date_ms;
    record.score = score;
    record.members = names.join(",");
    record.member_ids = members.to_vec();
    record.claimed_ids.clear();
    record.elapsed_seconds = elapsed_seconds;
}

/// The side with the higher score in a level range. A tie gives nobody the
/// range.
pub(super) fn leading_side(world: &World, festival_id: usize) -> Cabal {
    let dawn = world
        .festival
        .highest_record(Cabal::Dawn, festival_id)
        .score;
    let dusk = world
        .festival
        .highest_record(Cabal::Dusk, festival_id)
        .score;
    match dawn.cmp(&dusk) {
        std::cmp::Ordering::Greater => Cabal::Dawn,
        std::cmp::Ordering::Less => Cabal::Dusk,
        std::cmp::Ordering::Equal => Cabal::None,
    }
}

fn recompute_side_points(world: &mut World) {
    let points_of = |side: Cabal| -> i32 {
        let won = (0..FESTIVAL_COUNT).filter(|&id| leading_side(world, id) == side);
        won.map(|id| LEVEL_SCORES[id]).sum()
    };
    let (dawn_points, dusk_points) = (points_of(Cabal::Dawn), points_of(Cabal::Dusk));
    world.seven_signs.dawn_festival_score = dawn_points;
    world.seven_signs.dusk_festival_score = dusk_points;
}

fn shout_result(world: &World, key: RoomKey, guide: i32, leader: i32, score: i64) {
    let name = helpers::player_name_or_empty(world, leader);
    let festival = match super::level_limit(key.festival_id) {
        Some(limit) => format!("the festival for levels below {}", limit + 1),
        None => "the festival without a level limit".to_string(),
    };
    let text = format!("{name} has obtained {score} Blood Offerings in {festival}.");
    npc::say::npc_shout_text(world, guide, &text);
}

/// The invited members who are still in the leader's party. The invitation is
/// used up.
fn accept_rift_offer(world: &mut World, leader: i32) -> Option<Vec<i32>> {
    let invited = memo::read_rift_offer(world, leader)?;
    let members = party::party_members(world, leader).filter(|m| m[0] == leader)?;
    memo::remove_rift_offer(world, leader);
    Some(
        members
            .into_iter()
            .filter(|member| invited.contains(member))
            .collect(),
    )
}

pub(super) fn take_party_to_the_rift(world: &mut World, leader: i32) -> Option<&'static str> {
    let guests = accept_rift_offer(world, leader)?;
    super::store_players_with_festival(world, &[leader], &[]);
    let near_guests: Vec<i32> = guests
        .into_iter()
        .filter(|&guest| within_3d(world, leader, guest, RIFT_TELEPORT_RANGE))
        .collect();
    for guest in near_guests {
        if let Some(mut ctx) = QuestCtx::for_player(world, guest, RIFT_QUEST) {
            ctx.start_quest();
        }
        teleport_player(world, guest, RIFT_POST.0, RIFT_POST.1, RIFT_POST.2);
    }
    Some("rift_party")
}

pub(super) fn give_fragments(world: &mut World, leader: i32) -> Option<&'static str> {
    let guests = accept_rift_offer(world, leader)?;
    for &guest in &guests {
        if let Some(client_id) = helpers::client_for_player(world, guest) {
            inventory::give_item_with_earned_message(
                world,
                client_id,
                guest,
                DIMENSIONAL_FRAGMENT,
                GIFT_FRAGMENT_COUNT,
            );
        }
    }
    super::store_players_with_festival(world, &guests, &[]);
    Some("rift_fragments")
}
