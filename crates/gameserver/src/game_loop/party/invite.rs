//! Pending invite requests and the join/answer packet pair.

use super::PARTY_REQUEST_TIMEOUT_TICKS;
use super::REQUEST_TIMEOUT_TICKS;
use super::add_party_member;
use super::find_player_by_name;
use crate::game_loop::combat::pvp::is_invisible_gm;
use crate::game_loop::helpers::player;
use crate::game_loop::helpers::player_name_or_empty;
use crate::game_loop::helpers::send_action_failed;
use crate::game_loop::helpers::send_sm_to_player;
use crate::game_loop::helpers::send_to_player;
use crate::game_loop::moderation::punishment;
use crate::game_loop::social::chat::block_list;
use crate::model::components::social::PartyRef;
use crate::model::components::social::PendingRequest;
use crate::model::components::social::RequestKind;
use crate::model::party::LootRule;
use crate::model::party::Party;
use crate::network::client_packets as cp;
use crate::network::server_packets;
use crate::network::server_packets::SmParam;
use crate::network::server_packets::sm_ids;
use crate::scheduler::ScheduledTask;
use crate::world::World;

/// Installs a linked request on both sides, and its timeout tasks.
pub(crate) fn install_request(
    world: &mut World,
    requestor: i32,
    target: i32,
    kind: RequestKind,
    timeout_ticks: u64,
) {
    let seq = world.next_request_seq();
    world.objects.add_components(
        &requestor,
        PendingRequest {
            kind,
            other: target,
            answerer: false,
            seq,
        },
    );
    world.objects.add_components(
        &target,
        PendingRequest {
            kind,
            other: requestor,
            answerer: true,
            seq,
        },
    );
    let at = world.tick + timeout_ticks;
    world.scheduler.schedule(
        at,
        ScheduledTask::RequestTimeout {
            object_id: requestor,
            seq,
        },
    );
    world.scheduler.schedule(
        at,
        ScheduledTask::RequestTimeout {
            object_id: target,
            seq,
        },
    );
}

/// Drop one side's request slot; returns the removed request.
pub(super) fn take_request(world: &mut World, object_id: i32) -> Option<PendingRequest> {
    let req = world
        .objects
        .get_component::<PendingRequest>(&object_id)
        .copied()?;
    world.objects.remove_component::<PendingRequest>(&object_id);
    Some(req)
}

/// Clear a request from both sides (answer received / a side left the world).
pub(crate) fn clear_linked_request(world: &mut World, object_id: i32) -> Option<PendingRequest> {
    let req = take_request(world, object_id)?;
    if world
        .objects
        .get_component::<PendingRequest>(&req.other)
        .is_some_and(|r| r.seq == req.seq)
    {
        world.objects.remove_component::<PendingRequest>(&req.other);
    }
    Some(req)
}

/// Nobody answered the invitation in time.
pub(crate) fn handle_request_timeout(world: &mut World, object_id: i32, seq: u64) {
    let stale = !world
        .objects
        .get_component::<PendingRequest>(&object_id)
        .is_some_and(|r| r.seq == seq);
    if stale {
        return;
    }
    let Some(req) = take_request(world, object_id) else {
        return;
    };
    if !req.answerer && matches!(req.kind, RequestKind::CommandChannelInvite { .. }) {
        let name = SmParam::Text(player_name_or_empty(world, req.other));
        let message_id = sm_ids::SINCE_S1_DID_NOT_RESPOND_YOUR_CHANNEL_INVITATION_HAS_FAILED;
        send_sm_to_player(world, object_id, message_id, &[name]);
    }
    // Nobody answered, so the party that was made for this invitation is deleted.
    if req.answerer
        && let RequestKind::PartyInvite { party_id } = req.kind
    {
        drop_party_if_unborn(world, party_id);
    }
}

/// Remove a party that only ever existed inside a pending invite (single
/// member who never got `PartyRef` attached).
pub(super) fn drop_party_if_unborn(world: &mut World, party_id: u32) {
    let unborn = world.parties.get(&party_id).is_some_and(|p| {
        p.members.len() == 1 && !world.objects.has_component::<PartyRef>(&p.leader())
    });
    if unborn {
        world.parties.remove(&party_id);
    }
}

