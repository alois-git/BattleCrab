//! Phase 0: `SkillCaster.startCasting` — and `stop_casting`, where every
//! cast-stop path funnels.

use super::set_item_skill_reuse;
use super::set_skill_reuse;
use super::stop_channelizing;
use super::target_state;
use crate::game_loop::character::inventory;
use crate::game_loop::combat::run_queued_action;
use crate::game_loop::helpers;
use crate::game_loop::net::broadcast;
use crate::game_loop::space::position;
use crate::model::Player;
use crate::model::PlayerIntent;
use crate::model::components::combat::Casting;
use crate::model::components::combat::Intent;
use crate::model::components::combat::QueuedAction;
use crate::model::components::space::Position;
use crate::model::components::stats::Vitals;
use crate::model::formulas;
use crate::model::skill::NextAction;
use crate::model::skill::Skill;
use crate::model::skill::target::OperateType;
use crate::network::server_packets;
use crate::scheduler::ScheduledTask;
use crate::scheduler::ms_to_ticks;
use crate::world::World;
/// Whether the player holds the item that this skill uses up. A skill that uses
/// up nothing always passes.
pub(crate) fn has_skill_reagent(world: &World, object_id: i32, skill: &Skill) -> bool {
    skill.item_consume_id <= 0
        || skill.item_consume_count <= 0
        || world
            .objects
            .get_component::<crate::model::inventory::Inventory>(&object_id)
            .is_some_and(|inventory| {
                inventory.count_of(skill.item_consume_id) >= i64::from(skill.item_consume_count)
            })
}

/// Takes the item that this skill uses up, also when the skill comes from that
/// same item. The item handler only takes items whose skill uses up nothing, so
/// nothing is paid twice.
pub(crate) fn take_skill_reagent(world: &mut World, client_id: u32, object_id: i32, skill: &Skill) {
    if skill.item_consume_id > 0 && skill.item_consume_count > 0 {
        inventory::take_items(
            world,
            client_id,
            object_id,
            skill.item_consume_id,
            i64::from(skill.item_consume_count),
        );
    }
}

/// Where a player's cast comes from.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum CastOrigin {
    Skill,
    /// A skill used with Ctrl.
    ForcedSkill,
    /// The skill of an item, for example a scroll.
    Item {
        item_object_id: i32,
    },
}

