//! The requests of a player to use a skill, and all checks before the cast starts.

use super::CastOrigin;
use super::check_skill_reuse;
use super::in_cast_range;
use super::known_skill_level;
use super::resolve_cast_target;
use super::set_skill_reuse;
use super::start_casting;
use super::target_state;
use crate::game_loop::helpers;
use crate::game_loop::net::broadcast;
use crate::game_loop::space::position::maybe_position;
use crate::model::components;

use crate::game_loop::skills::effects::apply_skill_effects;
use crate::model::Player;

use crate::model::skill::target::OperateType;
use crate::model::skill::target::TargetType;
use crate::network::client_packets as cp;
use crate::network::server_packets;
use crate::world::World;
/// Handles `RequestMagicSkillUse`.
pub(crate) fn handle_request_magic_skill_use(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(pkt) = cp::combat::RequestMagicSkillUse::read(body) else {
        return;
    };
    let Some(object_id) = world.player_oid(client_id) else {
        return;
    };
    // A player who casts a buff on themselves stops walking.
    let self_buff = known_skill_level(world, object_id, pkt.magic_id)
        .and_then(|level| world.data.skill_data.get(pkt.magic_id, level))
        .is_some_and(|s| s.is_continuous && !s.is_debuff && s.target_type == TargetType::Self_);
    if self_buff && !crate::game_loop::space::boats::is_in_boat(world, object_id) {
        crate::game_loop::space::position::stop_movement(world, object_id);
    }
    use_magic(
        world,
        client_id,
        object_id,
        pkt.magic_id,
        pkt.ctrl_pressed,
        pkt.shift_pressed,
    );
}

/// `RequestExMagicSkillUseGround` (0xD0:0x2F): a player casts a skill at a point on the
/// ground. The client does not turn the character for these skills, so the server does.
pub(crate) fn handle_request_magic_skill_use_ground(
    world: &mut World,
    client_id: u32,
    ex_body: &[u8],
) {
    let Some(pkt) = cp::combat::RequestExMagicSkillUseGround::read(ex_body) else {
        return;
    };
    let Some(object_id) = world.player_oid(client_id) else {
        return;
    };
    world.objects.add_components(
        &object_id,
        crate::model::components::space::GroundSkillTarget {
            x: pkt.x,
            y: pkt.y,
            z: pkt.z,
        },
    );
    if let Some(pos) = world
        .objects
        .get_component_mut::<components::space::Position>(&object_id)
    {
        pos.heading = crate::model::movement::calculate_heading(
            (pkt.x - pos.x) as f64,
            (pkt.y - pos.y) as f64,
        );
    }
    if let Some(pos) = maybe_position(world, object_id) {
        // The client of the caster has already turned the character.
        broadcast::broadcast_to_others(
            world,
            object_id,
            &server_packets::validate_location(object_id, pos.x, pos.y, pos.z, pos.heading),
        );
    }
    use_magic(
        world,
        client_id,
        object_id,
        pkt.skill_id,
        pkt.ctrl_pressed,
        pkt.shift_pressed,
    );
}

/// A player wants to use a skill, by a click or from the queue: checks everything and
/// starts the cast.
pub(crate) fn use_magic(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    magic_id: i32,
    ctrl: bool,
    shift: bool,
) {
    use_magic_on(world, client_id, object_id, magic_id, ctrl, shift, None);
}

/// What the player clicked to start a cast.
#[derive(Clone, Copy)]
enum CastSource {
    KnownSkill { ctrl: bool, shift: bool },
    Item { item_object_id: i32 },
}

/// Like `use_magic`, for a player who first walked into range. The target is then the one
/// of the original click, even if the player has selected another one since.
pub(crate) fn use_magic_on(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    magic_id: i32,
    ctrl: bool,
    shift: bool,
    forced_target: Option<i32>,
) {
    if !can_use_skills(world, client_id, object_id) {
        return;
    }
    // Skills given by items, for example by an augmented weapon, count as known too.
    let Some(skill_level) = known_skill_level(world, object_id, magic_id) else {
        helpers::send_action_failed(world, client_id);
        return;
    };
    // An enchanted skill uses the data of its enchant level, or the normal data if there is
    // none.
    let sub_level = world
        .objects
        .get_component::<crate::model::components::skills::SkillEnchants>(&object_id)
        .and_then(|e| e.0.get(&magic_id).copied())
        .unwrap_or(0);
    let Some(skill) = world
        .data
        .skill_data
        .get_enchanted(magic_id, skill_level, sub_level)
        .or_else(|| world.data.skill_data.get(magic_id, skill_level))
        .cloned()
    else {
        return;
    };
    let source = CastSource::KnownSkill { ctrl, shift };
    cast_or_walk_into_range(world, client_id, object_id, &skill, forced_target, source);
}

