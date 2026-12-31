//! Command channels: several parties that act together. Their leaders invite each other,
//! and the leader of the first party leads the channel.

use crate::game_loop::character::inventory;
use crate::game_loop::combat::pvp::is_invisible_gm;
use crate::game_loop::helpers::player;
use crate::game_loop::helpers::send_to_client;
use crate::game_loop::helpers::send_to_player;
use crate::game_loop::skills::cast::known_skill_level;
use crate::game_loop::social::chat::block_list;
use crate::model::Player;
use crate::model::command_channel::CommandChannel;
use crate::model::components::social::{PartyRef, PendingRequest, RequestKind};
use crate::network::client_packets as cp;
use crate::network::server_packets::{self, PartyMemberInfoView, SmParam, sm_ids};
use crate::session::ClientSession;
use crate::world::World;

use crate::game_loop::helpers::player_name_or_empty;
use crate::game_loop::party::{REQUEST_TIMEOUT_TICKS, broadcast_to_party, install_request};

const STRATEGY_GUIDE_ITEM_ID: i32 = 8871;
const CLAN_IMPERIUM_SKILL_ID: i32 = 391;
const MAX_PARTIES: usize = 50;
const ONLY_CLAN_LEADERS_CAN_FORM_A_CHANNEL: i16 =
    sm_ids::COMMAND_CHANNELS_CAN_ONLY_BE_FORMED_BY_A_PARTY_LEADER_WHO_IS_ALSO_THE_LEADER_OF_A_LEVEL_5_CLAN;

pub(crate) fn party_id_of(world: &World, object_id: i32) -> Option<u32> {
    world
        .objects
        .get_component::<PartyRef>(&object_id)
        .map(|r| r.0)
}

/// The command channel a party belongs to (`Party._commandChannel`).
pub(crate) fn cc_id_of_party(world: &World, party_id: u32) -> Option<u32> {
    world
        .command_channels
        .iter()
        .find(|(_, cc)| cc.contains_party(party_id))
        .map(|(&id, _)| id)
}

pub(crate) fn channel_of(world: &World, player: i32) -> Option<u32> {
    cc_id_of_party(world, party_id_of(world, player)?)
}

/// All members of all parties in the channel.
pub(crate) fn cc_members(world: &World, cc_id: u32) -> Vec<i32> {
    let Some(cc) = world.command_channels.get(&cc_id) else {
        return Vec::new();
    };
    cc.parties
        .iter()
        .filter_map(|pid| world.parties.get(pid))
        .flat_map(|p| p.members.iter().copied())
        .collect()
}

/// Everyone who shares a kill with this party: the whole command channel, or else only the
/// party. Used for experience and for raid points.
pub(crate) fn cc_or_party_members(world: &World, party_id: u32) -> Vec<i32> {
    match cc_id_of_party(world, party_id) {
        Some(cc_id) => cc_members(world, cc_id),
        None => world
            .parties
            .get(&party_id)
            .map(|p| p.members.clone())
            .unwrap_or_default(),
    }
}

pub(crate) fn broadcast_to_cc(world: &World, cc_id: u32, packet: &[u8]) {
    for m in cc_members(world, cc_id) {
        send_to_player(world, m, packet.to_vec());
    }
}

pub(crate) fn broadcast_sm_to_cc(world: &World, cc_id: u32, message_id: i16, params: &[SmParam]) {
    broadcast_to_cc(
        world,
        cc_id,
        &server_packets::system_message_with(message_id, params),
    );
}

/// The highest level in the party.
pub(crate) fn party_level(world: &World, party_id: u32) -> i32 {
    world
        .parties
        .get(&party_id)
        .map(|p| {
            p.members
                .iter()
                .filter_map(|m| world.objects.get_component::<Player>(m))
                .map(|pl| pl.level)
                .max()
                .unwrap_or(0)
        })
        .unwrap_or(0)
}

fn has_clan_imperium(world: &World, player_oid: i32) -> bool {
    known_skill_level(world, player_oid, CLAN_IMPERIUM_SKILL_ID).is_some()
}

