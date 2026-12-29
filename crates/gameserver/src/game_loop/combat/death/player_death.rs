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

/// `Player.doDie`: mark dead, stop everything, apply the XP penalty,
/// broadcast `Die` with the to-village flag.
pub(crate) fn player_do_die(world: &mut World, player_oid: i32, killer_oid: i32) {
    if crate::game_loop::olympiad::in_match(world, player_oid) {
        crate::game_loop::olympiad::fighter_falls(world, player_oid);
        return;
    }
    // Every consequence of this death is Java's `killer.getActingPlayer()`, not
    // "the killer object": a kill landed by someone's **summon** carries the
    // same PK counter, karma, clan-war credit and exp-penalty relief as one
    // they landed themselves.
    //
    // Resolved once at the top rather than at each site. It was previously
    // shadowed part-way down, which happened to cover everything below it —
    // but any code added *above* that point would silently have used the raw
    // id, and there is no signal when that goes wrong.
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
        crate::game_loop::combat::target::set_ref(world, player_oid, None);
    }
    // C4 `User::Die` closes the trade before anything is dropped.
    crate::game_loop::commerce::trade::cancel_open_trade(world, player_oid);
    // Any cast dies with the caster (`abortCast`; also stops pre-launch
    // packets via the seq mismatch).
    crate::game_loop::skills::cast::abort_cast(world, player_oid);
    crate::game_loop::skills::cubic::remove_all_cubics(world, player_oid);
    crate::game_loop::activities::fishing::stop_fishing(world, player_oid);

    crate::game_loop::seven_signs::rift::on_player_died(world, player_oid);

    // `Player.doDie`'s `stopWaterTask()`: a corpse doesn't drown. Without this
    // the breath gauge would keep ticking damage into a dead body, and the bar
    // would still be on screen at the death dialog.
    crate::game_loop::space::water::stop_water_task(world, player_oid);

    // `Playable.doDie` → `killer.onKillUpdatePvPKarma(this)`: a player killer
    // takes the PvP/PK consequences (counters, karma) for this death.
    if world.objects.has_component::<Player>(&killer_oid) {
        crate::game_loop::combat::pvp::on_kill_update_pvp_karma(world, killer_oid, player_oid);
        // `Player.doDie`'s pvp/pk item reward (`Custom/PvpRewardItem.ini`),
        // paid to the killer and chosen by whether the victim was flagged. Its
        // own zone/instance guards live in the config, so it runs even where
        // the karma block above bails out.
        crate::game_loop::combat::pvp::pay_kill_reward(world, killer_oid, player_oid);
    }

    // Java `Player.doDie`: losing a cursed weapon on death is an if/else-if
    // chain with the rest — a cursed wielder drops *the weapon* (or it
    // vanishes on the disappear roll) and takes no item drop, clan
    // reputation change or exp loss. A victim of a cursed-weapon wielder
    // (`pk == null || !pk.isCursedWeaponEquipped()`) is spared all three too.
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
        // `PeaceZoneDeathNoPenalty`: a town death drops nothing and costs no
        // exp. (CT_0's `ONLY_PVE` zone has no zone in the datapack.)
        let peace_zone_no_penalty = world.cfg.character.peace_zone_death_no_penalty
            && has_zone_flag(world, player_oid, ZoneKind::Peace);
        if !peace_zone_no_penalty {
            // Before the XP penalty, which can change the level.
            drop_player_items(world, player_oid, killer_oid);
        }

        // Clan reputation for a mutual-war or siege kill.
        crate::game_loop::clans::wars::reputation_on_player_kill(world, killer_oid, player_oid);

        // Death XP penalty: `PLAYER_DELEVEL && !isLucky() && (insideSiegeZone
        // || !insidePvpZone) && !isOnEvent() && !peaceZoneNoPenalty` (Lucky
        // is checked in `apply_death_exp_penalty_ex`). An arena death is free;
        // a siege-zone death costs a quarter, as does a death to a clan the
        // victim's clan has declared war on (`isAtWarWith(pk)`, one-way,
        // neither in the academy).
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

    // `Player.doDie`: "calculate death penalty buff" — CT_0's Death Penalty
    // (skill 5076), which runs its own zone/Lucky/GM exemptions.
    super::death_penalty::calculate(world, player_oid, killer_oid);

    // `Playable.doDie`'s buff block: death normally strips everything, unless
    // Noblesse Blessing is up — then only the blessing goes. It comes after the
    // penalties, which the buffs may lower: Fortune of Noblesse for one (aCis).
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

    // `Instance.onDeath`: a corpse in an instance is expelled after
    // `EjectDeadPlayerTime` minutes unless it is resurrected first.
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

