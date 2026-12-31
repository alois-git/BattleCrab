use super::Combatant;
use super::apply_attack_damage;
use super::apply_door_damage;
use super::combatant;
use super::is_npc_oid;
use super::refresh_attack_stance;
use super::vitals_of;
use super::wields_two_handed;
use crate::data::item_data::kinds::WeaponType;
use crate::game_loop::net::broadcast;
use crate::game_loop::space::position;
use crate::game_loop::space::position::maybe_position;
use crate::game_loop::space::sight::can_see;
use crate::game_loop::{helpers, npc};

use crate::model::components::combat::AttackState;
use crate::model::components::combat::Intent;
use crate::model::components::space::Position;
use crate::model::formulas;
use crate::model::movement;
use crate::network::server_packets;
use crate::network::server_packets::SmParam;
use crate::network::server_packets::sm_ids;
use crate::scheduler::ScheduledTask;
use crate::scheduler::ms_to_ticks;
use crate::world::World;

/// Blunts and polearms do five times their damage to a siege gate.
const GATE_BREAKER_DAMAGE_FACTOR: f64 = 5.0;

fn is_door(world: &World, object_id: i32) -> bool {
    world
        .objects
        .has_component::<crate::model::door::Door>(&object_id)
}

/// Starts a normal attack of a player or an NPC: rolls the hits, shows the swing, and
/// schedules the damage. A siege gate is hit like a creature, but it cannot dodge and has
/// no shield.
pub(crate) fn do_auto_attack(world: &mut World, attacker_oid: i32, target_oid: i32) {
    let (Some(attacker), Some(target)) =
        (combatant(world, attacker_oid), combatant(world, target_oid))
    else {
        return;
    };
    if attacker.dead || target.dead {
        return;
    }
    // A stunned, sleeping or paralyzed attacker misses this swing. The intent stays, so the
    // attack goes on when the effect ends.
    let is_summon = is_summon(world, attacker_oid);
    if !is_summon && crate::game_loop::abnormal::is_blocked_from_actions(world, attacker_oid) {
        return;
    }
    // Either side may have entered a peace zone since the attack started, so every swing
    // checks it.
    if crate::game_loop::space::zones::peace_zone_forbids_attack(world, attacker_oid, target_oid) {
        give_up_attack_in_peace_zone(world, attacker_oid, is_summon);
        return;
    }
    if super::pvp::may_never_attack(world, attacker_oid, target_oid) {
        world.objects.remove_component::<Intent>(&attacker_oid);
        return;
    }
    if !can_see(world, attacker_oid, target_oid) {
        if let Some(client_id) = helpers::client_for_player(world, attacker_oid) {
            helpers::send_sm_and_action_failed(world, client_id, sm_ids::CANNOT_SEE_TARGET, &[]);
        }
        world.objects.remove_component::<Intent>(&attacker_oid);
        return;
    }

    crate::game_loop::skills::effects::end_fake_death_protection(world, attacker_oid);
    let swing_ms = formulas::timing::calculate_time_between_attacks(attacker.p_atk_spd);
    // A bow first needs to be reloaded, with arrows and MP.
    let weapon_type = super::ranged::equipped_weapon_type(world, attacker_oid).unwrap_or_default();
    let mut next_attack_ms = swing_ms;
    if super::ranged::is_ranged(weapon_type) {
        match super::ranged::prepare_ranged_shot(world, attacker_oid, swing_ms) {
            Ok(shot_ms) => next_attack_ms = shot_ms,
            Err(why) => {
                super::ranged::report_refusal(world, attacker_oid, why);
                return;
            }
        }
    }
    let hit_delays_ms = hit_delays_ms(world, attacker_oid, weapon_type, swing_ms);

    turn_to(world, attacker_oid, &attacker, &target);
    charge_automatic_shots(world, attacker_oid);

    let swing = Swing {
        attacker_oid,
        attacker: &attacker,
        is_dual: formulas::timing::is_dual(weapon_type),
        has_soulshot: is_soulshot_charged(world, attacker_oid),
    };
    let hits = roll_hits(world, &swing, target_oid, &target);

    remember_swing(world, attacker_oid, swing_ms, swing.has_soulshot);
    schedule_hits(world, &swing, &hits, &hit_delays_ms);
    schedule_next_action(world, attacker_oid, swing_ms, next_attack_ms);

    let attack_packet = server_packets::attack(
        attacker_oid,
        &hits,
        attacker.x,
        attacker.y,
        attacker.z,
        target.x,
        target.y,
        target.z,
    );
    if is_npc_oid(attacker_oid) {
        let Some(region) = position::region_cell_of(world, attacker_oid) else {
            return;
        };
        let instance = helpers::instance_of(world, attacker_oid);
        broadcast::broadcast_near_region_in(world, region, instance, &attack_packet);
    } else {
        broadcast::broadcast_including_self(world, attacker_oid, &attack_packet);
    }

    crate::game_loop::skills::cubic::on_owner_attack(world, attacker_oid, target_oid);
    flag_attacking_player(world, attacker_oid, &hits);
}

