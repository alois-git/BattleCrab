use super::academy;
use super::add_clan_reputation;
use super::add_clan_skill;
use super::broadcast_to_clan;
use super::clan_leader_of;
use super::clan_membership;
use super::clan_skill_pairs;
use super::has_clan_privilege;
use super::online_members;
use super::send_to_member;
use super::set_clan_level;
use crate::db::DbCommand;
use crate::game_loop::character::inventory;
use crate::game_loop::helpers::{send_npc_html, send_to_client};
use crate::game_loop::net::broadcast;
use crate::game_loop::space::position::maybe_position;
use crate::game_loop::{clans, helpers};
use crate::model::Player;
use crate::model::clan::{Clan, ClanMember, SUBUNIT_ACADEMY, default_rank_of_unit};
use crate::network::server_packets;
use crate::network::server_packets::SmParam;
use crate::network::server_packets::sm_ids;
use crate::world::World;
use commons::network::PacketReader;
use commons::util::now_millis;

/// `AcquireSkillType.PLEDGE` on the wire (skill lists + acquire packets).
const ACQUIRE_TYPE_PLEDGE: i16 = crate::network::enter_world::acquire_skill_type::PLEDGE as i16;

const ADENA: i32 = 57;
const BLOOD_MARK: i32 = 1419;
const ALLIANCE_MANIFESTO: i32 = 3874;
const SEAL_OF_ASPIRATION: i32 = 3870;

/// What a clan pays for its next level.
enum LevelUpPrice {
    /// Paid by the leader, to reach levels 1 to 5.
    Leader { sp: i64, item_id: i32, count: i64 },
    /// Paid by the clan, to reach levels 6 to 8.
    Clan { reputation: i32, members: i32 },
}

fn level_up_price(world: &World, level: i32) -> Option<LevelUpPrice> {
    let leader = |sp, item_id, count| Some(LevelUpPrice::Leader { sp, item_id, count });
    match level {
        0 => leader(20_000, ADENA, 650_000),
        1 => leader(100_000, ADENA, 2_500_000),
        2 => leader(350_000, BLOOD_MARK, 1),
        3 => leader(1_000_000, ALLIANCE_MANIFESTO, 1),
        4 => leader(2_500_000, SEAL_OF_ASPIRATION, 1),
        5..=7 => {
            let step = (level - 5) as usize;
            let feature = &world.cfg.feature;
            Some(LevelUpPrice::Clan {
                reputation: feature.clan_level_reputation_costs[step],
                members: feature.clan_level_member_requirements[step],
            })
        }
        _ => None,
    }
}

/// Raises the level of the clan, if the leader can pay.
pub(crate) fn handle_increase_clan_level(world: &mut World, client_id: u32, player_oid: i32) {
    let Some(clan_id) = clan_leader_of(world, player_oid) else {
        helpers::send_sm_bare_to_client(
            world,
            client_id,
            sm_ids::YOU_ARE_NOT_AUTHORIZED_TO_DO_THAT,
        );
        return;
    };
    let Some(clan) = world.clans.get(&clan_id) else {
        return;
    };
    if now_millis() < clan.dissolving_expiry_time {
        helpers::send_sm_bare_to_client(
            world,
            client_id,
            sm_ids::YOU_CANNOT_RAISE_YOUR_CLAN_LEVEL_DURING_THE_TERM_OF_DISPERSION_POSTPONEMENT,
        );
        return;
    }
    let level = clan.level;
    let Some(price) = level_up_price(world, level) else {
        return;
    };
    let paid = match price {
        LevelUpPrice::Leader { sp, item_id, count } => {
            pay_as_leader(world, client_id, player_oid, sp, item_id, count)
        }
        LevelUpPrice::Clan {
            reputation,
            members,
        } => pay_as_clan(world, clan_id, player_oid, reputation, members),
    };
    if !paid {
        helpers::send_sm_bare_to_client(
            world,
            client_id,
            sm_ids::THE_CONDITIONS_NECESSARY_TO_INCREASE_THE_CLAN_S_LEVEL_HAVE_NOT_BEEN_MET,
        );
        return;
    }

    crate::game_loop::character::player_info::broadcast_user_info(world, player_oid);
    set_clan_level(world, clan_id, level + 1);

    const CLAN_LEVEL_UP_EFFECT: i32 = 5103;
    if let Some(pos) = maybe_position(world, player_oid) {
        let use_pkt = server_packets::magic_skill_use_raw(
            (player_oid, pos.x, pos.y, pos.z),
            (player_oid, pos.x, pos.y, pos.z),
            CLAN_LEVEL_UP_EFFECT,
            1,
            0,
        );
        broadcast::broadcast_including_self(world, player_oid, &use_pkt);
        let launched = server_packets::magic_skill_launched(
            player_oid,
            CLAN_LEVEL_UP_EFFECT,
            1,
            &[player_oid],
        );
        broadcast::broadcast_including_self(world, player_oid, &launched);
    }
}