pub(crate) fn handle_request_ex_ask_join_mpcc(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(pkt) = cp::party::RequestExAskJoinMpcc::read(body) else {
        return;
    };
    let Some(requestor) = world.player_oid(client_id) else {
        return;
    };
    let target = crate::game_loop::party::find_player_by_name(world, &pkt.name).map(|(_, oid)| oid);
    invite(world, requestor, target, false);
}

/// Invites the party of the target. The guide stands in for the skill Clan Imperium and is
/// used up when the channel is formed.
pub(crate) fn use_strategy_guide(world: &mut World, player_oid: i32) {
    let Some(target) = crate::game_loop::combat::target::current_player(world, player_oid) else {
        return;
    };
    let leads_channel = channel_of(world, player_oid)
        .and_then(|id| world.command_channels.get(&id))
        .is_some_and(|channel| channel.is_leader(player_oid));
    if !leads_channel {
        invite(world, player_oid, Some(target), true);
    }
}

fn invite(world: &mut World, requestor: i32, target: Option<i32>, uses_guide: bool) {
    let target_leader = match find_invited_leader(world, requestor, target, uses_guide) {
        Ok(target_leader) => target_leader,
        Err(refusal) => {
            if let Some((message_id, params)) = refusal {
                send_sm(world, requestor, message_id, &params);
            }
            return;
        }
    };
    install_request(
        world,
        requestor,
        target_leader,
        RequestKind::CommandChannelInvite { uses_guide },
        REQUEST_TIMEOUT_TICKS,
    );
    let requestor_name = player_name_or_empty(world, requestor);
    send_to_player(
        world,
        target_leader,
        server_packets::ex_ask_join_mpcc(&requestor_name),
    );
}

/// The message for the player whose invitation is refused. `None` refuses without a message.
type InviteRefusal = Option<(i16, Vec<SmParam>)>;

/// The leader of the target's party if the requestor can invite that party, or why not. The
/// checks and their order are those of aCis (`CommandChannel.invite`).
fn find_invited_leader(
    world: &World,
    requestor: i32,
    target: Option<i32>,
    uses_guide: bool,
) -> Result<i32, InviteRefusal> {
    let refuse = |message_id: i16| Err(Some((message_id, vec![])));
    let refuse_with_name = |message_id: i16, oid: i32| {
        let name = SmParam::Text(player_name_or_empty(world, oid));
        Err(Some((message_id, vec![name])))
    };

    let Some(target) = target else {
        return refuse(sm_ids::YOU_HAVE_INVITED_THE_WRONG_TARGET);
    };
    if block_list::is_blocking_everyone(world, target) {
        return refuse_with_name(sm_ids::S1_IS_BLOCKING_EVERYTHING, target);
    }
    if block_list::is_in_block_list(world, target, requestor) {
        return refuse_with_name(sm_ids::S1_HAS_PLACED_YOU_ON_HIS_HER_IGNORE_LIST_2, target);
    }
    if is_invisible_gm(world, target)
        || has_cursed_weapon(world, target)
        || has_cursed_weapon(world, requestor)
    {
        return Err(None);
    }
    let own_party_id = party_id_of(world, requestor);
    let target_party_id = party_id_of(world, target).filter(|&id| own_party_id != Some(id));
    let Some(target_party_id) = target_party_id else {
        return refuse(sm_ids::YOU_HAVE_INVITED_THE_WRONG_TARGET);
    };
    let own_channel = channel_of(world, requestor).and_then(|id| world.command_channels.get(&id));
    let may_invite = leads_own_party(world, requestor)
        && match own_channel {
            Some(channel) => channel.is_leader(requestor),
            None => uses_guide || has_clan_imperium(world, requestor),
        };
    if !may_invite {
        return refuse(sm_ids::YOU_DO_NOT_HAVE_AUTHORITY_TO_INVITE_SOMEONE_TO_THE_COMMAND_CHANNEL);
    }
    let Some(target_leader) = world.parties.get(&target_party_id).map(|p| p.leader()) else {
        return Err(None);
    };
    if cc_id_of_party(world, target_party_id).is_some() {
        return refuse_with_name(
            sm_ids::S1_S_PARTY_IS_ALREADY_A_MEMBER_OF_THE_COMMAND_CHANNEL,
            target_leader,
        );
    }
    let is_busy = |oid: i32| world.objects.has_component::<PendingRequest>(&oid);
    if is_busy(requestor) {
        return refuse(sm_ids::WAITING_FOR_ANOTHER_REPLY);
    }
    if is_busy(target_leader) {
        return refuse_with_name(sm_ids::S1_IS_BUSY_PLEASE_TRY_AGAIN_LATER, target_leader);
    }
    Ok(target_leader)
}

