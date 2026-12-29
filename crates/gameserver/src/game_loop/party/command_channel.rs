//! Command channels: several parties that act together. Their leaders invite each other,
//! and the leader of the first party leads the channel.

use crate::game_loop::helpers::send_to_client;
use crate::game_loop::helpers::send_to_player;
use crate::model::Player;
use crate::model::command_channel::CommandChannel;
use crate::model::components::social::{PartyRef, PendingRequest, RequestKind};
use crate::network::client_packets as cp;
use crate::network::server_packets::{self, PartyMemberInfoView, SmParam, sm_ids};
use crate::session::ClientSession;
use crate::world::World;

use crate::game_loop::helpers::player_name_or_empty;
use crate::game_loop::party::{REQUEST_TIMEOUT_TICKS, broadcast_to_party, install_request};

/// One of these gives a party leader the right to form a channel. See
/// [`has_forming_right`].
const STRATEGY_GUIDE_ITEM_ID: i32 = 8871;
const CLAN_IMPERIUM_SKILL_ID: i32 = 391;
const FORMING_CLAN_LEVEL: i32 = 5;
const FORMING_PLEDGE_CLASS: u8 = 5;

fn send_text(world: &World, object_id: i32, text: &str) {
    send_sm(
        world,
        object_id,
        sm_ids::S1_2,
        &[SmParam::Text(text.to_string())],
    );
}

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

/// Whether the player may form a command channel: as the leader of a clan of level 5, with
/// a Strategy Guide, or as a Baron or higher with the skill Clan Imperium.
fn has_forming_right(world: &World, object_id: i32) -> bool {
    let Some(player) = world.objects.get_component::<Player>(&object_id) else {
        return false;
    };
    if let Some(clan) = world.clans.get(&player.clan_id) {
        if clan.leader_id == object_id && clan.level >= FORMING_CLAN_LEVEL {
            return true;
        }
        if player.pledge_class >= FORMING_PLEDGE_CLASS
            && world
                .objects
                .get_component::<crate::model::components::skills::SkillBook>(&object_id)
                .is_some_and(|book| book.0.contains_key(&CLAN_IMPERIUM_SKILL_ID))
        {
            return true;
        }
    }
    world
        .objects
        .get_component::<crate::model::inventory::Inventory>(&object_id)
        .is_some_and(|inv| {
            inv.items()
                .iter()
                .any(|i| i.item_id == STRATEGY_GUIDE_ITEM_ID)
        })
}

pub(crate) fn handle_request_ex_ask_join_mpcc(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(pkt) = cp::party::RequestExAskJoinMpcc::read(body) else {
        return;
    };
    let Some(requestor) = world.player_oid(client_id) else {
        return;
    };
    let Some((_, target)) = crate::game_loop::party::find_player_by_name(world, &pkt.name) else {
        return;
    };

    // Without a party the player gets no answer at all.
    let Some(req_party) = party_id_of(world, requestor) else {
        return;
    };
    if party_id_of(world, target) == Some(req_party) {
        return; // own party
    }
    let leads_party = world
        .parties
        .get(&req_party)
        .is_some_and(|p| p.is_leader(requestor));
    let cc_id = cc_id_of_party(world, req_party);
    let leads_channel = cc_id.is_none()
        || cc_id.is_some_and(|id| {
            world
                .command_channels
                .get(&id)
                .is_some_and(|cc| cc.is_leader(requestor))
        });
    if !leads_party || !leads_channel {
        send_sm(
            world,
            requestor,
            sm_ids::YOU_DO_NOT_HAVE_AUTHORITY_TO_INVITE_SOMEONE_TO_THE_COMMAND_CHANNEL,
            &[],
        );
        return;
    }

    // Target-side checks.
    let Some(target_party) = party_id_of(world, target) else {
        send_text(
            world,
            requestor,
            &format!(
                "{} doesn't have party and cannot be invited to Command Channel.",
                player_name_or_empty(world, target)
            ),
        );
        return;
    };
    if cc_id_of_party(world, target_party).is_some() {
        send_sm(
            world,
            requestor,
            sm_ids::S1_S_PARTY_IS_ALREADY_A_MEMBER_OF_THE_COMMAND_CHANNEL,
            &[SmParam::PlayerName(player_name_or_empty(world, target))],
        );
        return;
    }

    if !has_forming_right(world, requestor) {
        send_sm(
            world,
            requestor,
            sm_ids::COMMAND_CHANNELS_CAN_ONLY_BE_FORMED_BY_A_PARTY_LEADER_WHO_IS_ALSO_THE_LEADER_OF_A_LEVEL_5_CLAN,
            &[],
        );
        return;
    }

    // The dialog always goes to the target *party's leader*, not the clicked
    // player.
    let Some(target_leader) = world.parties.get(&target_party).map(|p| p.leader()) else {
        return;
    };
    if world
        .objects
        .get_component::<PendingRequest>(&target_leader)
        .is_some()
    {
        send_sm(
            world,
            requestor,
            sm_ids::S1_IS_BUSY_PLEASE_TRY_AGAIN_LATER,
            &[SmParam::PlayerName(player_name_or_empty(
                world,
                target_leader,
            ))],
        );
        return;
    }

    install_request(
        world,
        requestor,
        target_leader,
        RequestKind::CommandChannelInvite,
        REQUEST_TIMEOUT_TICKS,
    );
    let requestor_name = player_name_or_empty(world, requestor);
    send_sm(
        world,
        target_leader,
        sm_ids::S1_HAS_INVITED_YOU_TO_JOIN_A_COMMAND_CHANNEL_DO_YOU_WISH_TO_ACCEPT,
        &[SmParam::PlayerName(requestor_name.clone())],
    );
    send_to_player(
        world,
        target_leader,
        server_packets::ex_ask_join_mpcc(&requestor_name),
    );
    send_text(
        world,
        requestor,
        &format!(
            "You invited {} to your Command Channel.",
            player_name_or_empty(world, target_leader)
        ),
    );
}

