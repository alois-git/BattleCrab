//! Effects that remove buffs by category or slot. Those with a fixed list of slots are in
//! `skills::instant`.

use super::buffs_snapshot;
use super::{forget_hidden_buffs, handle_buff_expire};
use crate::game_loop::helpers::{is_dead, stat_value};
use crate::model::formulas::land_rate;
use crate::model::skill::BuffSlot;
use crate::model::skill::Skill;
use crate::model::skill::effects::DispelSlot;
use crate::model::stats::Stat;
use crate::world::World;
/// Removes all buffs and debuffs, except those that stay after death.
pub(crate) fn remove_all_effects(world: &mut World, target_oid: i32) {
    forget_hidden_buffs(world, target_oid, |_| true);
    for (skill_id, _) in removable_effects(world, target_oid) {
        handle_buff_expire(world, target_oid, skill_id);
    }
}

/// The skill id and the magic level of each effect that can be cleared.
fn removable_effects(world: &World, target_oid: i32) -> Vec<(i32, i32)> {
    buffs_snapshot(world, target_oid, |b| {
        (!b.passive).then_some((b.skill_id, b.skill_level))
    })
    .into_iter()
    .filter_map(|(skill_id, skill_level)| {
        let skill = world.data.skill_data.get(skill_id, skill_level)?;
        (!skill.stay_after_death).then_some((skill_id, skill.magic_level))
    })
    .collect()
}

/// The Cancel Magic of monsters and bosses, with the chances of the official C4 server.
/// After each success the scan starts again. The first full pass that removes nothing ends
/// it.
pub(crate) fn dispel_all(world: &mut World, target_oid: i32, dispel_magic_level: i32) {
    loop {
        let removed =
            removable_effects(world, target_oid)
                .into_iter()
                .find(|&(_, buff_magic_level)| {
                    world.roll(100)
                        < land_rate::dispel_all_chance_percent(dispel_magic_level, buff_magic_level)
                });
        let Some((skill_id, _)) = removed else {
            return;
        };
        handle_buff_expire(world, target_oid, skill_id);
    }
}

/// Removes up to `max` buffs of any type, the newest first, for example with Cancellation.
/// Songs and dances count as buffs. The chance is that of the official C4 server. The slot
/// `ALL` does nothing.
pub(crate) fn dispel_by_category(
    world: &mut World,
    target_oid: i32,
    skill: &Skill,
    slot: &DispelSlot,
    rate: i32,
    max: i32,
) {
    if is_dead(world, target_oid) {
        return;
    }
    let mut candidates: Vec<(i32, i32, BuffSlot)> = buffs_snapshot(world, target_oid, |b| {
        Some((b.skill_id, b.skill_level, b.slot))
    });
    candidates.reverse();
    let mut to_dispel: Vec<i32> = Vec::new();
    match slot {
        DispelSlot::Buff => {
            for (sid, slvl, buff_slot) in candidates {
                if to_dispel.len() >= max as usize {
                    break;
                }
                let Some(bs) = world.data.skill_data.get(sid, slvl).cloned() else {
                    continue;
                };
                // Static skills and skills that cannot be dispelled stay.
                if !matches!(buff_slot, BuffSlot::Buff | BuffSlot::Dance)
                    || !bs.can_be_dispelled
                    || bs.is_static()
                {
                    continue;
                }
                if dispel_succeeds(
                    world,
                    target_oid,
                    skill,
                    rate,
                    &bs,
                    land_rate::CANCEL_CHANCE_RANGE_PERCENT,
                ) {
                    to_dispel.push(sid);
                }
            }
        }
        DispelSlot::Debuff => {
            for &(sid, slvl, _) in &candidates {
                if to_dispel.len() >= max as usize {
                    break;
                }
                let Some(bs) = world.data.skill_data.get(sid, slvl) else {
                    continue;
                };
                if !bs.is_debuff || !bs.can_be_dispelled {
                    continue;
                }
                if world.roll(100) <= rate {
                    to_dispel.push(sid);
                }
            }
        }
        DispelSlot::All => {}
    }
    for skill_id in to_dispel {
        handle_buff_expire(world, target_oid, skill_id);
    }
}

/// Rolls whether `dispel` removes `held` from the target, with the official C4
/// chance ([`land_rate::dispel_chance_percent`]). The dispel resistance of the
/// target (Arcane Protection, Ultimate Defense) protects its buffs only.
pub(crate) fn dispel_succeeds(
    world: &mut World,
    target_oid: i32,
    dispel: &Skill,
    base_rate_percent: i32,
    held: &Skill,
    chance_range_percent: (f64, f64),
) -> bool {
    let target_factor = if held.is_debuff {
        1.0
    } else {
        let resistance_percent = stat_value(world, target_oid, Stat::ResistDispelBuff, 0.0);
        1.0 + resistance_percent / 100.0
    };
    let chance_percent = land_rate::dispel_chance_percent(
        &land_rate::DispelAttempt {
            base_rate_percent,
            dispel_magic_level: dispel.magic_level,
            buff_magic_level: held.magic_level,
            buff_abnormal_time_seconds: held.abnormal_time,
            target_factor,
        },
        chance_range_percent,
    );
    f64::from(world.roll(100)) < chance_percent
}
