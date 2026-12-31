use super::MS_PER_TICK;
use super::academy;
use super::apply_clan_skills_to_member;
use super::broadcast_to_clan;
use super::clan_create_cooldown_ms;
use super::clan_dissolve_delay_ms;
use super::clan_has_declared_war;
use super::clan_join_penalty_ms;
use super::clan_leader_of;
use super::clan_name_or_empty;
use super::destroy_clan;
use super::hall_ownership::owns_a_hall;
use super::has_clan_privilege;
use super::in_siege_zone;
use super::online_members;
use super::refuse_if_blocked_by;
use super::refuse_if_blocking_everyone;
use super::refuse_if_busy;
use super::refuse_if_clanless;
use super::remove_clan_skills_from_member;
use super::send_to_member;
use super::sync_clan_insignia;
use crate::db::DbCommand;
use crate::game_loop::clans;
use crate::game_loop::clans::clan_of_or_zero;
use crate::game_loop::helpers::class_level;
use crate::game_loop::helpers::client_for_player;
use crate::game_loop::helpers::player_name_or_empty;
use crate::game_loop::helpers::send_sm_bare_to_client as send_sm;
use crate::game_loop::helpers::send_sm_to_player as send_sm_with;
use crate::model::Player;
use crate::model::clan::CL_DISMISS;
use crate::model::clan::CL_JOIN_CLAN;
use crate::model::clan::{ClanMember, default_rank_of_unit};
use crate::network::server_packets;
use crate::network::server_packets::SmParam;
use crate::network::server_packets::sm_ids;
use crate::world::World;
use commons::network::PacketReader;
use commons::util::now_millis;
use tracing::warn;

/// Whether the player may invite the target. The player gets a message if not. This is
/// checked again when the target accepts, because things can change in the meantime.
fn check_clan_join_condition(
    world: &World,
    requestor_oid: i32,
    target_oid: i32,
    pledge_type: i32,
) -> bool {
    let Some(req) = world.objects.get_component::<Player>(&requestor_oid) else {
        return false;
    };
    let clan_id = req.clan_id;
    let requestor_privs = req.clan_privs;
    let Some(clan) = world.clans.get(&clan_id) else {
        return false;
    };
    if !clan.has_privilege(requestor_oid, requestor_privs, CL_JOIN_CLAN) {
        send_sm_with(
            world,
            requestor_oid,
            sm_ids::YOU_ARE_NOT_AUTHORIZED_TO_DO_THAT,
            &[],
        );
        return false;
    }
    let Some(target) = world.objects.get_component::<Player>(&target_oid) else {
        send_sm_with(
            world,
            requestor_oid,
            sm_ids::YOU_HAVE_INVITED_THE_WRONG_TARGET,
            &[],
        );
        return false;
    };
    if requestor_oid == target_oid {
        send_sm_with(
            world,
            requestor_oid,
            sm_ids::YOU_CANNOT_ASK_YOURSELF_TO_APPLY_TO_A_CLAN,
            &[],
        );
        return false;
    }
    if refuse_if_blocked_by(
        world,
        requestor_oid,
        target_oid,
        sm_ids::S1_HAS_PLACED_YOU_ON_HIS_HER_IGNORE_LIST,
    ) {
        return false;
    }
    if clan.char_penalty_expiry_time > now_millis() {
        send_sm_with(
            world,
            requestor_oid,
            sm_ids::AFTER_A_CLAN_MEMBER_IS_DISMISSED_FROM_A_CLAN_THE_CLAN_MUST_WAIT_AT_LEAST_A_DAY_BEFORE_ACCEPTING_A_NEW_MEMBER,
            &[],
        );
        return false;
    }
    if target.clan_id != 0 {
        send_sm_with(
            world,
            requestor_oid,
            sm_ids::S1_IS_WORKING_WITH_ANOTHER_CLAN,
            &[SmParam::Text(target.name.clone())],
        );
        return false;
    }
    if target.clan_join_expiry_time > now_millis() {
        send_sm_with(
            world,
            requestor_oid,
            sm_ids::S1_CANNOT_JOIN_THE_CLAN_BECAUSE_ONE_DAY_HAS_NOT_YET_PASSED_SINCE_HE_SHE_LEFT_ANOTHER_CLAN,
            &[SmParam::Text(target.name.clone())],
        );
        return false;
    }
    if (target.level >= 40 || class_level(world, target.class_id) >= 2) && pledge_type == -1 {
        send_sm_with(
            world,
            requestor_oid,
            sm_ids::S1_DOES_NOT_MEET_THE_REQUIREMENTS_TO_JOIN_A_CLAN_ACADEMY,
            &[SmParam::Text(target.name.clone())],
        );
        send_sm_with(
            world,
            requestor_oid,
            sm_ids::TO_JOIN_A_CLAN_ACADEMY_CHARACTERS_MUST_BE_LEVEL_40_OR_BELOW_NOT_BELONG_ANOTHER_CLAN_AND_NOT_YET_COMPLETED_THEIR_2ND_CLASS_TRANSFER,
            &[],
        );
        return false;
    }
    if clan.sub_pledge_members_count(pledge_type) >= clan.max_members_of(pledge_type) {
        if pledge_type == 0 {
            send_sm_with(
                world,
                requestor_oid,
                sm_ids::S1_IS_FULL_AND_CANNOT_ACCEPT_ADDITIONAL_CLAN_MEMBERS_AT_THIS_TIME,
                &[SmParam::Text(clan.name.clone())],
            );
        } else {
            send_sm_with(world, requestor_oid, sm_ids::THE_ACADEMY_ROYAL_GUARD_ORDER_OF_KNIGHTS_IS_FULL_AND_CANNOT_ACCEPT_NEW_MEMBERS_AT_THIS_TIME, &[]);
        }
        return false;
    }
    true
}