/// Whether the creature is a servitor or a pet.
fn is_summon(world: &World, object_id: i32) -> bool {
    use crate::model::components::summons::{PetOf, ServitorOf};
    world.objects.has_component::<ServitorOf>(&object_id)
        || world.objects.has_component::<PetOf>(&object_id)
}

fn give_up_attack_in_peace_zone(world: &mut World, attacker_oid: i32, is_summon: bool) {
    if is_summon {
        npc::ai::clear_aggro(world, attacker_oid);
        npc::ai::set_active_intention(world, attacker_oid);
    } else {
        world.objects.remove_component::<Intent>(&attacker_oid);
    }
    let player_oid = crate::game_loop::combat::pvp::acting_player(world, attacker_oid);
    if let Some(client_id) = helpers::client_for_player(world, player_oid) {
        helpers::send_action_failed(world, client_id);
    }
}

fn turn_to(world: &mut World, attacker_oid: i32, attacker: &Combatant, target: &Combatant) {
    let heading = movement::calculate_heading(
        (target.x - attacker.x) as f64,
        (target.y - attacker.y) as f64,
    );
    if let Some(pos) = world.objects.get_component_mut::<Position>(&attacker_oid) {
        pos.heading = heading;
    }
}

/// Shots that are used automatically are charged before the swing.
fn charge_automatic_shots(world: &mut World, attacker_oid: i32) {
    if is_npc_oid(attacker_oid) {
        // A summon uses its owner's Beast shots.
        crate::game_loop::servitor::recharge_shots(world, attacker_oid, true);
    } else if !is_soulshot_charged(world, attacker_oid) {
        crate::game_loop::items::recharge_shots(world, attacker_oid, true, false, false);
    }
}

/// What the hits of one swing have in common.
struct Swing<'a> {
    attacker_oid: i32,
    attacker: &'a Combatant,
    /// A dual weapon hits twice for half the damage.
    is_dual: bool,
    /// A charged soulshot counts for every hit of the swing.
    has_soulshot: bool,
}

/// Rolls each hit on its own: one on the target, or two with a dual weapon, and then one on
/// every further target of a polearm.
fn roll_hits(
    world: &mut World,
    swing: &Swing,
    target_oid: i32,
    target: &Combatant,
) -> Vec<server_packets::AttackHit> {
    let weapon_id = world
        .objects
        .get_component::<crate::model::inventory::Inventory>(&swing.attacker_oid)
        .map_or(0, |inv| {
            inv.paperdoll_item_id(crate::model::inventory::PaperdollSlot::RHand)
        });
    let weapon_grade = world
        .data
        .item_data
        .get(weapon_id)
        .map_or(0, |t| t.crystal_type.level());

    let mut hits = Vec::new();
    for _ in 0..if swing.is_dual { 2 } else { 1 } {
        let hit = roll_hit(world, swing, target_oid, target, swing.is_dual);
        hits.push(hit.to_packet(target_oid, weapon_grade));
    }
    for extra_oid in sweep_targets(world, swing.attacker_oid, target_oid, weapon_id) {
        let Some(extra_target) = combatant(world, extra_oid) else {
            continue;
        };
        let hit = roll_hit(world, swing, extra_oid, &extra_target, false);
        hits.push(hit.to_packet(extra_oid, weapon_grade));
    }
    hits
}