/// Port of `SkillCaster.startCasting` (phase 0). Narrowing: no `MAGIC_REUSE_RATE` stat (reuse = the skill's `reuseDelay`), no fame/
/// clan-rep consumes (item reagents ARE consumed — see below), no
/// `stopEffectsOnAction`. Facing the target is a server-side heading change
/// only: CT_0's `MoveToPawn` cosmetic is gated on `!isCastingNow()`, which is
/// already true by then (`addSkillCaster` runs first), so it never fires.
pub(crate) fn start_casting(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    skill: &Skill,
    target_oid: i32,
    origin: CastOrigin,
) {
    use server_packets::{SmParam, sm_ids};

    crate::game_loop::skills::effects::end_fake_death_protection(world, object_id);
    let Some(player) = world.objects.get_component::<Player>(&object_id) else {
        return;
    };
    let Some(combat) = world
        .objects
        .get_component::<crate::model::components::stats::CombatStats>(&object_id)
    else {
        return;
    };
    // Java reads the flag *before* `rechargeShots` below, so a cast that charges its own shot
    // only speeds up from the **next** one — which is where this read sits.
    let spiritshot_charged = player.is_charged_shot(crate::model::ShotType::Spiritshots)
        || player.is_charged_shot(crate::model::ShotType::BlessedSpiritshots);
    let (hit_ms, cancel_ms, cool_ms) =
        formulas::timing::calc_cast_times(combat, skill, spiritshot_charged);
    let displayed_cast_time = hit_ms + cancel_ms;

    // `SkillCaster`: recharge shots before the cast so the shot bonus is
    // in effect when the effects land (`rechargeShots(useSoulShot, useSpiritShot)`).
    crate::game_loop::skills::shots::recharge_skill_shots(world, object_id, skill);

    // Register the reuse (skipped when trivially short, like Java's `> 10`),
    // under the shared group id when the skill has one.
    let reuse_ms = if let CastOrigin::Item { .. } = origin {
        set_item_skill_reuse(world, object_id, skill)
    } else {
        set_skill_reuse(world, object_id, skill)
    };

    take_skill_reagent(world, client_id, object_id, skill);

    // The post-cast raid-curse scan (Java runs it at the tail of the cast, so
    // the skill itself goes off first). Catches a high-level player *helping*
    // a low-level raid party from outside the fight, which the damage-side
    // check never sees.
    crate::game_loop::raid_curse::on_skill_cast_near_raid(world, object_id, skill.is_bad());

    // A new cast wipes the queue slot — Java clears `_queuedSkill` on every
    // successful `useMagic`, `changeIntention` drops `_nextIntention` for
    // offensive skills, and `setIntention(CAST)` cancels a pending equip.
    world.objects.remove_component::<QueuedAction>(&object_id);

    // Stop movement (`clientStopMoving`) — the client freezes on its own; the
    // broadcast pins the position for everyone else. The interrupted manual
    // move is NOT resumed: `PlayerAI.changeIntention` does save the MOVE_TO
    // as `_nextIntention` when a good-skill CAST comes in, but
    // `startCasting` immediately follows with `setIntention(IDLE)`, whose
    // `changeIntention(IDLE)` wipes `_nextIntention` ("Also replace other
    // intentions with idle. (Mainly done for AI_INTENTION_MOVE_TO)").
    position::stop_movement(world, object_id);
    // Every cast ends the auto-attack, as on official C4. A skill whose next
    // action is an attack starts it again when the cast ends.
    let is_attacking = matches!(
        world.objects.get_component::<Intent>(&object_id),
        Some(Intent(PlayerIntent::Attack { .. }))
    );
    if is_attacking {
        world.objects.remove_component::<Intent>(&object_id);
    }

    // Face the target (Java: `setHeading`; no packet).
    if target_oid != object_id {
        let Some((tx, ty, _, _)) = target_state(world, target_oid) else {
            return;
        };
        let heading = {
            let Some(pos) = world.objects.get_component::<Position>(&object_id) else {
                return;
            };
            crate::model::movement::calculate_heading((tx - pos.x) as f64, (ty - pos.y) as f64)
        };
        if let Some(pos) = world.objects.get_component_mut::<Position>(&object_id) {
            pos.heading = heading;
        }
    }

    // Initial MP consume + StatusUpdate (re-checked here in Java too).
    let mut mp_update = None;
    if skill.mp_initial_consume > 0 {
        let Some(vitals) = world.objects.get_component_mut::<Vitals>(&object_id) else {
            return;
        };
        if vitals.cur_mp < skill.mp_initial_consume as f64 {
            helpers::send_sm_and_action_failed(world, client_id, sm_ids::NOT_ENOUGH_MP, &[]);
            return;
        }
        vitals.cur_mp -= skill.mp_initial_consume as f64;
        mp_update = Some(vitals.cur_mp as i32);
    }
    if let Some(mp) = mp_update {
        helpers::send_to_client(
            world,
            client_id,
            server_packets::status_update(
                object_id,
                &[(server_packets::status_update_type::CUR_MP, mp)],
            ),
        );
        crate::game_loop::party::notify_party_vitals(world, object_id);
    }

    // Broadcast the cast start, then the caster-only YOU_USE_S1 + cast bar.
    {
        let Some((tx, ty, tz, _)) = target_state(world, target_oid) else {
            return;
        };
        let caster = &world
            .objects
            .get_component::<Player>(&object_id)
            .expect("player");
        let Some(caster_pos) = world.objects.get_component::<Position>(&object_id) else {
            return;
        };
        broadcast::broadcast_including_self(
            world,
            object_id,
            &server_packets::magic_skill_use(
                caster,
                caster_pos,
                (target_oid, tx, ty, tz),
                skill.id,
                skill.level,
                displayed_cast_time,
                reuse_ms,
            ),
        );
    }
    // CT_0: skill 2046 (pet summoning) says "Summoning your pet." instead.
    if skill.id == 2046 {
        helpers::send_sm_bare_to_client(world, client_id, sm_ids::SUMMONING_YOUR_PET);
    } else {
        helpers::send_sm_to_client(
            world,
            client_id,
            sm_ids::YOU_USE_S1,
            &[SmParam::SkillName {
                id: skill.id,
                level: skill.level,
            }],
        );
    }
    helpers::send_to_client(
        world,
        client_id,
        server_packets::setup_gauge(object_id, 0, displayed_cast_time),
    );

    let cast_seq = {
        let Some(player) = world.objects.get_component_mut::<Player>(&object_id) else {
            return;
        };
        player.cast_seq += 1;
        player.cast_seq
    };
    begin_cast(
        world, object_id, target_oid, skill, cast_seq, hit_ms, cancel_ms, cool_ms,
    );
    let attacks_after =
        skill.next_action == NextAction::Attack && origin != CastOrigin::ForcedSkill;
    if let Some(casting) = world.objects.get_component_mut::<Casting>(&object_id) {
        casting.0.attacks_after = attacks_after;
        if let CastOrigin::Item { item_object_id } = origin {
            casting.0.item_object_id = Some(item_object_id);
        }
    }

    if skill.effects.iter().any(|effect| {
        matches!(
            effect,
            crate::model::skill::effects::SkillEffect::TakeCastle { .. }
        )
    }) {
        crate::game_loop::siege::announce_engraving_started(world, object_id);
    }

    // `SkillCaster.startCasting`: "Trigger any skill cast start effects" —
    // the `START` scope on the primary target, after the costs are paid and
    // before the channelizer starts.
    if !skill.start_effects.is_empty() {
        crate::game_loop::skills::effects::ct0::apply_start_effects(
            world,
            object_id,
            target_oid,
            skill,
            hit_ms + cancel_ms + cool_ms,
        );
    }

    // `SkillCaster.startCasting`'s channeling hook: the `SkillChannelizer`
    // fixed-rate task — first fire after `channelingStart`, then every
    // `channelingTickInterval` (the tick handler re-schedules itself while
    // the cast lives; `stop_casting` removing `Casting` is Java's
    // `stopChanneling`, on completion and abort alike).
    if skill.operate_type == OperateType::Channeling && skill.channeling_tick_ms > 0 {
        world.scheduler.schedule(
            world.tick + ms_to_ticks(skill.channeling_start_ms),
            ScheduledTask::ChannelingTick {
                player_object_id: object_id,
                cast_seq,
            },
        );
    }
}