fn has_cursed_weapon(world: &World, player_oid: i32) -> bool {
    player(world, player_oid).is_some_and(|p| p.cursed_weapon_equipped_id != 0)
}

fn leads_own_party(world: &World, player_oid: i32) -> bool {
    party_id_of(world, player_oid)
        .and_then(|id| world.parties.get(&id))
        .is_some_and(|party| party.is_leader(player_oid))
}

/// Forms a channel with the party of `leader`. Returns its id.
pub(crate) fn create_channel(world: &mut World, leader: i32, leader_party: u32) -> u32 {
    let cc_id = world.next_command_channel_id;
    world.next_command_channel_id += 1;
    let level = party_level(world, leader_party);
    world
        .command_channels
        .insert(cc_id, CommandChannel::new(leader, leader_party, level));
    send_sm(
        world,
        leader,
        sm_ids::THE_COMMAND_CHANNEL_HAS_BEEN_FORMED,
        &[],
    );
    broadcast_to_party(world, leader_party, &server_packets::ex_open_mpcc(), None);
    cc_id
}

/// Adds a party. The parties already in the channel see it in their window.
pub(crate) fn add_party_to_channel(world: &mut World, cc_id: u32, party_id: u32) {
    let level = party_level(world, party_id);
    show_party_change(world, cc_id, party_id, true);
    let Some(cc) = world.command_channels.get_mut(&cc_id) else {
        return;
    };
    cc.parties.push(party_id);
    cc.level = cc.level.max(level);
    broadcast_to_party(
        world,
        party_id,
        &server_packets::system_message_with(sm_ids::YOU_HAVE_JOINED_THE_COMMAND_CHANNEL, &[]),
        None,
    );
    broadcast_to_party(world, party_id, &server_packets::ex_open_mpcc(), None);
}

/// Tells everyone in the channel that a party joins or has left.
fn show_party_change(world: &World, cc_id: u32, party_id: u32, has_joined: bool) {
    let Some(party) = world.parties.get(&party_id) else {
        return;
    };
    let leader_name = player_name_or_empty(world, party.leader());
    let member_count = party.members.len() as i32;
    let update = server_packets::ex_mpcc_party_info_update(
        &leader_name,
        party.leader(),
        member_count,
        has_joined,
    );
    broadcast_to_cc(world, cc_id, &update);
}

pub(crate) fn handle_request_ex_accept_join_mpcc(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(pkt) = cp::party::RequestExAcceptJoinMpcc::read(body) else {
        return;
    };
    let Some(answerer) = world.player_oid(client_id) else {
        return;
    };
    let request = world
        .objects
        .get_component::<PendingRequest>(&answerer)
        .copied()
        .filter(|request| request.answerer);
    let Some(PendingRequest {
        kind: RequestKind::CommandChannelInvite { uses_guide },
        other: requestor,
        ..
    }) = request
    else {
        let message_id = sm_ids::NO_USER_HAS_BEEN_INVITED_TO_THE_COMMAND_CHANNEL;
        send_sm(world, answerer, message_id, &[]);
        return;
    };
    crate::game_loop::party::clear_linked_request(world, answerer);
    if has_cursed_weapon(world, answerer) || has_cursed_weapon(world, requestor) {
        return;
    }
    if pkt.response == 1 {
        accept_invitation(world, requestor, answerer, uses_guide);
    } else {
        let name = SmParam::Text(player_name_or_empty(world, answerer));
        let message_id = sm_ids::S1_HAS_DECLINED_THE_CHANNEL_INVITATION;
        send_sm(world, requestor, message_id, &[name]);
    }
}

