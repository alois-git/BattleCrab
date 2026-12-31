use super::attacker_display_name;
use super::is_npc_oid;
use super::refresh_attack_stance;
use crate::game_loop::net::broadcast;
use crate::game_loop::npc::ai::hit_response;
use crate::game_loop::skills::cast::break_cast;
use crate::game_loop::space::position;
use crate::game_loop::{helpers, npc};
use crate::model::components::combat::Casting;
use crate::model::components::stats::PlayerVitals;
use crate::model::components::stats::Speeds;
use crate::model::components::stats::Vitals;
use crate::model::formulas;
use crate::model::npc::NpcAi;
use crate::model::npc::NpcIntention;
use crate::model::npc::{AggroList, Npc};
use crate::model::stats::{BaseStat, Stat};
use crate::network::server_packets;
use crate::network::server_packets::SmParam;
use crate::network::server_packets::sm_ids;
use crate::world::World;

/// `magic_type` of a physical skill. 1 is magic, 2 a static skill such as a
/// scroll of escape.
const PHYSICAL_SKILL_MAGIC_TYPE: i32 = 0;

/// Applies the damage of a normal attack or a skill to a player or an NPC.
///
/// `skill_magic` is `None` for a normal attack and tells for a skill whether it is magic.
/// Only a normal attack can be reflected or give the attacker HP. Damage over time
/// (`is_dot`) also hurts a target whose HP are protected.
pub(crate) fn apply_attack_damage(
    world: &mut World,
    attacker: i32,
    target: i32,
    damage: f64,
    is_dot: bool,
    skill_magic: Option<bool>,
) {
    apply_attack_damage_ex(world, attacker, target, damage, is_dot, skill_magic, false);
}

/// [`apply_attack_damage`] with `directly_to_hp`, for a skill such as Backstab
/// that leaves the CP of a player alone.
pub(crate) fn apply_attack_damage_ex(
    world: &mut World,
    attacker: i32,
    target: i32,
    damage: f64,
    is_dot: bool,
    skill_magic: Option<bool>,
    directly_to_hp: bool,
) {
    let on_hit = skill_magic.is_none() && !is_dot && damage > 0.0;
    let is_bow = on_hit
        && super::ranged::is_ranged(
            super::ranged::equipped_weapon_type(world, attacker).unwrap_or_default(),
        );
    let reflected = if on_hit && !is_bow {
        reflected_damage(world, target, damage)
    } else {
        0.0
    };
    apply_physical_damage_ex(
        world,
        attacker,
        target,
        damage,
        is_dot,
        skill_magic.is_some(),
        directly_to_hp,
    );
    if reflected > 0.0 {
        apply_physical_damage(world, target, attacker, reflected, false, false);
    }
    if on_hit && !is_bow {
        absorb_damage(world, attacker, damage);
    }
    crate::game_loop::servitor::tamed_beast::on_owner_attacked(world, target, attacker);
    // The target's own skills may answer to any damage, also that of a skill.
    crate::game_loop::skills::effects::fire_damage_received_triggers(
        world,
        target,
        attacker,
        damage as i32,
        is_dot,
    );
}

/// A normal hit gives the attacker a share of its damage as HP, up to their full HP.
fn absorb_damage(world: &mut World, attacker: i32, damage: f64) {
    use crate::model::stats::Stat;
    let Some(v) = world.objects.get_component::<Vitals>(&attacker).copied() else {
        return;
    };
    let hp_percent = helpers::stat_value(world, attacker, Stat::AbsorbDamagePercent, 0.0);
    if hp_percent > 0.0 {
        let missing_hp = (v.max_hp as f64 - v.cur_hp).trunc();
        let absorbed = ((hp_percent / 100.0) * damage).trunc().min(missing_hp);
        if absorbed > 0.0 {
            helpers::absorb_into_hp(world, attacker, absorbed);
        }
        crate::game_loop::skills::effects::broadcast_vitals(world, attacker);
    }
}