fn pay_as_leader(
    world: &mut World,
    client_id: u32,
    player_oid: i32,
    sp: i64,
    item_id: i32,
    count: i64,
) -> bool {
    let has_sp = world
        .objects
        .get_component::<Player>(&player_oid)
        .is_some_and(|p| p.sp >= sp);
    if !has_sp || !inventory::take_exactly(world, client_id, player_oid, item_id, count) {
        return false;
    }
    if let Some(p) = world.objects.get_component_mut::<Player>(&player_oid) {
        p.sp -= sp;
    }
    if item_id == ADENA {
        helpers::send_sm_to_player(
            world,
            player_oid,
            sm_ids::S1_ADENA_DISAPPEARED,
            &[SmParam::Long(count)],
        );
    }
    helpers::send_sm_to_player(
        world,
        player_oid,
        sm_ids::YOUR_SP_HAS_DECREASED_BY_S1,
        &[SmParam::Int(sp as i32)],
    );
    if item_id != ADENA {
        helpers::send_sm_to_player(
            world,
            player_oid,
            sm_ids::S1_HAS_DISAPPEARED,
            &[SmParam::ItemName(item_id)],
        );
    }
    true
}

fn pay_as_clan(
    world: &mut World,
    clan_id: i32,
    player_oid: i32,
    reputation: i32,
    members: i32,
) -> bool {
    let meets_price = world
        .clans
        .get(&clan_id)
        .is_some_and(|c| c.reputation_score >= reputation && c.members.len() >= members as usize);
    if !meets_price {
        return false;
    }
    add_clan_reputation(world, clan_id, -reputation);
    helpers::send_sm_to_player(
        world,
        player_oid,
        sm_ids::S1_POINTS_HAVE_BEEN_DEDUCTED_FROM_THE_CLAN_S_REPUTATION_SCORE,
        &[SmParam::Int(reputation)],
    );
    true
}

/// Shows the leader the clan skills that can be learned. Without any, the leader is told
/// when to come back. Other players get `NotClanLeader.htm`.
pub(crate) fn show_pledge_skill_list(world: &World, client_id: u32, player_oid: i32) {
    let Some(clan_id) = clan_leader_of(world, player_oid) else {
        send_villagemaster_html(world, client_id, "NotClanLeader.htm");
        return;
    };
    let Some(clan) = world.clans.get(&clan_id) else {
        return;
    };
    let available = world
        .data
        .pledge_skill_trees
        .available_pledge_skills(clan.level, &clan.skills);
    if available.is_empty() {
        if clan.level < 8 {
            let next = if clan.level < 5 { 5 } else { clan.level + 1 };
            helpers::send_sm_to_player(
                world,
                player_oid,
                sm_ids::YOU_DO_NOT_HAVE_ANY_FURTHER_SKILLS_TO_LEARN_COME_BACK_WHEN_YOU_HAVE_REACHED_LEVEL_S1,
                &[SmParam::Int(next)],
            );
        } else {
            send_villagemaster_html(world, client_id, "NoMoreSkills.htm");
        }
        return;
    }
    // The last value is the required social rank. It is always 0 here.
    use crate::network::enter_world::{AcquireSkillRow, acquire_skill_list, acquire_skill_type};
    let rows: Vec<AcquireSkillRow> = available
        .iter()
        .map(|l| AcquireSkillRow {
            id: l.skill_id,
            next_level: l.skill_level,
            max_level: l.skill_level,
            sp_cost: l.level_up_sp.min(i32::MAX as i64) as i32,
            requirements: 0,
        })
        .collect();
    if let Some(list) = acquire_skill_list(acquire_skill_type::PLEDGE, &rows) {
        send_to_client(world, client_id, list);
    }
}

