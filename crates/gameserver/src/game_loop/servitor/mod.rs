//! Pets and servitors.
//!
//! Both are ordinary NPCs with a [`ServitorOf`] component that names the owner. A servitor
//! is summoned by a skill and has a limited time. A pet is summoned with its collar, needs
//! food and gains experience.

mod ai;
mod death;
pub(crate) mod exchange;
mod exp;
mod feeding;
pub(crate) mod lifetime;
pub(crate) mod pet;
mod pet_name;
mod restore;
mod shots;
mod stats;
pub(crate) mod tamed_beast;

use crate::game_loop::helpers::restore_hp_mp;
use crate::game_loop::helpers::send_to_player;
use crate::game_loop::space::position::maybe_position;
use crate::game_loop::time::TICKS_PER_SECOND;
use crate::model::components::space::{Collision, Position};
use crate::model::components::stats::{CombatStats, Speeds, Vitals};
use crate::model::components::summons::ServitorOf;
use crate::network::server_packets;
use crate::world::World;
pub(crate) use ai::{
    is_attacking_or_in_combat, is_door_or_siege_flag, pet_fed_percent, pet_too_high_level,
    servitor_attack, servitor_follow_tick, summon_can_attack, summon_do_attack,
    summon_move_to_target, summon_of, summon_param_skill, summon_skill_level, summon_stop,
    summon_toggle_follow, summon_use_skill, unsummon_summon,
};
#[cfg(test)]
pub(crate) use ai::{servitor_stop, servitor_toggle_follow};
pub(crate) use death::{pet_decay, pet_do_die, pet_restore_exp};
pub(crate) use exp::{
    add_pet_exp, exp_share_beside_servitor, split_exp_with_pet, sync_collar_enchant,
};
#[cfg(test)]
pub(crate) use feeding::apply_feed;
use feeding::npc_template_id;
pub(crate) use feeding::{
    handle_feed_tick, handle_get_item_from_pet, handle_give_item_to_pet, handle_pet_use_item,
    is_hungry, is_uncontrollable, send_pet_item_list, start_feed,
};
use lifetime::notify_owner;
pub(crate) use lifetime::{broadcast_summon_info, handle_life_tick, on_owner_leave_world};
pub(crate) use pet::{
    active_pet_collar, equip_pet_item, handle_request_pet_get_item, pet_of, pet_pickup_think,
    summon_pet, sync_pet_row,
};
pub(crate) use pet_name::{given_name, handle_request_change_pet_name, on_pet_name_checked};
pub(crate) use restore::{restore_pet_on_login, restore_servitor_on_login, sync_summon_row};
pub(crate) use shots::{
    is_soulshot_charged, recharge_shots, recharge_spiritshots, uncharge_blessed_spiritshot,
    uncharge_soulshot, uncharge_spiritshot, use_beast_shot,
};
pub(crate) use stats::recalculate_pet_stats;

const LIFE_TICK_SECS: u64 = 5;

/// How often a servitor takes the items that its skill needs to keep it. A siege weapon
/// takes them more often.
const CONSUME_INTERVAL_SECS: u64 = 240;
const SIEGE_WEAPON_CONSUME_INTERVAL_SECS: u64 = 60;

fn is_siege_weapon_template(world: &World, npc_id: i32) -> bool {
    world
        .data
        .npc_data
        .get(npc_id)
        .is_some_and(|t| t.race == Some(crate::enums::Race::SiegeWeapon as i32))
}

/// Whether this is a siege golem or another summoned siege weapon.
pub(crate) fn is_siege_weapon(world: &World, object_id: i32) -> bool {
    crate::game_loop::npc::npc_template(world, object_id)
        .is_some_and(|t| is_siege_weapon_template(world, t.id))
}

pub(crate) fn is_swoop_cannon(world: &World, object_id: i32) -> bool {
    crate::game_loop::npc::npc_template(world, object_id)
        .is_some_and(|t| (14_839..=14_869).contains(&t.id))
}

/// How often this servitor takes the item that keeps it.
fn consume_interval_secs(world: &World, npc_id: i32) -> u64 {
    if is_siege_weapon_template(world, npc_id) {
        SIEGE_WEAPON_CONSUME_INTERVAL_SECS
    } else {
        CONSUME_INTERVAL_SECS
    }
}

