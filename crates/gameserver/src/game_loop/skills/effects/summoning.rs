//! Effects that summon NPCs and totems, and the one that turns a servitor on its owner.

use crate::game_loop::character::inventory;
use crate::game_loop::helpers;
use crate::game_loop::helpers::send_sm_to_player as send_sm_with;
use crate::game_loop::net::broadcast;
use crate::game_loop::space::position;
use crate::game_loop::space::position::maybe_position;
use crate::game_loop::space::position::pos_of;
use crate::model::components::stats::Vitals;
use crate::model::skill::Skill;
use crate::network::server_packets;
use crate::world::World;
/// Summons NPCs at the target: a totem at a point on the ground, or an ordinary NPC such as
/// a Holiday Tree.
pub(crate) fn summon_npc(
    world: &mut World,
    target_oid: i32,
    skill: &Skill,
    npc_id: i32,
    npc_count: i32,
    despawn_delay: i32,
) {
    let effected_alive_player = world
        .objects
        .has_component::<crate::model::Player>(&target_oid)
        && world
            .objects
            .get_component::<Vitals>(&target_oid)
            .is_some_and(|v| !v.dead);
    if !effected_alive_player {
        return;
    }
    if world
        .objects
        .get_component::<crate::model::Player>(&target_oid)
        .is_some_and(|p| p.is_mounted())
    {
        return;
    }
    // A ground skill summons at the chosen place, any other at its target.
    let fallback = pos_of(world, target_oid).unwrap_or((0, 0, 0));
    let (x, y, z) = if skill.target_type == crate::model::skill::target::TargetType::Ground {
        world
            .objects
            .get_component::<crate::model::components::space::GroundSkillTarget>(&target_oid)
            .map(|g| (g.x, g.y, g.z))
            .unwrap_or(fallback)
    } else {
        fallback
    };
    let is_effect_point = world
        .data
        .npc_data
        .get(npc_id)
        .is_some_and(|t| t.type_name == "EffectPoint");
    for _ in 0..npc_count.max(1) {
        if is_effect_point {
            crate::game_loop::skills::effect_point::spawn_effect_point(
                world,
                target_oid,
                npc_id,
                x,
                y,
                z,
                despawn_delay,
            );
        } else {
            crate::game_loop::skills::effect_point::spawn_plain_summon(
                world,
                target_oid,
                npc_id,
                x,
                y,
                z,
                despawn_delay,
            );
        }
    }
}

/// Makes somebody else's servitor attack its owner. It no longer obeys while the buff
/// lasts.
pub(crate) fn betray(world: &mut World, caster_oid: i32, target_oid: i32) {
    let Some(owner) = crate::game_loop::servitor::owner_of(world, target_oid) else {
        return;
    };
    if !world
        .objects
        .has_component::<crate::model::Player>(&caster_oid)
    {
        return;
    }
    crate::game_loop::servitor::servitor_attack(world, owner, owner);
}

/// Chant of Gate (1429): teleports every other party member to the caster without asking
/// them.
///
/// A member who cannot be summoned stays, see [`check_summon_target_status`]. The caster
/// gets the message.
pub(crate) fn call_party(world: &mut World, caster_oid: i32) {
    let Some(members) = crate::game_loop::party::party_members(world, caster_oid) else {
        // Without a party nothing happens.
        return;
    };
    let Some(dest) = maybe_position(world, caster_oid) else {
        return;
    };

    for member in members {
        if member == caster_oid {
            continue;
        }
        if let Some((sm, params)) = check_summon_target_status(world, member, caster_oid) {
            send_sm_with(world, caster_oid, sm, &params);
            continue;
        }
        crate::game_loop::death::teleport_player(world, member, dest.x, dest.y, dest.z);
    }
}

