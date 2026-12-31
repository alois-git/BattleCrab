//! Clans: creating and destroying them, their level and reputation, and what members see
//! when they log in. The submodules hold the rest. Everything is exported here, so callers
//! write `clans::name`.

use crate::game_loop::helpers::{player_name_or_empty, send_to_client, send_to_player};
use commons::network::PacketReader;
use tracing::warn;

use crate::db::DbCommand;
use crate::model::Player;
use crate::model::clan::{ALL_CLAN_PRIVILEGES, Clan, ClanMember, default_rank_of_unit};
use crate::network::server_packets::{self, SmParam, sm_ids};
use crate::world::World;

use super::helpers::client_for_player;
use super::social::chat::block_list;

pub(crate) mod academy;
pub(crate) mod alliance;
pub mod clan_skills;
mod crests;
pub(crate) mod hall_auction;
pub(crate) mod hall_function;
pub(crate) mod hall_ownership;
pub(crate) mod hall_rent;
mod membership;
mod ranks;
mod sub_pledge;
pub(crate) mod wars;

pub(crate) use alliance::{
    ally_clan_ids, handle_ally_dismiss, handle_ally_leave, handle_create_ally,
    handle_dissolve_ally, handle_request_ally_info, handle_request_answer_join_ally,
    handle_request_dismiss_ally, handle_request_join_ally,
};
#[cfg(test)]
pub(crate) use crests::refresh_clan_crest_on_members_for_test;

pub(crate) use clan_skills::{
    add_clan_skill, apply_clan_skills_to_member, apply_siege_skills_to_leader, clan_skill_pairs,
    force_new_leader, give_clan_skills, online_members, remove_clan_skills_from_member,
    remove_siege_skills_from_leader,
};
pub(crate) use crests::{
    handle_request_ally_crest, handle_request_ex_pledge_crest_large,
    handle_request_ex_set_pledge_crest_large, handle_request_pledge_crest,
    handle_request_set_ally_crest, handle_request_set_pledge_crest,
};
pub(crate) use membership::{
    handle_clan_dissolve_task, handle_dissolve_clan, handle_recover_clan,
    handle_request_answer_join_pledge, handle_request_join_pledge,
    handle_request_oust_pledge_member, handle_request_withdrawal_pledge, remove_clan_member,
    schedule_clan_dissolve,
};
pub(crate) use ranks::{
    broadcast_clan_status, handle_cancel_clan_leader_change, handle_change_clan_leader,
    handle_increase_clan_level, handle_learn_pledge_skill, handle_request_give_nick_name,
    handle_request_pledge_member_info, handle_request_pledge_member_list,
    handle_request_pledge_member_power_info, handle_request_pledge_power,
    handle_request_pledge_power_grade_list, handle_request_pledge_reorganize_member,
    handle_request_pledge_set_member_power_grade, handle_request_pledge_skill_info,
    show_pledge_skill_list,
};
pub(crate) use sub_pledge::{
    handle_assign_subpledge_leader, handle_create_academy, handle_create_knight,
    handle_create_royal, handle_rename_pledge,
};
pub(crate) use wars::{
    clan_has_declared_war, handle_request_pledge_war_list, handle_request_start_pledge_war,
    handle_request_stop_pledge_war, handle_request_surrender_pledge_war, mutual_war_between,
    war_relation_bits,
};

use crate::game_loop::helpers;
// Every `clans` submodule reaches this through `use super::*`, so it is
// re-exported here rather than imported once per file.
pub(crate) use commons::util::now_millis;

/// The clan with this name. Upper and lower case do not matter, because players type the
/// names by hand.
pub(crate) fn by_name<'w>(world: &'w World, name: &str) -> Option<&'w Clan> {
    world
        .clans
        .values()
        .find(|c| c.name.eq_ignore_ascii_case(name))
}

/// Whether a clan has this name already, in any spelling of upper and lower case.
pub(crate) fn name_taken(world: &World, name: &str) -> bool {
    by_name(world, name).is_some()
}