/// A servitor farther away than this comes back to its owner, whatever it was doing.
const LEASH_DISTANCE: f64 = 2000.0;

/// The Sin Eater has the level of its owner, not the one in its NPC data.
const SIN_EATER_DISPLAY_ID: i32 = 12564;

/// The servitor of the player. There is at most one.
pub(crate) fn servitor_of(world: &World, owner_oid: i32) -> Option<i32> {
    let oid = world
        .objects
        .get_component::<crate::model::components::summons::SummonRef>(&owner_oid)?
        .servitor?;
    // Validated on read: a despawn path that forgot to clear the link yields
    // `None` here rather than a dangling id.
    world
        .objects
        .get_component::<crate::model::npc::Npc>(&oid)
        .map(|_| oid)
}

/// The owner of a pet or servitor.
pub(crate) fn owner_of(world: &World, servitor_oid: i32) -> Option<i32> {
    world
        .objects
        .get_component::<ServitorOf>(&servitor_oid)
        .map(|s| s.owner_object_id)
        .filter(|&owner| owner != 0)
}

/// Summons a servitor. It replaces the one the player already has.
#[allow(clippy::too_many_arguments)]
pub(crate) fn summon_servitor(
    world: &mut World,
    owner_oid: i32,
    npc_id: i32,
    reference_skill: i32,
    life_time: i32,
    consume_item_id: i32,
    consume_item_count: i64,
) -> Option<i32> {
    world
        .objects
        .get_component::<crate::model::Player>(&owner_oid)?;
    unsummon_servitor(world, owner_oid);

    let pos = maybe_position(world, owner_oid)?;
    let servitor_oid = crate::game_loop::npc::spawn_unseen_npc_at(
        world,
        npc_id,
        pos.x,
        pos.y,
        pos.z,
        pos.heading,
    )?;

    // Without a lifetime the servitor stays until the player leaves.
    let expires_at_tick = if life_time > 0 {
        world.tick + (life_time as u64) * TICKS_PER_SECOND
    } else {
        u64::MAX
    };
    world.objects.add_components(
        &servitor_oid,
        ServitorOf {
            owner_object_id: owner_oid,
            reference_skill,
            expires_at_tick,
            life_time_secs: life_time,
            following: true,
            defending: false,
            consume_item_id,
            consume_item_count,
            next_consume_tick: if consume_item_id > 0 {
                world.tick + consume_interval_secs(world, npc_id) * TICKS_PER_SECOND
            } else {
                u64::MAX
            },
        },
    );
    crate::game_loop::npc::ai::set_running(world, servitor_oid);
    restore_hp_mp(world, servitor_oid);
    set_summon_link(world, owner_oid, Some(servitor_oid), None, false);
    world.scheduler.schedule(
        world.tick + LIFE_TICK_SECS * TICKS_PER_SECOND,
        crate::scheduler::ScheduledTask::ServitorLifeTick { servitor_oid },
    );
    send_pet_info(world, owner_oid, servitor_oid, PetInfoKind::Summoned);
    // The others see the summoning animation.
    broadcast_summon_info(world, servitor_oid, true);
    Some(servitor_oid)
}

/// Removes the pet or servitor from the world and returns its object id.
pub(crate) fn unsummon_servitor(world: &mut World, owner_oid: i32) -> Option<i32> {
    // A pet also carries `ServitorOf`, so this one path retires either kind;
    // clear both halves of the link rather than guessing which it was.
    let servitor_oid = servitor_of(world, owner_oid).or_else(|| pet_of(world, owner_oid))?;
    let summon_type = summon_type(world, servitor_oid);
    set_summon_link(world, owner_oid, None, None, false);
    set_summon_link(world, owner_oid, None, None, true);
    let region = world
        .objects
        .get_component::<crate::model::components::space::RegionCell>(&servitor_oid)?
        .0;
    crate::game_loop::npc::despawn_npc(world, servitor_oid, region);
    // "Delete the pet client side last, so nothing above can re-create it with
    // a PetInfo."
    send_to_player(
        world,
        owner_oid,
        server_packets::pet_delete(summon_type, servitor_oid),
    );
    Some(servitor_oid)
}

