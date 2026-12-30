//! Parties: inviting, leaving and dismissing, the leader, sharing loot and experience, and
//! the windows of the members.

use crate::game_loop::helpers::send_to_player;
use crate::game_loop::skills::skill_by_id;

use crate::geo::distance::within_2d_xy;

use crate::model::Player;

use crate::model::components::skills::Buffs;
use crate::model::components::social::PartyRef;
use crate::model::components::space::Position;
use crate::model::components::stats::{PlayerVitals, Vitals};
use crate::model::components::summons::PetOf;
use crate::model::skill::target::OperateType;
use crate::network::server_packets::{self, PartyMemberView};
use crate::scheduler::ScheduledTask;

use crate::world::World;

/// How long most requests to another player stay open: 15 seconds.
pub(crate) const REQUEST_TIMEOUT_TICKS: u64 = 15 * 10;
/// How long a party invitation stays open: 30 seconds.
const PARTY_REQUEST_TIMEOUT_TICKS: u64 = 30 * 10;
/// How often the members get each other's positions: every 12 seconds.
const POSITION_BROADCAST_TICKS: u64 = 12 * 10;

// Whose buffs `PartySpelled` carries.
const PLAYER_BUFFS: i32 = 0;
const PET_BUFFS: i32 = 1;
const SERVITOR_BUFFS: i32 = 2;

/// Finds a player who is online. Capital and small letters do not matter.
pub(crate) fn find_player_by_name(world: &World, name: &str) -> Option<(u32, i32)> {
    world.in_game_clients().find(|&(_, oid)| {
        world
            .objects
            .get_component::<Player>(&oid)
            .is_some_and(|p| p.name.eq_ignore_ascii_case(name))
    })
}

/// The member fields the party-window packets carry.
pub(crate) fn member_view(world: &World, object_id: i32) -> Option<PartyMemberView> {
    let p = world.objects.get_component::<Player>(&object_id)?;
    let v = world.objects.get_component::<Vitals>(&object_id)?;
    let pv = world.objects.get_component::<PlayerVitals>(&object_id)?;
    Some(PartyMemberView {
        object_id,
        name: p.name.clone(),
        cp: pv.cur_cp as i32,
        max_cp: pv.max_cp,
        hp: v.cur_hp as i32,
        max_hp: v.max_hp,
        mp: v.cur_mp as i32,
        max_mp: v.max_mp,
        level: p.level,
        class_id: p.class_id,
        race: p.race,
    })
}

/// Sends a packet to all members except `exclude`.
pub(crate) fn broadcast_to_party(
    world: &World,
    party_id: u32,
    packet: &[u8],
    exclude: Option<i32>,
) {
    let Some(party) = world.parties.get(&party_id) else {
        return;
    };
    for &m in &party.members {
        if exclude == Some(m) {
            continue;
        }
        send_to_player(world, m, packet.to_vec());
    }
}

pub(crate) mod command_channel;
mod invite;
mod loot;
mod membership;
mod rewards;
pub(in crate::game_loop) mod rooms;

pub(crate) use invite::{
    clear_linked_request, handle_request_answer_join_party, handle_request_join_party,
    handle_request_timeout, install_request,
};

pub(crate) use loot::{distribute_item, looter_of_ground_item, spoil_looter};
pub(crate) use membership::{
    LeaveType, add_party_member, handle_request_change_party_leader,
    handle_request_oust_party_member, handle_request_withdrawal_party, on_player_leave_world,
    remove_party_member,
};
pub(crate) use rewards::distribute_xp_and_sp;