/// The shared arm of `SkillCaster.startCasting`, player and NPC caster alike:
/// occupy the `Casting` slot and arm the `SkillLaunch` timer `hit_ms` out.
/// Everything caster-specific stays with the callers — the cast-time formulas
/// differ deliberately (DEX/WIT for a player, raw `atkSpd/333` for an NPC),
/// and the sequence counter lives on `Player` for one and `NpcAi` for the
/// other.
#[allow(clippy::too_many_arguments)]
pub(crate) fn begin_cast(
    world: &mut World,
    caster_oid: i32,
    target_oid: i32,
    skill: &Skill,
    seq: u64,
    hit_ms: i32,
    cancel_ms: i32,
    cool_ms: i32,
) {
    world.objects.add_components(
        &caster_oid,
        Casting(crate::model::CastState {
            skill_id: skill.id,
            skill_level: skill.level,
            skill_sub_level: skill.sub_level,
            target_object_id: target_oid,
            seq,
            cancel_ms,
            cool_ms,
            ..Default::default()
        }),
    );
    world.scheduler.schedule(
        world.tick + ms_to_ticks(hit_ms),
        ScheduledTask::SkillLaunch {
            player_object_id: caster_oid,
            cast_seq: seq,
        },
    );
}

/// Every cast-stop path funnels here — Java `SkillCaster.stopCasting`: free
/// the casting slot, then fire whatever the cast held back (the queued skill
/// `useMagic` replay, or `EVT_FINISH_CASTING` → the saved MOVE_TO / pending
/// equip). The dead don't replay (guarded in `run_queued_action`; the slot is
/// also cleared in `player_do_die`).
pub(crate) fn stop_casting(world: &mut World, object_id: i32) {
    world.objects.remove_component::<Casting>(&object_id);
    // Java `stopChanneling()` runs off the same stop path.
    stop_channelizing(world, object_id);
    run_queued_action(world, object_id);
}
