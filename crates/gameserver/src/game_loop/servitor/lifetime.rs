//! Servitor visibility and lifetime: the `SummonInfo` broadcast, the 5 s
//! life tick with its consume cost, and owner-logout cleanup.

use super::LEASH_DISTANCE;
use super::LIFE_TICK_SECS;
use super::sync_pet_row;
use super::sync_summon_row;
use super::unsummon_servitor;
use crate::game_loop::character::inventory;
use crate::game_loop::space::position;
use crate::game_loop::{helpers, npc};
use crate::model::components;

use crate::game_loop::time::TICKS_PER_SECOND;

use crate::network::server_packets;
use crate::world::World;
/// The packet that shows a pet or servitor to other players. `None` if it is gone.
pub(crate) fn summon_info_packet(
    world: &World,
    servitor_oid: i32,
    viewer_oid: i32,
    summoned: bool,
    value: u8,
) -> Option<Vec<u8>> {
    let link = world
        .objects
        .get_component::<components::summons::ServitorOf>(&servitor_oid)
        .copied()?;
    let npc = world
        .objects
        .get_component::<crate::model::npc::Npc>(&servitor_oid)?;
    let t = npc.template(world)?;
    let pos = world
        .objects
        .get_component::<components::space::Position>(&servitor_oid)?;
    let speeds = world
        .objects
        .get_component::<components::stats::Speeds>(&servitor_oid)?;
    let owner_name = world
        .objects
        .get_component::<crate::model::Player>(&link.owner_object_id)
        .filter(|_| helpers::client_for_player(world, link.owner_object_id).is_some())
        .map(|p| p.name.clone())
        .unwrap_or_default();
    // A betrayed servitor (Betray, 1380) is attackable whoever looks at it.
    let betrayed = crate::game_loop::abnormal::flags_of(world, servitor_oid)
        & crate::model::skill::effect_flag::BETRAYED
        != 0;
    let is_attackable_by_viewer = betrayed
        || crate::game_loop::combat::target::is_auto_attackable(world, viewer_oid, servitor_oid);
    // A summon has the PvP flag and the karma of its owner.
    let pvp_flag = world
        .objects
        .get_component::<components::combat::PvpState>(&link.owner_object_id)
        .map_or(0, |s| s.flag as i32);
    let karma = world
        .objects
        .get_component::<crate::model::Player>(&link.owner_object_id)
        .map_or(0, |p| p.karma);
    let live = crate::game_loop::space::visibility::npc_live_state(world, servitor_oid);
    Some(server_packets::summon_info(
        servitor_oid,
        t,
        pos,
        speeds,
        &live,
        super::given_name(world, servitor_oid).unwrap_or(&t.name),
        &owner_name,
        is_attackable_by_viewer,
        pvp_flag,
        karma,
        0,
        value,
        summoned,
    ))
}

/// `SummonInfo` to every nearby player except the owner (who has the
/// `PetInfo` view). Used when the servitor first appears.
pub(crate) fn broadcast_summon_info(world: &mut World, servitor_oid: i32, summoned: bool) {
    use crate::model::components::space::RegionCell;
    let Some(link) = world
        .objects
        .get_component::<components::summons::ServitorOf>(&servitor_oid)
        .copied()
    else {
        return;
    };
    let Some(region) = position::region_cell_of(world, servitor_oid) else {
        return;
    };
    for cs in world.clients.values() {
        let crate::session::ClientSession::InGame(session) = cs else {
            continue;
        };
        let viewer = session.player_object_id();
        if viewer == link.owner_object_id {
            continue; // the owner has the PetInfo view
        }
        let Some(vr) = world.objects.get_component::<RegionCell>(&viewer) else {
            continue;
        };
        if crate::world::regions_adjacent(region, vr.0)
            && let Some(pkt) = summon_info_packet(world, servitor_oid, viewer, summoned, 0)
        {
            cs.send(pkt);
        }
    }
}

