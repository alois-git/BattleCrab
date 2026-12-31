use super::die_options;
use super::item_drop::drop_player_items;
use super::level_for_exp;
use super::set_level;
use crate::game_loop::helpers::send_sm_to_player;
use crate::game_loop::net::broadcast;
use crate::model::Player;
use crate::model::components::combat::Intent;
use crate::model::components::space::Movement;
use crate::model::components::stats::StatModifiers;
use crate::model::components::stats::Vitals;
use crate::network::server_packets;
use crate::network::server_packets::SmParam;
use crate::network::server_packets::sm_ids;
use crate::world::World;

/// A player dies: everything stops, the losses are applied, and the choice where to restart
/// is shown.
pub(crate) fn player_do_die(world: &mut World, player_oid: i32, killer_oid: i32) {
    if crate::game_loop::olympiad::in_match(world, player_oid) {
        crate::game_loop::olympiad::fighter_falls(world, player_oid);
        return;
    }
    // A kill by a summon counts as a kill by its owner.
    let killer_oid = crate::game_loop::combat::pvp::acting_player(world, killer_oid);
    let level_at_death = crate::game_loop::helpers::level_of(world, player_oid).unwrap_or(1);
    {
        let Some((mut player, mut vitals)) = world
            .objects
            .get_many_mut::<(&mut Player, &mut Vitals)>(&player_oid)
        else {
            return;
        };
        if vitals.dead {
            return;
        }
        vitals.dead = true;
        vitals.cur_hp = 0.0;
        // Nothing of an earlier death is left to give back, and the force
        // charges are gone (C4).
        player.lost_exp_on_death = 0;
        player.revive_request = None;
        player.charges = 0;
        world.objects.remove_component::<Movement>(&player_oid);
        world.objects.remove_component::<Intent>(&player_oid);
        world
            .objects
            .remove_component::<crate::model::components::combat::QueuedAction>(&player_oid);
    }
    crate::game_loop::combat::target::drop_target_notify(world, player_oid);
    // C4 `User::Die` closes the trade before anything is dropped.
    crate::game_loop::commerce::trade::cancel_open_trade(world, player_oid);
    crate::game_loop::skills::cast::abort_cast(world, player_oid);
    crate::game_loop::skills::cubic::remove_all_cubics(world, player_oid);
    crate::game_loop::activities::fishing::stop_fishing(world, player_oid);

    crate::game_loop::seven_signs::rift::on_player_died(world, player_oid);

    // A dead player does not drown any more, and the bar disappears.
    crate::game_loop::space::water::stop_water_task(world, player_oid);

    if world.objects.has_component::<Player>(&killer_oid) {
        crate::game_loop::combat::pvp::on_kill_update_pvp_karma(world, killer_oid, player_oid);
        // The killer may get an item (`PvpRewardItem.ini`), depending on whether the victim
        // was flagged.
        crate::game_loop::combat::pvp::pay_kill_reward(world, killer_oid, player_oid);
    }

    // The bearer of a cursed weapon loses only the weapon: no items, no clan reputation and
    // no XP. A victim of such a bearer loses none of these either.
    let was_cursed = world
        .objects
        .get_component::<Player>(&player_oid)
        .is_some_and(|p| p.cursed_weapon_equipped_id != 0);
    let killer_cursed = world
        .objects
        .get_component::<Player>(&killer_oid)
        .is_some_and(|k| k.cursed_weapon_equipped_id != 0);
    if was_cursed {
        crate::game_loop::items::cursed_weapon::on_wielder_death(world, player_oid, killer_oid);
    } else if !killer_cursed {
        use crate::data::zone_data::ZoneKind;
        use crate::game_loop::space::zones::has_zone_flag;
        let inside_pvp_zone = has_zone_flag(world, player_oid, ZoneKind::Pvp);
        let inside_siege_zone = has_zone_flag(world, player_oid, ZoneKind::Siege);
        // With `PeaceZoneDeathNoPenalty` a death in town costs no items and no XP.
        let peace_zone_no_penalty = world.cfg.character.peace_zone_death_no_penalty
            && has_zone_flag(world, player_oid, ZoneKind::Peace);
        if !peace_zone_no_penalty {
            // Before the XP penalty, which can change the level.
            drop_player_items(world, player_oid, killer_oid);
        }

        crate::game_loop::clans::wars::reputation_on_player_kill(world, killer_oid, player_oid);

        // A death in an arena costs no XP. In a siege zone, or against a clan that the
        // victim's clan is at war with, it costs a quarter.
        let is_spared_by_charm =
            inside_siege_zone && super::charm_of_courage::use_up(world, player_oid);
        if world.cfg.character.player_delevel
            && !is_spared_by_charm
            && (inside_siege_zone || !inside_pvp_zone)
            && !crate::game_loop::events::is_on_event(world, player_oid)
            && !peace_zone_no_penalty
        {
            let at_war =
                crate::game_loop::clans::wars::player_at_war_with(world, player_oid, killer_oid);
            apply_death_exp_penalty_ex(
                world,
                player_oid,
                at_war || inside_siege_zone,
                Some(killer_oid),
            );
        }
    }

    super::death_penalty::calculate(world, player_oid, killer_oid);

    // The buffs go only after the penalties, because some of them lower the penalties, for
    // example Fortune of Noblesse (aCis).
    stop_effects_on_death(world, player_oid);

    let opts = die_options(world, player_oid);
    broadcast::broadcast_including_self(world, player_oid, &server_packets::die(player_oid, opts));
    broadcast::broadcast_including_self(
        world,
        player_oid,
        &server_packets::status_update(
            player_oid,
            &[(server_packets::status_update_type::CUR_HP, 0)],
        ),
    );

    // A dead player who is not resurrected must leave the instance after
    // `EjectDeadPlayerTime` seconds.
    crate::game_loop::space::instances::arm_eject_on_death(world, player_oid);

    reduce_karma_on_death(world, player_oid, level_at_death);
}

