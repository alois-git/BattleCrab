use super::stop_casting;
use crate::game_loop::helpers::send_sm_bare_to_player;
use crate::game_loop::helpers::send_to_player;
use crate::game_loop::net::broadcast;
use crate::model::components::combat::Casting;
use crate::network::server_packets;
use crate::world::World;

/// Aborts a cast that has not launched yet. `MagicSkillCanceled` stops the animation for
/// everyone, the caster included.
pub(crate) fn abort_cast(world: &mut World, object_id: i32) {
    let abortable = world
        .objects
        .get_component::<Casting>(&object_id)
        .is_some_and(|c| !c.0.launched);
    if !abortable {
        return;
    }
    emit_cast_abort(world, object_id);
}

/// Stops the cast and its animation. The caster must also get `MagicSkillCanceled`, because
/// no other packet stops the animation on their client.
fn emit_cast_abort(world: &mut World, object_id: i32) {
    broadcast::broadcast_including_self(
        world,
        object_id,
        &server_packets::magic_skill_canceld(object_id),
    );
    send_to_player(world, object_id, server_packets::action_failed());
    stop_casting(world, object_id);
}

/// Stops a cast in any phase, even after it has launched. A stun, sleep or paralysis uses
/// it, so the skill does not take effect any more.
pub(crate) fn abort_all_skill_casters(world: &mut World, object_id: i32) {
    if !world.objects.has_component::<Casting>(&object_id) {
        return;
    }
    emit_cast_abort(world, object_id);
}

/// Aborts the cast in any phase, but only if the creature has no target.
///
/// Teleports and monsters that drag a player to them use it. They happen when the skill has
/// already launched, where [`abort_cast`] does nothing. Without `MagicSkillCanceled` the
/// client would go on playing the escape animation at the destination, up to 5 minutes for
/// skill 2099.
pub(crate) fn abort_cast_when_untargeted(world: &mut World, object_id: i32) {
    if !world.objects.has_component::<Casting>(&object_id) {
        return;
    }
    if crate::game_loop::combat::target::current(world, object_id).is_some() {
        return;
    }
    emit_cast_abort(world, object_id);
}

/// Incoming damage breaks a cast that has not launched yet. A player is also told that the
/// casting was interrupted.
pub(crate) fn break_cast(world: &mut World, object_id: i32) {
    let breakable = world
        .objects
        .get_component::<Casting>(&object_id)
        .is_some_and(|c| !c.0.launched);
    if !breakable {
        return;
    }
    abort_cast(world, object_id);
    send_sm_bare_to_player(
        world,
        object_id,
        server_packets::sm_ids::YOUR_CASTING_HAS_BEEN_INTERRUPTED,
    );
}

/// The level at which the player knows a skill: learned, given by the clan or by an item. The
/// learned level wins, so an item cannot lower it.
pub(crate) fn known_skill_level(world: &World, object_id: i32, skill_id: i32) -> Option<i32> {
    use crate::model::components::skills::{ClanSkills, OptionSkills, SkillBook};

    let learned = world.objects.get_component::<SkillBook>(&object_id);
    let from_clan = world.objects.get_component::<ClanSkills>(&object_id);
    let from_items = world.objects.get_component::<OptionSkills>(&object_id);
    learned
        .and_then(|skills| skills.0.get(&skill_id))
        .or_else(|| from_clan.and_then(|skills| skills.0.get(&skill_id)))
        .or_else(|| from_items.and_then(|skills| skills.0.get(&skill_id)))
        .copied()
}
