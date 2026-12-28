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
use crate::model::movement::get_position;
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

/// Port of `Creature.doAutoAttack` + `generateAttackTargetData`/`generateHit`
/// shared by players and NPCs: roll the hits now, broadcast `Attack`, land them
/// later via the scheduler. A siege gate is hit like a creature, but it cannot
/// dodge and has no shield.
pub(crate) fn do_auto_attack(world: &mut World, attacker_oid: i32, target_oid: i32) {
    let Some(attacker) = combatant(world, attacker_oid) else {
        return;
    };
    let Some(target) = combatant(world, target_oid) else {
        return;
    };
    if attacker.dead || target.dead {
        return;
    }
    // `doAutoAttack`: `if (isAttackDisabled() && !isSummon()) return;` —
    // `isDisabled()` is a stun/sleep/paralyze (`hasBlockActions()`) or the
    // physical-attack mute. `AttackRequest` already refuses a *new* attack;
    // this stops a loop that was running when the stun landed from swinging
    // straight through it. The intent stays, so the loop resumes when the
    // stun ends, as Java's ATTACK intention does.
    let is_summon = world
        .objects
        .has_component::<crate::model::components::summons::ServitorOf>(&attacker_oid)
        || world
            .objects
            .has_component::<crate::model::components::summons::PetOf>(&attacker_oid);
    if !is_summon
        && (crate::game_loop::abnormal::is_blocked_from_actions(world, attacker_oid)
            || crate::game_loop::abnormal::is_physical_attack_muted(world, attacker_oid))
    {
        return;
    }

    // Either side may have entered a peace zone since the attack started, so
    // every swing checks it. This ends the attack, as `setIntentionActive()`
    // does.
    if crate::game_loop::space::zones::peace_zone_forbids_attack(world, attacker_oid, target_oid) {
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
        return;
    }

    // GeoData LOS check (`doAutoAttack`).
    if !can_see(world, attacker_oid, target_oid) {
        if let Some(client_id) = helpers::client_for_player(world, attacker_oid) {
            crate::game_loop::helpers::send_sm_and_action_failed(
                world,
                client_id,
                sm_ids::CANNOT_SEE_TARGET,
                &[],
            );
        }
        world.objects.remove_component::<Intent>(&attacker_oid);
        return;
    }

    let time_atk = formulas::timing::calculate_time_between_attacks(attacker.p_atk_spd);
    // Ranged weapons run Java's `doAttack` BOW/CROSSBOW gate before the swing:
    // reload delay, ammunition, MP.
    let weapon_type = super::ranged::equipped_weapon_type(world, attacker_oid).unwrap_or_default();
    let mut next_attack_ms = time_atk;
    if super::ranged::is_ranged(weapon_type) {
        match super::ranged::prepare_ranged_shot(world, attacker_oid, weapon_type, time_atk) {
            Ok(shot_ms) => next_attack_ms = shot_ms,
            Err(why) => {
                super::ranged::report_refusal(world, attacker_oid, why);
                return;
            }
        }
    }
    let is_dual = formulas::timing::is_dual(weapon_type);
    let hit_delays_ms = hit_delays_ms(world, attacker_oid, weapon_type, time_atk);

    // Face the target (Java `setHeading(calculateHeadingFrom(...))`).
    let heading = movement::calculate_heading(
        (target.x - attacker.x) as f64,
        (target.y - attacker.y) as f64,
    );
    if let Some(pos) = world.objects.get_component_mut::<Position>(&attacker_oid) {
        pos.heading = heading;
    }

    // Java `doAttack`: "Always try to charge soulshots" before the swing —
    // the auto-use toggle re-charges the physical shot if the player set one.
    if is_npc_oid(attacker_oid) {
        // A **summon** charges from its owner's Beast shots (Java
        // `Summon.rechargeShots`); a plain monster has no owner and no-ops.
        crate::game_loop::servitor::recharge_shots(world, attacker_oid, true);
    } else if !world
        .objects
        .get_component::<crate::model::Player>(&attacker_oid)
        .is_some_and(|p| p.is_charged_shot(crate::model::ShotType::Soulshots))
    {
        crate::game_loop::items::recharge_shots(world, attacker_oid, true, false, false);
    }

    // `generateAttackTargetData` — one swing can carry several hits, and a
    // **dual** weapon rolls the whole ladder twice (miss, shield, crit,
    // damage), each hit at half damage. A charged soulshot boosts every hit of
    // the swing.
    let weapon_id = world
        .objects
        .get_component::<crate::model::inventory::Inventory>(&attacker_oid)
        .map(|inv| inv.paperdoll_item_id(crate::model::inventory::PaperdollSlot::RHand))
        .unwrap_or(0);
    let has_soulshot = is_soulshot_charged(world, attacker_oid);

    let mut rolled: Vec<RolledHit> = Vec::new();
    for _ in 0..if is_dual { 2 } else { 1 } {
        rolled.push(generate_hit(
            world,
            attacker_oid,
            &attacker,
            target_oid,
            &target,
            is_dual,
            has_soulshot,
        ));
    }

    // `Hit.getGrade()`: the equipped weapon's crystal-grade ordinal.
    let weapon_grade = world
        .data
        .item_data
        .get(weapon_id)
        .map(|t| t.crystal_type.level())
        .unwrap_or(0);

    let mut hits: Vec<server_packets::AttackHit> = rolled
        .iter()
        .map(|hit| hit.to_packet(target_oid, weapon_grade))
        .collect();
    // Java rolls a fresh `generateHit` for every swept target: its own miss,
    // crit, shield and damage against its own defences.
    for extra in sweep_targets(world, attacker_oid, target_oid, weapon_id) {
        let Some(extra_target) = combatant(world, extra) else {
            continue;
        };
        let hit = generate_hit(
            world,
            attacker_oid,
            &attacker,
            extra,
            &extra_target,
            false,
            has_soulshot,
        );
        hits.push(hit.to_packet(extra, weapon_grade));
    }

    let now = world.tick;
    // Anything that swings needs the component: it carries both the swing
    // period and the counter an abort invalidates the pending hit with, and a
    // creature that acquired one only lazily could not be aborted mid-swing.
    if !world.objects.has_component::<AttackState>(&attacker_oid) {
        world
            .objects
            .add_components(&attacker_oid, AttackState::default());
    }
    if let Some(st) = world
        .objects
        .get_component_mut::<AttackState>(&attacker_oid)
    {
        st.attack_end_tick = now + ms_to_ticks(time_atk);
        st.has_soulshot_to_spend = has_soulshot;
    }
    // Stamped onto every hit of this swing so an abort can invalidate them.
    let swing_seq = world
        .objects
        .get_component::<AttackState>(&attacker_oid)
        .map_or(0, |st| st.swing_seq);
    for (index, hit) in hits.iter().enumerate() {
        let delay_ms = if is_dual && index == 1 {
            hit_delays_ms.last
        } else {
            hit_delays_ms.first
        };
        world.scheduler.schedule(
            now + ms_to_ticks(delay_ms),
            ScheduledTask::AttackHit {
                swing_seq,
                attacker: attacker_oid,
                target: hit.target_object_id,
                damage: hit.damage,
                miss: hit.miss,
                crit: hit.crit,
            },
        );
    }
    // Swing-end hook (Java's `EVT_READY_TO_ACT` schedule in `doAttack`).
    // Players: fire the action the swing held back, if any. NPCs: re-run the AI
    // think at the swing's end so it re-swings at the weapon's attack rate
    // instead of stalling until the coarse 1 s `AttackableAI` tick — the fix for
    // the "attack, pause a second, attack again" stutter (siege guards & mobs).
    // An archer thinks again when his bow is reloaded.
    if !is_npc_oid(attacker_oid) {
        world.scheduler.schedule(
            now + ms_to_ticks(time_atk),
            ScheduledTask::AttackFinish {
                object_id: attacker_oid,
            },
        );
    } else {
        world.scheduler.schedule(
            now + ms_to_ticks(next_attack_ms),
            ScheduledTask::NpcAttackReady {
                npc_oid: attacker_oid,
            },
        );
    }

    // Broadcast the swing (all of its hits in one packet).
    let pkt = server_packets::attack(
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
        broadcast::broadcast_near_region_in(
            world,
            region,
            helpers::instance_of(world, attacker_oid),
            &pkt,
        );
    } else {
        broadcast::broadcast_including_self(world, attacker_oid, &pkt);
    }

    // `Creature.doAttack` tail: outside a PVP zone, and not self-targeting, the
    // attacker enters stance and flags against a player target.
    //
    // Java hangs both off `getActingPlayer()`, which is **not** the same as
    // "the attacker is a player": a summon's acting player is its owner, so a
    // pet's swing flags and stances the *owner*. This block used to live in the
    // player-only `else` above, so a summon attacking a player flagged nobody —
    // a player could attack through their pet and never go purple, leaving the
    // victim unable to retaliate without taking the karma.
    //
    // A plain monster resolves to itself, is not a player, and so still flags
    // nobody.
    let actor = crate::game_loop::combat::pvp::acting_player(world, attacker_oid);
    if world.objects.has_component::<crate::model::Player>(&actor) {
        refresh_attack_stance(world, actor);
        for hit in &hits {
            crate::game_loop::combat::pvp::update_pvp_status_target(
                world,
                actor,
                hit.target_object_id,
            );
        }
    }
}