/// The part of a normal hit that comes back at the attacker, unless the target is
/// invulnerable. As on the official C4 server it has no upper limit, and a raid boss
/// reflects whatever the attacker's level is.
pub(crate) fn reflected_damage(world: &World, target: i32, damage: f64) -> f64 {
    use crate::model::stats::Stat;
    if helpers::is_dead(world, target)
        || crate::game_loop::skills::abnormal::is_hp_blocked(world, target)
        || world
            .objects
            .get_component::<crate::model::components::player::AdminFlags>(&target)
            .is_some_and(|f| f.invul)
    {
        return 0.0;
    }
    let percent = helpers::stat_value(world, target, Stat::ReflectDamagePercent, 0.0);
    if percent <= 0.0 {
        return 0.0;
    }
    ((percent / 100.0) * damage).trunc()
}

/// `from_skill` is false for a normal attack, for reflected damage and for the damage of a
/// zone. Only then the attacker's bonus to hate counts.
pub(crate) fn apply_physical_damage(
    world: &mut World,
    attacker: i32,
    target: i32,
    damage: f64,
    is_dot: bool,
    from_skill: bool,
) {
    apply_physical_damage_ex(world, attacker, target, damage, is_dot, from_skill, false);
}

fn apply_physical_damage_ex(
    world: &mut World,
    attacker: i32,
    target: i32,
    damage: f64,
    is_dot: bool,
    from_skill: bool,
    directly_to_hp: bool,
) {
    if !is_dot && crate::game_loop::abnormal::is_hp_blocked(world, target) {
        return;
    }
    if is_npc_oid(target) {
        // A hit wakes a sleeping monster and can end a stun. Damage over time does neither.
        if !is_dot {
            crate::game_loop::skills::effects::stop_effects_on_damage(world, target);
            if damage > 0.0 {
                crate::game_loop::skills::effects::try_break_stun(world, attacker, target);
            }
        }
        let cause = match (is_dot, from_skill) {
            (true, _) => DamageCause::OverTime,
            (false, true) => DamageCause::Skill,
            (false, false) => DamageCause::AutoAttack,
        };
        npc_lose_hp(world, target, attacker, damage, cause);
    } else {
        // A damage-over-time tick neither ends a fake death nor frees from a stun.
        if !is_dot && damage > 0.0 {
            crate::game_loop::skills::effects::break_fake_death_on_hit(world, target);
            crate::game_loop::skills::effects::try_break_stun(world, attacker, target);
        }
        let kept = damage_left_after_transfer(world, target, attacker, damage, is_dot);
        player_receive_damage_ex(world, target, attacker, kept, directly_to_hp);
    }
    if !is_dot {
        roll_cast_interruption(world, attacker, target, damage);
    }
}

/// A hit may interrupt the spell its target is casting, as on the official C4 server. This
/// is the same for players, summons, monsters and raid bosses. A physical skill is never
/// interrupted, nor is a spell that has already launched.
fn roll_cast_interruption(world: &mut World, attacker: i32, target: i32, damage: f64) {
    if !world.cfg.character.alt_game_cancel_cast
        || damage <= 0.0
        || attacker == target
        || helpers::is_dead(world, target)
        || is_unharmed_by_hits(world, target)
    {
        return;
    }
    let casts_a_spell = world
        .objects
        .get_component::<Casting>(&target)
        .filter(|cast| !cast.0.launched)
        .and_then(|cast| {
            world.data.skill_data.get_enchanted(
                cast.0.skill_id,
                cast.0.skill_level,
                cast.0.skill_sub_level,
            )
        })
        .is_some_and(|skill| skill.magic_type != PHYSICAL_SKILL_MAGIC_TYPE);
    if !casts_a_spell {
        return;
    }
    let max_hp = world
        .objects
        .get_component::<Vitals>(&target)
        .map_or(0, |v| v.max_hp);
    let chance_percent = formulas::progression::cast_interruption_chance_percent(
        &formulas::progression::HitOnCaster {
            damage,
            caster_max_hp: f64::from(max_hp),
            caster_level: helpers::level_of(world, target).unwrap_or(1),
            caster_men: crate::game_loop::skills::effects::base_stat(world, target, BaseStat::Men),
            attacker_level: helpers::level_of(world, attacker).unwrap_or(1),
            cancel_damage_add: helpers::stat_add(world, target, Stat::AttackCancel),
            cancel_damage_factor: helpers::stat_mul(world, target, Stat::AttackCancel),
        },
    );
    if world.roll(100) < chance_percent {
        break_cast(world, target);
    }
}