/// Casts the skill of an item. The player does not have to know the skill.
pub(crate) fn use_item_skill_on(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    skill: &crate::model::skill::Skill,
    target_object_id: i32,
    item_object_id: i32,
) {
    if can_use_skills(world, client_id, object_id) {
        cast_or_walk_into_range(
            world,
            client_id,
            object_id,
            skill,
            Some(target_object_id),
            CastSource::Item { item_object_id },
        );
    }
}

fn can_use_skills(world: &World, client_id: u32, object_id: i32) -> bool {
    if helpers::is_dead(world, object_id)
        || crate::game_loop::abnormal::all_skills_disabled(world, object_id)
    {
        helpers::send_action_failed(world, client_id);
        return false;
    }
    true
}

/// The checks every cast goes through. When they pass, the player casts, or
/// first walks to a target that is out of range.
fn cast_or_walk_into_range(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    skill: &crate::model::skill::Skill,
    forced_target: Option<i32>,
    source: CastSource,
) {
    use server_packets::sm_ids;

    let (ctrl, shift) = match source {
        CastSource::KnownSkill { ctrl, shift } => (ctrl, shift),
        // A player cannot force the use of an item, and a seed is a harmless skill
        // on a monster.
        CastSource::Item { .. } => (true, false),
    };

    if crate::game_loop::abnormal::is_control_blocked(world, object_id) {
        helpers::send_action_failed(world, client_id);
        return;
    }

    // A passive skill cannot be cast.
    if skill.operate_type == OperateType::Passive {
        helpers::send_action_failed(world, client_id);
        return;
    }
    // A player who is fishing can only use fishing skills, and Pumping and Reeling only
    // with a fish on the line.
    if let Some((message, action_failed)) =
        crate::game_loop::activities::fishing::refuse_skill(world, object_id, skill)
    {
        helpers::send_sm_bare_to_client(world, client_id, message);
        if action_failed {
            helpers::send_action_failed(world, client_id);
        }
        return;
    }
    // A sitting player cannot cast. The check above only covers the 2.5 seconds of sitting
    // down.
    if crate::game_loop::character::sit_stand::is_resting(world, object_id) {
        helpers::send_sm_and_action_failed(
            world,
            client_id,
            sm_ids::YOU_CANNOT_MOVE_WHILE_SITTING,
            &[],
        );
        return;
    }
    // Using an active toggle switches it off. A new toggle first switches off the others in
    // its group. Some toggles, the necessary ones, cannot be switched off this way.
    if skill.operate_type == OperateType::Toggle {
        let already_on = world
            .objects
            .get_component::<crate::model::components::skills::Buffs>(&object_id)
            .is_some_and(|b| b.0.iter().any(|x| x.skill_id == skill.id));
        if already_on {
            if !skill.necessary_toggle {
                crate::game_loop::skills::effects::handle_buff_expire(world, object_id, skill.id);
            }
            helpers::send_action_failed(world, client_id);
            return;
        }
        let feigns_death = skill.effect_flags() & crate::model::skill::effect_flag::FAKE_DEATH != 0;
        if feigns_death && crate::game_loop::skills::effects::has_just_stood_up(world, object_id) {
            helpers::send_action_failed(world, client_id);
            return;
        }
        if skill.toggle_group_id > 0 {
            // Only one toggle of a group can be active, so the others are switched off.
            let siblings: Vec<i32> = world
                .objects
                .get_component::<crate::model::components::skills::Buffs>(&object_id)
                .map(|b| {
                    b.0.iter()
                        .map(|x| x.skill_id)
                        .filter(|&id| {
                            world
                                .data
                                .skill_data
                                .get(id, 1)
                                .is_some_and(|s| s.toggle_group_id == skill.toggle_group_id)
                        })
                        .collect()
                })
                .unwrap_or_default();
            for sibling in siblings {
                crate::game_loop::skills::effects::handle_buff_expire(world, object_id, sibling);
            }
        }
        // A toggle works at once, without a cast bar and without the launch and finish
        // phases. Its target is always the caster.
        if !check_skill_reuse(world, client_id, object_id, skill) {
            return;
        }
        // A cast time of 0 plays the animation without a cast bar.
        if !skill.not_broadcastable
            && let (Some(caster), Some(pos)) = (
                world.objects.get_component::<Player>(&object_id),
                maybe_position(world, object_id),
            )
        {
            let pkt = server_packets::magic_skill_use(
                caster,
                &pos,
                (object_id, pos.x, pos.y, pos.z),
                skill.id,
                skill.level,
                0,
                crate::game_loop::skills::effects::reuse_time_for(world, object_id, skill),
            );
            broadcast::broadcast_including_self(world, object_id, &pkt);
        }
        apply_skill_effects(world, object_id, object_id, skill);
        crate::game_loop::skills::shots::spend_skill_shot(world, object_id, skill);
        set_skill_reuse(world, object_id, skill);
        helpers::send_action_failed(world, client_id);
        return;
    } else if !matches!(
        skill.operate_type,
        OperateType::Active | OperateType::Channeling
    ) {
        return;
    }
    // These target types never find a target. The client only needs an ActionFailed.
    if skill.target_type.resolves_to_nothing() {
        helpers::send_action_failed(world, client_id);
        return;
    }
    // A ground skill without a chosen point is refused without a message.
    if skill.target_type == TargetType::Ground
        && !world
            .objects
            .has_component::<crate::model::components::space::GroundSkillTarget>(&object_id)
    {
        helpers::send_action_failed(world, client_id);
        return;
    }
    // Silence stops magic skills and the physical mute stops the others. Static skills
    // (`magic_type` 2) ignore both.
    if skill.magic_type != 2 {
        let muted = if skill.magic_type == 1 {
            crate::game_loop::abnormal::is_muted(world, object_id)
        } else {
            crate::game_loop::abnormal::is_physical_muted(world, object_id)
        };
        if muted {
            helpers::send_action_failed(world, client_id);
            return;
        }
    }

    if !check_skill_reuse(world, client_id, object_id, skill) {
        return;
    }

    // The target is checked before the queue and the MP.
    let Some(caster_pos) = maybe_position(world, object_id) else {
        return;
    };
    let caster_target =
        forced_target.or_else(|| crate::game_loop::combat::target::current(world, object_id));
    // Blessing of Protection stops a harmful skill before anything else is checked.
    if skill.is_bad()
        && let Some(t) = caster_target
        && (world.objects.has_component::<Player>(&t)
            || world
                .objects
                .has_component::<crate::model::components::summons::ServitorOf>(&t))
        && crate::game_loop::combat::pvp::protection_blessing_blocks(world, object_id, t)
    {
        helpers::send_sm_and_action_failed(
            world,
            client_id,
            sm_ids::THAT_IS_THE_INCORRECT_TARGET,
            &[],
        );
        return;
    }
    // Not at the top of the function: the toggles above need `&mut world`.
    let Some(player) = world.objects.get_component::<Player>(&object_id) else {
        return;
    };
    let target_oid = match resolve_cast_target(
        world,
        player,
        &caster_pos,
        caster_target,
        skill,
        ctrl,
        shift,
    ) {
        Ok(oid) => oid,
        Err(sm_id) => {
            helpers::send_sm_and_action_failed(world, client_id, sm_id, &[]);
            return;
        }
    };

    // Some conditions of the skill depend on the target, so they are checked after it is
    // known.
    if let Err(refusal) =
        crate::game_loop::skills::conditions::check_cast(world, object_id, skill, target_oid)
    {
        crate::game_loop::skills::conditions::send_refusal(
            world, client_id, object_id, skill, target_oid, &refusal,
        );
        return;
    }

    // A skill with a single target must be allowed against this player or summon.
    if !matches!(skill.target_type, TargetType::Self_ | TargetType::Ground)
        && skill.affect_scope == crate::model::skill::target::AffectScope::Single
        && helpers::is_playable(world, target_oid)
        && !crate::game_loop::combat::pvp::allows_peace_attack(world, object_id)
        && !crate::game_loop::combat::pvp::check_pvp_skill(
            world, object_id, target_oid, skill, ctrl,
        )
    {
        helpers::send_sm_and_action_failed(
            world,
            client_id,
            sm_ids::THAT_IS_THE_INCORRECT_TARGET,
            &[],
        );
        return;
    }

    // A player who is casting or swinging gets the skill queued. It is checked again when
    // it is its turn. The MP check comes later, so a skill that is too expensive now is
    // queued as well.
    let mid_swing = world
        .objects
        .get_component::<components::combat::AttackState>(&object_id)
        .is_some_and(|st| st.attack_end_tick > world.tick);
    if mid_swing
        || world
            .objects
            .has_component::<components::combat::Casting>(&object_id)
    {
        world.objects.add_components(
            &object_id,
            match source {
                CastSource::KnownSkill { ctrl, shift } => components::combat::QueuedAction::Skill {
                    skill_id: skill.id,
                    ctrl,
                    shift,
                },
                CastSource::Item { item_object_id } => {
                    components::combat::QueuedAction::UseItem { item_object_id }
                }
            },
        );
        helpers::send_action_failed(world, client_id);
        return;
    }

    // A rooted caster cannot rush.
    if skill.fly.is_some() && crate::game_loop::abnormal::is_movement_disabled(world, object_id) {
        helpers::send_action_failed(world, client_id);
        return;
    }

    // The rates change the MP cost of the skill, but not its initial MP cost.
    let scaled_mp_consume =
        crate::game_loop::skills::effects::mp_consume_for(world, object_id, skill);
    let Some(v) = world
        .objects
        .get_component::<components::stats::Vitals>(&object_id)
    else {
        return;
    };
    if v.cur_mp < (skill.mp_initial_consume + scaled_mp_consume) as f64 {
        helpers::send_sm_and_action_failed(world, client_id, sm_ids::NOT_ENOUGH_MP, &[]);
        return;
    }
    if v.cur_hp < f64::from(skill.hp_consume) {
        helpers::send_sm_and_action_failed(world, client_id, sm_ids::NOT_ENOUGH_HP, &[]);
        return;
    }
    let charges = helpers::player(world, object_id).map_or(0, |p| p.charges);
    if charges < skill.charge_consume {
        // The client shows this message as "Not enough energy".
        helpers::send_sm_and_action_failed(world, client_id, sm_ids::NOT_ENOUGH_LUCK, &[]);
        return;
    }
    // The skill's item must be in the inventory. It is taken when the cast starts.
    if !super::has_skill_reagent(world, object_id, skill) {
        helpers::send_message(
            world,
            client_id,
            "There are not enough necessary items to use the skill.",
        );
        helpers::send_action_failed(world, client_id);
        return;
    }

    // With shift the player does not walk. This check measures from centre to centre
    // without the collision radii, so it is stricter than the range check for walking
    // below.
    if shift
        && skill.cast_range > 0
        && target_oid != object_id
        && let Some((tx, ty, _, _)) = target_state(world, target_oid)
    {
        let (dx, dy) = ((tx - caster_pos.x) as f64, (ty - caster_pos.y) as f64);
        if dx * dx + dy * dy > (skill.cast_range as f64).powi(2) {
            helpers::send_sm_and_action_failed(
                world,
                client_id,
                sm_ids::THE_DISTANCE_IS_TOO_FAR_AND_SO_THE_CASTING_HAS_BEEN_STOPPED,
                &[],
            );
            return;
        }
    }

    // Out of range the player first walks to the target. This distance includes the
    // collision radii of both.
    let out_of_range = skill.cast_range > 0
        && target_oid != object_id
        && !in_cast_range(
            world,
            object_id,
            &caster_pos,
            target_oid,
            skill.cast_range,
            false,
        );

    // The click is accepted, so it replaces a cast that the player was still walking to. A
    // refused click leaves that one alone.
    crate::game_loop::combat::stop_follow(world, object_id);
    if matches!(
        world
            .objects
            .get_component::<components::combat::Intent>(&object_id),
        Some(components::combat::Intent(
            crate::model::PlayerIntent::Cast { .. }
                | crate::model::PlayerIntent::CastItemSkill { .. }
        ))
    ) {
        world
            .objects
            .remove_component::<components::combat::Intent>(&object_id);
    }

    if out_of_range {
        let intent = match source {
            CastSource::KnownSkill { ctrl, shift } => crate::model::PlayerIntent::Cast {
                skill_id: skill.id,
                ctrl,
                shift,
                target_object_id: target_oid,
            },
            CastSource::Item { item_object_id } => crate::model::PlayerIntent::CastItemSkill {
                skill_id: skill.id,
                skill_level: skill.level,
                item_object_id,
                target_object_id: target_oid,
            },
        };
        world
            .objects
            .add_components(&object_id, components::combat::Intent(intent));
        // The walk starts at once, not on the next tick.
        match source {
            CastSource::KnownSkill { .. } => {
                crate::game_loop::combat::player_cast_think(world, object_id)
            }
            CastSource::Item { .. } => {
                crate::game_loop::combat::player_item_cast_think(world, object_id)
            }
        }
        return;
    }

    let origin = match source {
        CastSource::Item { item_object_id } => CastOrigin::Item { item_object_id },
        CastSource::KnownSkill { ctrl: true, .. } => CastOrigin::ForcedSkill,
        CastSource::KnownSkill { ctrl: false, .. } => CastOrigin::Skill,
    };
    start_casting(world, client_id, object_id, skill, target_oid, origin);
}