/// As on C4 the exp lost in this death works karma off, as much as earning the
/// same exp would. A death that costs no exp leaves the karma alone.
fn reduce_karma_on_death(world: &mut World, player_oid: i32, level_at_death: i32) {
    let Some((karma, lost_exp)) = world
        .objects
        .get_component::<Player>(&player_oid)
        .map(|p| (p.karma, p.lost_exp_on_death))
    else {
        return;
    };
    let karma_lost =
        super::progression::calculate_karma_lost(world, level_at_death, -(lost_exp as f64));
    if karma > 0 && karma_lost > 0 {
        crate::game_loop::combat::pvp::set_karma(world, player_oid, karma - karma_lost);
    }
}

/// Death removes all buffs except those that stay after death. With Noblesse Blessing or a
/// self-resurrection such as Salvation (1410) only that one buff is lost, and the others
/// stay. Losing the self-resurrection is what offers the player to come back to life.
///
/// Passives are in the same list but stay.
#[cfg(test)]
pub(crate) fn stop_effects_on_death_for_test(world: &mut World, player_oid: i32) {
    stop_effects_on_death(world, player_oid);
}

fn stop_effects_on_death(world: &mut World, player_oid: i32) {
    use crate::model::skill::effect_flag;

    let sparing = effect_flag::NOBLESS_BLESSING | effect_flag::RESURRECTION_SPECIAL;
    let blessed = crate::game_loop::abnormal::flags_of(world, player_oid) & sparing != 0;
    crate::game_loop::skills::effects::expire_buffs_where(world, player_oid, |world, buff| {
        !buff.passive
            && if blessed {
                // Only the buff that spares the others is lost.
                buff.effect_flags & sparing != 0
            } else {
                !world
                    .data
                    .skill_data
                    .get(buff.skill_id, buff.skill_level)
                    .is_some_and(|s| s.stay_after_death)
            }
    });
}

/// Whether a beginner is protected by the passive skill Lucky, up to level 9. Such a player
/// loses no experience and no items at death.
pub(crate) fn is_lucky(world: &World, player_oid: i32) -> bool {
    /// The Lucky skill of new characters.
    const LUCKY_SKILL_ID: i32 = 194;
    world
        .objects
        .get_component::<Player>(&player_oid)
        .is_some_and(|p| p.level <= 9)
        && world
            .objects
            .get_component::<crate::model::components::skills::SkillBook>(&player_oid)
            .is_some_and(|book| book.0.contains_key(&LUCKY_SKILL_ID))
}