/// Brings the pet or servitor to the owner, who has just arrived from a teleport. It stops
/// whatever it was doing.
pub(crate) fn bring_summon_to_owner(world: &mut World, owner_oid: i32) {
    let Some(summon_oid) = summon_of(world, owner_oid) else {
        return;
    };
    let Some(place) = maybe_position(world, owner_oid) else {
        return;
    };
    crate::game_loop::skills::cast::abort_cast(world, summon_oid);
    crate::game_loop::ai::clear_aggro(world, summon_oid);
    crate::game_loop::npc::ai::set_active_intention(world, summon_oid);
    crate::game_loop::npc::relocate_unseen_npc(
        world,
        summon_oid,
        (place.x, place.y, place.z),
        place.heading,
    );
    send_pet_info(world, owner_oid, summon_oid, PetInfoKind::Teleported);
    broadcast_summon_info(world, summon_oid, false);
}

/// Why `PetInfo` is sent. The packet has 0 for teleported, 1 for default and 2 for
/// summoned.
#[derive(Clone, Copy)]
pub(crate) enum PetInfoKind {
    Teleported,
    Summoned,
    Default,
}

/// Sends the owner the data of the summon. Others get it through [`broadcast_summon_info`].
pub(crate) fn send_pet_info(world: &World, owner_oid: i32, servitor_oid: i32, kind: PetInfoKind) {
    let Some(pkt) = build_pet_info(world, owner_oid, servitor_oid, kind) else {
        return;
    };
    send_to_player(world, owner_oid, pkt);
    // `PetInfo` clears the buff icons of the summon in the client.
    crate::game_loop::party::show_buffs_to_party(world, servitor_oid);
    send_pet_status_update(world, owner_oid, servitor_oid);
}

fn build_pet_info(
    world: &World,
    owner_oid: i32,
    servitor_oid: i32,
    kind: PetInfoKind,
) -> Option<Vec<u8>> {
    let value = match kind {
        PetInfoKind::Teleported => 0,
        PetInfoKind::Summoned => 2,
        PetInfoKind::Default => 1,
    };
    with_pet_info_view(
        world,
        owner_oid,
        servitor_oid,
        value,
        server_packets::pet_info,
    )
}

/// 2 for a pet, 1 for a servitor.
pub(crate) fn summon_type(world: &World, servitor_oid: i32) -> i32 {
    if world
        .objects
        .has_component::<crate::model::components::summons::PetOf>(&servitor_oid)
    {
        2
    } else {
        1
    }
}

