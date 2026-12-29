//! Servitors — the summoned-creature half of G29.
//!
//! Java models a servitor as a `Summon` (a `Creature` subclass) owned by a
//! player. This port reuses the existing NPC entity and marks it with a
//! [`ServitorOf`] component instead: a servitor is already "an NPC with a
//! template, stats, position and an AI", and the only genuinely new state is
//! the owner link and the lifetime.
//!
//! **Scope of this slice:** summoning, ownership, unsummon and the owner's
//! `PetInfo` view. The servitor stands where it was summoned; follow/attack AI
//! and the `SummonInfo` packet that shows it to *other* players are separate
//! slices (see `PLAN_G29_SERVITOR_SUMMON.md`).

mod ai;
mod death;
pub(crate) mod evolve;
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

/// Java's `Servitor.run()` period — a fixed `usedtime = 5000` ms.
const LIFE_TICK_SECS: u64 = 5;

/// Java's default `consumeItemInterval`:
///
/// ```java
/// final int consumeItemInterval = (_consumeItemInterval > 0 ? _consumeItemInterval
///     : (template.getRace() != Race.SIEGE_WEAPON ? 240 : 60)) * 1000;
/// ```
///
/// **240 s for an ordinary servitor, 60 s for a siege weapon.** The split is
/// not decoration: Summon Siege Golem (13) is learnable and costs 40 C-grade
/// gemstones a go, so running it on the ordinary interval quarters the price of
/// the most expensive summon in the game.
///
/// No skill on this dist declares a `consumeItemInterval` of its own, so the
/// default arm is the whole of it.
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

/// The consume period for one servitor — [`CONSUME_INTERVAL_SECS`] unless the
/// template's `<race>` is `SIEGE_WEAPON`.
fn consume_interval_secs(world: &World, npc_id: i32) -> u64 {
    if is_siege_weapon_template(world, npc_id) {
        SIEGE_WEAPON_CONSUME_INTERVAL_SECS
    } else {
        CONSUME_INTERVAL_SECS
    }
}

/// Java's leash: further than this from its owner and the servitor is forced
/// back into follow, regardless of what it was doing.
const LEASH_DISTANCE: f64 = 2000.0;

/// The Sin Eater's display id — the one species Java summons at its *owner's*
/// level rather than its template level (`Pet`'s three-arg constructor).
const SIN_EATER_DISPLAY_ID: i32 = 12564;

/// Java `Player.getServitors()` — this port scans rather than caching a second
/// index, because a player has at most one servitor on this dist.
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

/// The inverse of [`servitor_of`] — given a servitor, who owns it. The owner
/// link lives on the servitor as `ServitorOf`, which is also what makes Java's
/// `canStart` (`effected.isSummon()`) expressible: no component, not a
/// servitor, no owner.
pub(crate) fn owner_of(world: &World, servitor_oid: i32) -> Option<i32> {
    world
        .objects
        .get_component::<ServitorOf>(&servitor_oid)
        .map(|s| s.owner_object_id)
        .filter(|&owner| owner != 0)
}

/// `Summon.instant` — spawn a servitor for `owner_oid`.
///
/// Java unsummons any existing servitors first (`player.getServitors().values()
/// .forEach(s -> s.unSummon(player))`), so re-casting swaps rather than stacks.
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
    // Players only (Java's `if (!effected.isPlayer()) return`).
    world
        .objects
        .get_component::<crate::model::Player>(&owner_oid)?;
    unsummon_servitor(world, owner_oid);

    let pos = maybe_position(world, owner_oid)?;
    let servitor_oid =
        crate::game_loop::npc::spawn_npc_at(world, npc_id, pos.x, pos.y, pos.z, pos.heading)?;

    // `lifeTime <= 0` → Java's `Integer.MAX_VALUE` ("Classic hack. Resummon
    // upon entering game."), i.e. no expiry while the session lasts.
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
            // Java: a fresh summon follows (`getFollowStatus()` defaults true).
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
    // `summon.setCurrentHp(getMaxHp()); setCurrentMp(getMaxMp())`.
    restore_hp_mp(world, servitor_oid);
    set_summon_link(world, owner_oid, Some(servitor_oid), None, false);
    // Java arms `_summonLifeTask` at a fixed 5 s period.
    world.scheduler.schedule(
        world.tick + LIFE_TICK_SECS * TICKS_PER_SECOND,
        crate::scheduler::ScheduledTask::ServitorLifeTick { servitor_oid },
    );
    send_pet_info(world, owner_oid, servitor_oid, PetInfoKind::Summoned);
    // Everyone else nearby gets `SummonInfo` with the spawn animation — Java's
    // `setShowSummonAnimation(true)` before `spawnMe()`.
    broadcast_summon_info(world, servitor_oid, true);
    Some(servitor_oid)
}

/// `Summon.unSummon` — remove the owner's servitor from the world.
///
/// Returns the object id that went away, so callers can report it.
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

/// The `value` byte of `PetInfo`: 0 = teleported, 1 = default, 2 = summoned
/// (Java sends 2 whenever `isShowSummonAnimation()`).
#[derive(Clone, Copy)]
pub(crate) enum PetInfoKind {
    Summoned,
    Default,
}

/// CT_0 `Summon.updateAndBroadcastStatus`'s owner half: `PetInfo` followed by
/// `PetStatusUpdate`. Other players get `SummonInfo` (see
/// [`broadcast_summon_info`]).
pub(crate) fn send_pet_info(world: &World, owner_oid: i32, servitor_oid: i32, kind: PetInfoKind) {
    let Some(pkt) = build_pet_info(world, owner_oid, servitor_oid, kind) else {
        return;
    };
    send_to_player(world, owner_oid, pkt);
    send_pet_status_update(world, owner_oid, servitor_oid);
}

fn build_pet_info(
    world: &World,
    owner_oid: i32,
    servitor_oid: i32,
    kind: PetInfoKind,
) -> Option<Vec<u8>> {
    let value = match kind {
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

/// Java `getSummonType()`: 2 for a pet, 1 for a servitor.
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

/// Gather the CT_0 `PetInfo` fields for the owner's summon and hand them to
/// `build` (`PetInfo` or `PetStatusUpdate`).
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

    // `getLifeTimeRemaining()` / `getLifeTime()` ride in the fed/max-fed pair
    // for a servitor — this is what draws the summon's remaining-time bar.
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
        // `Summon.getExpForThisLevel` reads the player table for a servitor.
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
    // `Summon.getSoulShotsPerHit` defaults to 1 (no template shot counts are
    // modelled); a pet reads its level row.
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

/// CT_0 `PetStatusUpdate` — the owner's HP/MP/food/exp bars.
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