/// Whether a player can be summoned by another one. A refusal is a message for the caster,
/// not for that player.
///
/// The order of the checks decides which message is shown, because several reasons can be
/// true at once.
pub(crate) fn check_summon_target_status(
    world: &World,
    member: i32,
    summoner: i32,
) -> Option<(i16, Vec<server_packets::SmParam>)> {
    use server_packets::{SmParam, sm_ids};

    let name = helpers::player_name_or_empty(world, member);
    let pc = || vec![SmParam::PlayerName(name.clone())];
    let text = || vec![SmParam::Text(name.clone())];

    // Dead, or pretending to be.
    if helpers::is_dead(world, member)
        || crate::game_loop::abnormal::flags_of(world, member)
            & crate::model::skill::effect_flag::FAKE_DEATH
            != 0
    {
        return Some((
            sm_ids::S1_IS_DEAD_AT_THE_MOMENT_AND_CANNOT_BE_SUMMONED,
            pc(),
        ));
    }
    if world
        .objects
        .get_component::<crate::model::Player>(&member)
        .is_some_and(|p| p.store_type != 0)
    {
        return Some((
            sm_ids::S1_IS_CURRENTLY_TRADING_OR_OPERATING_A_PRIVATE_STORE_AND_CANNOT_BE_SUMMONED,
            pc(),
        ));
    }
    // A rooted player counts as fighting.
    let rooted = crate::game_loop::abnormal::flags_of(world, member)
        & crate::model::skill::effect_flag::ROOTED
        != 0;
    if rooted || crate::game_loop::combat::has_attack_stance(world, member) {
        return Some((sm_ids::S1_IS_ENGAGED_IN_COMBAT_AND_CANNOT_BE_SUMMONED, pc()));
    }
    // Only a running match. A player who is just registered or watching gets another
    // message below.
    if crate::game_loop::olympiad::in_match(world, member) {
        return Some((
            sm_ids::YOU_CANNOT_SUMMON_PLAYERS_WHO_ARE_CURRENTLY_PARTICIPATING_IN_THE_GRAND_OLYMPIAD,
            Vec::new(),
        ));
    }
    let flying = world
        .objects
        .get_component::<crate::model::Player>(&member)
        .is_some_and(crate::model::Player::is_flying);
    if crate::game_loop::events::is_on_event(world, member)
        || crate::game_loop::seven_signs::festival::is_inside_a_hall(world, member)
        || flying
        || crate::game_loop::npc::teleporter::has_combat_flag(world, member)
    {
        return Some((
            sm_ids::YOUR_TARGET_IS_IN_AN_AREA_WHICH_BLOCKS_SUMMONING,
            Vec::new(),
        ));
    }
    if world
        .objects
        .has_component::<crate::model::components::player::OlympiadObserver>(&member)
        || world.olympiad.is_registered(member)
    {
        return Some((sm_ids::S1_IS_IN_A_STATE_WHICH_PREVENTS_SUMMONING, text()));
    }
    // A player in jail cannot be summoned.
    if world
        .objects
        .get_component::<crate::model::Player>(&member)
        .is_some_and(|p| p.jailed)
    {
        return Some((sm_ids::S1_IS_IN_AN_AREA_WHICH_BLOCKS_SUMMONING, text()));
    }
    if crate::game_loop::seven_signs::dungeons::blocks_summon(world, summoner, member) {
        return Some((
            sm_ids::YOUR_TARGET_IS_IN_AN_AREA_WHICH_BLOCKS_SUMMONING,
            Vec::new(),
        ));
    }
    None
}

/// Asks a player whether they want to be summoned, for example by Summon Friend. The
/// question is open for 30 seconds, and the answer comes to [`accept_summon_request`].
///
/// The item that the summoning costs is taken from the summoned player before the question,
/// so it is lost even if they refuse.
pub(crate) fn call_pc_player(
    world: &mut World,
    caster_oid: i32,
    target_oid: i32,
    item_id: i32,
    item_count: i64,
) {
    use server_packets::{SmParam, sm_ids};

    if caster_oid == target_oid
        || !world
            .objects
            .has_component::<crate::model::Player>(&caster_oid)
        || !world
            .objects
            .has_component::<crate::model::Player>(&target_oid)
    {
        return;
    }
    if let Some((sm, params)) = check_summon_target_status(world, target_oid, caster_oid) {
        send_sm_with(world, caster_oid, sm, &params);
        return;
    }
    if item_id != 0 && item_count != 0 {
        let held = world
            .objects
            .get_component::<crate::model::inventory::Inventory>(&target_oid)
            .map_or(0, |inv| inv.count_of(item_id));
        if held < item_count {
            send_sm_with(
                world,
                target_oid,
                sm_ids::S1_IS_REQUIRED_FOR_SUMMONING,
                &[SmParam::ItemName(item_id)],
            );
            return;
        }
        // This also updates the inventory window of the player.
        let target_client = helpers::client_for_player(world, target_oid).unwrap_or(0);
        inventory::take_items(world, target_client, target_oid, item_id, item_count);
        send_sm_with(
            world,
            target_oid,
            sm_ids::S1_HAS_DISAPPEARED,
            &[SmParam::ItemName(item_id)],
        );
    }

    let (x, y, z) = position::pos_of(world, caster_oid).unwrap_or((0, 0, 0));
    let name = helpers::player_name_or_empty(world, caster_oid);
    if let Some(p) = world
        .objects
        .get_component_mut::<crate::model::Player>(&target_oid)
    {
        p.summon_request = Some(crate::model::SummonRequest {
            summoner_object_id: caster_oid,
            x,
            y,
            z,
        });
    }
    helpers::send_to_player(
        world,
        target_oid,
        server_packets::confirm_dlg_with(
            sm_ids::S1_WISHES_TO_SUMMON_YOU_FROM_S2_DO_YOU_ACCEPT as i32,
            &[SmParam::Text(name), SmParam::ZoneName { x, y, z }],
            30_000,
            caster_oid,
        ),
    );
}