/// The place of the clan by reputation, or 0 if it has none or is not in the first 99.
fn reputation_rank(world: &World, clan_id: i32) -> i32 {
    const RANKED_CLAN_COUNT: usize = 99;
    let Some(score) = world.clans.get(&clan_id).map(|c| c.reputation_score) else {
        return 0;
    };
    if score <= 0 {
        return 0;
    }
    let better_clan_count = world
        .clans
        .values()
        .filter(|c| (-c.reputation_score, c.id) < (-score, clan_id))
        .count();
    if better_clan_count < RANKED_CLAN_COUNT {
        better_clan_count as i32 + 1
    } else {
        0
    }
}

/// The owned clan hall, the rank and the war status, which the clan window also shows.
pub(crate) fn clan_extras(world: &World, clan_id: i32) -> server_packets::ClanExtras {
    server_packets::ClanExtras {
        hideout_id: world
            .clan_halls
            .values()
            .find(|h| h.owner_id == clan_id)
            .map_or(0, |h| h.id),
        rank: reputation_rank(world, clan_id),
        at_war: clan_has_declared_war(world, clan_id),
    }
}

/// `PledgeShowInfoUpdate` for a clan registered in the world (`None` when the
/// id is unknown).
pub(crate) fn pledge_show_info_update_of(world: &World, clan_id: i32) -> Option<Vec<u8>> {
    let clan = world.clans.get(&clan_id)?;
    Some(server_packets::pledge_show_info_update(
        clan,
        clan_extras(world, clan_id),
    ))
}

/// The full `new PledgeShowMemberListAll(clan, player)` burst for a clan
/// registered in the world (empty when the id is unknown).
pub(crate) fn pledge_member_list_burst(world: &World, clan_id: i32) -> Vec<Vec<u8>> {
    world.clans.get(&clan_id).map_or_else(Vec::new, |clan| {
        server_packets::pledge_show_member_list_all_burst(
            clan,
            clan_extras(world, clan_id),
            &world.objects,
        )
    })
}

/// How long a player must wait before creating another clan.
pub(crate) fn clan_create_cooldown_ms(world: &World) -> i64 {
    i64::from(world.cfg.character.alt_clan_create_days) * super::time::MILLIS_PER_DAY
}

/// How long a player must wait before joining another clan.
pub(crate) fn clan_join_penalty_ms(world: &World) -> i64 {
    i64::from(world.cfg.character.alt_clan_join_days) * super::time::MILLIS_PER_DAY
}

/// How long it takes until a dissolved clan is gone.
pub(crate) fn clan_dissolve_delay_ms(world: &World) -> i64 {
    i64::from(world.cfg.character.alt_clan_dissolve_days) * super::time::MILLIS_PER_DAY
}

/// The whole name must match `ClanNameTemplate`.
fn matches_clan_name_template(world: &World, name: &str) -> bool {
    let template = &world.cfg.server.clan_name_template;
    match regex::Regex::new(&format!("^(?:{template})$")) {
        Ok(pattern) => pattern.is_match(name),
        Err(e) => {
            warn!("ClanNameTemplate [{template}] is not a valid pattern: {e}");
            true
        }
    }
}

/// `create_clan <name>` at a village master. `extra` is only there if the player typed a
/// name with a space.
pub(crate) fn handle_create_clan(
    world: &mut World,
    client_id: u32,
    player_oid: i32,
    name: &str,
    extra: &str,
) {
    if name.is_empty() {
        helpers::send_sm_bare_to_client(world, client_id, sm_ids::PLEASE_CREATE_YOUR_CLAN_NAME);
        return;
    }
    if !extra.is_empty() || !matches_clan_name_template(world, name) {
        helpers::send_sm_bare_to_client(world, client_id, sm_ids::CLAN_NAME_IS_INVALID);
        return;
    }
    create_clan(world, player_oid, name);
}