/// Lets the party of `answerer` join the channel of `requestor`, which is formed if there is
/// none. Both parties may have changed since the invitation.
fn accept_invitation(world: &mut World, requestor: i32, answerer: i32, uses_guide: bool) {
    let requestor_party_id = party_id_of(world, requestor);
    let joining_party_id = party_id_of(world, answerer).filter(|&id| {
        requestor_party_id != Some(id)
            && leads_own_party(world, answerer)
            && cc_id_of_party(world, id).is_none()
    });

    let own_channel_id = channel_of(world, requestor);
    let own_channel = own_channel_id.and_then(|id| world.command_channels.get(&id));
    if let (Some(channel_id), Some(channel)) = (own_channel_id, own_channel)
        && requestor_party_id == channel.parties.first().copied()
    {
        let is_full = channel.parties.len() >= MAX_PARTIES;
        let Some(joining_party_id) = joining_party_id else {
            return;
        };
        if is_full {
            send_sm(world, requestor, sm_ids::THE_COMMAND_CHANNEL_IS_FULL, &[]);
            send_sm(world, answerer, sm_ids::THE_COMMAND_CHANNEL_IS_FULL, &[]);
            return;
        }
        add_party_to_channel(world, channel_id, joining_party_id);
        return;
    }

    let founding_party_id = requestor_party_id.filter(|_| leads_own_party(world, requestor));
    let Some(founding_party_id) = founding_party_id else {
        send_sm(world, requestor, ONLY_CLAN_LEADERS_CAN_FORM_A_CHANNEL, &[]);
        return;
    };
    if own_channel_id.is_some() {
        let message_id = sm_ids::YOU_HAVE_JOINED_A_CHANNEL_THAT_WAS_ALREADY_OPEN;
        send_sm(world, requestor, message_id, &[]);
        return;
    }
    if !uses_guide && !has_clan_imperium(world, requestor) {
        send_sm(world, requestor, ONLY_CLAN_LEADERS_CAN_FORM_A_CHANNEL, &[]);
        return;
    }
    let Some(joining_party_id) = joining_party_id else {
        return;
    };
    if uses_guide {
        let Some(client_id) = crate::game_loop::helpers::client_for_player(world, requestor) else {
            return;
        };
        if !inventory::take_items(world, client_id, requestor, STRATEGY_GUIDE_ITEM_ID, 1) {
            return;
        }
        inventory::tell_items_are_gone(world, requestor, STRATEGY_GUIDE_ITEM_ID, 1);
    }
    let channel_id = create_channel(world, requestor, founding_party_id);
    add_party_to_channel(world, channel_id, joining_party_id);
}

/// Closes the channel and its window for all parties. The caller sends the message about
/// it.
pub(crate) fn disband_channel(world: &mut World, cc_id: u32) {
    let Some(cc) = world.command_channels.remove(&cc_id) else {
        return;
    };
    for party_id in cc.parties {
        broadcast_to_party(world, party_id, &server_packets::ex_close_mpcc(), None);
    }
}

/// Removes a party. The channel closes when fewer than two are left.
pub(crate) fn remove_party_from_channel(world: &mut World, cc_id: u32, party_id: u32) {
    let remaining = {
        let Some(cc) = world.command_channels.get_mut(&cc_id) else {
            return;
        };
        cc.parties.retain(|&p| p != party_id);
        cc.parties.clone()
    };
    let level = remaining
        .iter()
        .map(|&p| party_level(world, p))
        .max()
        .unwrap_or(0);
    if let Some(cc) = world.command_channels.get_mut(&cc_id) {
        cc.level = level;
    }
    broadcast_to_party(world, party_id, &server_packets::ex_close_mpcc(), None);
    show_party_change(world, cc_id, party_id, false);
    if remaining.len() < 2 {
        broadcast_sm_to_cc(
            world,
            cc_id,
            sm_ids::THE_COMMAND_CHANNEL_HAS_BEEN_DISBANDED,
            &[],
        );
        disband_channel(world, cc_id);
    }
}