/// Shows a page of the clan master.
fn send_villagemaster_html(world: &World, client_id: u32, file: &str) {
    let html = crate::data::htm_cache::read_htm_for_client(
        world,
        client_id,
        format!(
            "{}data/scripts/ai/others/VillageMaster/ClanMaster/{file}",
            world.data.root
        ),
    )
    .unwrap_or_else(|| "<html><body>My Text is missing:<br></body></html>".to_string());
    send_npc_html(world, client_id, 0, &html);
}

/// The leader clicked a clan skill: shows what it costs.
pub(crate) fn handle_request_pledge_skill_info(
    world: &World,
    client_id: u32,
    skill_id: i32,
    skill_level: i32,
) {
    let Some(player) = world.player_oid(client_id) else {
        return;
    };
    if clan_leader_of(world, player).is_none() {
        return;
    }
    let Some(learn) = world
        .data
        .pledge_skill_trees
        .pledge_skill(skill_id, skill_level)
    else {
        return;
    };
    send_to_client(
        world,
        client_id,
        server_packets::acquire_skill_info(
            learn.skill_id,
            learn.skill_level,
            learn.level_up_sp as i32,
            ACQUIRE_TYPE_PLEDGE as i32,
            &[], // the pledge tree here carries no required items
        ),
    );
}

/// The leader learns a clan skill, which costs reputation. With `LifeCrystalNeeded` it also
/// costs items. These are taken one after the other, so a leader who lacks the second item
/// has already lost the first.
pub(crate) fn handle_learn_pledge_skill(
    world: &mut World,
    client_id: u32,
    skill_id: i32,
    skill_level: i32,
) {
    let Some(player) = world.player_oid(client_id) else {
        return;
    };
    let Some(clan_id) = clan_leader_of(world, player) else {
        return;
    };
    let Some(clan) = world.clans.get(&clan_id) else {
        return;
    };
    let Some(learn) = world
        .data
        .pledge_skill_trees
        .pledge_skill(skill_id, skill_level)
        .cloned()
    else {
        return;
    };
    // The client only offers the next level of a skill, and only if the clan's level is
    // high enough.
    if clan.skills.get(&skill_id).copied().unwrap_or(0) != skill_level - 1
        || clan.level < learn.get_level
    {
        return;
    }
    let rep_cost = learn.level_up_sp as i32;
    if clan.reputation_score < rep_cost {
        helpers::send_sm_bare_to_player(
            world,
            player,
            sm_ids::THE_ATTEMPT_TO_ACQUIRE_THE_SKILL_HAS_FAILED_BECAUSE_OF_AN_INSUFFICIENT_CLAN_REPUTATION_SCORE,
        );
        show_pledge_skill_list(world, client_id, player);
        return;
    }
    if world.cfg.character.life_crystal_needed {
        for &(item_id, count) in &learn.required_items {
            if !crate::game_loop::character::inventory::take_exactly(
                world, client_id, player, item_id, count,
            ) {
                helpers::send_sm_bare_to_player(
                    world,
                    player,
                    sm_ids::YOU_DO_NOT_HAVE_THE_NECESSARY_MATERIALS_OR_PREREQUISITES_TO_LEARN_THIS_SKILL,
                );
                show_pledge_skill_list(world, client_id, player);
                return;
            }
            helpers::send_sm_to_player(
                world,
                player,
                sm_ids::S2_S1_HAS_DISAPPEARED,
                &[SmParam::ItemName(item_id), SmParam::Long(count)],
            );
        }
    }
    // `takeReputationScore` (negative add: clamp + persist + pledge-window
    // refresh to every online member).
    add_clan_reputation(world, clan_id, -rep_cost);
    helpers::send_sm_to_player(
        world,
        player,
        sm_ids::S1_POINTS_HAVE_BEEN_DEDUCTED_FROM_THE_CLAN_S_REPUTATION_SCORE,
        &[SmParam::Int(rep_cost)],
    );
    add_clan_skill(world, clan_id, skill_id, skill_level);
    let pkt = server_packets::pledge_skill_list(&clan_skill_pairs(world, clan_id));
    for oid in online_members(world, clan_id) {
        send_to_member(world, oid, pkt.clone());
    }
    send_to_client(world, client_id, server_packets::acquire_skill_done());
    show_pledge_skill_list(world, client_id, player);
}

use crate::model::clan::{CL_MANAGE_RANKS, RANK9_PRIVS_MASK};