/// Creates a clan. Returns its id, or `None` if it is not allowed, and then the leader
/// already got a message.
pub(crate) fn create_clan(world: &mut World, leader_oid: i32, name: &str) -> Option<i32> {
    let leader_client = client_for_player(world, leader_oid)?;
    let name = name.to_string();

    let p = world.objects.get_component::<Player>(&leader_oid)?;
    if p.level < 10 {
        helpers::send_sm_bare_to_client(
            world,
            leader_client,
            sm_ids::YOU_DO_NOT_MEET_THE_CRITERIA_IR_ORDER_TO_CREATE_A_CLAN,
        );
        return None;
    }
    if p.clan_id != 0 {
        helpers::send_sm_bare_to_client(
            world,
            leader_client,
            sm_ids::YOU_HAVE_FAILED_TO_CREATE_A_CLAN,
        );
        return None;
    }
    if now_millis() < p.clan_create_expiry_time {
        helpers::send_sm_bare_to_client(
            world,
            leader_client,
            sm_ids::YOU_MUST_WAIT_10_DAYS_BEFORE_CREATING_A_NEW_CLAN,
        );
        return None;
    }
    if !name.chars().all(|c| c.is_ascii_alphanumeric()) || name.len() < 2 {
        helpers::send_sm_bare_to_client(world, leader_client, sm_ids::CLAN_NAME_IS_INVALID);
        return None;
    }
    if name.len() > 16 {
        helpers::send_sm_bare_to_client(
            world,
            leader_client,
            sm_ids::CLAN_NAME_S_LENGTH_IS_INCORRECT,
        );
        return None;
    }
    if name_taken(world, &name) {
        send_to_client(
            world,
            leader_client,
            server_packets::system_message_with(
                sm_ids::S1_ALREADY_EXISTS,
                &[SmParam::Text(name.clone())],
            ),
        );
        return None;
    }

    // --- create ---
    let Some(clan_id) = world.alloc_object_id() else {
        warn!("create_clan: object-id pool exhausted.");
        return None;
    };
    let leader = {
        let p = world
            .objects
            .get_component::<Player>(&leader_oid)
            .expect("checked above");
        ClanMember {
            char_id: leader_oid,
            name: p.name.clone(),
            level: p.level,
            class_id: p.class_id,
            sex: p.is_female as i32,
            race: p.race,
            power_grade: 1,
            title: p.title.clone(),
            pledge_type: 0,
            apprentice: 0,
            sponsor: 0,
        }
    };
    let clan = Clan {
        id: clan_id,
        name: name.clone(),
        leader_id: leader_oid,
        level: 0,
        reputation_score: 0,
        castle_id: 0,
        members: vec![leader],
        skills: Default::default(),
        warehouse: Default::default(),
        char_penalty_expiry_time: 0,
        dissolving_expiry_time: 0,
        rank_privs: Default::default(),
        new_leader_id: 0,
        sub_pledges: Default::default(),
        ally_id: 0,
        ally_name: String::new(),
        ally_penalty_expiry_time: 0,
        ally_penalty_type: 0,
        crest_id: 0,
        crest_large_id: 0,
        ally_crest_id: 0,
    };
    let _ = world.db.send(DbCommand::InsertClan {
        clan_id,
        name: name.clone(),
        leader_id: leader_oid,
    });
    let _ = world.db.send(DbCommand::UpdateCharClan {
        char_id: leader_oid,
        clan_id,
        clan_privs: ALL_CLAN_PRIVILEGES,
    });
    {
        let p = world
            .objects
            .get_component_mut::<Player>(&leader_oid)
            .expect("checked above");
        p.clan_id = clan_id;
        p.clan_privs = ALL_CLAN_PRIVILEGES;
        p.clan_leader = true;
        p.power_grade = 1;
        p.set_clan_rank(clan.pledge_class_of(leader_oid));
    }

    send_to_client(
        world,
        leader_client,
        server_packets::pledge_show_info_update(&clan, server_packets::ClanExtras::default()),
    );
    send_to_client(
        world,
        leader_client,
        server_packets::pledge_show_member_list_all(
            &clan,
            server_packets::ClanExtras::default(),
            &world.objects,
        ),
    );
    if let Some(m) = clan.member(leader_oid) {
        send_to_client(
            world,
            leader_client,
            server_packets::pledge_show_member_list_update(m, true),
        );
    }
    helpers::send_sm_bare_to_client(world, leader_client, sm_ids::YOUR_CLAN_HAS_BEEN_CREATED);
    world.clans.insert(clan_id, clan);
    super::character::player_info::broadcast_user_info(world, leader_oid);
    Some(clan_id)
}