/// Without [`AttackState`] the swing could not be aborted: it holds the attack period and
/// the number of the current swing.
fn remember_swing(world: &mut World, attacker_oid: i32, swing_ms: i32, has_soulshot: bool) {
    if !world.objects.has_component::<AttackState>(&attacker_oid) {
        world
            .objects
            .add_components(&attacker_oid, AttackState::default());
    }
    let attack_end_tick = world.tick + ms_to_ticks(swing_ms);
    if let Some(st) = world
        .objects
        .get_component_mut::<AttackState>(&attacker_oid)
    {
        st.attack_end_tick = attack_end_tick;
        st.has_soulshot_to_spend = has_soulshot;
    }
}

fn schedule_hits(
    world: &mut World,
    swing: &Swing,
    hits: &[server_packets::AttackHit],
    hit_delays_ms: &HitDelaysMs,
) {
    // Every hit carries this number, so an abort can cancel the hits that are still to
    // come.
    let swing_seq = world
        .objects
        .get_component::<AttackState>(&swing.attacker_oid)
        .map_or(0, |st| st.swing_seq);
    for (index, hit) in hits.iter().enumerate() {
        let delay_ms = if swing.is_dual && index == 1 {
            hit_delays_ms.last
        } else {
            hit_delays_ms.first
        };
        world.scheduler.schedule(
            world.tick + ms_to_ticks(delay_ms),
            ScheduledTask::AttackHit {
                swing_seq,
                attacker: swing.attacker_oid,
                target: hit.target_object_id,
                damage: hit.damage,
                miss: hit.miss,
                crit: hit.crit,
            },
        );
    }
}

/// At the end of the swing a player does what was queued meanwhile. An NPC thinks again at
/// once, so that it attacks as fast as its weapon allows. An archer thinks again when the
/// bow is reloaded.
fn schedule_next_action(world: &mut World, attacker_oid: i32, swing_ms: i32, next_attack_ms: i32) {
    let (delay_ms, task) = if is_npc_oid(attacker_oid) {
        let npc_oid = attacker_oid;
        (next_attack_ms, ScheduledTask::NpcAttackReady { npc_oid })
    } else {
        let object_id = attacker_oid;
        (swing_ms, ScheduledTask::AttackFinish { object_id })
    };
    world
        .scheduler
        .schedule(world.tick + ms_to_ticks(delay_ms), task);
}

/// Attacking a player outside a PvP zone flags the attacker. For a summon this is its
/// owner. Otherwise a player could attack through a pet without being flagged.
fn flag_attacking_player(world: &mut World, attacker_oid: i32, hits: &[server_packets::AttackHit]) {
    let actor = crate::game_loop::combat::pvp::acting_player(world, attacker_oid);
    if !world.objects.has_component::<crate::model::Player>(&actor) {
        return;
    }
    refresh_attack_stance(world, actor);
    for hit in hits {
        crate::game_loop::combat::pvp::update_pvp_status_target(world, actor, hit.target_object_id);
    }
}

/// When the blows of one swing hit. Only a pair of weapons strikes twice. For any other
/// weapon both times are the same.
struct HitDelaysMs {
    first: i32,
    last: i32,
}

/// A player's blow hits at a fixed part of the swing that depends on the kind of weapon. A
/// monster has its own part, for example 0.39 for a wolf.
fn hit_delays_ms(
    world: &World,
    attacker_oid: i32,
    weapon_type: WeaponType,
    swing_ms: i32,
) -> HitDelaysMs {
    use formulas::timing;
    let (last_factor, first_dual_share) = match npc::npc_template(world, attacker_oid) {
        Some(template) => (
            template
                .hit_time_factor
                .unwrap_or(timing::ONE_HANDED_HIT_TIME_FACTOR),
            timing::NPC_FIRST_DUAL_HIT_SHARE,
        ),
        None => (
            timing::player_hit_time_factor(weapon_type, wields_two_handed(world, attacker_oid)),
            timing::PLAYER_FIRST_DUAL_HIT_SHARE,
        ),
    };
    let last_ms = f64::from(swing_ms) * last_factor;
    let first_ms = if timing::is_dual(weapon_type) {
        last_ms * first_dual_share
    } else {
        last_ms
    };
    HitDelaysMs {
        first: first_ms as i32,
        last: last_ms as i32,
    }
}

fn is_soulshot_charged(world: &World, attacker_oid: i32) -> bool {
    if is_npc_oid(attacker_oid) {
        crate::game_loop::servitor::is_soulshot_charged(world, attacker_oid)
    } else {
        world
            .objects
            .get_component::<crate::model::Player>(&attacker_oid)
            .is_some_and(|p| p.is_charged_shot(crate::model::ShotType::Soulshots))
    }
}