/// Clears the clan window of every online member and sends the member list again.
pub(crate) fn broadcast_clan_status(world: &World, clan_id: i32) {
    if !world.clans.contains_key(&clan_id) {
        return;
    }
    let delete_all = server_packets::pledge_show_member_list_delete_all();
    let burst = super::pledge_member_list_burst(world, clan_id);
    for oid in online_members(world, clan_id) {
        send_to_member(world, oid, delete_all.clone());
        for pkt in &burst {
            send_to_member(world, oid, pkt.clone());
        }
    }
}

/// `RequestPledgePower` (0xCC): action 1 shows the rights of a rank, action 2 lets the
/// leader change them. Rank 9, the academy, can only get some of the rights.
pub(crate) fn handle_request_pledge_power(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(player) = world.player_oid(client_id) else {
        return;
    };
    let mut r = PacketReader::new(body);
    let Some(rank) = r.read_i32() else { return };
    let Some(action) = r.read_i32() else { return };
    let privs = if action == 2 {
        r.read_i32().unwrap_or(0)
    } else {
        0
    };

    let Some((clan_id, _, is_leader)) = clan_membership(world, player) else {
        return;
    };
    if action == 2 && is_leader {
        let privs = if rank == 9 {
            privs & RANK9_PRIVS_MASK
        } else {
            privs
        };
        set_rank_privs(world, clan_id, rank, privs);
    }
    if action == 1 {
        let current = world
            .clans
            .get(&clan_id)
            .map(|c| c.rank_privs_of(rank))
            .unwrap_or(0);
        send_to_client(
            world,
            client_id,
            server_packets::manage_pledge_power(current),
        );
    }
}

/// Saves the rights of a rank and gives them to the online members who have it.
fn set_rank_privs(world: &mut World, clan_id: i32, rank: i32, privs: i32) {
    let Some(clan) = world.clans.get_mut(&clan_id) else {
        return;
    };
    clan.rank_privs.insert(rank, privs);
    let leader_id = clan.leader_id;
    let member_ids: Vec<i32> = clan.members.iter().map(|m| m.char_id).collect();
    let _ = world.db.send(DbCommand::SaveClanRankPrivs {
        clan_id,
        rank,
        privs,
    });
    for oid in member_ids {
        if oid == leader_id {
            continue;
        }
        let holds_rank = world
            .objects
            .get_component::<Player>(&oid)
            .is_some_and(|p| p.power_grade == rank);
        if holds_rank {
            if let Some(p) = world.objects.get_component_mut::<Player>(&oid) {
                p.clan_privs = privs;
            }
            crate::game_loop::character::player_info::broadcast_user_info(world, oid);
        }
    }
    broadcast_clan_status(world, clan_id);
}

/// `RequestPledgePowerGradeList` (0xD0:0x13): sends all nine ranks.
pub(crate) fn handle_request_pledge_power_grade_list(world: &World, client_id: u32) {
    let Some(player) = world.player_oid(client_id) else {
        return;
    };
    if clan_membership(world, player).is_none() {
        return;
    }
    let ranks: Vec<i32> = (1..=9).collect();
    send_to_client(
        world,
        client_id,
        server_packets::pledge_power_grade_list(&ranks),
    );
}

/// Resolve a named member of the acting player's clan; `None` when the player
/// is clanless or the name is not in the roster.
fn clan_member_by_name(world: &World, player: i32, name: &str) -> Option<(i32, ClanMember)> {
    let clan_id = clans::clan_of(world, player)?;
    let clan = world.clans.get(&clan_id)?;
    clan.member_by_name(name).map(|m| (clan_id, m.clone()))
}

/// `RequestPledgeMemberPowerInfo` (ex 0x14): one member's rank + that rank's
/// current privilege mask.
pub(crate) fn handle_request_pledge_member_power_info(
    world: &World,
    client_id: u32,
    ex_body: &[u8],
) {
    let Some(player) = world.player_oid(client_id) else {
        return;
    };
    let mut r = PacketReader::new(ex_body);
    let Some(_unk) = r.read_i32() else { return };
    let Some(name) = r.read_string() else { return };
    let Some((clan_id, member)) = clan_member_by_name(world, player, &name) else {
        return;
    };
    // The live grade for an online member (roster snapshots refresh lazily).
    let grade = world
        .objects
        .get_component::<Player>(&member.char_id)
        .map(|p| p.power_grade)
        .unwrap_or(member.power_grade);
    let privs = world
        .clans
        .get(&clan_id)
        .map(|c| c.rank_privs_of(grade))
        .unwrap_or(0);
    send_to_client(
        world,
        client_id,
        server_packets::pledge_receive_power_info(grade, &member.name, privs),
    );
}