/// `RequestJoinPledge` (0x26): a clan member invites the target player. Guards,
/// then parks the invite in the `PendingRequest` slot and puts `AskJoinPledge`
/// on the target's screen.
pub(crate) fn handle_request_join_pledge(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(player) = world.player_oid(client_id) else {
        return;
    };
    let mut r = PacketReader::new(body);
    let Some(target_oid) = r.read_i32() else {
        return;
    };
    let Some(pledge_type) = r.read_i32() else {
        return;
    };

    if refuse_if_blocking_everyone(world, player) {
        return;
    }
    let clan_id = clan_of_or_zero(world, player);
    let Some(clan) = world.clans.get(&clan_id) else {
        return;
    };
    let is_dissolving = clan.dissolving_expiry_time > 0;
    if is_dissolving && has_clan_privilege(world, player, CL_JOIN_CLAN) {
        send_sm_with(
            world,
            player,
            sm_ids::YOU_HAVE_ALREADY_REQUESTED_THE_DISSOLUTION_OF_YOUR_CLAN,
            &[],
        );
        return;
    }
    // Only an online player can be invited.
    if client_for_player(world, target_oid).is_none() {
        send_sm_with(
            world,
            player,
            sm_ids::YOU_HAVE_INVITED_THE_WRONG_TARGET,
            &[],
        );
        return;
    }
    if !check_clan_join_condition(world, player, target_oid, pledge_type) {
        return;
    }
    if pledge_type != 0
        && !world
            .clans
            .get(&clan_id)
            .is_some_and(|c| c.sub_pledges.contains_key(&pledge_type))
    {
        // The client only offers units that the clan has, so this packet is forged.
        warn!("Clan invite with pledge type {pledge_type} refused — no such sub-unit.");
        return;
    }
    if refuse_if_busy(world, player, target_oid) {
        return;
    }
    crate::game_loop::party::install_request(
        world,
        player,
        target_oid,
        crate::model::components::social::RequestKind::ClanInvite {
            clan_id,
            pledge_type,
        },
        crate::game_loop::party::REQUEST_TIMEOUT_TICKS,
    );
    let clan_name = clan_name_or_empty(world, clan_id);
    let sub_pledge_name = world
        .clans
        .get(&clan_id)
        .and_then(|c| c.sub_pledges.get(&pledge_type))
        .map(|sp| sp.name.clone());
    send_to_member(
        world,
        target_oid,
        server_packets::ask_join_pledge(
            player,
            sub_pledge_name.as_deref(),
            pledge_type,
            &clan_name,
        ),
    );
}