/// When the blows of one swing land. Only a pair of weapons strikes twice; for
/// any other weapon both times are the same.
struct HitDelaysMs {
    first: i32,
    last: i32,
}

/// A player's blow lands at a fixed part of the swing for his kind of weapon. A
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

/// The first blow of a charged swing that lands spends the soulshot. A swing
/// that misses or is aborted keeps it (official C4).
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

/// One rolled hit of a swing (Java `Hit`).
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

/// Java `generateHit`: miss, then crit, shield and damage against `target`.
/// `half_damage` halves the damage (each hit of a dual weapon's pair).
fn generate_hit(
    world: &mut World,
    attacker_oid: i32,
    attacker: &Combatant,
    target_oid: i32,
    target: &Combatant,
    half_damage: bool,
    has_soulshot: bool,
) -> RolledHit {
    let position = get_position(attacker.x, attacker.y, target.x, target.y, target.heading);
    let condition = world.data.hit_condition_bonus.condition_bonus(
        attacker.z,
        target.z,
        position,
        // `World::now_millis` rather than the free function: the night flag is
        // a decision the client can observe, and tests pin the clock with it.
        crate::game_loop::upkeep::game_time::is_night_at(world.now_millis()),
    );
    let miss_roll = world.roll(1000);
    let miss =
        formulas::physical::calc_hit_miss(attacker.accuracy, target.evasion, condition, miss_roll);
    if miss {
        return RolledHit {
            miss,
            crit: false,
            damage: 0,
            ss: false,
            shield: formulas::physical::SHIELD_NONE,
        };
    }
    // CT_0 `generateHit`: crit first, then the shield roll (official C4 rates:
    // a crit or a bow shot is blocked three times as often), then
    // `calcPhysDam(…, null, shld, crit, ss)`.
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
    let mut damage = super::calc_phys_dam(
        world,
        attacker_oid,
        target_oid,
        None,
        shield,
        crit,
        has_soulshot,
    );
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

/// The polearm sweep's extra targets — Java's `ATTACK_COUNT_MAX` loop in
/// `generateAttackTargetData`.
///
/// Returns nothing at all unless the attacker's `ATTACK_COUNT_MAX` exceeds 1,
/// which on this dist means Polearm Mastery 216 (`HitNumber` 5). Candidates
/// must be alive, attackable without Ctrl, outside peace zones, inside the
/// **weapon's** attack radius (66
/// for a polearm, 40 for most others) and within its attack angle of the
/// attacker's heading (120° for both — a weapon that declares no
/// `damage_range` falls back to angle 0, which selects nothing).
///
/// Java also skips the sweep when `PHYSICAL_POLEARM_TARGET_SINGLE > 0` — Focus
/// Attack (317), a toggle that trades the sweep for accuracy and crit damage.
/// Its two stat halves landed long before the sweep gate did, so until G34 S4
/// the toggle was a pure bonus with no cost.
fn sweep_targets(world: &World, attacker_oid: i32, main_target: i32, weapon_id: i32) -> Vec<i32> {
    let max_targets = helpers::stat_add(
        world,
        attacker_oid,
        crate::model::stats::Stat::AttackCountMax,
    ) as i32
        + 1; // the base 1 target
    if max_targets <= 1 {
        return Vec::new();
    }
    // Focus Attack: give up the sweep entirely.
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
        // Only auto-attackable creatures are swept up (Java `isAutoAttackable`).
        // A monster sweeps by template, never a player.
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
        // `Math.abs(calculateDirectionTo(obj) - headingAngle) > angle` → skip.
        let direction = dy.atan2(dx).to_degrees();
        if crate::model::movement::angle_between_degrees(direction, heading_deg) > angle as f64 {
            continue;
        }
        out.push(candidate);
        room -= 1;
    }
    out
}