pub(crate) fn handle_request_join_party(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(requestor) = world.player_oid(client_id) else {
        return;
    };
    let Some(pkt) = cp::party::RequestJoinParty::read(body) else {
        return;
    };
    let target = match find_party_candidate(world, requestor, &pkt.name) {
        Ok(target) => target,
        Err(refusal) => {
            match refusal {
                InviteRefusal::Silent => {}
                InviteRefusal::Message(message_id, params) => {
                    send_sm_to_player(world, requestor, message_id, &params);
                }
                InviteRefusal::Text(text) => {
                    crate::game_loop::helpers::send_message_to_player(world, requestor, &text);
                }
                InviteRefusal::InRift => {
                    crate::game_loop::seven_signs::rift::refuse_invite(world, requestor);
                }
            }
            send_action_failed(world, client_id);
            return;
        }
    };

    let own_party = world.objects.get_component::<PartyRef>(&requestor);
    let party_id = if let Some(&PartyRef(party_id)) = own_party {
        party_id
    } else {
        // The new party exists from now on, but the inviting player only joins it when the
        // other one accepts.
        let Some(rule) = LootRule::from_id(pkt.loot_rule_id) else {
            return;
        };
        let party_id = world.next_party_id;
        world.next_party_id += 1;
        let seq = world.next_request_seq();
        world
            .parties
            .insert(party_id, Party::new(requestor, rule, seq));
        party_id
    };
    let invite_expiry_tick = world.tick + REQUEST_TIMEOUT_TICKS;
    let Some(party) = world.parties.get_mut(&party_id) else {
        return;
    };
    party.pending_invitation = true;
    party.pending_invite_expiry_tick = invite_expiry_tick;
    let loot_rule_id = party.distribution.id();
    install_request(
        world,
        requestor,
        target,
        RequestKind::PartyInvite { party_id },
        PARTY_REQUEST_TIMEOUT_TICKS,
    );
    send_sm_to_player(
        world,
        requestor,
        sm_ids::YOU_HAVE_INVITED_S1_TO_YOUR_PARTY,
        &[SmParam::Text(player_name_or_empty(world, target))],
    );
    let requestor_name = player_name_or_empty(world, requestor);
    send_to_player(
        world,
        target,
        server_packets::ask_join_party(&requestor_name, loot_rule_id),
    );
}

enum InviteRefusal {
    Silent,
    Message(i16, Vec<SmParam>),
    Text(String),
    InRift,
}