pub(crate) fn handle_request_ex_oust_from_mpcc(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(pkt) = cp::party::RequestExOustFromMpcc::read(body) else {
        return;
    };
    let Some(player) = world.player_oid(client_id) else {
        return;
    };

    let target_party = crate::game_loop::party::find_player_by_name(world, &pkt.name)
        .and_then(|(_, target)| party_id_of(world, target));
    let Some(target_party) = target_party else {
        return;
    };
    let own_channel = channel_of(world, player)
        .and_then(|id| Some((id, world.command_channels.get(&id)?)))
        .filter(|(_, channel)| channel.is_leader(player));
    let Some((cc_id, channel)) = own_channel else {
        let message_id = sm_ids::ONLY_THE_CREATOR_OF_A_CHANNEL_CAN_USE_THE_CHANNEL_DISMISS_COMMAND;
        send_sm(world, player, message_id, &[]);
        return;
    };
    if party_id_of(world, player) == Some(target_party) || !channel.contains_party(target_party) {
        return;
    }
    let ousted_leader_name = world
        .parties
        .get(&target_party)
        .map(|p| player_name_or_empty(world, p.leader()))
        .unwrap_or_default();

    remove_party_from_channel(world, cc_id, target_party);
    broadcast_to_party(
        world,
        target_party,
        &server_packets::system_message_with(
            sm_ids::YOU_WERE_DISMISSED_FROM_THE_COMMAND_CHANNEL,
            &[],
        ),
        None,
    );
    let name = SmParam::Text(ousted_leader_name);
    let message_id = sm_ids::S1_S_PARTY_HAS_BEEN_DISMISSED_FROM_THE_COMMAND_CHANNEL;
    send_sm(world, player, message_id, &[name]);
}

pub(crate) fn handle_request_ex_mpcc_show_party_members_info(
    world: &mut World,
    client_id: u32,
    body: &[u8],
) {
    let Some(pkt) = cp::party::RequestExMpccShowPartyMembersInfo::read(body) else {
        return;
    };
    let Some(ClientSession::InGame(_)) = world.clients.get(&client_id) else {
        return;
    };
    // Anyone can ask for any party, even outside a command channel.
    let Some(party_id) = party_id_of(world, pkt.party_leader_object_id) else {
        return;
    };
    let members: Vec<PartyMemberInfoView> = world
        .parties
        .get(&party_id)
        .map(|p| p.members.clone())
        .unwrap_or_default()
        .into_iter()
        .filter_map(|oid| {
            world
                .objects
                .get_component::<Player>(&oid)
                .map(|pl| PartyMemberInfoView {
                    name: pl.name.clone(),
                    object_id: oid,
                    class_id: pl.class_id,
                })
        })
        .collect();
    send_to_client(
        world,
        client_id,
        server_packets::ex_mpcc_show_party_member_info(&members),
    );
}

/// A new member of a party in a channel gets the window of the channel.
pub(crate) fn on_party_member_added(world: &World, party_id: u32, new_member: i32) {
    if cc_id_of_party(world, party_id).is_some() {
        send_to_player(world, new_member, server_packets::ex_open_mpcc());
    }
}

pub(crate) fn on_party_member_removed(world: &World, party_id: u32, leaver: i32) {
    if cc_id_of_party(world, party_id).is_some() {
        send_to_player(world, leaver, server_packets::ex_close_mpcc());
    }
}

