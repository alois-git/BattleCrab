//! Registration (CT_0 `Olympiad.registerNoble` / `unRegisterNoble` /
//! `removeDisconnectedCompetitor`) and the waiting-list counts.

use super::REGISTRATION_CLOSES_BEFORE_END_MS;
use crate::game_loop::helpers::send_message_to_player;
use crate::game_loop::helpers::send_sm_bare_to_player as send_sm;
use crate::game_loop::helpers::send_sm_to_player;
use crate::model::Player;
use crate::model::olympiad::CompetitionType;
use crate::model::olympiad::NobleStats;
use crate::network::server_packets::SmParam;
use crate::network::server_packets::sm_ids;
use crate::world::World;

/// The weight penalty level at which a noble is refused.
const MAX_WEIGHT_PENALTY: i32 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Registration {
    Joined,
    /// The player has been told why.
    Refused,
    /// The Olympiad Manager answers a noble without points with a page.
    NoPoints,
}

/// `Olympiad.registerNoble`: join the classed or non-classed waiting list.
pub(crate) fn register(world: &mut World, object_id: i32, kind: CompetitionType) -> Registration {
    let Some((name, class_id, base_class_id, is_noble, cursed_weapon_id, on_event)) =
        world.objects.get_component::<Player>(&object_id).map(|p| {
            (
                p.name.clone(),
                p.class_id,
                p.base_class_id,
                p.is_noble,
                p.cursed_weapon_equipped_id,
                p.registered_on_event,
            )
        })
    else {
        return Registration::Refused;
    };
    if !world.olympiad.in_comp_period {
        send_sm(
            world,
            object_id,
            sm_ids::THE_GRAND_OLYMPIAD_GAMES_ARE_NOT_CURRENTLY_IN_PROGRESS,
        );
        return Registration::Refused;
    }
    let fishing = crate::game_loop::activities::fishing::is_fishing(world, object_id);
    if fishing {
        send_sm(world, object_id, sm_ids::YOU_CANNOT_DO_THAT_WHILE_FISHING);
        return Registration::Refused;
    }
    if !is_noble {
        send_sm(
            world,
            object_id,
            sm_ids::ONLY_NOBLESSE_CAN_PARTICIPATE_IN_THE_OLYMPIAD,
        );
        return Registration::Refused;
    }
    if base_class_id != class_id {
        send_sm(
            world,
            object_id,
            sm_ids::YOU_CANNOT_PARTICIPATE_IN_THE_GRAND_OLYMPIAD_GAMES_WITH_A_CHARACTER_IN_THEIR_SUBCLASS,
        );
        return Registration::Refused;
    }
    if cursed_weapon_id != 0 {
        send_sm_to_player(
            world,
            object_id,
            sm_ids::IF_YOU_POSSESS_S1_YOU_CANNOT_PARTICIPATE_IN_THE_OLYMPIAD,
            &[SmParam::ItemName(cursed_weapon_id)],
        );
        return Registration::Refused;
    }
    if !has_room_to_fight(world, object_id) {
        send_sm(
            world,
            object_id,
            sm_ids::YOU_CAN_T_JOIN_A_GRAND_OLYMPIAD_GAME_MATCH_WITH_THAT_MUCH_STUFF_ON_YOU_REDUCE_YOUR_WEIGHT_TO_BELOW_80_PERCENT_FULL_AND_REQUEST_TO_JOIN_AGAIN,
        );
        return Registration::Refused;
    }
    let ms_to_end = world.olympiad.comp_end_tick.saturating_sub(world.tick) as i64 * 100;
    if ms_to_end < REGISTRATION_CLOSES_BEFORE_END_MS {
        send_sm(
            world,
            object_id,
            sm_ids::THE_REQUEST_TO_PARTICIPATE_IN_THE_GAME_CANNOT_BE_MADE_STARTING_FROM_10_MINUTES_BEFORE_THE_END_OF_THE_GAME,
        );
        return Registration::Refused;
    }
    if on_event {
        send_message_to_player(
            world,
            object_id,
            "You can't join olympiad while participating on events.",
        );
        return Registration::Refused;
    }
    if world
        .olympiad
        .class_registers
        .get(&class_id)
        .is_some_and(|list| list.contains(&object_id))
    {
        send_sm(
            world,
            object_id,
            sm_ids::YOU_HAVE_ALREADY_JOINED_THE_WAITING_LIST_FOR_A_CLASS_SPECIFIC_MATCH,
        );
        return Registration::Refused;
    }
    // `isRegisteredInComp`: on a list, or already picked for a game.
    if world.olympiad.is_registered(object_id) || world.olympiad.is_in_competition(object_id) {
        send_sm(
            world,
            object_id,
            sm_ids::YOU_HAVE_ALREADY_JOINED_THE_WAITING_LIST_FOR_A_NON_CLASS_SPECIFIC_MATCH,
        );
        return Registration::Refused;
    }
    let start_points = world.cfg.olympiad.start_points;
    let points = world
        .olympiad
        .nobles
        .entry(object_id)
        .or_insert_with(|| NobleStats::fresh(class_id, name, start_points))
        .points;
    if points <= 0 {
        return Registration::NoPoints;
    }
    match kind {
        CompetitionType::Classed => {
            world
                .olympiad
                .class_registers
                .entry(class_id)
                .or_default()
                .push(object_id);
            send_sm(
                world,
                object_id,
                sm_ids::YOU_HAVE_BEEN_REGISTERED_IN_THE_GRAND_OLYMPIAD_GAMES_WAITING_LIST_FOR_A_CLASS_SPECIFIC_MATCH,
            );
        }
        CompetitionType::NonClassed => {
            world.olympiad.non_class_registers.push(object_id);
            send_sm(
                world,
                object_id,
                sm_ids::YOU_HAVE_BEEN_REGISTERED_IN_THE_GRAND_OLYMPIAD_GAMES_WAITING_LIST_FOR_A_NON_CLASS_SPECIFIC_MATCH,
            );
        }
    }
    Registration::Joined
}