/// `RequestAnswerJoinPledge` (0x27): the player answers an invitation to a clan. The
/// conditions are checked again, because they may have changed.
pub(crate) fn handle_request_answer_join_pledge(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(player) = world.player_oid(client_id) else {
        return;
    };
    let answer = PacketReader::new(body).read_i32().unwrap_or(0);

    let Some(req) = world
        .objects
        .get_component::<crate::model::components::social::PendingRequest>(&player)
        .copied()
    else {
        return;
    };
    let crate::model::components::social::RequestKind::ClanInvite {
        clan_id,
        pledge_type,
    } = req.kind
    else {
        return;
    };
    if !req.answerer {
        return;
    }
    crate::game_loop::party::clear_linked_request(world, player);
    let requestor = req.other;

    if answer == 0 {
        send_sm_with(
            world,
            player,
            sm_ids::YOU_DIDN_T_RESPOND_TO_S1_S_INVITATION_JOINING_HAS_BEEN_CANCELLED,
            &[SmParam::Text(player_name_or_empty(world, requestor))],
        );
        send_sm_with(
            world,
            requestor,
            sm_ids::S1_DID_NOT_RESPOND_INVITATION_TO_THE_CLAN_HAS_BEEN_CANCELLED,
            &[SmParam::Text(player_name_or_empty(world, player))],
        );
        return;
    }
    // The conditions may have changed since the invitation.
    if world
        .objects
        .get_component::<Player>(&requestor)
        .map(|p| p.clan_id)
        != Some(clan_id)
    {
        return;
    }
    if !check_clan_join_condition(world, requestor, player, pledge_type) {
        return;
    }
    if clan_of_or_zero(world, player) != 0 {
        return;
    }
    add_clan_member(world, clan_id, player, pledge_type);
}