/// `ScheduledTask::AttackHit` — `onHitTimeNotDual` + `onHitTarget`: the swing
/// lands (or misses).
/// Java `Creature.abortAttack()` — the swing already in flight never lands.
///
/// Java cancels the scheduled hit through its task handle. The port's
/// scheduler cannot cancel, so this bumps the attacker's swing counter and the
/// stale hit is dropped when it fires (see `AttackState::swing_seq`). The
/// observable behaviour is the same: no damage, no hit packet, no aggro.
///
/// A creature with no `AttackState` has never swung, so there is nothing to
/// abort — the miss is not silent, it is vacuous.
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
    // Java `abortAttack()` cancels the scheduled hit; the port drops it here
    // instead, because a heap-backed scheduler has no cancel handle. A stale
    // seq means the swing was aborted after this hit was queued — by a stun,
    // a paralyze, or anything else that calls `abort_attack`.
    if world
        .objects
        .get_component::<AttackState>(&attacker)
        .is_some_and(|st| st.swing_seq != swing_seq)
    {
        return;
    }
    // Attacker died mid-swing → EVT_CANCEL (nothing lands).
    let attacker_alive = vitals_of(world, attacker).map(|v| !v.dead);
    if attacker_alive != Some(true) {
        return;
    }
    // Target dead/gone → skipped (Java's per-hit target check).
    if super::target_is_dead(world, target) {
        return;
    }

    // An arrow misses a target that went behind something since the shot.
    let is_ranged = super::ranged::equipped_weapon_type(world, attacker)
        .is_some_and(super::ranged::is_ranged);
    let is_hidden = is_ranged && !can_see(world, attacker, target);
    if miss || is_hidden {
        // CT_0 `Player.sendDamageMessage(miss)` — `YOU_HAVE_MISSED` to the
        // attacker — and `Creature.sendDamageMessage`'s target half:
        // `YOU_HAVE_AVOIDED_S1_S_ATTACK` naming the attacker.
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
        }
        return;
    }

    // CT_0 `Player.sendDamageMessage`: `CRITICAL_HIT` on a crit, then
    // `YOU_HIT_FOR_S1_DAMAGE`.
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

    spend_soulshot_of_swing(world, attacker);

    if is_door(world, target) {
        // It checks the siege again, since it can end during the swing.
        apply_door_damage(world, attacker, target, damage);
        return;
    }

    if damage > 0 {
        crate::game_loop::items::cursed_weapon::empty_cp_on_hit(world, attacker, target);
    }

    // The auto-attack path is `doAttack` proper: vampiric absorb + reflect ride
    // along (`skill_magic = None` — there is no skill).
    apply_attack_damage(world, attacker, target, damage as f64, false, None);

    // Java `OnCreatureDamageDealt` — the event `TriggerSkillByAttack` listens
    // on. Fired after the damage lands, and only for a *normal* attack (this
    // is the autoattack path; `allowSkillAttack` defaults to false, so skill
    // hits would be rejected anyway).
    crate::game_loop::skills::effects::fire_attack_triggers(world, attacker, target, damage, crit);
    // The augment-option procs ride the same event (Java runs both loops in
    // `onHitTarget`): `ATTACK` on a normal hit, `CRITICAL` on a crit.
    crate::game_loop::skills::effects::fire_option_attack_triggers(world, attacker, target, crit);
    if crit {
        crate::game_loop::items::item_skills::cast_weapon_skill_on_critical(
            world, attacker, target,
        );
    }
}

/// How an attacker shows up in the *victim's* damage messages ($c2).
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