/// `RequestPledgeMemberList` (0x4D): the clan window asks for the members again.
pub(crate) fn handle_request_pledge_member_list(world: &mut World, client_id: u32) {
    let Some(player) = world.player_oid(client_id) else {
        return;
    };
    let Some(clan_id) = clans::clan_of(world, player) else {
        return;
    };
    for pkt in super::pledge_member_list_burst(world, clan_id) {
        send_to_client(world, client_id, pkt);
    }
    crate::game_loop::character::player_info::send_user_info(world, player);
}

/// `RequestPledgeMemberInfo` (ex 0x16): the member-detail pane.
pub(crate) fn handle_request_pledge_member_info(world: &World, client_id: u32, ex_body: &[u8]) {
    let Some(player) = world.player_oid(client_id) else {
        return;
    };
    let mut r = PacketReader::new(ex_body);
    let Some(_unk) = r.read_i32() else { return };
    let Some(name) = r.read_string() else { return };
    let Some((clan_id, mut member)) = clan_member_by_name(world, player, &name) else {
        return;
    };
    // Live title/grade for online members.
    if let Some(p) = world.objects.get_component::<Player>(&member.char_id) {
        member.title = p.title.clone();
        member.power_grade = p.power_grade;
    }
    send_member_info(world, client_id, clan_id, member);
}

/// Shows a member's details in the clan window.
fn send_member_info(world: &World, client_id: u32, clan_id: i32, member: ClanMember) {
    // For a member of a unit this is the name of the unit.
    let unit_name = world
        .clans
        .get(&clan_id)
        .map(|c| {
            if member.pledge_type == 0 {
                c.name.clone()
            } else {
                c.sub_pledges
                    .get(&member.pledge_type)
                    .map(|sp| sp.name.clone())
                    .unwrap_or_else(|| c.name.clone())
            }
        })
        .unwrap_or_default();
    let partner_name = academy::partner_name(world, clan_id, member.char_id);
    send_to_client(
        world,
        client_id,
        server_packets::pledge_receive_member_info(&member, &unit_name, &partner_name),
    );
}

/// `RequestPledgeSetMemberPowerGrade` (0xD0:0x15): gives a member another rank, but never
/// the leader. The member gets the rights of the new rank at the next login, or when the
/// rights of that rank are edited.
pub(crate) fn handle_request_pledge_set_member_power_grade(
    world: &mut World,
    client_id: u32,
    ex_body: &[u8],
) {
    let Some(player) = world.player_oid(client_id) else {
        return;
    };
    let mut r = PacketReader::new(ex_body);
    let Some(name) = r.read_string() else { return };
    let Some(grade) = r.read_i32() else { return };

    let Some((clan_id, privs, _)) = clan_membership(world, player) else {
        return;
    };
    let has_priv = world
        .clans
        .get(&clan_id)
        .is_some_and(|c| c.has_privilege(player, privs, CL_MANAGE_RANKS));
    if !has_priv {
        helpers::send_sm_bare_to_player(world, player, sm_ids::YOU_ARE_NOT_AUTHORIZED_TO_DO_THAT);
        return;
    }
    if !(1..=9).contains(&grade) {
        return;
    }
    let Some((_, member)) = clan_member_by_name(world, player, &name) else {
        return;
    };
    let leader_id = world.clans.get(&clan_id).map(|c| c.leader_id).unwrap_or(0);
    if member.char_id == leader_id {
        return;
    }
    // Academy members always have rank 9.
    if academy::member_is_academy(world, clan_id, member.char_id) {
        helpers::send_sm_bare_to_player(
            world,
            player,
            sm_ids::THAT_PRIVILEGE_CANNOT_BE_GRANTED_TO_A_CLAN_ACADEMY_MEMBER,
        );
        return;
    }

    if let Some(c) = world.clans.get_mut(&clan_id)
        && let Some(m) = c.members.iter_mut().find(|m| m.char_id == member.char_id)
    {
        m.power_grade = grade;
    }
    if let Some(p) = world.objects.get_component_mut::<Player>(&member.char_id) {
        p.power_grade = grade;
    }
    let _ = world.db.send(DbCommand::UpdateCharPowerGrade {
        char_id: member.char_id,
        power_grade: grade,
    });

    let online = helpers::client_for_player(world, member.char_id).is_some();
    let update = {
        let c = world.clans.get(&clan_id).expect("checked above");
        c.member(member.char_id)
            .map(|m| server_packets::pledge_show_member_list_update(m, online))
    };
    if let Some(pkt) = update {
        broadcast_to_clan(world, clan_id, &pkt);
    }
    let sm = server_packets::system_message_with(
        sm_ids::CLAN_MEMBER_S1_S_PRIVILEGE_LEVEL_HAS_BEEN_CHANGED_TO_S2,
        &[SmParam::Text(member.name.clone()), SmParam::Int(grade)],
    );
    broadcast_to_clan(world, clan_id, &sm);
    broadcast_clan_status(world, clan_id);
}