/// The first blow of a charged swing that hits uses up the soulshot. A swing that misses or
/// is aborted keeps it (official C4).
fn spend_soulshot_of_swing(world: &mut World, attacker_oid: i32) {
    let has_soulshot_to_spend = world
        .objects
        .get_component_mut::<AttackState>(&attacker_oid)
        .is_some_and(|state| std::mem::take(&mut state.has_soulshot_to_spend));
    if !has_soulshot_to_spend {
        return;
    }
    if is_npc_oid(attacker_oid) {
        crate::game_loop::servitor::uncharge_soulshot(world, attacker_oid);
    } else if let Some(player) = world
        .objects
        .get_component_mut::<crate::model::Player>(&attacker_oid)
    {
        player.uncharge_shot(crate::model::ShotType::Soulshots);
    }
}

/// One rolled hit of a swing.
#[derive(Clone, Copy)]
struct RolledHit {
    miss: bool,
    crit: bool,
    damage: i32,
    ss: bool,
    shield: u8,
}

impl RolledHit {
    /// The grade is per hit, 0 without a soulshot.
    fn to_packet(self, target_object_id: i32, weapon_grade: i32) -> server_packets::AttackHit {
        server_packets::AttackHit {
            target_object_id,
            damage: self.damage,
            miss: self.miss,
            crit: self.crit,
            blocked: self.shield != formulas::physical::SHIELD_NONE,
            soulshot: self.ss,
            ss_grade: if self.ss { weapon_grade } else { 0 },
        }
    }
}

/// Rolls one hit against the target. `half_damage` is for the two hits of a dual weapon.
fn roll_hit(
    world: &mut World,
    swing: &Swing,
    target_oid: i32,
    target: &Combatant,
    half_damage: bool,
) -> RolledHit {
    let Swing {
        attacker_oid,
        attacker,
        has_soulshot,
        ..
    } = *swing;
    let position = super::normal_hit_position_of(world, attacker_oid, target_oid);
    let hit_chance_percent = formulas::physical::hit_chance_percent(
        attacker.accuracy,
        target.evasion,
        helpers::is_playable(world, attacker_oid) && helpers::is_playable(world, target_oid),
        position,
        target.z - attacker.z,
    );
    let hit_roll = world.roll(1000);
    let miss = !formulas::physical::is_hit(hit_chance_percent, hit_roll);
    if miss {
        return RolledHit {
            miss,
            crit: false,
            damage: 0,
            ss: false,
            shield: formulas::physical::SHIELD_NONE,
        };
    }
    // The critical comes before the shield. As on official C4 a shield blocks a critical or
    // a bow shot three times as often.
    let crit = super::roll_crit(world, attacker_oid, target_oid, None);
    let weapon_type = super::ranged::equipped_weapon_type(world, attacker_oid);
    let bow = weapon_type == Some(WeaponType::Bow);
    let shield = super::roll_shield(
        world,
        attacker_oid,
        target_oid,
        false,
        formulas::physical::ShieldAttack::AutoAttack { bow, crit },
    );
    let mut damage =
        super::normal_hit_damage(world, attacker_oid, target_oid, shield, crit, has_soulshot);
    let breaks_gates = matches!(weapon_type, Some(WeaponType::Blunt | WeaponType::Pole));
    if breaks_gates && is_door(world, target_oid) {
        damage *= GATE_BREAKER_DAMAGE_FACTOR;
    }
    let damage = damage as i32;
    let damage = if half_damage { damage / 2 } else { damage };
    RolledHit {
        miss,
        crit,
        damage,
        ss: has_soulshot,
        shield,
    }
}

/// What many normal attacks of one creature on another come to.
pub(crate) struct AttackForecast {
    pub miss_percent: f64,
    pub critical_percent: f64,
    pub shield_percent: f64,
    pub damage_per_second: f64,
}