/// Sets the level of a clan and shows it to its members.
pub(crate) fn set_clan_level(world: &mut World, clan_id: i32, level: i32) {
    let member_ids: Vec<i32> = {
        let Some(clan) = world.clans.get_mut(&clan_id) else {
            return;
        };
        clan.level = level;
        clan.members.iter().map(|m| m.char_id).collect()
    };
    let _ = world.db.send(DbCommand::UpdateClanLevel { clan_id, level });
    let info = pledge_show_info_update_of(world, clan_id).expect("checked above");
    broadcast_to_clan(world, clan_id, &info);
    broadcast_to_clan(
        world,
        clan_id,
        &crate::network::enter_world::system_message(sm_ids::YOUR_CLAN_S_SKILL_LEVEL_HAS_INCREASED),
    );
    for oid in member_ids {
        // The level change may cross a pledge-class boundary (the on-head crown);
        // recompute per member before the UserInfo/CharInfo re-broadcast.
        let clan_rank = world
            .clans
            .get(&clan_id)
            .map_or(0, |c| c.pledge_class_of(oid));
        if let Some(p) = world.objects.get_component_mut::<Player>(&oid) {
            p.set_clan_rank(clan_rank);
        }
        // Some items can only be worn with a certain rank.
        crate::game_loop::items::check_item_restriction(world, oid);
        super::character::player_info::broadcast_user_info(world, oid);
    }
    let leader_id = world.clans.get(&clan_id).map(|c| c.leader_id).unwrap_or(0);
    if leader_id != 0 && client_for_player(world, leader_id).is_some() {
        if level >= super::siege::SIEGE_CLAN_MIN_LEVEL {
            apply_siege_skills_to_leader(world, clan_id, leader_id);
        } else {
            remove_siege_skills_from_leader(world, leader_id);
        }
        // From level 5 a clan can collect reputation.
        if level > 4
            && let Some(cid) = client_for_player(world, leader_id)
        {
            helpers::send_sm_bare_to_client(
                world,
                cid,
                sm_ids::NOW_THAT_YOUR_CLAN_LEVEL_IS_ABOVE_LEVEL_5_IT_CAN_ACCUMULATE_CLAN_REPUTATION_POINTS,
            );
        }
    }
}

/// Adds points to the clan's reputation, or takes them away if negative. Returns the new
/// value.
///
/// The clan skills only work while the reputation is above 0. The members lose them when it
/// falls to 0 and get them back when it rises again.
pub(crate) fn add_clan_reputation(world: &mut World, clan_id: i32, points: i32) -> Option<i32> {
    let clan = world.clans.get_mut(&clan_id)?;
    let had_reputation = clan.reputation_score > 0;
    let new_score = clan.add_reputation_score(points);
    let _ = world.db.send(DbCommand::UpdateClanReputation {
        clan_id,
        reputation: new_score,
    });
    let has_reputation = new_score > 0;
    if has_reputation != had_reputation {
        clan_skills::switch_clan_skills(world, clan_id, has_reputation);
    }
    let info = pledge_show_info_update_of(world, clan_id).expect("checked above");
    broadcast_to_clan(world, clan_id, &info);
    Some(new_score)
}