/// `(getInventoryLimit() * 0.8) <= getInventory().getSize() || getWeightPenalty() >= 3`,
/// inverted: the noble has room to fight.
pub(super) fn has_room_to_fight(world: &World, object_id: i32) -> bool {
    use crate::game_loop::stats::weight;
    let items = world
        .objects
        .get_component::<crate::model::inventory::Inventory>(&object_id)
        .map_or(0, |inv| inv.items().len());
    (items as f64) < f64::from(weight::inventory_limit(world, object_id)) * 0.8
        && weight::current_penalty(world, object_id) < MAX_WEIGHT_PENALTY
}

/// `Olympiad.unRegisterNoble`: leave the waiting list.
pub(crate) fn unregister(world: &mut World, object_id: i32) -> bool {
    let is_noble = world
        .objects
        .get_component::<Player>(&object_id)
        .is_some_and(|p| p.is_noble);
    if !world.olympiad.in_comp_period {
        send_sm(
            world,
            object_id,
            sm_ids::THE_GRAND_OLYMPIAD_GAMES_ARE_NOT_CURRENTLY_IN_PROGRESS,
        );
        return false;
    }
    if !is_noble {
        send_sm(
            world,
            object_id,
            sm_ids::ONLY_NOBLESSE_CAN_PARTICIPATE_IN_THE_OLYMPIAD,
        );
        return false;
    }
    if !world.olympiad.is_registered(object_id) {
        send_sm(
            world,
            object_id,
            sm_ids::YOU_ARE_NOT_CURRENTLY_REGISTERED_ON_ANY_GRAND_OLYMPIAD_GAMES_WAITING_LIST,
        );
        return false;
    }
    if world.olympiad.is_in_competition(object_id) {
        send_message_to_player(
            world,
            object_id,
            "Can't deregister whilst you are already selected for a game",
        );
        return false;
    }
    world.olympiad.remove_registration(object_id);
    send_sm(
        world,
        object_id,
        sm_ids::YOU_HAVE_BEEN_REMOVED_FROM_THE_GRAND_OLYMPIAD_GAMES_WAITING_LIST,
    );
    true
}

/// `Olympiad.removeDisconnectedCompetitor`, run when a player leaves the
/// world: a fighter already in the stadium is marked disconnected, and the
/// player leaves any waiting list without a message.
pub(crate) fn remove_disconnected_competitor(world: &mut World, object_id: i32) {
    for m in &mut world.olympiad.matches {
        if m.in_arena {
            if m.player_a == object_id {
                m.disconnected_a = true;
            } else if m.player_b == object_id {
                m.disconnected_b = true;
            }
        }
    }
    world.olympiad.remove_registration(object_id);
}

/// `Olympiad.getWaitingList`: `[classed, non-classed]` waiting counts, or
/// `None` outside the competition period.
pub(crate) fn waiting_list(world: &World) -> Option<(usize, usize)> {
    if !world.olympiad.in_comp_period {
        return None;
    }
    let classed = world.olympiad.class_registers.values().map(Vec::len).sum();
    Some((classed, world.olympiad.non_class_registers.len()))
}

/// Send a system message with a single integer argument (the countdown seconds).
pub(super) fn send_sm_int(world: &World, object_id: i32, sm_id: i16, value: i32) {
    send_sm_to_player(world, object_id, sm_id, &[SmParam::Int(value)]);
}