/// Rolls many attacks with the normal rules, without hitting anybody. A dual weapon counts
/// as its two hits.
pub(crate) fn forecast_attacks(
    world: &mut World,
    attacker_oid: i32,
    target_oid: i32,
) -> Option<AttackForecast> {
    const ROLLS: u32 = 10_000;
    let attacker = combatant(world, attacker_oid)?;
    let target = combatant(world, target_oid)?;
    let weapon_type = super::ranged::equipped_weapon_type(world, attacker_oid).unwrap_or_default();
    let swing = Swing {
        attacker_oid,
        attacker: &attacker,
        is_dual: formulas::timing::is_dual(weapon_type),
        has_soulshot: false,
    };
    let (mut misses, mut criticals, mut blocks, mut damage) = (0, 0, 0, 0.0);
    for _ in 0..ROLLS {
        // Two half hits are one full hit.
        let hit = roll_hit(world, &swing, target_oid, &target, false);
        misses += u32::from(hit.miss);
        criticals += u32::from(hit.crit);
        blocks += u32::from(hit.shield != formulas::physical::SHIELD_NONE);
        damage += f64::from(hit.damage);
    }
    let percent = |count: u32| f64::from(count) * 100.0 / f64::from(ROLLS);
    let swing_ms = formulas::timing::calculate_time_between_attacks(attacker.p_atk_spd);
    let swings_per_second = 1000.0 / f64::from(swing_ms.max(1));
    Some(AttackForecast {
        miss_percent: percent(misses),
        critical_percent: percent(criticals),
        shield_percent: percent(blocks),
        damage_per_second: damage / f64::from(ROLLS) * swings_per_second,
    })
}

/// The other targets of a polearm swing.
///
/// A polearm hits 6 targets, or 11 or 16 with Polearm Mastery (216), the main target
/// included, as in aCis. The others must be alive, attackable without Ctrl, outside peace
/// zones, inside the weapon's attack radius (66), and inside its angle: 120 means 60
/// degrees to each side of the attacker's heading.
///
/// Focus Attack (317) hits only one target, with more accuracy and critical damage.
fn sweep_targets(world: &World, attacker_oid: i32, main_target: i32, weapon_id: i32) -> Vec<i32> {
    if world.data.item_data.weapon_type(weapon_id) != WeaponType::Pole {
        return Vec::new();
    }
    let max_targets = helpers::stat_add(
        world,
        attacker_oid,
        crate::model::stats::Stat::AttackCountMax,
    ) as i32;
    if max_targets <= 1 {
        return Vec::new();
    }
    // Focus Attack: only the main target is hit.
    if world
        .objects
        .get_component::<crate::model::components::stats::StatModifiers>(&attacker_oid)
        .map(|m| {
            crate::model::stat_finalize::finalize(
                m,
                crate::model::stats::Stat::PhysicalPolearmTargetSingle,
                0.0,
            )
        })
        .unwrap_or(0.0)
        > 0.0
    {
        return Vec::new();
    }
    let Some(template) = world.data.item_data.get(weapon_id) else {
        return Vec::new();
    };
    let (radius, angle) = (template.attack_radius, template.attack_angle);
    if radius <= 0 || angle <= 0 {
        return Vec::new();
    }
    let Some(origin) = maybe_position(world, attacker_oid) else {
        return Vec::new();
    };
    let Some(region) = position::region_cell_of(world, attacker_oid) else {
        return Vec::new();
    };
    let heading_deg = origin.heading as f64 * 360.0 / 65536.0;

    let mut out = Vec::new();
    let mut room = max_targets - 1; // the main target already used one
    let attacker_is_playable = helpers::is_playable(world, attacker_oid);
    let mut candidates = world.npcs_visible_from(region);
    if attacker_is_playable {
        candidates.extend(world.players_visible_from(region));
    }
    let attacker_instance = helpers::instance_of(world, attacker_oid);
    for candidate in candidates {
        if room <= 0 {
            break;
        }
        if candidate == main_target || candidate == attacker_oid {
            continue;
        }
        if vitals_of(world, candidate).is_none()
            || crate::game_loop::client::actions::is_alike_dead(world, candidate)
        {
            continue;
        }
        // A monster never hits other players with its swing.
        let attackable = if attacker_is_playable {
            helpers::instance_of(world, candidate) == attacker_instance
                && super::target::is_auto_attackable(world, attacker_oid, candidate)
                && !crate::game_loop::space::zones::peace_zone_forbids_attack(
                    world,
                    attacker_oid,
                    candidate,
                )
        } else {
            npc::npc_template(world, candidate).is_some_and(|t| t.is_auto_attackable())
        };
        if !attackable {
            continue;
        }
        let Some(pos) = maybe_position(world, candidate) else {
            continue;
        };
        let (dx, dy) = ((pos.x - origin.x) as f64, (pos.y - origin.y) as f64);
        if (dx * dx + dy * dy).sqrt() > radius as f64 {
            continue;
        }
        let direction = dy.atan2(dx).to_degrees();
        let angle_off_heading =
            crate::model::movement::angle_between_degrees(direction, heading_deg);
        if angle_off_heading > f64::from(angle) / 2.0 {
            continue;
        }
        out.push(candidate);
        room -= 1;
    }
    out
}