pub(crate) fn handle_position_broadcast(world: &mut World, party_id: u32, seq: u64) {
    let Some(party) = world.parties.get(&party_id) else {
        return;
    };
    if party.seq != seq {
        return;
    }
    let locations: Vec<(i32, i32, i32, i32)> = party
        .members
        .iter()
        .filter_map(|&m| {
            world
                .objects
                .get_component::<Position>(&m)
                .map(|p| (m, p.x, p.y, p.z))
        })
        .collect();
    let pkt = server_packets::party_member_position(&locations);
    broadcast_to_party(world, party_id, &pkt, None);
    world.scheduler.schedule(
        world.tick + POSITION_BROADCAST_TICKS,
        ScheduledTask::PartyPositionBroadcast { party_id, seq },
    );
}

/// Updates the party windows of the others when the HP, MP or CP of a member change.
pub(crate) fn notify_party_vitals(world: &World, object_id: i32) {
    notify_party_window(world, object_id);
}

/// Updates the party windows of the others after a level up.
pub(crate) fn notify_party_all(world: &World, object_id: i32) {
    notify_party_window(world, object_id);
}

/// Shows the party the buffs of a member, or of a member's pet or servitor. Without a party
/// only the owner sees the buffs of a summon. Toggles are left out, as in aCis.
pub(crate) fn show_buffs_to_party(world: &World, object_id: i32) {
    let owner = crate::game_loop::servitor::owner_of(world, object_id);
    let party = world
        .objects
        .get_component::<PartyRef>(&owner.unwrap_or(object_id))
        .map(|party| party.0);
    if party.is_none() && owner.is_none() {
        return;
    }
    let Some(buffs) = world.objects.get_component::<Buffs>(&object_id) else {
        return;
    };
    let mut shown = crate::network::enter_world::buffs_with_icon(buffs, world.tick);
    shown.retain(|&(skill_id, level, _)| {
        skill_by_id(world, skill_id, level)
            .is_none_or(|skill| skill.operate_type != OperateType::Toggle)
    });
    let kind = if owner.is_none() {
        PLAYER_BUFFS
    } else if world.objects.has_component::<PetOf>(&object_id) {
        PET_BUFFS
    } else {
        SERVITOR_BUFFS
    };
    let packet = server_packets::party_spelled(kind, object_id, &shown);
    match (party, owner) {
        (Some(party_id), _) => broadcast_to_party(world, party_id, &packet, None),
        (None, Some(owner)) => send_to_player(world, owner, packet),
        (None, None) => {}
    }
}

fn notify_party_window(world: &World, object_id: i32) {
    let Some(PartyRef(party_id)) = world.objects.get_component::<PartyRef>(&object_id).copied()
    else {
        return;
    };
    let Some(view) = member_view(world, object_id) else {
        return;
    };
    let pkt = server_packets::party_small_window_update(&view);
    broadcast_to_party(world, party_id, &pkt, Some(object_id));
}

/// The members of the player's party, or `None` without a party. Use [`group_or_self`] if a
/// player without a party should count as a party of one.
pub(crate) fn party_members(world: &World, object_id: i32) -> Option<Vec<i32>> {
    world
        .objects
        .get_component::<PartyRef>(&object_id)
        .and_then(|r| world.parties.get(&r.0))
        .map(|p| p.members.clone())
}

/// The members of the player's party. A player without a party counts as a party of one.
pub(crate) fn group_or_self(world: &World, object_id: i32) -> Vec<i32> {
    party_members(world, object_id).unwrap_or_else(|| vec![object_id])
}

pub(crate) fn same_party(world: &World, a: i32, b: i32) -> bool {
    match (
        world.objects.get_component::<PartyRef>(&a).map(|r| r.0),
        world.objects.get_component::<PartyRef>(&b).map(|r| r.0),
    ) {
        (Some(pa), Some(pb)) => pa == pb,
        _ => false,
    }
}

/// The members within `range` of a corpse. Only they can get loot from it.
fn members_within(world: &World, members: &[i32], corpse: (i32, i32), range: f64) -> Vec<i32> {
    members
        .iter()
        .copied()
        .filter(|&m| within_2d_xy(world, m, corpse.0, corpse.1, range))
        .collect()
}