/// For a party that is dissolved or fights a party duel. If it leads the channel, the
/// channel closes.
pub(crate) fn take_party_out_of_channel(world: &mut World, party_id: u32) {
    let Some(cc_id) = cc_id_of_party(world, party_id) else {
        return;
    };
    let leader_party_dissolved = world
        .command_channels
        .get(&cc_id)
        .zip(world.parties.get(&party_id))
        .is_some_and(|(cc, p)| p.contains(cc.leader));
    if leader_party_dissolved {
        broadcast_sm_to_cc(
            world,
            cc_id,
            sm_ids::THE_COMMAND_CHANNEL_HAS_BEEN_DISBANDED,
            &[],
        );
        disband_channel(world, cc_id);
    } else {
        remove_party_from_channel(world, cc_id, party_id);
    }
}

/// If the leading party of a channel gets a new leader, that player also leads the channel.
pub(crate) fn on_party_leader_changed(
    world: &mut World,
    party_id: u32,
    old_leader: i32,
    new_leader: i32,
) {
    let Some(cc_id) = cc_id_of_party(world, party_id) else {
        return;
    };
    let level = world
        .objects
        .get_component::<Player>(&new_leader)
        .map(|p| p.level)
        .unwrap_or(0);
    let Some(cc) = world.command_channels.get_mut(&cc_id) else {
        return;
    };
    if !cc.is_leader(old_leader) {
        return;
    }
    cc.leader = new_leader;
    if level > cc.level {
        cc.level = level;
    }
    broadcast_sm_to_cc(
        world,
        cc_id,
        sm_ids::COMMAND_CHANNEL_AUTHORITY_HAS_BEEN_TRANSFERRED_TO_S1,
        &[SmParam::PlayerName(player_name_or_empty(world, new_leader))],
    );
}

// The rights to the loot of raid bosses.

use crate::game_loop::helpers::send_sm_to_player as send_sm;
use crate::game_loop::net::broadcast::broadcast_from;
use crate::game_loop::npc;
use crate::model::components::commerce::RaidLootRights;
use crate::scripts::antharas;
use crate::scripts::baium::BAIUM;
use crate::scripts::core_boss::CORE;
use crate::scripts::frintezza::is_scarlet;
use crate::scripts::orfen::ORFEN;
use crate::scripts::queen_ant::QUEEN_ANT;
use crate::scripts::valakas::VALAKAS;
use crate::scripts::zaken::ZAKEN;

/// The first command channel with enough members (`RaidLootRightsCCSize`) that hits a raid
/// boss gets the right to its loot. Every further hit extends this right. It does not count
/// for the minions of the boss. [`loot_rights_cc`] checks whether it is still valid.
pub(crate) fn on_raid_attacked_loot_rights(world: &mut World, npc_oid: i32, attacker_oid: i32) {
    // Only the raid boss itself counts, not its minions.
    if world
        .objects
        .has_component::<crate::game_loop::npc::minions::MinionOf>(&npc_oid)
        || !crate::game_loop::raid_curse::gives_raid_curse(world, npc_oid)
    {
        return;
    }
    // The acting player: a servitor/pet hit counts for its owner.
    let player = if world.objects.has_component::<Player>(&attacker_oid) {
        attacker_oid
    } else if let Some(owner) = crate::game_loop::servitor::owner_of(world, attacker_oid) {
        owner
    } else {
        return;
    };
    let Some(cc_id) = party_id_of(world, player).and_then(|pid| cc_id_of_party(world, pid)) else {
        return;
    };
    let now = world.tick;
    match loot_rights_cc(world, npc_oid) {
        // Same channel: refresh the claim.
        Some(holder) if holder == cc_id => {
            if let Some(r) = world.objects.get_component_mut::<RaidLootRights>(&npc_oid) {
                r.last_attack_tick = now;
            }
        }
        // Another channel still holds an unexpired claim: nothing.
        Some(_) => {}
        // Free, or expired.
        None => {
            let needed = members_needed_for_loot_rights(world, npc_oid);
            if needed.is_some_and(|needed| cc_members(world, cc_id).len() >= needed) {
                grant_loot_rights(world, npc_oid, cc_id);
            }
        }
    }
}