/// `//invul`, or a summon whose owner is still protected after entering the
/// world.
fn is_unharmed_by_hits(world: &World, object_id: i32) -> bool {
    world
        .objects
        .get_component::<crate::model::components::player::AdminFlags>(&object_id)
        .is_some_and(|flags| flags.invul)
        || crate::game_loop::servitor::owner_of(world, object_id)
            .is_some_and(|owner| super::spawn_protection::is_protected(world, owner))
}

/// An NPC takes damage: it hates the attacker, fights back, loses HP and may die.
pub(crate) fn npc_receive_damage(
    world: &mut World,
    npc_oid: i32,
    attacker_oid: i32,
    damage: f64,
    auto_attack: bool,
) {
    let cause = if auto_attack {
        DamageCause::AutoAttack
    } else {
        DamageCause::Skill
    };
    npc_lose_hp(world, npc_oid, attacker_oid, damage, cause);
}

#[derive(Clone, Copy, PartialEq)]
enum DamageCause {
    AutoAttack,
    Skill,
    /// Poison and bleeding. They count for the reward but provoke nobody.
    OverTime,
}

fn npc_lose_hp(
    world: &mut World,
    npc_oid: i32,
    attacker_oid: i32,
    damage: f64,
    cause: DamageCause,
) {
    let provokes = cause != DamageCause::OverTime;
    if helpers::is_dead(world, npc_oid) {
        return;
    }
    if crate::game_loop::siege::is_harmless_to_headquarters(world, npc_oid, attacker_oid) {
        return;
    }
    crate::game_loop::siege::warn_of_attack_on_headquarters(world, npc_oid);
    if attacker_oid != npc_oid && crate::game_loop::servitor::owner_of(world, npc_oid).is_some() {
        refresh_attack_stance(world, npc_oid);
        if provokes {
            super::summon_messages::tell_owner_of_hit_taken(
                world,
                npc_oid,
                attacker_oid,
                damage as i32,
            );
        }
    }
    // While the owner is protected after logging in, the servitor cannot be hurt.
    if crate::game_loop::servitor::owner_of(world, npc_oid)
        .is_some_and(|owner| super::spawn_protection::is_protected(world, owner))
    {
        return;
    }
    // The Sin Eater complains when it is hit.
    crate::scripts::sin_eater::on_attacked(world, npc_oid);
    // An advanced headquarters takes half the damage.
    let damage = if world
        .objects
        .has_component::<crate::model::components::player::AdvancedHeadquarter>(&npc_oid)
    {
        damage / 2.0
    } else {
        damage
    };
    if !world.objects.has_component::<Npc>(&npc_oid) {
        return;
    }
    let now = world.tick;
    // A `ChampionHp` of 0 means no change.
    let champion_divisor = {
        let cfg = &world.cfg.champion;
        let is_champion = cfg.enable
            && world
                .objects
                .get_component::<Npc>(&npc_oid)
                .is_some_and(|n| n.champion);
        if is_champion && cfg.hp != 0 {
            cfg.hp as f64
        } else {
            1.0
        }
    };

    let mut became_running = false;
    let mut died = false;
    // A summon only fights back in its defending mode, and never against its owner. In
    // passive mode it should step aside, which is not implemented.
    let summon_retaliates = match world
        .objects
        .get_component::<crate::model::components::summons::ServitorOf>(&npc_oid)
    {
        Some(link) => link.defending && link.owner_object_id != attacker_oid,
        None => true,
    };
    // An invulnerable NPC keeps its HP, but the hit still counts for hate and scripts.
    let flags = world
        .objects
        .get_component::<crate::model::components::player::AdminFlags>(&npc_oid)
        .copied()
        .unwrap_or_default();
    let is_invulnerable = flags.invul;
    let is_undying = flags.undying || npc::npc_template(world, npc_oid).is_some_and(|t| t.undying);
    // A script can switch off the AI of an NPC. It then still hates and runs, but does not
    // turn on its attacker.
    let core_ai_disabled = npc::core_ai_disabled(world, npc_oid);
    // Only normal attacks get the attacker's bonus to hate. Sword/Blunt Weapon Mastery
    // (217) therefore helps a tank with ordinary swings, not with skills.
    let hate = hit_response::hate_of_hit(world, npc_oid, attacker_oid, damage);
    let previous_target = world
        .objects
        .get_component::<AggroList>(&npc_oid)
        .and_then(AggroList::most_hated);
    let mut is_woken = false;
    let (cur_hp, max_hp) = {
        let Some((mut aggro, mut ai, mut vitals, mut speeds)) =
            world
                .objects
                .get_many_mut::<(&mut AggroList, &mut NpcAi, &mut Vitals, &mut Speeds)>(&npc_oid)
        else {
            return;
        };
        // The damage is always counted, because it decides who gets the reward for the
        // kill.
        let entry = aggro.0.entry(attacker_oid).or_default();
        entry.damage += damage;
        if summon_retaliates && provokes {
            entry.hate += hate;
            if ai.global_aggro < 0 {
                ai.global_aggro = 0;
            }
            ai.attack_timeout_tick = now + ATTACK_TIMEOUT_TICKS;
            if !speeds.running {
                speeds.running = true;
                became_running = true;
            }
            if !core_ai_disabled && !ai.is_retreating() {
                is_woken = ai.intention != NpcIntention::Attack;
                ai.intention = NpcIntention::Attack;
            }
        }

        // A champion does not have more HP. Instead each hit is divided by `ChampionHp`,
        // while the hate comes from the full damage.
        if !is_invulnerable {
            vitals.cur_hp -= damage / champion_divisor;
        }
        if is_undying {
            vitals.cur_hp = vitals.cur_hp.max(1.0);
        } else if vitals.cur_hp <= 0.0 {
            vitals.cur_hp = 0.0;
            died = true;
        }
        (vitals.cur_hp as i32, vitals.max_hp)
    };
    if !died {
        crate::game_loop::npc::bosses::combat::slow_strider_rider(world, npc_oid, attacker_oid);
    }
    // The hit that brings the curse still counts, so this comes after the damage.
    crate::game_loop::raid_curse::on_raid_attacked(world, npc_oid, attacker_oid);
    if !died && provokes {
        crate::game_loop::safe_spots::on_hit(world, npc_oid, attacker_oid, hate);
        if is_woken {
            npc::ai::answer_attack_soon(world, npc_oid);
        }
    }
    if provokes {
        hit_response::on_monster_hit(
            world,
            &hit_response::Hit {
                victim: npc_oid,
                attacker: attacker_oid,
                damage,
                victims_target: previous_target,
                is_deadly: died,
            },
        );
    }

    // A large enough command channel earns the right to the loot with this hit.
    crate::game_loop::party::command_channel::on_raid_attacked_loot_rights(
        world,
        npc_oid,
        attacker_oid,
    );

    let is_skill = world.quest_attack_skill.is_some();
    crate::game_loop::seven_signs::festival::monsters::on_attacked(
        world,
        npc_oid,
        attacker_oid,
        is_skill,
    );

    if !died {
        crate::game_loop::hall_siege::warriors::on_hit(world, npc_oid, attacker_oid);
    }

    // Quest scripts hear about the attack before the monster can die. The blow of a summon
    // counts for its owner.
    let quest_attacker = if world
        .objects
        .has_component::<crate::model::Player>(&attacker_oid)
    {
        Some((attacker_oid, false))
    } else {
        crate::game_loop::servitor::owner_of(world, attacker_oid).map(|owner| (owner, true))
    };
    if let Some((player_oid, is_summon)) = quest_attacker {
        let npc_id = npc::npc_id_of(world, npc_oid).unwrap_or(0);
        let skill_id = world.quest_attack_skill;
        crate::game_loop::quests::notify_attack_with_damage(
            world, player_oid, npc_oid, npc_id, skill_id, is_summon, damage,
        );
    }
    let Some(region) = position::region_cell_of(world, npc_oid) else {
        return;
    };

    if became_running {
        broadcast::broadcast_near_region_in(
            world,
            region,
            helpers::instance_of(world, npc_oid),
            &server_packets::change_move_type(npc_oid, true),
        );
    }
    if died {
        npc::npc_do_die(world, npc_oid, attacker_oid);
        return;
    }
    broadcast::broadcast_near_region_in(
        world,
        region,
        helpers::instance_of(world, npc_oid),
        &server_packets::status_update(
            npc_oid,
            &[
                (server_packets::status_update_type::MAX_HP, max_hp),
                (server_packets::status_update_type::CUR_HP, cur_hp),
            ],
        ),
    );
}

