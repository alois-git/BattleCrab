//! Reconnect resummon: restoring the pet or servitor that was out when the
//! owner logged off.

use super::PetInfoKind;
use super::broadcast_summon_info;
use super::send_pet_info;
use super::servitor_of;
use super::summon_pet;
use crate::game_loop::skills::skill_by_id;
use crate::game_loop::time::TICKS_PER_SECOND;
use crate::model::components::stats::Vitals;
use crate::model::components::summons::ServitorOf;
use crate::world::World;
/// Brings back the pet that was out when the owner left, if `RestorePetOnReconnect` is on.
/// Must run after the bag is loaded, because the pet needs its collar.
pub(crate) fn restore_pet_on_login(world: &mut World, owner_oid: i32) {
    if !world.cfg.character.restore_pet_on_reconnect {
        return;
    }
    let collar = world
        .objects
        .get_component::<crate::model::components::summons::PlayerPets>(&owner_oid)
        .and_then(|p| p.0.values().find(|r| r.restore).map(|r| r.collar_object_id));
    let Some(collar) = collar else { return };
    // The collar may have been traded or destroyed in the meantime.
    let have_collar = world
        .objects
        .get_component::<crate::model::inventory::Inventory>(&owner_oid)
        .is_some_and(|inv| inv.items().iter().any(|i| i.object_id == collar));
    if !have_collar {
        return;
    }
    // The pet is summoned as usual and reads its saved state.
    if let Some(p) = world
        .objects
        .get_component_mut::<crate::model::Player>(&owner_oid)
    {
        p.pending_pet_collar = Some(collar);
    }
    summon_pet(world, owner_oid);
}

/// Copies the state of the servitor to the owner's data, before it leaves the world.
pub(crate) fn sync_summon_row(world: &mut World, owner_oid: i32) {
    if !world.cfg.character.restore_servitor_on_reconnect {
        return;
    }
    let Some(servitor_oid) = servitor_of(world, owner_oid) else {
        // Nothing out: clear any stale row, or a servitor dismissed before
        // logout would come back anyway.
        if let Some(s) = world
            .objects
            .get_component_mut::<crate::model::components::summons::PlayerSummons>(&owner_oid)
        {
            s.0.clear();
        }
        return;
    };
    let Some(link) = world
        .objects
        .get_component::<ServitorOf>(&servitor_oid)
        .copied()
    else {
        return;
    };
    // 0 means that the servitor has no time limit.
    let remaining_secs = if link.expires_at_tick == u64::MAX {
        0
    } else {
        ((link.expires_at_tick.saturating_sub(world.tick)) / TICKS_PER_SECOND) as i32
    };
    let (cur_hp, cur_mp) = world
        .objects
        .get_component::<Vitals>(&servitor_oid)
        .map(|v| (v.cur_hp as i32, v.cur_mp as i32))
        .unwrap_or((0, 0));
    // The servitor keeps its buffs.
    let now = world.tick;
    let buffs = world
        .objects
        .get_component::<crate::model::components::skills::Buffs>(&servitor_oid)
        .map(|b| {
            b.0.iter()
                .filter(|buf| buf.expires_at_tick > now)
                .map(|buf| crate::db::SkillBuffRow {
                    skill_id: buf.skill_id,
                    skill_level: buf.skill_level,
                    remaining_time_secs: ((buf.expires_at_tick - now) / TICKS_PER_SECOND) as i32,
                })
                .collect()
        })
        .unwrap_or_default();
    let row = crate::db::SummonRow {
        summon_skill_id: link.reference_skill,
        cur_hp,
        cur_mp,
        remaining_secs,
        buffs,
    };
    if world
        .objects
        .get_component::<crate::model::components::summons::PlayerSummons>(&owner_oid)
        .is_none()
    {
        world.objects.add_components(
            &owner_oid,
            crate::model::components::summons::PlayerSummons::default(),
        );
    }
    if let Some(s) = world
        .objects
        .get_component_mut::<crate::model::components::summons::PlayerSummons>(&owner_oid)
    {
        s.0.clear();
        s.0.push(row);
    }
}

/// Brings back the servitor that was out when the owner left, if
/// `RestoreServitorOnReconnect` is on. It is summoned again at the player's current level
/// of the skill, then gets back its HP, MP and remaining time.
pub(crate) fn restore_servitor_on_login(world: &mut World, owner_oid: i32) {
    if !world.cfg.character.restore_servitor_on_reconnect {
        return;
    }
    let Some(row) = world
        .objects
        .get_component::<crate::model::components::summons::PlayerSummons>(&owner_oid)
        .and_then(|s| s.0.first().cloned())
    else {
        return;
    };
    // The saved data is used up in any case. Otherwise a skill that the player no longer
    // knows would be tried at every login.
    if let Some(s) = world
        .objects
        .get_component_mut::<crate::model::components::summons::PlayerSummons>(&owner_oid)
    {
        s.0.clear();
    }
    let Some(level) = world
        .objects
        .get_component::<crate::model::components::skills::SkillBook>(&owner_oid)
        .and_then(|b| b.0.get(&row.summon_skill_id).copied())
    else {
        return; // unlearned across a subclass change — nothing to restore
    };
    let Some(skill) = skill_by_id(world, row.summon_skill_id, level) else {
        return;
    };
    crate::game_loop::skills::effects::apply_skill_effects(world, owner_oid, owner_oid, &skill);

    // Stamp the saved state back over the fresh summon.
    let Some(servitor_oid) = servitor_of(world, owner_oid) else {
        return;
    };
    if let Some(v) = world.objects.get_component_mut::<Vitals>(&servitor_oid) {
        v.cur_hp = (row.cur_hp as f64).clamp(1.0, v.max_hp as f64);
        v.cur_mp = (row.cur_mp as f64).clamp(0.0, v.max_mp as f64);
    }
    if row.remaining_secs > 0 {
        let expires = world.tick + (row.remaining_secs as u64) * TICKS_PER_SECOND;
        if let Some(s) = world.objects.get_component_mut::<ServitorOf>(&servitor_oid) {
            s.expires_at_tick = expires;
        }
    }
    // The buffs did not run while the owner was offline.
    if !row.buffs.is_empty() {
        crate::game_loop::skills::effects::restore_persisted_buffs(world, servitor_oid, &row.buffs);
    }
    send_pet_info(world, owner_oid, servitor_oid, PetInfoKind::Summoned);
    broadcast_summon_info(world, servitor_oid, true);
}