/// Forms a channel with the party of `leader`. Returns its id.
pub(crate) fn create_channel(world: &mut World, leader: i32, leader_party: u32) -> u32 {
    let cc_id = world.next_command_channel_id;
    world.next_command_channel_id += 1;
    let level = party_level(world, leader_party);
    world
        .command_channels
        .insert(cc_id, CommandChannel::new(leader, leader_party, level));
    broadcast_to_party(
        world,
        leader_party,
        &server_packets::system_message_with(sm_ids::THE_COMMAND_CHANNEL_HAS_BEEN_FORMED, &[]),
        None,
    );
    broadcast_to_party(world, leader_party, &server_packets::ex_open_mpcc(), None);
    cc_id
}

/// Adds a party. The others are told first, so the new party does not get the message about
/// itself.
pub(crate) fn add_party_to_channel(world: &mut World, cc_id: u32, party_id: u32) {
    let level = party_level(world, party_id);
    let Some(cc) = world.command_channels.get_mut(&cc_id) else {
        return;
    };
    cc.parties.push(party_id);
    if level > cc.level {
        cc.level = level;
    }
    broadcast_to_party(
        world,
        party_id,
        &server_packets::system_message_with(sm_ids::YOU_HAVE_JOINED_THE_COMMAND_CHANNEL, &[]),
        None,
    );
    broadcast_to_party(world, party_id, &server_packets::ex_open_mpcc(), None);
}

pub(crate) fn handle_request_ex_accept_join_mpcc(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(pkt) = cp::party::RequestExAcceptJoinMpcc::read(body) else {
        return;
    };
    let Some(answerer) = world.player_oid(client_id) else {
        return;
    };
    let Some(req) = world
        .objects
        .get_component::<PendingRequest>(&answerer)
        .copied()
        .filter(|r| r.answerer && r.kind == RequestKind::CommandChannelInvite)
    else {
        return;
    };
    crate::game_loop::party::clear_linked_request(world, answerer);
    let requestor = req.other;

    if pkt.response != 1 {
        send_text(
            world,
            requestor,
            "The player declined to join your Command Channel.",
        );
        return;
    }

    // The parties may have changed since the invitation.
    let Some(req_party) = party_id_of(world, requestor) else {
        return;
    };
    let Some(ans_party) = party_id_of(world, answerer) else {
        return;
    };
    if cc_id_of_party(world, ans_party).is_some() {
        return;
    }

    let mut new_cc = false;
    let cc_id = match cc_id_of_party(world, req_party) {
        Some(id) => id,
        None => {
            new_cc = true;
            create_channel(world, requestor, req_party)
        }
    };
    if new_cc {
        // The player who invited gets this message twice, once with everyone else.
        send_sm(
            world,
            requestor,
            sm_ids::THE_COMMAND_CHANNEL_HAS_BEEN_FORMED,
            &[],
        );
    }
    add_party_to_channel(world, cc_id, ans_party);
    if !new_cc {
        // Same duplicate on the join side (`addParty` already told the party).
        send_sm(
            world,
            answerer,
            sm_ids::YOU_HAVE_JOINED_THE_COMMAND_CHANNEL,
            &[],
        );
    }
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

    let target = crate::game_loop::party::find_player_by_name(world, &pkt.name).map(|(_, oid)| oid);
    let target_party = target.and_then(|t| party_id_of(world, t));
    let player_party = party_id_of(world, player);
    let player_cc = player_party.and_then(|p| cc_id_of_party(world, p));
    let target_cc = target_party.and_then(|p| cc_id_of_party(world, p));
    let is_cc_leader = player_cc.is_some_and(|id| {
        world
            .command_channels
            .get(&id)
            .is_some_and(|cc| cc.is_leader(player))
    });
    if target.is_none()
        || target_party.is_none()
        || player_party.is_none()
        || player_cc.is_none()
        || target_cc != player_cc
        || !is_cc_leader
    {
        send_sm(world, player, sm_ids::YOUR_TARGET_CANNOT_BE_FOUND, &[]);
        return;
    }
    if target == Some(player) {
        return;
    }
    let (cc_id, target_party) = (player_cc.unwrap(), target_party.unwrap());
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
    // Only when the channel survived the removal.
    if world.command_channels.contains_key(&cc_id) {
        broadcast_sm_to_cc(
            world,
            cc_id,
            sm_ids::S1_S_PARTY_HAS_BEEN_DISMISSED_FROM_THE_COMMAND_CHANNEL,
            &[SmParam::PlayerName(ousted_leader_name)],
        );
    }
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

/// A party in a channel is dissolved. If it leads the channel, the channel closes too.
pub(crate) fn on_party_dissolving(world: &mut World, party_id: u32) {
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