/// Collects what the packets about a summon show and passes it to `build`.
fn with_pet_info_view(
    world: &World,
    owner_oid: i32,
    servitor_oid: i32,
    value: u8,
    build: impl FnOnce(&server_packets::PetInfoView) -> Vec<u8>,
) -> Option<Vec<u8>> {
    use crate::model::inventory::PaperdollSlot;
    let npc = world
        .objects
        .get_component::<crate::model::npc::Npc>(&servitor_oid)?;
    let template = npc.template(world)?;
    let pos = world.objects.get_component::<Position>(&servitor_oid)?;
    let vitals = world.objects.get_component::<Vitals>(&servitor_oid)?;
    let cs = world.objects.get_component::<CombatStats>(&servitor_oid)?;
    let speeds = world.objects.get_component::<Speeds>(&servitor_oid)?;
    let collision = world.objects.get_component::<Collision>(&servitor_oid)?;
    let servitor = world.objects.get_component::<ServitorOf>(&servitor_oid)?;
    let pet = world
        .objects
        .get_component::<crate::model::components::summons::PetOf>(&servitor_oid)
        .copied();
    let owner = world
        .objects
        .get_component::<crate::model::Player>(&owner_oid)?;
    let pvp_flag = world
        .objects
        .get_component::<crate::model::components::combat::PvpState>(&owner_oid)
        .map_or(0, |s| s.flag as i32);
    let live = crate::game_loop::space::visibility::npc_live_state(world, servitor_oid);

    // A servitor has no food. The bar shows its remaining time instead.
    let fed = match pet {
        Some(p) => (p.fed, p.max_fed),
        None if servitor.life_time_secs > 0 => {
            let remaining = servitor.expires_at_tick.saturating_sub(world.tick) / TICKS_PER_SECOND;
            (remaining as i32, servitor.life_time_secs)
        }
        None => (0, 0),
    };

    let pet_template = pet.and(world.data.pet_data.get(npc.npc_id));
    let level = pet.map_or(template.level, |p| p.level);
    let (exp, exp_this_level, exp_next_level) = match (pet, pet_template) {
        (Some(p), Some(t)) => (p.exp, t.exp_for_level(level), t.exp_for_level(level + 1)),
        _ => (
            0,
            world.data.experience.exp_for_level(level),
            world.data.experience.exp_for_level(level + 1),
        ),
    };
    let pet_inv = pet.and_then(|_| {
        world
            .objects
            .get_component::<crate::model::inventory::PetInventory>(&owner_oid)
    });
    let (weapon, armor, weight) = pet_inv.map_or((0, 0, 0), |inv| {
        (
            inv.0.paperdoll_item_id(PaperdollSlot::RHand),
            inv.0.paperdoll_item_id(PaperdollSlot::Chest),
            crate::game_loop::stats::weight::total_load(&inv.0, &world.data) as i32,
        )
    });
    // A servitor uses one shot per attack. For a pet it depends on its level.
    let (soulshots, spiritshots) = pet_template
        .and_then(|t| t.level_row(level))
        .map_or((1, 1), |r| (r.soulshot_count, r.spiritshot_count));
    let cats = &world.data.categories;
    let mountable = pet.is_some()
        && (cats.contains("STRIDER", npc.npc_id) || cats.contains("WYVERN_GROUP", npc.npc_id));

    let view = server_packets::PetInfoView {
        summon_type: if pet.is_some() { 2 } else { 1 },
        object_id: servitor_oid,
        display_id: template.display_id,
        pos,
        speeds,
        live: &live,
        base_p_atk_spd: template.base_p_atk_spd,
        collision_radius: collision.radius,
        collision_height: collision.height,
        weapon,
        armor,
        has_owner: true,
        value,
        // The client shows its own name for an empty one: an unnamed pet, or a
        // servitor whose template is not server-side named.
        name: match given_name(world, servitor_oid) {
            Some(name) => name,
            None if pet.is_none() && template.server_side_name => &template.name,
            None => "",
        },
        title: &owner.name,
        pvp_flag,
        karma: owner.karma,
        fed,
        hp: (vitals.cur_hp as i32, vitals.max_hp),
        mp: (vitals.cur_mp as i32, vitals.max_mp),
        sp: pet.map_or(0, |p| p.sp as i32),
        level,
        exp,
        exp_this_level,
        exp_next_level,
        weight,
        max_load: if pet.is_some() {
            crate::game_loop::stats::weight::max_load(world, servitor_oid)
        } else {
            0
        },
        p_atk: cs.p_atk as i32,
        p_def: cs.p_def as i32,
        m_atk: cs.m_atk as i32,
        m_def: cs.m_def as i32,
        accuracy: cs.accuracy,
        evasion: cs.evasion,
        critical: cs.crit_hit as i32,
        move_speed: speeds.move_speed() as i32,
        mountable,
        team: npc.team,
        soulshots_per_hit: soulshots,
        spiritshots_per_hit: spiritshots,
    };
    Some(build(&view))
}

/// Updates the owner's window with the HP, MP, food and experience.
fn send_pet_status_update(world: &World, owner_oid: i32, servitor_oid: i32) {
    if let Some(pkt) = with_pet_info_view(
        world,
        owner_oid,
        servitor_oid,
        0,
        server_packets::pet_status_update,
    ) {
        send_to_player(world, owner_oid, pkt);
    }
}

/// Set or clear the owner's summon link. Every spawn and despawn path goes
/// through here, so the link can never be updated in only one direction.
fn set_summon_link(
    world: &mut World,
    owner_oid: i32,
    servitor: Option<i32>,
    pet: Option<i32>,
    is_pet: bool,
) {
    if world
        .objects
        .get_component::<crate::model::components::summons::SummonRef>(&owner_oid)
        .is_none()
    {
        world.objects.add_components(
            &owner_oid,
            crate::model::components::summons::SummonRef::default(),
        );
    }
    if let Some(r) = world
        .objects
        .get_component_mut::<crate::model::components::summons::SummonRef>(&owner_oid)
    {
        if is_pet {
            r.pet = pet;
        } else {
            r.servitor = servitor;
        }
    }
}