/// The player with this name if the requestor can invite them to a party, or why not. The
/// checks and their order are those of aCis (`RequestJoinParty`).
fn find_party_candidate(world: &World, requestor: i32, name: &str) -> Result<i32, InviteRefusal> {
    let refuse = |message_id: i16| Err(InviteRefusal::Message(message_id, vec![]));
    let refuse_with_name = |message_id: i16, oid: i32| {
        let name = SmParam::Text(player_name_or_empty(world, oid));
        Err(InviteRefusal::Message(message_id, vec![name]))
    };
    let is_either = |target: i32, is_so: &dyn Fn(i32) -> bool| is_so(target) || is_so(requestor);

    if block_list::is_blocking_everyone(world, requestor) {
        return refuse(sm_ids::WHILE_BLOCKING_EVERYTHING_IT_IS_NOT_POSSIBLE_TO_SEND_INVITATIONS_FOR_ORGANIZING_PARTIES);
    }
    let Some((_, target)) = find_player_by_name(world, name) else {
        return refuse(sm_ids::YOU_MUST_FIRST_SELECT_A_USER_TO_INVITE_TO_YOUR_PARTY);
    };
    if block_list::is_blocking_everyone(world, target) {
        return refuse_with_name(sm_ids::S1_IS_BLOCKING_EVERYTHING, target);
    }
    if block_list::is_in_block_list(world, target, requestor) {
        return refuse_with_name(sm_ids::S1_HAS_PLACED_YOU_ON_HIS_HER_IGNORE_LIST, target);
    }
    let has_cursed_weapon =
        |oid: i32| player(world, oid).is_some_and(|p| p.cursed_weapon_equipped_id != 0);
    if is_either(target, &has_cursed_weapon) {
        return Err(InviteRefusal::Silent);
    }
    if target == requestor || is_invisible_gm(world, target) {
        return refuse(sm_ids::YOU_HAVE_INVITED_THE_WRONG_TARGET);
    }
    if world.objects.has_component::<PartyRef>(&target) {
        return refuse_with_name(
            sm_ids::S1_IS_A_MEMBER_OF_ANOTHER_PARTY_AND_CANNOT_BE_INVITED,
            target,
        );
    }
    if punishment::is_party_banned(world, requestor) {
        return Err(InviteRefusal::Text("You have been reported as an illegal program user, so participating in a party is not allowed.".into()));
    }
    if punishment::is_party_banned(world, target) {
        return Err(InviteRefusal::Text(format!(
            "{} has been reported as an illegal program user and cannot join a party.",
            player_name_or_empty(world, target)
        )));
    }
    if is_either(target, &|oid| player(world, oid).is_some_and(|p| p.jailed)) {
        return Err(InviteRefusal::Text(
            "The player you tried to invite is currently jailed.".into(),
        ));
    }
    if is_either(target, &|oid| {
        crate::game_loop::olympiad::in_match(world, oid)
    }) {
        return Err(InviteRefusal::Silent);
    }
    if world.objects.has_component::<PendingRequest>(&requestor) {
        return refuse(sm_ids::WAITING_FOR_ANOTHER_REPLY);
    }
    if world.objects.has_component::<PendingRequest>(&target) {
        return refuse_with_name(sm_ids::S1_IS_BUSY_PLEASE_TRY_AGAIN_LATER, target);
    }

    let own_party = world
        .objects
        .get_component::<PartyRef>(&requestor)
        .and_then(|party_ref| world.parties.get(&party_ref.0));
    if let Some(party) = own_party {
        if !party.is_leader(requestor) {
            return refuse(sm_ids::ONLY_THE_LEADER_CAN_GIVE_OUT_INVITATIONS);
        }
        if crate::game_loop::seven_signs::rift::is_party_in_rift(world, requestor) {
            return Err(InviteRefusal::InRift);
        }
        if party.members.len() >= world.cfg.character.alt_party_max_members {
            return refuse(sm_ids::THE_PARTY_IS_FULL);
        }
        if party.pending_invitation && party.pending_invite_expiry_tick > world.tick {
            return refuse(sm_ids::WAITING_FOR_ANOTHER_REPLY);
        }
    }
    Ok(target)
}

pub(crate) fn handle_request_answer_join_party(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(player) = world.player_oid(client_id) else {
        return;
    };
    let response = cp::party::read_answer(body).unwrap_or(0);

    let Some(req) = world
        .objects
        .get_component::<PendingRequest>(&player)
        .copied()
    else {
        return;
    };
    let (RequestKind::PartyInvite { party_id }, true) = (req.kind, req.answerer) else {
        return;
    };
    clear_linked_request(world, player);
    let requestor = req.other;

    if !world.parties.contains_key(&party_id) {
        return;
    }
    // The player who invited has joined another party in the meantime.
    if world
        .objects
        .get_component::<PartyRef>(&requestor)
        .is_some_and(|r| r.0 != party_id)
    {
        if let Some(party) = world.parties.get_mut(&party_id) {
            party.pending_invitation = false;
        }
        drop_party_if_unborn(world, party_id);
        return;
    }

    send_to_player(
        world,
        requestor,
        server_packets::join_party(response.clamp(-1, 1)),
    );

    if response == 1 {
        let (member_count, max) = (
            world.parties[&party_id].members.len(),
            world.cfg.character.alt_party_max_members,
        );
        if member_count >= max {
            send_sm_to_player(world, player, sm_ids::THE_PARTY_IS_FULL, &[]);
            send_sm_to_player(world, requestor, sm_ids::THE_PARTY_IS_FULL, &[]);
        } else {
            // The first member has accepted, so the leader joins the party too.
            if !world.objects.has_component::<PartyRef>(&requestor) {
                world.objects.add_components(&requestor, PartyRef(party_id));
            }
            add_party_member(world, party_id, player);
            // If the player who invited is in a party room, the new member joins it too.
            super::rooms::on_party_invite_accepted(world, requestor, player);
        }
    } else {
        if response == -1 {
            let msg = format!(
                "{} is set to refuse party requests and cannot receive a party request.",
                player_name_or_empty(world, player)
            );
            crate::game_loop::helpers::send_message_to_player(world, requestor, &msg);
        }
        // A declined first invite dissolves the embryo party.
        drop_party_if_unborn(world, party_id);
    }

    if let Some(party) = world.parties.get_mut(&party_id) {
        party.pending_invitation = false;
    }
}