/// `Playable.doDie`'s effect block.
///
/// Java: a `NOBLESS_BLESSING` (or `RESURRECTION_SPECIAL`) holder stops *only*
/// that effect and keeps the rest of its buffs through death and the following
/// resurrection; everyone else runs
/// `stopAllEffectsExceptThoseThatLastThroughDeath`, which strips every active
/// buff whose skill isn't `<stayAfterDeath>`.
///
/// Both flags spare the buff list as of G34 S4: `ResurrectionSpecial`
/// (Salvation 1410, Soul of the Phoenix 438) landed the second source, and
/// being stripped here is exactly what fires its revive proposal.
///
/// Passive entries are skipped: Java's sweep runs over `EffectList._actives`
/// only, while this port parks the grade-penalty passives in the same `Buffs`
/// vec — dropping those would silently unwind a passive's stat pump on death.
#[cfg(test)]
pub(crate) fn stop_effects_on_death_for_test(world: &mut World, player_oid: i32) {
    stop_effects_on_death(world, player_oid);
}

fn stop_effects_on_death(world: &mut World, player_oid: i32) {
    use crate::model::skill::effect_flag;

    // Java tests the two flags separately but does the same thing for each:
    // stop that one effect, keep the rest.
    let sparing = effect_flag::NOBLESS_BLESSING | effect_flag::RESURRECTION_SPECIAL;
    let blessed = crate::game_loop::abnormal::flags_of(world, player_oid) & sparing != 0;
    crate::game_loop::skills::effects::expire_buffs_where(world, player_oid, |world, buff| {
        !buff.passive
            && if blessed {
                // `stopEffects(EffectFlag.NOBLESS_BLESSING)` /
                // `stopEffects(EffectFlag.RESURRECTION_SPECIAL)` — that effect
                // and nothing else.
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

/// Java `Player.isLucky()` — `getLevel() <= 9 && isAffectedBySkill(194)`.
///
/// Lucky is a passive skill every new character knows, so knowing it is the
/// whole mechanic: it exempts a newbie from the death exp penalty and from
/// losing items. Java's other reader is
/// `PlayerStat.updateVitalityPoints`, where being lucky skips vitality
/// consumption outright; `vitality::update_vitality_points` calls this for
/// exactly that.
pub(crate) fn is_lucky(world: &World, player_oid: i32) -> bool {
    /// `CommonSkill.LUCKY`.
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

/// `calculateDeathExpPenalty`'s killer branch — which of the three
/// `REDUCE_EXP_LOST_BY_*` stats scales the loss. Java's `if/else if` order is
/// raid → monster → playable, and a `null` killer skips all three.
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
        Stat::ReduceExpLostByRaid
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

/// `Player.calculateDeathExpPenalty` + `PlayableStat.removeExp` + the SM 539
/// notice. `at_war_with_killer` quarters the loss (Java's `atWar`: a clan-war
/// death or a death inside a siege zone).
pub(crate) fn apply_death_exp_penalty_ex(
    world: &mut World,
    player_oid: i32,
    at_war_with_killer: bool,
    // Java `calculateDeathExpPenalty(killer)` — the killer picks which of the
    // three `REDUCE_EXP_LOST_BY_*` stats applies. `None` is Java's
    // `killer == null`, which skips the whole branch.
    killer_oid: Option<i32>,
) {
    // `Player.doDie`: "Should not penalize player when lucky, in a PvP zone or
    // event" — `isLucky()` is `getLevel() <= 9 && isAffectedBySkill(LUCKY)`,
    // i.e. the newbie passive Lucky (194). Ported here rather than at the call
    // site because every caller of this function is a death penalty (G34 S4).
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
    // `calculateDeathExpPenalty`'s killer branch: a raid, an ordinary monster
    // or a playable each scale the lost *percentage* by their own stat
    // (`Residence Death Fortune` 610 grants the mob one at ×0.88).
    let mut percent = percent * reduce_exp_lost_mul(world, player_oid, killer_oid);
    // `if (getKarma() > 0) percentLost *= RATE_KARMA_EXP_LOST;` —
    // a PK can be made to lose more (or less) than everyone else. 1 here.
    if world
        .objects
        .get_component::<Player>(&player_oid)
        .is_some_and(|p| p.karma > 0)
    {
        percent *= world.cfg.rates.rate_karma_exp_lost;
    }
    let level_exp = hi - lo;
    let mut lost = ((level_exp as f64) * percent / 100.0).round() as i64;
    // "Capping loss to 10% of current level experience."
    lost = lost.min(level_exp / 10);
    if at_war_with_killer
        || crate::game_loop::seven_signs::festival::is_inside_a_hall(world, player_oid)
    {
        lost /= 4;
    }

    // `removeExp` keeps at least 1 exp; the loss may drop several levels.
    lost = lost.min(exp - 1).max(0);
    if lost == 0 {
        return;
    }

    let new_exp = exp - lost;
    if let Some(p) = world.objects.get_component_mut::<Player>(&player_oid) {
        p.exp = new_exp;
        // Java keeps `_expBeforeDeath` and subtracts; the difference is the
        // only thing a resurrection reads, so record that directly.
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