/// `RequestPledgeReorganizeMember` (0xD0:0x2C): swaps two members between their units.
/// `member_name` goes to `new_pledge_type`, and `selected_member` takes the place that
/// became free.
pub(crate) fn handle_request_pledge_reorganize_member(
    world: &mut World,
    client_id: u32,
    ex_body: &[u8],
) {
    let Some(player) = world.player_oid(client_id) else {
        return;
    };
    let mut r = PacketReader::new(ex_body);
    let (Some(is_member_selected), Some(member_name), Some(new_pledge_type), Some(selected_name)) =
        (r.read_i32(), r.read_string(), r.read_i32(), r.read_string())
    else {
        return;
    };
    let Some((clan_id, _)) = clans::clan_and_privs(world, player) else {
        return;
    };
    let Some(clan) = world.clans.get(&clan_id) else {
        return;
    };
    if clan.leader_id != player {
        helpers::send_sm_bare_to_player(world, player, sm_ids::ONLY_THE_CLAN_LEADER_IS_ENABLED);
        return;
    }
    let Some(member) = clan.member_by_name(&member_name).cloned() else {
        return;
    };
    // Without a selected member the member just joins the new unit. Otherwise the two change
    // places.
    let swapped = (is_member_selected != 0)
        .then(|| clan.member_by_name(&selected_name).cloned())
        .flatten();
    let has_place = if is_member_selected == 0 {
        clan.sub_pledge_members_count(new_pledge_type) < clan.max_members_of(new_pledge_type)
    } else {
        swapped
            .as_ref()
            .is_some_and(|s| s.pledge_type == new_pledge_type && can_change_unit(clan, s))
    };
    let is_known_unit = new_pledge_type == 0
        || new_pledge_type != SUBUNIT_ACADEMY && clan.sub_pledges.contains_key(&new_pledge_type);
    if !is_known_unit
        || member.pledge_type == new_pledge_type
        || !can_change_unit(clan, &member)
        || !has_place
    {
        // The client has already moved the member in its window.
        send_member_info(world, client_id, clan_id, member);
        return;
    }

    let old_pledge_type = member.pledge_type;
    move_to_unit(world, clan_id, member.char_id, new_pledge_type);
    if let Some(swapped) = swapped {
        move_to_unit(world, clan_id, swapped.char_id, old_pledge_type);
    }
    broadcast_clan_status(world, clan_id);
}

/// The clan leader, the captains and the academy members stay in their unit.
fn can_change_unit(clan: &Clan, member: &ClanMember) -> bool {
    member.pledge_type != SUBUNIT_ACADEMY
        && member.char_id != clan.leader_id
        && clan.leader_sub_pledge_of(member.char_id) == 0
}

/// Moves a member to another unit, where they get the usual rank of that unit.
fn move_to_unit(world: &mut World, clan_id: i32, member_id: i32, pledge_type: i32) {
    let grade = default_rank_of_unit(pledge_type);
    store_unit_and_rank(world, clan_id, member_id, pledge_type, grade);
    let Some(clan) = world.clans.get(&clan_id) else {
        return;
    };
    let clan_rank = clan.pledge_class_of(member_id);
    let privs = clan.rank_privs_of(grade);
    if let Some(p) = world.objects.get_component_mut::<Player>(&member_id) {
        p.clan_privs = privs;
        p.set_clan_rank(clan_rank);
    }
    crate::game_loop::character::player_info::broadcast_user_info(world, member_id);
}

