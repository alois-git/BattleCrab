//! The Death Penalty: a debuff with levels 1 to 15 (skill 5076) that can grow by one level
//! at each death. The level is stored in the character's variables under
//! [`DEATH_PENALTY_LEVEL`].

use crate::game_loop::helpers;
use crate::model::Player;
use crate::model::components::player::PlayerVariables;
use crate::model::skill::active_buff::ActiveBuff;
use crate::model::stats::Stat;
use crate::network::server_packets::{SmParam, sm_ids};
use crate::world::World;

/// The level of this skill is the level of the penalty.
pub(crate) const DEATH_PENALTY_SKILL: i32 = 5076;
const MAX_LEVEL: i32 = 15;
/// The player variable that holds the level.
pub(crate) const DEATH_PENALTY_LEVEL: &str = "DEATH_PENALTY_LEVEL";

pub(crate) fn level(world: &World, player_oid: i32) -> i32 {
    world
        .objects
        .get_component::<PlayerVariables>(&player_oid)
        .map_or(0, |v| v.get_int(DEATH_PENALTY_LEVEL, 0))
}

pub(crate) fn set_level(world: &mut World, player_oid: i32, level: i32) {
    let mut vars = world
        .objects
        .get_component::<PlayerVariables>(&player_oid)
        .cloned()
        .unwrap_or_default();
    if level > 0 {
        vars.set_int(DEATH_PENALTY_LEVEL, level);
    } else {
        vars.0.remove(DEATH_PENALTY_LEVEL);
    }
    world.objects.add_components(&player_oid, vars);
}

/// May raise the Death Penalty of a player who died.
///
/// The chance is `DeathPenaltyChance`, lowered by skills against raid bosses or monsters
/// such as Fortune of Noblesse (1325). A player with karma always gets it. There is none
/// after a kill by a player, not even for a red player (as in aCis). Game masters,
/// beginners with Lucky, event players, and players in a PvP or siege zone are spared too.
pub(crate) fn calculate(world: &mut World, player_oid: i32, killer_oid: i32) {
    use crate::data::zone_data::ZoneKind;
    use crate::game_loop::space::zones::has_zone_flag;

    let resurrect_special = crate::game_loop::abnormal::flags_of(world, player_oid)
        & crate::model::skill::effect_flag::RESURRECTION_SPECIAL
        != 0;
    if resurrect_special
        || super::is_lucky(world, player_oid)
        || crate::game_loop::events::is_on_event(world, player_oid)
        || has_zone_flag(world, player_oid, ZoneKind::Pvp)
        || has_zone_flag(world, player_oid, ZoneKind::Siege)
        || helpers::is_gm(world, player_oid)
        || helpers::is_playable(world, killer_oid)
    {
        return;
    }

    let reduce = if crate::game_loop::npc::is_raid_npc(world, killer_oid) {
        Some(Stat::ReduceDeathPenaltyByRaid)
    } else if crate::game_loop::npc::npc_template(world, killer_oid).is_some_and(|t| t.is_monster())
    {
        Some(Stat::ReduceDeathPenaltyByMob)
    } else {
        None
    };
    let percent = reduce.map_or(1.0, |stat| {
        helpers::stat_mul(world, player_oid, stat) + helpers::stat_add(world, player_oid, stat)
    });
    let karma = world
        .objects
        .get_component::<Player>(&player_oid)
        .map_or(0, |p| p.karma);
    // Players with karma need no roll.
    let rolls = karma > 0 || {
        let roll = world.roll(100) + 1;
        f64::from(roll) <= f64::from(world.cfg.character.death_penalty_chance) * percent
    };
    if rolls {
        increase(world, player_oid);
    }
}

/// Whether Fortune of Noblesse (1325) or a Raid Blessing (2168) guards this
/// player against `killer_oid`: they work only when a raid boss kills.
pub(crate) fn is_guarded_by_a_raid_charm(world: &World, player_oid: i32, killer_oid: i32) -> bool {
    crate::game_loop::npc::is_raid_npc(world, killer_oid)
        && helpers::stat_mul(world, player_oid, Stat::ReduceDeathPenaltyByRaid) <= 0.0
}

/// Raises the Death Penalty by one level, up to 15.
pub(crate) fn increase(world: &mut World, player_oid: i32) {
    let current = level(world, player_oid);
    if current >= MAX_LEVEL {
        return;
    }
    let next = current + 1;
    set_level(world, player_oid, next);
    apply_pump(world, player_oid, next);
    notify(world, player_oid, next);
}

/// Lowers the Death Penalty by one level. At 0 it is gone.
pub(crate) fn decrease(world: &mut World, player_oid: i32) {
    let current = level(world, player_oid);
    if current <= 0 {
        return;
    }
    let next = current - 1;
    set_level(world, player_oid, next);
    apply_pump(world, player_oid, next);
    notify(world, player_oid, next);
}

/// Takes the whole Death Penalty away.
pub(crate) fn remove(world: &mut World, player_oid: i32) {
    if level(world, player_oid) <= 0 {
        return;
    }
    set_level(world, player_oid, 0);
    apply_pump(world, player_oid, 0);
    notify(world, player_oid, 0);
}

/// Puts the stored penalty back at login, without a message.
pub(crate) fn restore(world: &mut World, player_oid: i32) {
    let current = level(world, player_oid);
    if current > 0 {
        apply_pump(world, player_oid, current);
    }
}

/// Replaces the passive bonuses of the old level by those of the new one.
fn apply_pump(world: &mut World, player_oid: i32, level: i32) {
    let effects = (level > 0)
        .then(|| world.data.skill_data.get(DEATH_PENALTY_SKILL, level))
        .flatten()
        .map(|s| s.stat_modifier_effects());
    crate::game_loop::stats::context::with_stat_ctx(world, player_oid, |ctx| {
        ctx.remove(DEATH_PENALTY_SKILL);
        if let Some(effects) = effects {
            ctx.apply(ActiveBuff::passive_pump(
                DEATH_PENALTY_SKILL,
                level,
                effects,
            ));
        }
    });
}

fn notify(world: &mut World, player_oid: i32, level: i32) {
    if let Some(client_id) = helpers::client_for_player(world, player_oid) {
        helpers::send_etc_status_update(world, client_id, player_oid);
        crate::game_loop::character::player_info::send_user_info(world, player_oid);
    }
    if level > 0 {
        helpers::send_sm_to_player(
            world,
            player_oid,
            sm_ids::YOUR_DEATH_PENALTY_IS_NOW_LEVEL_S1,
            &[SmParam::Int(level)],
        );
    } else {
        helpers::send_sm_bare_to_player(
            world,
            player_oid,
            sm_ids::YOUR_DEATH_PENALTY_HAS_BEEN_LIFTED,
        );
    }
}
