//! The start of a cast, and the end that every cast goes through.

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
        let count = i64::from(skill.item_consume_count);
        if inventory::take_items(world, client_id, object_id, skill.item_consume_id, count) {
            inventory::tell_items_are_gone(world, object_id, skill.item_consume_id, count);
        }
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

/// Starts a cast after all checks have passed: stops the caster, turns them to the target,
/// takes the first part of the MP and the item, and schedules the launch.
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
    // This is read before new shots are charged below, so a shot only speeds up the next
    // cast.
    let spiritshot_charged = player.is_charged_shot(crate::model::ShotType::Spiritshots)
        || player.is_charged_shot(crate::model::ShotType::BlessedSpiritshots);
    let (hit_ms, cancel_ms, cool_ms) =
        formulas::timing::calc_cast_times(combat, skill, spiritshot_charged);
    let displayed_cast_time = hit_ms + cancel_ms;

    // The shots are charged before the cast, so that they count for its effects.
    crate::game_loop::skills::shots::recharge_skill_shots(world, object_id, skill);

    let reuse_ms = if let CastOrigin::Item { .. } = origin {
        set_item_skill_reuse(world, object_id, skill)
    } else {
        set_skill_reuse(world, object_id, skill)
    };

    take_skill_reagent(world, client_id, object_id, skill);

    // A high-level player who helps a party fight a low-level raid boss is cursed. The
    // skill itself still works.
    crate::game_loop::raid_curse::on_skill_cast_near_raid(world, object_id);

    // A new cast drops whatever was queued.
    world.objects.remove_component::<QueuedAction>(&object_id);

    // Stops the caster for everyone who sees them. The walk is not continued after the
    // cast.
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
            crate::model::skill::effects::SkillEffect::TakeCastle
        )
    }) {
        crate::game_loop::siege::announce_engraving_started(world, object_id);
    }

    // Some effects act at the start, after the costs have been paid.
    if !skill.start_effects.is_empty() {
        crate::game_loop::skills::effects::ct0::apply_start_effects(
            world,
            object_id,
            target_oid,
            skill,
            hit_ms + cancel_ms + cool_ms,
        );
    }

    // Schedules the first tick of a channeled skill. Each tick schedules the next one while
    // the cast is running.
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

/// Marks the creature as casting and schedules the launch after `hit_ms`. Players and NPCs
/// both use it, but they compute the cast time differently.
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

/// Ends a cast, however it ended, and then does what waited behind it, such as a queued
/// skill or a walk.
pub(crate) fn stop_casting(world: &mut World, object_id: i32) {
    world.objects.remove_component::<Casting>(&object_id);
    stop_channelizing(world, object_id);
    run_queued_action(world, object_id);
}
