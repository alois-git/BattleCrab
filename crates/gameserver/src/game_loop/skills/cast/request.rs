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

use crate::model::Player;
use crate::model::PlayerIntent;
use crate::model::components::space::Position;
use crate::model::skill::Skill;
use crate::model::skill::target::AffectScope;
use crate::model::skill::target::OperateType;
use crate::model::skill::target::TargetType;
use crate::network::client_packets as cp;
use crate::network::server_packets::{self, sm_ids};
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
    if let Some(pos) = world.objects.get_component_mut::<Position>(&object_id) {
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

/// A player who wants to cast a skill, and what they clicked.
#[derive(Clone, Copy)]
struct CastAttempt<'a> {
    client_id: u32,
    object_id: i32,
    skill: &'a Skill,
    source: CastSource,
}

impl CastAttempt<'_> {
    /// Whether the player held Ctrl. The use of an item cannot be forced, but it counts as
    /// forced here, because a seed is a harmless skill on a monster.
    fn is_forced(&self) -> bool {
        match self.source {
            CastSource::KnownSkill { ctrl, .. } => ctrl,
            CastSource::Item { .. } => true,
        }
    }

    /// Whether the player held Shift, which means that they do not want to walk.
    fn stands_still(&self) -> bool {
        matches!(self.source, CastSource::KnownSkill { shift: true, .. })
    }

    fn refuse(&self, world: &World) {
        helpers::send_action_failed(world, self.client_id);
    }

    fn refuse_with_message(&self, world: &World, message_id: i16) {
        helpers::send_sm_and_action_failed(world, self.client_id, message_id, &[]);
    }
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
    let attempt = CastAttempt {
        client_id,
        object_id,
        skill: &skill,
        source: CastSource::KnownSkill { ctrl, shift },
    };
    cast_or_walk_into_range(world, attempt, forced_target);
}