/// How large a command channel must be when it hits this boss. `None` for the
/// bosses who give the right to the channel that enters their lair.
fn members_needed_for_loot_rights(world: &World, npc_oid: i32) -> Option<usize> {
    const MEMBERS_FOR_LAIR_BOSSES: usize = 36;
    match npc::npc_id_of(world, npc_oid)? {
        QUEEN_ANT | CORE | ORFEN | ZAKEN => Some(MEMBERS_FOR_LAIR_BOSSES),
        BAIUM | VALAKAS => None,
        id if antharas::is_antharas(id) || is_scarlet(id) => None,
        _ => Some(world.cfg.character.raid_loot_rights_cc_size.max(0) as usize),
    }
}

/// The channel earns the loot of the boss, and everyone around is told.
pub(crate) fn grant_loot_rights(world: &mut World, boss_oid: i32, cc_id: u32) {
    let Some(leader) = world
        .command_channels
        .get(&cc_id)
        .map(|channel| crate::game_loop::helpers::player_name_or_empty(world, channel.leader))
    else {
        return;
    };
    let rights = RaidLootRights {
        cc_id,
        last_attack_tick: world.tick,
    };
    world.objects.add_components(&boss_oid, rights);
    broadcast_sm_to_cc(
        world,
        cc_id,
        server_packets::sm_ids::S1_S_COMMAND_CHANNEL_HAS_LOOTING_RIGHTS,
        &[SmParam::Text(leader.clone())],
    );
    let on_screen = format!("{leader}'s Command Channel has looting rights.");
    broadcast_from(
        world,
        boss_oid,
        &server_packets::ex_show_screen_message(&on_screen, 2, 10_000),
    );
}

/// Gives the loot of a boss to the largest command channel in its lair, if it
/// has enough members there.
pub(crate) fn grant_loot_rights_in_lair(
    world: &mut World,
    boss_oid: i32,
    players_in_lair: &[i32],
    needed: usize,
) {
    let mut members_by_channel: std::collections::BTreeMap<u32, usize> = Default::default();
    for &player in players_in_lair {
        if let Some(channel) = channel_of(world, player) {
            *members_by_channel.entry(channel).or_default() += 1;
        }
    }
    let largest = members_by_channel
        .into_iter()
        .max_by_key(|&(_, member_count)| member_count);
    if let Some((channel, member_count)) = largest
        && member_count >= needed
    {
        grant_loot_rights(world, boss_oid, channel);
    }
}

pub(crate) fn leader_with_loot_rights(world: &World, npc_oid: i32) -> Option<i32> {
    let channel = loot_rights_cc(world, npc_oid)?;
    Some(world.command_channels.get(&channel)?.leader)
}

/// The command channel currently holding looting rights on this NPC, if the
/// claim hasn't expired (`RaidLootRightsInterval` since the last hit).
pub(crate) fn loot_rights_cc(world: &World, npc_oid: i32) -> Option<u32> {
    let r = world.objects.get_component::<RaidLootRights>(&npc_oid)?;
    let interval_ticks = world.cfg.character.raid_loot_rights_interval * 10;
    (world.tick.saturating_sub(r.last_attack_tick) <= interval_ticks
        && world.command_channels.contains_key(&r.cc_id))
    .then_some(r.cc_id)
}

/// Whether the owner of a drop is in the same command channel or party as `picker`.
pub(crate) fn is_in_looter_party(world: &World, picker: i32, owner: i32) -> bool {
    let Some(picker_party) = party_id_of(world, picker) else {
        return false;
    };
    if let Some(cc_id) = cc_id_of_party(world, picker_party) {
        return cc_members(world, cc_id).contains(&owner);
    }
    is_in_party_with(world, picker, owner)
}

pub(crate) fn is_in_party_with(world: &World, player: i32, other: i32) -> bool {
    party_id_of(world, player)
        .and_then(|party| world.parties.get(&party))
        .is_some_and(|party| party.contains(other))
}