/// Destroys a clan. Its members lose the clan and its skills, its wars end and its hall and
/// sieges are given up.
pub(crate) fn destroy_clan(world: &mut World, clan_id: i32) {
    let (leader_id, member_ids) = {
        let Some(clan) = world.clans.get(&clan_id) else {
            return;
        };
        (
            clan.leader_id,
            clan.members.iter().map(|m| m.char_id).collect::<Vec<_>>(),
        )
    };
    crate::game_loop::hall_siege::on_clan_destroyed(world, clan_id);
    hall_ownership::on_clan_destroyed(world, clan_id);
    crate::game_loop::siege::on_clan_destroyed(world, clan_id);
    // The members must still be in the clan to get this message.
    broadcast_to_clan(
        world,
        clan_id,
        &crate::network::enter_world::system_message(sm_ids::CLAN_HAS_DISPERSED),
    );

    let leader_expiry = now_millis() + clan_create_cooldown_ms(world);
    let delete_all = server_packets::pledge_show_member_list_delete_all();
    for oid in &member_ids {
        let online = {
            if let Some(p) = world.objects.get_component_mut::<Player>(oid) {
                p.clan_id = 0;
                p.clan_privs = 0;
                p.clan_leader = false;
                p.set_clan_rank(0);
                p.ally_id = 0;
                p.lvl_joined_academy = 0;
                p.apprentice = 0;
                p.sponsor = 0;
                if *oid == leader_id {
                    p.clan_create_expiry_time = leader_expiry;
                }
                // Only nobles keep their title.
                if !p.is_noble {
                    p.title.clear();
                }
                true
            } else {
                false
            }
        };
        if online {
            // The ex-members stay online, so the pledge skills must drop.
            remove_clan_skills_from_member(world, *oid);
            send_to_player(world, *oid, delete_all.clone());
        }
    }
    world.clans.remove(&clan_id);
    wars::forget_wars_of(world, clan_id);
    let _ = world.db.send(DbCommand::DestroyClan {
        clan_id,
        leader_id,
        leader_expiry,
    });
    // broadcastUserInfo for the now clan-less online members.
    for oid in member_ids {
        super::character::player_info::broadcast_user_info(world, oid);
    }
}

/// `RequestPledgeInfo`: answers with the name of a clan and its alliance.
pub(crate) fn handle_request_pledge_info(world: &World, client_id: u32, body: &[u8]) {
    if !matches!(
        world.clients.get(&client_id),
        Some(crate::session::ClientSession::InGame(_))
    ) {
        return;
    }
    let Some(clan_id) = PacketReader::new(body).read_i32() else {
        return;
    };
    let Some(clan) = world.clans.get(&clan_id) else {
        return;
    };
    send_to_client(world, client_id, server_packets::pledge_info(clan));
}

/// A member logs in: updates the member list of the clan and tells the others.
pub(crate) fn on_enter_world(world: &mut World, client_id: u32, object_id: i32) {
    let Some(p) = world.objects.get_component::<Player>(&object_id) else {
        return;
    };
    let clan_id = p.clan_id;
    if clan_id == 0 {
        return;
    }
    let level = p.level;
    let (is_leader, clan_rank) = world
        .clans
        .get(&clan_id)
        .map(|c| (c.leader_id == object_id, c.pledge_class_of(object_id)))
        .unwrap_or((false, 0));
    // The leader has all rights. Everyone else has those of their rank, whatever is stored
    // with the character.
    let rank_privs = {
        let grade = p.power_grade;
        world.clans.get(&clan_id).map(|c| {
            let grade = if grade == 0 {
                default_rank_of_unit(p.pledge_type)
            } else {
                grade
            };
            (grade, c.rank_privs_of(grade))
        })
    };
    sync_clan_insignia(world, clan_id, object_id);
    crate::game_loop::siege::on_enter_world(world, object_id);
    crate::game_loop::hall_siege::on_enter_world(world, object_id);
    if let Some(p) = world.objects.get_component_mut::<Player>(&object_id) {
        p.clan_leader = is_leader;
        p.set_clan_rank(clan_rank);
        if is_leader {
            p.clan_privs = ALL_CLAN_PRIVILEGES;
            p.power_grade = 1;
        } else if let Some((grade, privs)) = rank_privs {
            p.power_grade = grade;
            p.clan_privs = privs;
        }
    }
    let Some(clan) = world.clans.get_mut(&clan_id) else {
        warn!("Player {object_id} carries unknown clan id {clan_id}.");
        return;
    };
    if let Some(m) = clan.members.iter_mut().find(|m| m.char_id == object_id) {
        m.level = level;
    }
    for pkt in pledge_member_list_burst(world, clan_id) {
        send_to_client(world, client_id, pkt);
    }
    let clan = world.clans.get(&clan_id).expect("checked above");
    send_to_client(
        world,
        client_id,
        server_packets::pledge_status_changed(clan),
    );
    notify_members(world, clan_id, object_id, true);
    apply_clan_skills_to_member(world, clan_id, object_id);
    apply_siege_skills_to_leader(world, clan_id, object_id);
}