/// Casts the skill of an item. The player does not have to know the skill.
pub(crate) fn use_item_skill_on(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    skill: &Skill,
    target_object_id: i32,
    item_object_id: i32,
) {
    if can_use_skills(world, client_id, object_id) {
        let attempt = CastAttempt {
            client_id,
            object_id,
            skill,
            source: CastSource::Item { item_object_id },
        };
        cast_or_walk_into_range(world, attempt, Some(target_object_id));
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
    attempt: CastAttempt<'_>,
    forced_target: Option<i32>,
) {
    let CastAttempt {
        client_id,
        object_id,
        skill,
        source,
    } = attempt;

    if !is_free_to_cast(world, &attempt) {
        return;
    }
    if skill.operate_type == OperateType::Toggle {
        use_toggle(world, &attempt);
        return;
    }
    if !is_active_skill_usable(world, &attempt) {
        return;
    }

    // The target is checked before the queue and the MP.
    let Some(caster_pos) = maybe_position(world, object_id) else {
        return;
    };
    let Some(target_oid) = allowed_target(world, &attempt, &caster_pos, forced_target) else {
        return;
    };

    // A player who is casting or swinging gets the skill queued. It is checked again when
    // it is its turn. The MP check comes later, so a skill that is too expensive now is
    // queued as well.
    if is_casting_or_swinging(world, object_id) {
        queue_cast(world, &attempt);
        return;
    }
    if !has_skill_cost(world, &attempt) {
        return;
    }
    if attempt.stands_still() && is_too_far_without_walking(world, skill, &caster_pos, target_oid) {
        attempt.refuse_with_message(
            world,
            sm_ids::THE_DISTANCE_IS_TOO_FAR_AND_SO_THE_CASTING_HAS_BEEN_STOPPED,
        );
        return;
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
    forget_cast_intent(world, object_id);

    if out_of_range {
        walk_into_range(world, &attempt, target_oid);
        return;
    }
    let origin = match source {
        CastSource::Item { item_object_id } => CastOrigin::Item { item_object_id },
        CastSource::KnownSkill { ctrl: true, .. } => CastOrigin::ForcedSkill,
        CastSource::KnownSkill { ctrl: false, .. } => CastOrigin::Skill,
    };
    start_casting(world, client_id, object_id, skill, target_oid, origin);
}

/// Whether nothing about the player's own state forbids the skill. Tells the player if
/// something does.
fn is_free_to_cast(world: &World, attempt: &CastAttempt<'_>) -> bool {
    let &CastAttempt {
        client_id,
        object_id,
        skill,
        ..
    } = attempt;

    if crate::game_loop::abnormal::is_control_blocked(world, object_id)
        || skill.operate_type == OperateType::Passive
    {
        attempt.refuse(world);
        return false;
    }
    // A player who is fishing can only use fishing skills, and Pumping and Reeling only
    // with a fish on the line.
    if let Some((message, action_failed)) =
        crate::game_loop::activities::fishing::refuse_skill(world, object_id, skill)
    {
        helpers::send_sm_bare_to_client(world, client_id, message);
        if action_failed {
            attempt.refuse(world);
        }
        return false;
    }
    // A sitting player cannot cast. The check above only covers the 2.5 seconds of sitting
    // down.
    if crate::game_loop::character::sit_stand::is_resting(world, object_id) {
        attempt.refuse_with_message(world, sm_ids::YOU_CANNOT_MOVE_WHILE_SITTING);
        return false;
    }
    true
}

/// Switches a toggle on, or off if it is active.
///
/// A toggle works at once, without a cast bar and without the launch and finish phases.
/// Its target is always the caster.
fn use_toggle(world: &mut World, attempt: &CastAttempt<'_>) {
    use crate::game_loop::skills::effects;

    let &CastAttempt {
        client_id,
        object_id,
        skill,
        ..
    } = attempt;

    let already_on = world
        .objects
        .get_component::<components::skills::Buffs>(&object_id)
        .is_some_and(|b| b.0.iter().any(|x| x.skill_id == skill.id));
    if already_on {
        effects::handle_buff_expire(world, object_id, skill.id);
        attempt.refuse(world);
        return;
    }
    let feigns_death = skill.effect_flags() & crate::model::skill::effect_flag::FAKE_DEATH != 0;
    if feigns_death && effects::has_just_stood_up(world, object_id) {
        attempt.refuse(world);
        return;
    }
    if !check_skill_reuse(world, client_id, object_id, skill) {
        return;
    }
    show_toggle_animation(world, object_id, skill);
    effects::apply_skill_effects(world, object_id, object_id, skill);
    crate::game_loop::skills::shots::spend_skill_shot(world, object_id, skill);
    set_skill_reuse(world, object_id, skill);
    attempt.refuse(world);
}

fn show_toggle_animation(world: &World, object_id: i32, skill: &Skill) {
    // A cast time of 0 plays the animation without a cast bar.
    const CAST_TIME_MS: i32 = 0;

    let (Some(caster), Some(pos)) = (
        world.objects.get_component::<Player>(&object_id),
        maybe_position(world, object_id),
    ) else {
        return;
    };
    let pkt = server_packets::magic_skill_use(
        caster,
        &pos,
        (object_id, pos.x, pos.y, pos.z),
        skill.id,
        skill.level,
        CAST_TIME_MS,
        crate::game_loop::skills::effects::reuse_time_for(world, object_id, skill),
    );
    broadcast::broadcast_including_self(world, object_id, &pkt);
}

/// The checks of a skill with a cast time that do not need its target. Tells the player if
/// one fails.
fn is_active_skill_usable(world: &World, attempt: &CastAttempt<'_>) -> bool {
    let &CastAttempt {
        client_id,
        object_id,
        skill,
        ..
    } = attempt;

    if !matches!(
        skill.operate_type,
        OperateType::Active | OperateType::Channeling
    ) {
        return false;
    }
    // A ground skill without a chosen point is refused without a message.
    let lacks_ground_point = skill.target_type == TargetType::Ground
        && !world
            .objects
            .has_component::<components::space::GroundSkillTarget>(&object_id);
    // Some target types never find a target. The client only needs an ActionFailed.
    if skill.target_type.resolves_to_nothing()
        || lacks_ground_point
        || is_silenced(world, object_id, skill)
    {
        attempt.refuse(world);
        return false;
    }
    check_skill_reuse(world, client_id, object_id, skill)
}

/// Silence stops magic skills and the physical mute stops the others. Static skills
/// (`magic_type` 2) ignore both.
fn is_silenced(world: &World, object_id: i32, skill: &Skill) -> bool {
    match skill.magic_type {
        2 => false,
        1 => crate::game_loop::abnormal::is_muted(world, object_id),
        _ => crate::game_loop::abnormal::is_physical_muted(world, object_id),
    }
}

/// The target of the skill, if the player may cast it there. Otherwise the player is told
/// why not.
fn allowed_target(
    world: &World,
    attempt: &CastAttempt<'_>,
    caster_pos: &Position,
    forced_target: Option<i32>,
) -> Option<i32> {
    use crate::game_loop::skills::conditions;

    let &CastAttempt {
        client_id,
        object_id,
        skill,
        ..
    } = attempt;

    let caster_target =
        forced_target.or_else(|| crate::game_loop::combat::target::current(world, object_id));
    // Blessing of Protection and the rules of `pvp::may_never_attack` stop a harmful skill
    // before anything else is checked.
    if skill.is_bad()
        && let Some(t) = caster_target
        && helpers::is_playable(world, t)
        && (crate::game_loop::combat::pvp::protection_blessing_blocks(world, object_id, t)
            || crate::game_loop::combat::pvp::may_never_attack(world, object_id, t))
    {
        attempt.refuse_with_message(world, sm_ids::THAT_IS_THE_INCORRECT_TARGET);
        return None;
    }
    let player = world.objects.get_component::<Player>(&object_id)?;
    // As on aCis, the player gets no message.
    if !conditions::can_cast_on_mount(player, skill) {
        attempt.refuse(world);
        return None;
    }
    let target_oid = match resolve_cast_target(
        world,
        player,
        caster_pos,
        caster_target,
        skill,
        attempt.is_forced(),
        attempt.stands_still(),
    ) {
        Ok(oid) => oid,
        Err(message_id) => {
            attempt.refuse_with_message(world, message_id);
            return None;
        }
    };

    // Some conditions of the skill depend on the target, so they are checked after it is
    // known.
    if let Err(refusal) = conditions::check_cast(world, object_id, skill, target_oid) {
        conditions::send_refusal(world, client_id, skill, &refusal);
        return None;
    }
    if !is_pvp_allowed(world, attempt, target_oid) {
        attempt.refuse_with_message(world, sm_ids::THAT_IS_THE_INCORRECT_TARGET);
        return None;
    }
    Some(target_oid)
}

/// A skill with a single target must be allowed against this player or summon.
fn is_pvp_allowed(world: &World, attempt: &CastAttempt<'_>, target_oid: i32) -> bool {
    use crate::game_loop::combat::pvp;

    let &CastAttempt {
        object_id, skill, ..
    } = attempt;
    matches!(skill.target_type, TargetType::Self_ | TargetType::Ground)
        || skill.affect_scope != AffectScope::Single
        || !helpers::is_playable(world, target_oid)
        || pvp::allows_peace_attack(world, object_id)
        || pvp::check_pvp_skill(world, object_id, target_oid, skill, attempt.is_forced())
}

fn is_casting_or_swinging(world: &World, object_id: i32) -> bool {
    let mid_swing = world
        .objects
        .get_component::<components::combat::AttackState>(&object_id)
        .is_some_and(|st| st.attack_end_tick > world.tick);
    mid_swing
        || world
            .objects
            .has_component::<components::combat::Casting>(&object_id)
}

fn queue_cast(world: &mut World, attempt: &CastAttempt<'_>) {
    use components::combat::QueuedAction;

    let action = match attempt.source {
        CastSource::KnownSkill { ctrl, shift } => QueuedAction::Skill {
            skill_id: attempt.skill.id,
            ctrl,
            shift,
        },
        CastSource::Item { item_object_id } => QueuedAction::UseItem { item_object_id },
    };
    world.objects.add_components(&attempt.object_id, action);
    attempt.refuse(world);
}

/// Whether the player has the MP, HP, charges and items that the skill costs. Tells the
/// player what is missing. The items are taken when the cast starts.
fn has_skill_cost(world: &World, attempt: &CastAttempt<'_>) -> bool {
    let &CastAttempt {
        client_id,
        object_id,
        skill,
        ..
    } = attempt;

    // The rates change the MP cost of the skill, but not its initial MP cost.
    let scaled_mp_consume =
        crate::game_loop::skills::effects::mp_consume_for(world, object_id, skill);
    let Some(v) = world
        .objects
        .get_component::<components::stats::Vitals>(&object_id)
    else {
        return false;
    };
    if v.cur_mp < (skill.mp_initial_consume + scaled_mp_consume) as f64 {
        attempt.refuse_with_message(world, sm_ids::NOT_ENOUGH_MP);
        return false;
    }
    if v.cur_hp < f64::from(skill.hp_consume) {
        attempt.refuse_with_message(world, sm_ids::NOT_ENOUGH_HP);
        return false;
    }
    let charges = helpers::player(world, object_id).map_or(0, |p| p.charges);
    if charges < skill.charge_consume {
        // The client shows this message as "Not enough energy".
        attempt.refuse_with_message(world, sm_ids::NOT_ENOUGH_LUCK);
        return false;
    }
    if !super::has_skill_reagent(world, object_id, skill) {
        helpers::send_message(
            world,
            client_id,
            "There are not enough necessary items to use the skill.",
        );
        attempt.refuse(world);
        return false;
    }
    true
}

/// Whether a player who does not want to walk is too far away. This measures from centre to
/// centre without the collision radii, so it is stricter than [`in_cast_range`].
fn is_too_far_without_walking(
    world: &World,
    skill: &Skill,
    caster_pos: &Position,
    target_oid: i32,
) -> bool {
    if skill.cast_range <= 0 {
        return false;
    }
    let Some((tx, ty, _, _)) = target_state(world, target_oid) else {
        return false;
    };
    let (dx, dy) = ((tx - caster_pos.x) as f64, (ty - caster_pos.y) as f64);
    dx * dx + dy * dy > (skill.cast_range as f64).powi(2)
}

fn forget_cast_intent(world: &mut World, object_id: i32) {
    use components::combat::Intent;

    let walks_to_a_cast = matches!(
        world.objects.get_component::<Intent>(&object_id),
        Some(Intent(
            PlayerIntent::Cast { .. } | PlayerIntent::CastItemSkill { .. }
        ))
    );
    if walks_to_a_cast {
        world.objects.remove_component::<Intent>(&object_id);
    }
}

/// The player walks to the target and casts there. The walk starts at once, not on the next
/// tick.
fn walk_into_range(world: &mut World, attempt: &CastAttempt<'_>, target_object_id: i32) {
    use crate::game_loop::combat;
    use components::combat::Intent;

    let &CastAttempt {
        object_id, skill, ..
    } = attempt;
    match attempt.source {
        CastSource::KnownSkill { ctrl, shift } => {
            let intent = Intent(PlayerIntent::Cast {
                skill_id: skill.id,
                ctrl,
                shift,
                target_object_id,
            });
            world.objects.add_components(&object_id, intent);
            combat::player_cast_think(world, object_id);
        }
        CastSource::Item { item_object_id } => {
            let intent = Intent(PlayerIntent::CastItemSkill {
                skill_id: skill.id,
                skill_level: skill.level,
                item_object_id,
                target_object_id,
            });
            world.objects.add_components(&object_id, intent);
            combat::player_item_cast_think(world, object_id);
        }
    }
}