/// Sets and saves the unit and the rank of a member, online or not.
pub(super) fn store_unit_and_rank(
    world: &mut World,
    clan_id: i32,
    member_id: i32,
    pledge_type: i32,
    power_grade: i32,
) {
    if let Some(m) = world
        .clans
        .get_mut(&clan_id)
        .and_then(|c| c.members.iter_mut().find(|m| m.char_id == member_id))
    {
        m.pledge_type = pledge_type;
        m.power_grade = power_grade;
    }
    if let Some(p) = world.objects.get_component_mut::<Player>(&member_id) {
        p.pledge_type = pledge_type;
        p.power_grade = power_grade;
    }
    let _ = world.db.send(DbCommand::UpdateCharPledgeType {
        char_id: member_id,
        pledge_type,
    });
    let _ = world.db.send(DbCommand::UpdateCharPowerGrade {
        char_id: member_id,
        power_grade,
    });
}

/// Names a new clan leader. The change happens at the weekly reset, or at once if
/// `AltClanLeaderInstantActivation` is on.
pub(crate) fn handle_change_clan_leader(
    world: &mut World,
    client_id: u32,
    player_oid: i32,
    npc_oid: i32,
    name: &str,
) {
    if name.is_empty() {
        return;
    }
    let Some(p) = world.objects.get_component::<Player>(&player_oid) else {
        return;
    };
    let clan_id = p.clan_id;
    let player_name = p.name.clone();
    if clan_id == 0 || !p.clan_leader {
        helpers::send_sm_bare_to_client(
            world,
            client_id,
            sm_ids::YOU_ARE_NOT_AUTHORIZED_TO_DO_THAT,
        );
        return;
    }
    if player_name.eq_ignore_ascii_case(name) {
        return;
    }
    let Some((_, member)) = clan_member_by_name(world, player_oid, name) else {
        send_to_client(
            world,
            client_id,
            server_packets::system_message_with(
                sm_ids::S1_DOES_NOT_EXIST,
                &[SmParam::Text(name.to_string())],
            ),
        );
        return;
    };
    if helpers::client_for_player(world, member.char_id).is_none() {
        helpers::send_sm_bare_to_client(
            world,
            client_id,
            sm_ids::THAT_PLAYER_IS_NOT_CURRENTLY_ONLINE,
        );
        return;
    }
    if academy::member_is_academy(world, clan_id, member.char_id) {
        helpers::send_sm_bare_to_player(
            world,
            player_oid,
            sm_ids::THAT_PRIVILEGE_CANNOT_BE_GRANTED_TO_A_CLAN_ACADEMY_MEMBER,
        );
        return;
    }
    if world.cfg.character.alt_clan_leader_instant_activation {
        clans::force_new_leader(world, clan_id, member.char_id);
        return;
    }
    let already_pending = world
        .clans
        .get(&clan_id)
        .is_some_and(|c| c.new_leader_id != 0);
    let file = if already_pending {
        "9000-07-in-progress.htm"
    } else {
        if let Some(c) = world.clans.get_mut(&clan_id) {
            c.new_leader_id = member.char_id;
        }
        let _ = world.db.send(DbCommand::UpdateClanNewLeader {
            clan_id,
            new_leader_id: member.char_id,
        });
        "9000-07-success.htm"
    };
    send_clan_master_html(world, client_id, npc_oid, file);
}

pub(crate) fn handle_cancel_clan_leader_change(
    world: &mut World,
    client_id: u32,
    player_oid: i32,
    npc_oid: i32,
) {
    let Some(clan_id) = clan_leader_of(world, player_oid) else {
        helpers::send_sm_bare_to_client(
            world,
            client_id,
            sm_ids::YOU_ARE_NOT_AUTHORIZED_TO_DO_THAT,
        );
        return;
    };
    let pending = world
        .clans
        .get(&clan_id)
        .is_some_and(|c| c.new_leader_id != 0);
    if pending {
        if let Some(c) = world.clans.get_mut(&clan_id) {
            c.new_leader_id = 0;
        }
        let _ = world.db.send(DbCommand::UpdateClanNewLeader {
            clan_id,
            new_leader_id: 0,
        });
        send_clan_master_html(world, client_id, npc_oid, "9000-07-canceled.htm");
    } else {
        send_npc_html(
            world,
            client_id,
            npc_oid,
            "<html><body>You don't have clan leader delegation applications submitted yet!</body></html>",
        );
    }
}