/// A member leaves the world: tells the others.
pub(crate) fn on_leave_world(world: &World, object_id: i32, clan_id: i32) {
    if clan_id == 0 {
        return;
    }
    notify_members(world, clan_id, object_id, false);
}

/// `PledgeShowMemberListUpdate` about `subject` to every *other* online
/// clan member.
fn notify_members(world: &World, clan_id: i32, subject: i32, online: bool) {
    let Some(clan) = world.clans.get(&clan_id) else {
        return;
    };
    let Some(subject_member) = clan.member(subject) else {
        return;
    };
    let pkt = server_packets::pledge_show_member_list_update(subject_member, online);
    for m in &clan.members {
        if m.char_id == subject {
            continue;
        }
        send_to_player(world, m.char_id, pkt.clone());
    }
}

/// Sends a packet to every online member.
pub(crate) fn broadcast_to_clan(world: &World, clan_id: i32, pkt: &[u8]) {
    let Some(clan) = world.clans.get(&clan_id) else {
        return;
    };
    for m in &clan.members {
        send_to_player(world, m.char_id, pkt.to_vec());
    }
}

pub(crate) const MS_PER_TICK: i64 = 100;

pub(crate) fn send_to_member(world: &World, oid: i32, pkt: Vec<u8>) {
    send_to_player(world, oid, pkt);
}

/// The clan id, the rights in the clan, and whether the player leads it. `None` without a
/// clan.
pub(crate) fn clan_membership(world: &World, player_oid: i32) -> Option<(i32, i32, bool)> {
    world
        .objects
        .get_component::<Player>(&player_oid)
        .filter(|p| p.clan_id != 0)
        .map(|p| (p.clan_id, p.clan_privs, p.clan_leader))
}

/// The clan that the player leads, or `None`.
pub(crate) fn clan_leader_of(world: &World, player_oid: i32) -> Option<i32> {
    clan_membership(world, player_oid)
        .and_then(|(clan_id, _, is_leader)| is_leader.then_some(clan_id))
}

/// Copies the ids of the alliance and the crests to a member, because the packets about a
/// player read them there. All are 0 if the clan is gone.
pub(crate) fn sync_clan_insignia(world: &mut World, clan_id: i32, player_oid: i32) {
    let (ally_id, ally_crest_id, clan_crest_id, clan_crest_large_id) = world
        .clans
        .get(&clan_id)
        .map(|c| (c.ally_id, c.ally_crest_id, c.crest_id, c.crest_large_id))
        .unwrap_or((0, 0, 0, 0));
    if let Some(p) = world.objects.get_component_mut::<Player>(&player_oid) {
        p.ally_id = ally_id;
        p.ally_crest_id = ally_crest_id;
        p.clan_crest_id = clan_crest_id;
        p.clan_crest_large_id = clan_crest_large_id;
    }
}

/// Whether the player has a right in the clan. The leader has all of them.
pub(crate) fn has_clan_privilege(world: &World, oid: i32, privilege: i32) -> bool {
    let Some(p) = world.objects.get_component::<Player>(&oid) else {
        return false;
    };
    world
        .clans
        .get(&p.clan_id)
        .is_some_and(|c| c.has_privilege(oid, p.clan_privs, privilege))
}

/// A graduate of the academy may join another clan at once.
pub(crate) fn remove_clan_member_for_academy(world: &mut World, clan_id: i32, member_oid: i32) {
    remove_clan_member(world, clan_id, member_oid, 0);
}

/// Whether the player stands in the siege zone of any castle, even if no siege is running.
pub(crate) fn in_siege_zone(world: &World, player_oid: i32) -> bool {
    world
        .objects
        .get_component::<crate::model::components::space::Position>(&player_oid)
        .and_then(|pos| world.data.zone_data.siege_castle_at(pos.x, pos.y, pos.z))
        .is_some()
}