/// A chase ends after 120 s without a fight.
pub(crate) const ATTACK_TIMEOUT_TICKS: u64 = 1200;

/// Makes an NPC fight back although it lost no HP, for example after Spoil. The attacker
/// gets 1 hate.
pub(crate) fn npc_wake_on_attacked(world: &mut World, npc_oid: i32, attacker_oid: i32) {
    if helpers::is_dead(world, npc_oid) {
        return;
    }
    // Hitting one member of a pack makes the leader and the others help.
    npc::minions::on_assist(world, npc_oid, attacker_oid);
    let now = world.tick;
    let core_ai_disabled = npc::core_ai_disabled(world, npc_oid);
    let (became_running, is_woken) = {
        let Some((mut aggro, mut ai, mut speeds)) =
            world
                .objects
                .get_many_mut::<(&mut AggroList, &mut NpcAi, &mut Speeds)>(&npc_oid)
        else {
            return;
        };
        aggro.0.entry(attacker_oid).or_default().hate += 1.0;
        if ai.global_aggro < 0 {
            ai.global_aggro = 0;
        }
        ai.attack_timeout_tick = now + ATTACK_TIMEOUT_TICKS;
        let is_woken =
            !core_ai_disabled && !ai.is_retreating() && ai.intention != NpcIntention::Attack;
        if is_woken {
            ai.intention = NpcIntention::Attack;
        }
        let was_running = speeds.running;
        speeds.running = true;
        (!was_running, is_woken)
    };
    if is_woken {
        npc::ai::answer_attack_soon(world, npc_oid);
    }
    if became_running && let Some(region) = position::region_cell_of(world, npc_oid) {
        broadcast::broadcast_near_region_in(
            world,
            region,
            helpers::instance_of(world, npc_oid),
            &server_packets::change_move_type(npc_oid, true),
        );
    }
}