/// Adds a player to the clan and tells everyone about it.
pub(crate) fn add_clan_member(world: &mut World, clan_id: i32, player_oid: i32, pledge_type: i32) {
    send_to_member(world, player_oid, server_packets::join_pledge(clan_id));

    let grade = default_rank_of_unit(pledge_type);
    let member = {
        let Some(p) = world.objects.get_component::<Player>(&player_oid) else {
            return;
        };
        ClanMember {
            char_id: player_oid,
            name: p.name.clone(),
            level: p.level,
            class_id: p.class_id,
            sex: p.is_female as i32,
            race: p.race,
            power_grade: grade,
            title: p.title.clone(),
            pledge_type,
            apprentice: 0,
            sponsor: 0,
        }
    };
    let Some(clan) = world.clans.get_mut(&clan_id) else {
        return;
    };
    clan.members.push(member.clone());
    let clan_rank = clan.pledge_class_of(player_oid);
    let privs = clan.rank_privs_of(grade);
    sync_clan_insignia(world, clan_id, player_oid);
    if let Some(p) = world.objects.get_component_mut::<Player>(&player_oid) {
        p.clan_id = clan_id;
        p.clan_privs = privs;
        p.clan_leader = false;
        p.power_grade = grade;
        p.pledge_type = pledge_type;
        p.set_clan_rank(clan_rank);
        p.clan_join_expiry_time = 0;
    }
    // Some items can only be worn with a certain rank.
    crate::game_loop::items::check_item_restriction(world, player_oid);
    let _ = world.db.send(DbCommand::UpdateCharClan {
        char_id: player_oid,
        clan_id,
        clan_privs: privs,
    });
    let _ = world.db.send(DbCommand::UpdateCharPowerGrade {
        char_id: player_oid,
        power_grade: grade,
    });
    let _ = world.db.send(DbCommand::UpdateCharPledgeType {
        char_id: player_oid,
        pledge_type,
    });
    let _ = world.db.send(DbCommand::UpdateCharClanJoinExpiry {
        char_id: player_oid,
        expiry: 0,
    });
    academy::on_join(world, player_oid, pledge_type);

    send_sm_with(world, player_oid, sm_ids::ENTERED_THE_CLAN, &[]);
    let joined = server_packets::system_message_with(
        sm_ids::S1_HAS_JOINED_THE_CLAN,
        &[SmParam::Text(player_name_or_empty(world, player_oid))],
    );
    broadcast_to_clan(world, clan_id, &joined);

    // This includes the skills of the clan's castle.
    apply_clan_skills_to_member(world, clan_id, player_oid);

    let add = server_packets::pledge_show_member_list_add(&member, true);
    let info = super::pledge_show_info_update_of(world, clan_id).expect("inserted above");
    for oid in online_members(world, clan_id) {
        if oid != player_oid {
            send_to_member(world, oid, add.clone());
        }
        send_to_member(world, oid, info.clone());
    }
    // "this activates the clan tab on the new member".
    for pkt in super::pledge_member_list_burst(world, clan_id) {
        send_to_member(world, player_oid, pkt);
    }
    crate::game_loop::character::player_info::broadcast_user_info(world, player_oid);
}

/// The guards and orders that the member led have no captain any more.
pub(super) fn vacate_units_led_by(world: &mut World, clan_id: i32, member_oid: i32) {
    let Some(clan) = world.clans.get_mut(&clan_id) else {
        return;
    };
    let vacated: Vec<(i32, String)> = clan
        .sub_pledges
        .values_mut()
        .filter(|unit| unit.leader_id == member_oid)
        .map(|unit| {
            unit.leader_id = 0;
            (unit.id, unit.name.clone())
        })
        .collect();
    for (pledge_type, name) in vacated {
        let _ = world.db.send(DbCommand::UpdateSubPledge {
            clan_id,
            pledge_type,
            name,
            leader_id: 0,
        });
    }
}

/// Removes a member, who then cannot join a clan until the given time. The caller tells the
/// player and the clan about it.
///
/// The member also loses the academy data, the clan skills, the leadership of a unit, and
/// the castle's circlet if `RemoveCastleCirclets` is on.
pub(crate) fn remove_clan_member(
    world: &mut World,
    clan_id: i32,
    member_oid: i32,
    clan_join_expiry: i64,
) {
    // This must run while the member is still in the clan, because it looks the member up
    // there.
    academy::on_leave_clan(world, member_oid);
    // This must happen while the clan still has its castle and the member is still in the
    // list. Without a castle there is no circlet.
    if world.cfg.character.remove_castle_circlets {
        let castle_id = world.clans.get(&clan_id).map_or(0, |c| c.castle_id);
        crate::game_loop::siege::treasury::remove_circlet(world, member_oid, castle_id);
    }
    let Some(clan) = world.clans.get_mut(&clan_id) else {
        return;
    };
    let Some(idx) = clan.members.iter().position(|m| m.char_id == member_oid) else {
        warn!("Member {member_oid} not found in clan {clan_id} while trying to remove.");
        return;
    };
    clan.members.remove(idx);
    vacate_units_led_by(world, clan_id, member_oid);
    // Read before the mutable borrow below.
    let create_cooldown_ms = clan_create_cooldown_ms(world);
    let Some(clan) = world.clans.get_mut(&clan_id) else {
        return;
    };
    let was_leader = clan.leader_id == member_oid;
    let leader_expiry = if was_leader {
        now_millis() + create_cooldown_ms
    } else {
        0
    };

    let online = world.objects.get_component::<Player>(&member_oid).is_some();
    if online {
        // Only nobles keep their title.
        remove_clan_skills_from_member(world, member_oid);
        if let Some(p) = world.objects.get_component_mut::<Player>(&member_oid) {
            if !p.is_noble {
                p.title.clear();
            }
            p.clan_id = 0;
            p.clan_privs = 0;
            p.clan_leader = false;
            p.set_clan_rank(0);
            p.ally_id = 0;
            p.clan_join_expiry_time = clan_join_expiry;
            if was_leader {
                p.clan_create_expiry_time = leader_expiry;
            }
        }
        // Some items can only be worn with a certain rank.
        crate::game_loop::items::check_item_restriction(world, member_oid);
        send_to_member(
            world,
            member_oid,
            server_packets::pledge_show_member_list_delete_all(),
        );
        crate::game_loop::character::player_info::broadcast_user_info(world, member_oid);
    }
    let _ = world.db.send(DbCommand::RemoveClanMember {
        char_id: member_oid,
        clan_join_expiry,
        clan_create_expiry: leader_expiry,
    });
}

