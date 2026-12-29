//! A herb hides a weaker buff of its kind and brings it back when it ends (aCis
//! `EffectList`). For example, Herb of Speed hides Wind Walk for two minutes.

use super::apply_continuous_effects;
use crate::game_loop::helpers::is_dead;
use crate::game_loop::skills;
use crate::game_loop::time::TICKS_PER_SECOND;
use crate::model::components::skills::{Buffs, HiddenBuff, HiddenBuffs};
use crate::model::skill::Skill;
use crate::world::World;

/// The buffs that stay hidden while the new one is active: for a herb the ones already
/// hidden plus the one it replaces, for any other skill none. Call it before the replaced
/// buff is removed, and give the result to [`hide`] afterwards.
pub(super) fn hidden_by(world: &World, target_oid: i32, landing: &Skill) -> Vec<HiddenBuff> {
    let Some(buffs) = world.objects.get_component::<Buffs>(&target_oid) else {
        return Vec::new();
    };
    let replaced = buffs.rival_of(landing);
    if !landing.abnormal_instant || replaced.is_none() {
        return Vec::new();
    }
    let mut hidden: Vec<HiddenBuff> = world
        .objects
        .get_component::<HiddenBuffs>(&target_oid)
        .map(|hidden| {
            hidden
                .0
                .iter()
                .filter(|buff| buff.abnormal_type == landing.abnormal_type)
                .cloned()
                .collect()
        })
        .unwrap_or_default();
    hidden.extend(
        replaced
            .filter(|buff| buff.skill_id != landing.id && !buff.passive)
            .filter(|buff| buff.expires_at_tick != u64::MAX)
            .map(|buff| HiddenBuff {
                skill_id: buff.skill_id,
                skill_level: buff.skill_level,
                abnormal_type: buff.abnormal_type.clone(),
                abnormal_level: buff.abnormal_level,
                expires_at_tick: buff.expires_at_tick,
            }),
    );
    hidden
}

/// Replaces the hidden buffs of this abnormal type.
pub(super) fn hide(
    world: &mut World,
    target_oid: i32,
    abnormal_type: &str,
    hidden: Vec<HiddenBuff>,
) {
    forget_hidden_buffs(world, target_oid, |buff| {
        buff.abnormal_type == abnormal_type
    });
    if hidden.is_empty() {
        return;
    }
    match world.objects.get_component_mut::<HiddenBuffs>(&target_oid) {
        Some(all) => all.0.extend(hidden),
        None => world
            .objects
            .add_components(&target_oid, HiddenBuffs(hidden)),
    }
}

/// These hidden buffs will not come back.
pub(crate) fn forget_hidden_buffs(
    world: &mut World,
    target_oid: i32,
    is_forgotten: impl Fn(&HiddenBuff) -> bool,
) {
    if let Some(hidden) = world.objects.get_component_mut::<HiddenBuffs>(&target_oid) {
        hidden.0.retain(|buff| !is_forgotten(buff));
    }
}

/// A herb of this abnormal type is gone: the strongest buff it hid comes back
/// for the time it has left.
pub(super) fn bring_back(world: &mut World, target_oid: i32, abnormal_type: &str) {
    let now = world.tick;
    let strongest = world
        .objects
        .get_component::<HiddenBuffs>(&target_oid)
        .and_then(|hidden| {
            hidden
                .0
                .iter()
                .filter(|buff| buff.abnormal_type == abnormal_type && buff.expires_at_tick > now)
                .max_by_key(|buff| buff.abnormal_level)
                .cloned()
        });
    forget_hidden_buffs(world, target_oid, |buff| {
        buff.abnormal_type == abnormal_type
    });
    let Some(buff) = strongest.filter(|_| !is_dead(world, target_oid)) else {
        return;
    };
    let Some(skill) = skills::skill_by_id(world, buff.skill_id, buff.skill_level) else {
        return;
    };
    let seconds_left = (buff.expires_at_tick - now).div_ceil(TICKS_PER_SECOND) as i32;
    apply_continuous_effects(world, target_oid, target_oid, &skill, Some(seconds_left));
}