const TRANSFER_PAIN_RANGE: f64 = 900.0;

/// Transfer Pain: a servitor near its owner takes a share of all the damage
/// others do to him, down to its last hit point, and he takes the rest. A pet
/// takes nothing (aCis `PlayerStatus.reduceHp`).
fn damage_left_after_transfer(
    world: &mut World,
    player_oid: i32,
    attacker_oid: i32,
    damage: f64,
    is_dot: bool,
) -> f64 {
    let percent = helpers::stat_add(world, player_oid, Stat::TransferDamageSummonPercent);
    if percent <= 0.0
        || attacker_oid == player_oid
        || is_unharmed_by_hits(world, player_oid)
        || crate::game_loop::abnormal::is_hp_blocked(world, player_oid)
    {
        return damage;
    }
    let Some(servitor) = crate::game_loop::servitor::servitor_of(world, player_oid) else {
        return damage;
    };
    if !crate::geo::distance::within_3d(world, player_oid, servitor, TRANSFER_PAIN_RANGE) {
        return damage;
    }
    let servitor_hp = world
        .objects
        .get_component::<Vitals>(&servitor)
        .map_or(0.0, |v| v.cur_hp);
    let transferred = (damage * percent / 100.0)
        .trunc()
        .min(servitor_hp.trunc() - 1.0);
    if transferred <= 0.0 {
        return damage;
    }
    let cause = if is_dot {
        DamageCause::OverTime
    } else {
        DamageCause::Skill
    };
    npc_lose_hp(world, servitor, attacker_oid, transferred, cause);
    damage - transferred
}

/// A player takes the damage of a hit. Against players and summons the CP take it first.
/// Monsters hurt the HP directly.
#[cfg(test)]
pub(crate) fn player_receive_damage(
    world: &mut World,
    player_oid: i32,
    attacker_oid: i32,
    damage: f64,
) {
    player_receive_damage_ex(world, player_oid, attacker_oid, damage, false)
}