/// `RequestWithdrawalPledge` (0x28): a member (never the leader) leaves their
/// clan, taking the 1-day rejoin penalty.
pub(crate) fn handle_request_withdrawal_pledge(world: &mut World, client_id: u32) {
    let Some(player) = world.player_oid(client_id) else {
        return;
    };
    let Some(p) = world.objects.get_component::<Player>(&player) else {
        return;
    };
    let clan_id = p.clan_id;
    if refuse_if_clanless(world, player, clan_id) {
        return;
    }
    if p.clan_leader {
        send_sm_with(world, player, sm_ids::THE_CLAN_LEADER_CANNOT_WITHDRAW, &[]);
        return;
    }
    if crate::game_loop::combat::has_attack_stance(world, player) {
        send_sm_with(
            world,
            player,
            sm_ids::ONE_CANNOT_LEAVE_ONE_S_CLAN_DURING_COMBAT,
            &[],
        );
        return;
    }

    let name = player_name_or_empty(world, player);
    let penalty = now_millis() + clan_join_penalty_ms(world);
    remove_clan_member(world, clan_id, player, penalty);

    let withdrew = server_packets::system_message_with(
        sm_ids::S1_HAS_WITHDRAWN_FROM_THE_CLAN,
        &[SmParam::Text(name.clone())],
    );
    broadcast_to_clan(world, clan_id, &withdrew);
    broadcast_to_clan(
        world,
        clan_id,
        &server_packets::pledge_show_member_list_delete(&name),
    );
    send_sm_with(world, player, sm_ids::YOU_HAVE_WITHDRAWN_FROM_THE_CLAN, &[]);
    send_sm_with(
        world,
        player,
        sm_ids::AFTER_LEAVING_OR_HAVING_BEEN_DISMISSED_FROM_A_CLAN_YOU_MUST_WAIT_AT_LEAST_A_DAY_BEFORE_JOINING_ANOTHER_CLAN,
        &[],
    );
}