/// The factor for the lost XP from the skill that fits the killer: a raid boss, a monster
/// or a player.
fn reduce_exp_lost_mul(world: &World, player_oid: i32, killer_oid: Option<i32>) -> f64 {
    use crate::model::stats::Stat;
    let Some(killer) = killer_oid else {
        return 1.0;
    };
    let template = world
        .objects
        .get_component::<crate::model::npc::Npc>(&killer)
        .and_then(|n| world.data.npc_data.get(n.npc_id));
    let stat = if template.is_some_and(|t| t.is_raid()) {
        return 1.0;
    } else if template.is_some_and(|t| t.is_monster()) {
        Stat::ReduceExpLostByMob
    } else if crate::game_loop::helpers::is_playable(world, killer) {
        Stat::ReduceExpLostByPvp
    } else {
        return 1.0;
    };
    world
        .objects
        .get_component::<StatModifiers>(&player_oid)
        .map(|m| crate::model::stat_finalize::finalize(m, stat, 1.0))
        .unwrap_or(1.0)
}

pub(crate) fn apply_death_exp_penalty(world: &mut World, player_oid: i32) {
    apply_death_exp_penalty_ex(world, player_oid, false, None);
}

/// Takes the XP that a death costs and tells the player. `at_war_with_killer` lowers the
/// loss to a quarter. It is also set for a death in a siege zone.
pub(crate) fn apply_death_exp_penalty_ex(
    world: &mut World,
    player_oid: i32,
    at_war_with_killer: bool,
    // Without a killer no skill lowers the loss.
    killer_oid: Option<i32>,
) {
    if is_lucky(world, player_oid) {
        return;
    }
    let (level, exp) = {
        let Some(p) = world.objects.get_component::<Player>(&player_oid) else {
            return;
        };
        (p.level, p.exp)
    };
    let max_level = world.data.experience.max_level as i32;
    let percent = world.data.xp_lost.xp_percent(level);
    let (lo, hi) = if level < max_level {
        (
            world.data.experience.exp_for_level(level),
            world.data.experience.exp_for_level(level + 1),
        )
    } else {
        (
            world.data.experience.exp_for_level(max_level - 1),
            world.data.experience.exp_for_level(max_level),
        )
    };
    // Raids, monsters and players each have their own stat that lowers the loss. Residence
    // Death Fortune (610), for example, lowers that for monsters by 12 %.
    let mut percent = percent * reduce_exp_lost_mul(world, player_oid, killer_oid);
    // A setting can make players with karma lose more XP.
    if world
        .objects
        .get_component::<Player>(&player_oid)
        .is_some_and(|p| p.karma > 0)
    {
        percent *= world.cfg.rates.rate_karma_exp_lost;
    }
    let level_exp = hi - lo;
    let mut lost = ((level_exp as f64) * percent / 100.0).round() as i64;
    // The loss is at most 10 % of the XP that the level needs.
    lost = lost.min(level_exp / 10);
    if at_war_with_killer
        || crate::game_loop::seven_signs::festival::is_inside_a_hall(world, player_oid)
    {
        lost /= 4;
    }

    // At least 1 XP stays. The loss may cost several levels.
    lost = lost.min(exp - 1).max(0);
    if lost == 0 {
        return;
    }

    let new_exp = exp - lost;
    if let Some(p) = world.objects.get_component_mut::<Player>(&player_oid) {
        p.exp = new_exp;
        // A resurrection gives back a part of this.
        p.lost_exp_on_death = lost;
    }
    send_sm_to_player(
        world,
        player_oid,
        sm_ids::YOUR_EXPERIENCE_HAS_DECREASED_BY_S1,
        &[SmParam::Long(lost)],
    );
    let new_level = level_for_exp(world, new_exp, max_level);
    if new_level != level {
        set_level(world, player_oid, new_level);
    }
}