/// Like [`player_receive_damage`]. With `directly_to_hp` the CP are skipped, for example
/// for Backstab and for falling.
pub(crate) fn player_receive_damage_ex(
    world: &mut World,
    player_oid: i32,
    attacker_oid: i32,
    damage: f64,
    directly_to_hp: bool,
) {
    // Nobody dies in a duel. The last blow leaves 1 HP and ends it.
    if crate::game_loop::combat::duel::duel_lethal_guard(world, attacker_oid, player_oid, damage) {
        return;
    }
    // An offline shop cannot be hurt.
    if crate::game_loop::commerce::offline_trade::is_damage_immune(world, player_oid) {
        return;
    }
    // Any damage wakes a sleeping player and ends hiding. Unlike for monsters this includes
    // damage over time.
    crate::game_loop::skills::effects::stop_effects_on_damage(world, player_oid);
    // A sitting player stands up when hit. A private shop closes with it.
    crate::game_loop::character::sit_stand::interrupt_rest(world, player_oid);
    let attacker_is_playable = helpers::is_playable(world, attacker_oid);
    // Damage from oneself, such as drowning or lava, goes directly to the HP and sends no
    // damage message.
    let attacker_is_other = attacker_oid != player_oid;
    // With `//invul` a GM takes no damage. With `//undying` the GM keeps at least 1 HP.
    let flags = world
        .objects
        .get_component::<crate::model::components::player::AdminFlags>(&player_oid)
        .copied()
        .unwrap_or_default();
    if flags.invul {
        return;
    }
    crate::game_loop::olympiad::count_damage(world, attacker_oid, player_oid, damage);
    let mut died = false;
    let (cp_after, hp_after) = {
        let Some((mut vitals, mut pvitals)) = world
            .objects
            .get_many_mut::<(&mut Vitals, &mut PlayerVitals)>(&player_oid)
        else {
            return;
        };
        if vitals.dead {
            return;
        }
        let mut remaining = damage;
        if attacker_is_other && attacker_is_playable && !directly_to_hp {
            let cp_absorb = remaining.min(pvitals.cur_cp);
            pvitals.cur_cp -= cp_absorb;
            remaining -= cp_absorb;
        }
        vitals.cur_hp -= remaining;
        if vitals.cur_hp <= 0.0 {
            if flags.undying {
                vitals.cur_hp = 1.0;
            } else {
                vitals.cur_hp = 0.0;
                died = true;
            }
        }
        (pvitals.cur_cp as i32, vitals.cur_hp as i32)
    };

    // Some passives, such as Final Frenzy, start to work below a certain HP.
    crate::game_loop::stats::passive_skills::refresh_on_hp_change(world, player_oid);

    // Damage from oneself has its own message, for example that one cannot breathe under
    // water.
    if let Some(client_id) =
        helpers::client_for_player(world, player_oid).filter(|_| attacker_is_other)
    {
        let attacker_name = attacker_display_name(world, attacker_oid);
        helpers::send_to_client(
            world,
            client_id,
            server_packets::system_message_with(
                sm_ids::S1_HIT_YOU_FOR_S2_DAMAGE,
                &[attacker_name, SmParam::Int(damage as i32)],
            ),
        );
    }
    if !died {
        refresh_attack_stance(world, player_oid);
    }

    broadcast::broadcast_including_self(
        world,
        player_oid,
        &server_packets::status_update(
            player_oid,
            &[
                (server_packets::status_update_type::CUR_CP, cp_after),
                (server_packets::status_update_type::CUR_HP, hp_after),
            ],
        ),
    );
    crate::game_loop::party::notify_party_vitals(world, player_oid);

    if died {
        crate::game_loop::death::player_do_die(world, player_oid, attacker_oid);
        // The tutorial reacts to the first death.
        if !world.cfg.character.disable_tutorial {
            crate::game_loop::quests::notify_tutorial_event(world, player_oid, "CE30");
        }
        return;
    }
    // The tutorial reacts when the HP fall to 30 %.
    if !world.cfg.character.disable_tutorial
        && let Some(vitals) = world.objects.get_component::<Vitals>(&player_oid)
        && vitals.cur_hp <= f64::from(vitals.max_hp) * 0.3
    {
        crate::game_loop::quests::notify_tutorial_event(world, player_oid, "CE45");
    }
}