/// `RequestOustPledgeMember` (0x29): a member with the right to dismiss removes another one
/// by name. Afterwards the removed player cannot join a clan for a while, and the clan
/// cannot invite anyone.
pub(crate) fn handle_request_oust_pledge_member(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(player) = world.player_oid(client_id) else {
        return;
    };
    let Some(target_name) = PacketReader::new(body).read_string() else {
        return;
    };
    let Some((clan_id, privs)) = clans::clan_and_privs(world, player) else {
        return;
    };
    if refuse_if_clanless(world, player, clan_id) {
        return;
    }
    let Some(clan) = world.clans.get(&clan_id) else {
        return;
    };
    if !clan.has_privilege(player, privs, CL_DISMISS) {
        send_sm_with(
            world,
            player,
            sm_ids::YOU_ARE_NOT_AUTHORIZED_TO_DO_THAT,
            &[],
        );
        return;
    }
    if player_name_or_empty(world, player).eq_ignore_ascii_case(&target_name) {
        send_sm_with(world, player, sm_ids::YOU_CANNOT_DISMISS_YOURSELF, &[]);
        return;
    }
    let Some(member) = clan.member_by_name(&target_name).cloned() else {
        warn!("Oust target ({target_name}) is not a member of clan {clan_id}.");
        return;
    };
    if member.char_id == clan.leader_id {
        send_sm_with(
            world,
            player,
            sm_ids::YOU_ARE_NOT_AUTHORIZED_TO_DO_THAT,
            &[],
        );
        return;
    }
    let member_online = client_for_player(world, member.char_id).is_some();
    if member_online && crate::game_loop::combat::has_attack_stance(world, member.char_id) {
        send_sm_with(
            world,
            player,
            sm_ids::A_CLAN_MEMBER_MAY_NOT_BE_DISMISSED_DURING_COMBAT,
            &[],
        );
        return;
    }

    let penalty_until = now_millis() + clan_join_penalty_ms(world);
    remove_clan_member(world, clan_id, member.char_id, penalty_until);
    let dissolving = world
        .clans
        .get(&clan_id)
        .map(|c| c.dissolving_expiry_time)
        .unwrap_or(0);
    if let Some(c) = world.clans.get_mut(&clan_id) {
        c.char_penalty_expiry_time = penalty_until;
    }
    let _ = world.db.send(DbCommand::UpdateClanPenalties {
        clan_id,
        char_penalty_expiry_time: penalty_until,
        dissolving_expiry_time: dissolving,
    });

    let expelled = server_packets::system_message_with(
        sm_ids::CLAN_MEMBER_S1_HAS_BEEN_EXPELLED,
        &[SmParam::Text(member.name.clone())],
    );
    broadcast_to_clan(world, clan_id, &expelled);
    send_sm_with(
        world,
        player,
        sm_ids::YOU_HAVE_SUCCEEDED_IN_EXPELLING_THE_CLAN_MEMBER,
        &[],
    );
    send_sm_with(
        world,
        player,
        sm_ids::AFTER_A_CLAN_MEMBER_IS_DISMISSED_FROM_A_CLAN_THE_CLAN_MUST_WAIT_AT_LEAST_A_DAY_BEFORE_ACCEPTING_A_NEW_MEMBER,
        &[],
    );
    broadcast_to_clan(
        world,
        clan_id,
        &server_packets::pledge_show_member_list_delete(&member.name),
    );
    if member_online {
        send_sm_with(
            world,
            member.char_id,
            sm_ids::YOU_HAVE_RECENTLY_BEEN_DISMISSED_FROM_A_CLAN_YOU_ARE_NOT_ALLOWED_TO_JOIN_ANOTHER_CLAN_FOR_24_HOURS,
            &[],
        );
    }
}

const MIN_DISSOLVE_DELAY_MS: i64 = 300_000;