/// Whether the clan attacks or defends in a running siege.
pub(crate) fn is_in_siege_battle(world: &World, clan_id: i32) -> bool {
    world
        .sieges
        .values()
        .any(|s| s.in_progress && (s.is_attacker(clan_id) || s.is_defender(clan_id)))
}

/// Returns true if one of the two players already has an open request, and tells the player
/// who is busy.
pub(crate) fn refuse_if_busy(world: &World, player: i32, target_oid: i32) -> bool {
    let busy = world
        .objects
        .has_component::<crate::model::components::social::PendingRequest>(&player)
        || world
            .objects
            .has_component::<crate::model::components::social::PendingRequest>(&target_oid);
    if busy {
        helpers::send_sm_to_player(
            world,
            player,
            sm_ids::S1_IS_BUSY_PLEASE_TRY_AGAIN_LATER,
            &[SmParam::Text(player_name_or_empty(world, target_oid))],
        );
    }
    busy
}

/// Returns true if the player blocks everyone and so cannot invite anyone, and tells the player.
fn refuse_if_blocking_everyone(world: &World, player: i32) -> bool {
    let is_blocking = block_list::is_blocking_everyone(world, player);
    if is_blocking {
        helpers::send_sm_bare_to_player(world, player, sm_ids::YOU_ARE_NOW_BLOCKING_EVERYTHING);
    }
    is_blocking
}

/// Returns true if the target takes no invitation from the player, and tells the player.
/// `on_list_message` is the message for a player on the target's list.
fn refuse_if_blocked_by(world: &World, player: i32, target: i32, on_list_message: i16) -> bool {
    let message = if block_list::is_blocking_everyone(world, target) {
        sm_ids::S1_IS_BLOCKING_EVERYTHING
    } else if block_list::is_in_block_list(world, target, player) {
        on_list_message
    } else {
        return false;
    };
    let target_name = player_name_or_empty(world, target);
    helpers::send_sm_to_player(world, player, message, &[SmParam::Text(target_name)]);
    true
}

/// Returns true if the player has no clan, and tells the player.
pub(crate) fn refuse_if_clanless(world: &World, player_oid: i32, clan_id: i32) -> bool {
    if clan_id != 0 {
        return false;
    }
    helpers::send_sm_bare_to_player(
        world,
        player_oid,
        sm_ids::YOU_ARE_NOT_A_CLAN_MEMBER_AND_CANNOT_PERFORM_THIS_ACTION,
    );
    true
}

/// The name of a clan, or `None` if it does not exist.
pub(crate) fn clan_name(world: &World, clan_id: i32) -> Option<String> {
    world.clans.get(&clan_id).map(|c| c.name.clone())
}

/// The name of a clan, or an empty text if there is no such clan.
pub(crate) fn clan_name_or_empty(world: &World, clan_id: i32) -> String {
    clan_name(world, clan_id).unwrap_or_default()
}

/// The player's clan, or `None` without one.
pub(crate) fn clan_of(world: &World, player_object_id: i32) -> Option<i32> {
    world
        .objects
        .get_component::<Player>(&player_object_id)
        .map(|p| p.clan_id)
        .filter(|&clan_id| clan_id != 0)
}

/// The player's clan id and rights. The id is 0 without a clan. `None` if the player is not
/// in the world.
pub(crate) fn clan_and_privs(world: &World, player_object_id: i32) -> Option<(i32, i32)> {
    world
        .objects
        .get_component::<Player>(&player_object_id)
        .map(|p| (p.clan_id, p.clan_privs))
}

/// The clan the player leads.
pub(crate) fn led_clan_id(world: &World, player_object_id: i32) -> Option<i32> {
    let (clan_id, _) = clan_and_privs(world, player_object_id)?;
    let clan = world.clans.get(&clan_id)?;
    (clan.leader_id == player_object_id).then_some(clan_id)
}

/// The player's clan id, or 0 without one. Prefer [`clan_of`]: with 0, two players without
/// a clan look like members of the same clan.
pub(crate) fn clan_of_or_zero(world: &World, player_object_id: i32) -> i32 {
    clan_of(world, player_object_id).unwrap_or(0)
}