/// Runs every five seconds for a servitor. It leaves when its time is over or the owner has
/// no more items to keep it. If it is too far away, it comes back to its owner.
pub(crate) fn handle_life_tick(world: &mut World, servitor_oid: i32) {
    use crate::network::server_packets::{SmParam, sm_ids};
    let Some(link) = world
        .objects
        .get_component::<components::summons::ServitorOf>(&servitor_oid)
        .copied()
    else {
        return;
    };
    // A dead servitor needs no timer any more.
    if helpers::is_dead(world, servitor_oid) {
        return;
    }
    let owner = link.owner_object_id;

    // 1. Lifetime.
    if world.tick >= link.expires_at_tick {
        notify_owner(world, owner, sm_ids::SERVITOR_PASSED_AWAY, &[]);
        unsummon_servitor(world, owner);
        return;
    }

    // 2. Upkeep item. The period is the template's, not a constant: a siege
    // weapon pays every 60 s where every other servitor pays every 240 s.
    let interval =
        super::consume_interval_secs(world, npc::npc_id_of(world, servitor_oid).unwrap_or(0));
    if link.consume_item_id > 0 && world.tick >= link.next_consume_tick {
        // Take the item that keeps the servitor.
        use crate::model::inventory::Inventory;
        let have = world
            .objects
            .get_component::<Inventory>(&owner)
            .map(|inv| inv.count_of(link.consume_item_id))
            .unwrap_or(0);
        let taken = have >= link.consume_item_count;
        if taken {
            let changes = world
                .objects
                .get_component_mut::<Inventory>(&owner)
                .map(|inv| inv.remove_item(link.consume_item_id, link.consume_item_count))
                .unwrap_or_default();
            inventory::send_inventory_update(world, owner, changes);
            notify_owner(
                world,
                owner,
                sm_ids::A_SUMMONED_MONSTER_USES_S1,
                &[SmParam::ItemName(link.consume_item_id)],
            );
            if let Some(l) = world
                .objects
                .get_component_mut::<components::summons::ServitorOf>(&servitor_oid)
            {
                l.next_consume_tick = world.tick + interval * TICKS_PER_SECOND;
            }
        } else {
            notify_owner(
                world,
                owner,
                sm_ids::SINCE_YOU_DO_NOT_HAVE_ENOUGH_ITEMS_TO_MAINTAIN_THE_SERVITOR_S_STAY_THE_SERVITOR_WILL_DISAPPEAR,
                &[],
            );
            unsummon_servitor(world, owner);
            return;
        }
    }

    // 3. The remaining-time bar.
    if link.life_time_secs > 0 {
        let remaining = (link.expires_at_tick.saturating_sub(world.tick) / TICKS_PER_SECOND) as i32;
        helpers::send_to_player(
            world,
            owner,
            server_packets::set_summon_remain_time(link.life_time_secs, remaining),
        );
    }

    // A servitor that is too far away comes back, whatever it was doing.
    if crate::geo::distance::distance_3d(world, servitor_oid, owner)
        .is_some_and(|d| d > LEASH_DISTANCE)
    {
        if let Some(l) = world
            .objects
            .get_component_mut::<components::summons::ServitorOf>(&servitor_oid)
        {
            l.following = true;
        }
        crate::game_loop::npc::ai::set_active_intention(world, servitor_oid);
    }

    world.scheduler.schedule(
        world.tick + LIFE_TICK_SECS * TICKS_PER_SECOND,
        crate::scheduler::ScheduledTask::ServitorLifeTick { servitor_oid },
    );
}

pub(super) fn notify_owner(
    world: &World,
    owner_oid: i32,
    sm: i16,
    params: &[server_packets::SmParam],
) {
    helpers::send_sm_to_player(world, owner_oid, sm, params);
}

/// The owner leaves the world, and the pet or servitor goes too. Its state is saved, so it
/// can come back at the next login.
pub(crate) fn on_owner_leave_world(world: &mut World, owner_oid: i32) {
    // The state must be saved before the summon is removed.
    sync_pet_row(world, owner_oid);
    sync_summon_row(world, owner_oid);
    unsummon_servitor(world, owner_oid);
}