/// The leader dissolves the clan. The leader loses experience as after a death, and the
/// clan is destroyed after a waiting time.
pub(crate) fn handle_dissolve_clan(world: &mut World, client_id: u32, player_oid: i32) {
    let Some(clan_id) = clan_leader_of(world, player_oid) else {
        send_sm(world, client_id, sm_ids::YOU_ARE_NOT_AUTHORIZED_TO_DO_THAT);
        return;
    };
    let Some(clan) = world.clans.get(&clan_id) else {
        return;
    };
    if clan.ally_id != 0 {
        send_sm(
            world,
            client_id,
            sm_ids::YOU_CANNOT_DISPERSE_THE_CLANS_IN_YOUR_ALLIANCE,
        );
        return;
    }
    if clan_has_declared_war(world, clan_id) {
        send_sm(
            world,
            client_id,
            sm_ids::YOU_CANNOT_DISSOLVE_A_CLAN_WHILE_ENGAGED_IN_A_WAR,
        );
        return;
    }
    if clan.castle_id != 0 || owns_a_hall(world, clan_id) {
        send_sm(
            world,
            client_id,
            sm_ids::YOU_CANNOT_DISSOLVE_A_CLAN_WHILE_OWNING_A_CLAN_HALL_OR_CASTLE,
        );
        return;
    }
    if world.sieges.values().any(|s| s.is_registered(clan_id)) {
        send_sm(
            world,
            client_id,
            sm_ids::YOU_CANNOT_DISSOLVE_A_CLAN_DURING_A_SIEGE_OR_WHILE_PROTECTING_A_CASTLE,
        );
        return;
    }
    if in_siege_zone(world, player_oid) {
        send_sm(
            world,
            client_id,
            sm_ids::YOU_CANNOT_DISSOLVE_A_CLAN_DURING_A_SIEGE_OR_WHILE_PROTECTING_A_CASTLE,
        );
        return;
    }
    if clan.dissolving_expiry_time > now_millis() {
        send_sm(
            world,
            client_id,
            sm_ids::YOU_HAVE_ALREADY_REQUESTED_THE_DISSOLUTION_OF_YOUR_CLAN,
        );
        return;
    }

    let due = now_millis() + clan_dissolve_delay_ms(world);
    let char_penalty = clan.char_penalty_expiry_time;
    if let Some(c) = world.clans.get_mut(&clan_id) {
        c.dissolving_expiry_time = due;
    }
    let _ = world.db.send(DbCommand::UpdateClanPenalties {
        clan_id,
        char_penalty_expiry_time: char_penalty,
        dissolving_expiry_time: due,
    });
    // "The clan leader should take the XP penalty of a full death."
    crate::game_loop::death::apply_death_exp_penalty(world, player_oid);
    schedule_clan_dissolve(world, clan_id, due);
}

/// The leader cancels the dissolution.
pub(crate) fn handle_recover_clan(world: &mut World, client_id: u32, player_oid: i32) {
    let Some(clan_id) = clan_leader_of(world, player_oid) else {
        send_sm(world, client_id, sm_ids::YOU_ARE_NOT_AUTHORIZED_TO_DO_THAT);
        return;
    };
    let char_penalty = {
        let Some(c) = world.clans.get_mut(&clan_id) else {
            return;
        };
        if c.dissolving_expiry_time == 0 {
            send_sm(world, client_id, sm_ids::THERE_ARE_NO_REQUESTS_TO_DISPERSE);
            return;
        }
        c.dissolving_expiry_time = 0;
        c.char_penalty_expiry_time
    };
    let _ = world.db.send(DbCommand::UpdateClanPenalties {
        clan_id,
        char_penalty_expiry_time: char_penalty,
        dissolving_expiry_time: 0,
    });
}

/// Schedules the end of a clan that is being dissolved. It waits at least five minutes, so
/// a clan whose time is over at boot does not vanish at once.
pub(crate) fn schedule_clan_dissolve(world: &mut World, clan_id: i32, due: i64) {
    let delay_ticks = ((due - now_millis()).max(MIN_DISSOLVE_DELAY_MS) / MS_PER_TICK) as u64;
    world.scheduler.schedule(
        world.tick + delay_ticks,
        crate::scheduler::ScheduledTask::ClanDissolve { clan_id },
    );
}

/// The waiting time is over and the clan is destroyed, unless the leader has cancelled the
/// dissolution.
pub(crate) fn handle_clan_dissolve_task(world: &mut World, clan_id: i32) {
    let Some(clan) = world.clans.get(&clan_id) else {
        return;
    };
    if clan.dissolving_expiry_time == 0 || clan.dissolving_expiry_time > now_millis() {
        return;
    }
    destroy_clan(world, clan_id);
}