/// Serve a `data/scripts/ai/others/VillageMaster/ClanMaster/<file>` page through the
/// clicked NPC (the leader-transfer confirmations live with the script htmls).
fn send_clan_master_html(world: &World, client_id: u32, npc_oid: i32, file: &str) {
    let html = crate::data::htm_cache::read_htm_for_client(
        world,
        client_id,
        format!(
            "{}data/scripts/ai/others/VillageMaster/ClanMaster/{file}",
            world.data.root
        ),
    )
    .unwrap_or_else(|| "<html><body>My Text is missing:<br></body></html>".to_string())
    .replace("%objectId%", &npc_oid.to_string());
    send_npc_html(world, client_id, npc_oid, &html);
}

/// `RequestGiveNickName` (0x0B): gives a title.
///
/// A noble can always change their own title. In all other cases the player needs the right
/// to give titles and a clan of level 3. The message goes to the player who gets the title.
pub(crate) fn handle_request_give_nick_name(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(player) = world.player_oid(client_id) else {
        return;
    };
    let mut r = PacketReader::new(body);
    let Some(target) = r.read_string() else {
        return;
    };
    let Some(title) = r.read_string() else { return };

    let (is_noble, own_name, clan_id) = match world.objects.get_component::<Player>(&player) {
        Some(p) => (p.is_noble, p.name.clone(), p.clan_id),
        None => return,
    };

    if !is_valid_title(&title) {
        helpers::send_sm_bare_to_client(
            world,
            client_id,
            sm_ids::NOT_WORKING_PLEASE_TRY_AGAIN_LATER,
        );
        return;
    }

    // "Noblesse can bestow a title to themselves".
    if is_noble && target.eq_ignore_ascii_case(&own_name) {
        set_title_and_broadcast(world, player, title);
        return;
    }

    if !has_clan_privilege(world, player, crate::model::clan::CL_GIVE_TITLE) {
        helpers::send_sm_bare_to_client(
            world,
            client_id,
            sm_ids::YOU_ARE_NOT_AUTHORIZED_TO_DO_THAT,
        );
        return;
    }
    let level = world.clans.get(&clan_id).map_or(0, |c| c.level);
    if level < 3 {
        helpers::send_sm_bare_to_client(
            world,
            client_id,
            sm_ids::A_PLAYER_CAN_ONLY_BE_GRANTED_A_TITLE_IF_THE_CLAN_IS_LEVEL_3_OR_ABOVE,
        );
        return;
    }

    // A member who is offline gets another message than a player who is not in the clan.
    let member_id = world
        .clans
        .get(&clan_id)
        .and_then(|c| {
            c.members
                .iter()
                .find(|m| m.name.eq_ignore_ascii_case(&target))
        })
        .map(|m| m.char_id);
    let Some(member_id) = member_id else {
        helpers::send_sm_bare_to_client(world, client_id, sm_ids::THE_TARGET_MUST_BE_A_CLAN_MEMBER);
        return;
    };
    if !world.objects.has_component::<Player>(&member_id) {
        helpers::send_sm_bare_to_client(world, client_id, sm_ids::THAT_PLAYER_IS_NOT_ONLINE);
        return;
    }
    set_title_and_broadcast(world, member_id, title.clone());
    if member_id != player {
        let member_name = helpers::player_name_or_empty(world, member_id);
        helpers::send_sm_to_player(
            world,
            player,
            sm_ids::CLAN_MEMBER_S1_S_TITLE_HAS_BEEN_CHANGED_TO_S2,
            &[SmParam::Text(member_name), SmParam::Text(title)],
        );
    }
}

/// At most 16 letters, digits, spaces and the signs that aCis allows (`TitleRegexPattern`).
fn is_valid_title(title: &str) -> bool {
    title.chars().count() <= 16
        && title
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || " !@#$&()-`.+,/\"".contains(c))
}

fn set_title_and_broadcast(world: &mut World, oid: i32, title: String) {
    if let Some(p) = world.objects.get_component_mut::<Player>(&oid) {
        p.title = title.clone();
    }
    helpers::send_sm_bare_to_player(world, oid, sm_ids::YOUR_TITLE_HAS_BEEN_CHANGED);
    crate::game_loop::character::player_info::broadcast_user_info(world, oid);
    broadcast::broadcast_including_self(world, oid, &server_packets::nickname_changed(oid, &title));
}
