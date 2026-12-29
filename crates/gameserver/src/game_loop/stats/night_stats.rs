//! Bonuses that only work at night, such as Shadow Sense (294), which gives 3 accuracy.
//!
//! When day or night begins, the bonus is added to or removed from the buff itself. The
//! calculation of the stats therefore never has to look at the clock.

use crate::game_loop::helpers::send_sm_to_player;
use crate::model::skill::effects::SkillEffect;
use crate::network::server_packets::{SmParam, sm_ids};
use crate::world::World;

/// Only players with this skill get the message.
const SHADOW_SENSE: i32 = 294;

/// Adds or removes the night bonuses of a creature. Returns true if something changed, and
/// then the caller must send the new stats.
pub(crate) fn refresh_one(world: &mut World, object_id: i32, night: bool) -> bool {
    // What the buffs *should* contribute right now, keyed by skill id.
    let wanted: Vec<(i32, Vec<crate::model::skill::effects::StatModifierEffect>)> = {
        let Some(buffs) = world
            .objects
            .get_component::<crate::model::components::skills::Buffs>(&object_id)
        else {
            return false;
        };
        buffs
            .0
            .iter()
            .filter_map(|b| {
                let skill = world.data.skill_data.get(b.skill_id, b.skill_level)?;
                let grants: Vec<_> = skill
                    .effects
                    .iter()
                    .filter_map(|e| match e {
                        SkillEffect::NightStatModify { stat, amount, mode } if night => {
                            Some(crate::model::skill::effects::StatModifierEffect {
                                stat: *stat,
                                mode: *mode,
                                amount: *amount,
                                ..Default::default()
                            })
                        }
                        // There is no bonus during the day.
                        SkillEffect::NightStatModify { .. } => None,
                        _ => None,
                    })
                    .collect();
                // Other buffs stay as they are.
                skill
                    .effects
                    .iter()
                    .any(|e| matches!(e, SkillEffect::NightStatModify { .. }))
                    .then_some((b.skill_id, grants))
            })
            .collect()
    };
    if wanted.is_empty() {
        return false;
    }

    let mut changed = false;
    if let Some(buffs) = world
        .objects
        .get_component_mut::<crate::model::components::skills::Buffs>(&object_id)
    {
        for (skill_id, grants) in wanted {
            for b in buffs.0.iter_mut().filter(|b| b.skill_id == skill_id) {
                if b.effects.len() != grants.len() {
                    b.effects = grants.clone();
                    changed = true;
                }
            }
        }
    }
    if !changed {
        return false;
    }

    // Same rebuild-from-survivors the buff add/remove paths use: the maps
    // cannot be patched in place without drifting under rounding.
    crate::game_loop::stats::context::with_stat_ctx(world, object_id, |ctx| ctx.rebuild());
    true
}

/// Day or night has begun: updates all players. Only those who have learned Shadow Sense
/// get a message.
pub(crate) fn on_day_night_change(world: &mut World, night: bool) {
    let players: Vec<i32> = world.in_game_player_oids().collect();
    let sm = if night {
        sm_ids::IT_IS_NOW_MIDNIGHT_AND_THE_EFFECT_OF_S1_CAN_BE_FELT
    } else {
        sm_ids::IT_IS_DAWN_AND_THE_EFFECT_OF_S1_WILL_NOW_DISAPPEAR
    };
    for oid in players {
        if !refresh_one(world, oid, night) {
            continue;
        }
        let knows = world
            .objects
            .get_component::<crate::model::components::skills::SkillBook>(&oid)
            .is_some_and(|b| b.0.contains_key(&SHADOW_SENSE));
        if !knows {
            continue;
        }
        send_sm_to_player(
            world,
            oid,
            sm,
            &[SmParam::SkillName {
                id: SHADOW_SENSE,
                level: 1,
            }],
        );
    }
}