/// Stops a swing that has started, so that it does no damage. A scheduled hit cannot be
/// cancelled. Instead the number of the swing changes, and the old hit is ignored when its
/// time comes.
pub(crate) fn abort_attack(world: &mut World, object_id: i32) {
    if let Some(st) = world.objects.get_component_mut::<AttackState>(&object_id) {
        st.swing_seq = st.swing_seq.wrapping_add(1);
    }
}

pub(crate) fn handle_attack_hit(
    world: &mut World,
    attacker: i32,
    target: i32,
    damage: i32,
    miss: bool,
    crit: bool,
    swing_seq: u64,
) {
    // The swing was aborted, for example by a stun.
    if world
        .objects
        .get_component::<AttackState>(&attacker)
        .is_some_and(|st| st.swing_seq != swing_seq)
    {
        return;
    }
    // The attacker died during the swing.
    let attacker_alive = vitals_of(world, attacker).map(|v| !v.dead);
    if attacker_alive != Some(true) {
        return;
    }
    if super::target_is_dead(world, target) {
        return;
    }

    // An arrow misses a target that went behind something since the shot.
    let is_ranged =
        super::ranged::equipped_weapon_type(world, attacker).is_some_and(super::ranged::is_ranged);
    let is_hidden = is_ranged && !can_see(world, attacker, target);
    if miss || is_hidden {
        if let Some(client_id) = helpers::client_for_player(world, attacker) {
            helpers::send_sm_bare_to_client(world, client_id, sm_ids::YOU_HAVE_MISSED);
        }
        if let Some(client_id) = helpers::client_for_player(world, target) {
            let attacker_name = attacker_display_name(world, attacker);
            helpers::send_to_client(
                world,
                client_id,
                server_packets::system_message_with(
                    sm_ids::YOU_HAVE_AVOIDED_S1_S_ATTACK,
                    &[attacker_name],
                ),
            );
            refresh_attack_stance(world, target);
        } else if crate::game_loop::servitor::owner_of(world, target).is_some() {
            refresh_attack_stance(world, target);
        }
        return;
    }
    let damage = (f64::from(damage)
        * crate::game_loop::combat::pvp::noble_damage_factor(world, attacker, target))
        as i32;

    if let Some(client_id) = helpers::client_for_player(world, attacker) {
        if crit {
            helpers::send_sm_bare_to_client(world, client_id, sm_ids::CRITICAL_HIT);
        }
        if attacker != target {
            helpers::send_sm_to_client(
                world,
                client_id,
                sm_ids::YOU_HIT_FOR_S1_DAMAGE,
                &[SmParam::Int(damage)],
            );
        }
    }
    super::summon_messages::tell_owner_of_hit_given(world, attacker, target, damage, crit);

    spend_soulshot_of_swing(world, attacker);

    if is_door(world, target) {
        // It checks the siege again, since it can end during the swing.
        apply_door_damage(world, attacker, target, damage);
        return;
    }

    if damage > 0 {
        crate::game_loop::items::cursed_weapon::empty_cp_on_hit(world, attacker, target);
    }

    // A normal attack can also be reflected and drain HP.
    apply_attack_damage(world, attacker, target, damage as f64, false, None);

    // The skills that an augmentation casts on a normal or a critical hit.
    crate::game_loop::skills::effects::fire_option_attack_triggers(world, attacker, target, crit);
    if crit {
        crate::game_loop::items::item_skills::cast_weapon_skill_on_critical(
            world, attacker, target,
        );
    }
}

/// The name of the attacker in the damage messages of the victim.
pub(crate) fn attacker_display_name(world: &World, attacker: i32) -> SmParam {
    if let Some(p) = world
        .objects
        .get_component::<crate::model::Player>(&attacker)
    {
        SmParam::PlayerName(p.name.clone())
    } else if let Some(t) = npc::npc_template(world, attacker) {
        SmParam::NpcName(t.id)
    } else {
        SmParam::Text(String::new())
    }
}