/// The player answered the question whether they want to be summoned. Returns false when
/// the answer belongs to another question.
///
/// The client sends back the id of the summoner, which must be the one that asked last. A
/// question can be answered only once.
pub(crate) fn accept_summon_request(
    world: &mut World,
    target_oid: i32,
    requester_id: i32,
    accepted: bool,
) -> bool {
    let Some(req) = world
        .objects
        .get_component_mut::<crate::model::Player>(&target_oid)
        .and_then(|p| p.summon_request.take())
    else {
        return false;
    };
    let is_in_match = [target_oid, req.summoner_object_id]
        .into_iter()
        .any(|oid| crate::game_loop::olympiad::in_match(world, oid));
    if accepted && req.summoner_object_id == requester_id && !is_in_match {
        crate::game_loop::death::teleport_player(world, target_oid, req.x, req.y, req.z);
    }
    true
}

/// The caster jumps to a point 25 units behind the target. Some monsters catch fleeing
/// players this way with skill 4671.
pub(crate) fn teleport_to_target(world: &mut World, caster_oid: i32, target_oid: i32) {
    let (Some(from), Some(to)) = (
        maybe_position(world, caster_oid),
        maybe_position(world, target_oid),
    ) else {
        return;
    };

    // The direction behind the target. A full circle is 65536 heading units.
    let mut degrees = to.heading as f64 * 360.0 / 65536.0 + 180.0;
    if degrees > 360.0 {
        degrees -= 360.0;
    }
    let radians = degrees.to_radians();
    let x = (to.x as f64 + 25.0 * radians.cos()) as i32;
    let y = (to.y as f64 + 25.0 * radians.sin()) as i32;
    let dest = world
        .geo
        .get_valid_location(from.x, from.y, from.z, x, y, to.z);

    // The jump stops whatever the caster was doing.
    world
        .objects
        .remove_component::<crate::model::components::space::Movement>(&caster_oid);
    world
        .objects
        .remove_component::<crate::model::components::combat::Intent>(&caster_oid);
    world
        .objects
        .remove_component::<crate::model::components::combat::AttackState>(&caster_oid);
    crate::game_loop::skills::cast::abort_cast_when_untargeted(world, caster_oid);

    position::set_position(world, caster_oid, (dest.0, dest.1, dest.2));
    world.set_player_region(caster_oid, crate::world::region_of(dest.0, dest.1));
    broadcast::broadcast_including_self(
        world,
        caster_oid,
        &server_packets::validate_location(caster_oid, dest.0, dest.1, dest.2, from.heading),
    );
}

/// A monster teleports a player to itself. The player keeps the selected target.
/// [`call_pc_player`] is for summons by players.
pub(crate) fn call_pc(world: &mut World, caster_oid: i32, target_oid: i32, _skill: &Skill) {
    if caster_oid == target_oid {
        return;
    }
    if world
        .objects
        .has_component::<crate::model::Player>(&caster_oid)
    {
        return;
    }
    if !world
        .objects
        .has_component::<crate::model::Player>(&target_oid)
    {
        return;
    }
    let previous_target = crate::game_loop::combat::target::current(world, target_oid);
    crate::game_loop::combat::death::restart::teleport_to_object(world, target_oid, caster_oid);
    crate::game_loop::combat::target::set_ref(world, target_oid, previous_target);
}
