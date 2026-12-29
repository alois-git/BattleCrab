//! Checks which zones a player is in after a movement, and applies what changes when a zone
//! is entered or left. An ordinary movement is only checked after 100 units, and a teleport
//! always (`force`).

use crate::data::zone_data::ZoneKind;
use crate::game_loop::combat::pvp;
use crate::game_loop::space::position::maybe_position;
use crate::model::components::space::ZoneFlags;
use crate::model::components::stats::Speeds;
use crate::network::server_packets::{self, compass_zone};
use crate::world::World;

use crate::game_loop::helpers::{send_sm_bare_to_player, send_to_player};

/// Finds the zones at the player's position and applies the effects of every zone that was
/// entered or left.
pub(crate) fn revalidate_zone(world: &mut World, object_id: i32, force: bool) {
    let Some(pos) = maybe_position(world, object_id) else {
        return;
    };
    let Some(flags) = world
        .objects
        .get_component::<ZoneFlags>(&object_id)
        .copied()
    else {
        return;
    };

    // "This function is called too often from movement code."
    if !force {
        let (lx, ly, lz) = flags.last_validate;
        // f64: the fresh-player sentinel (`i32::MIN`) would overflow any
        // integer square.
        let (dx, dy, dz) = (
            pos.x as f64 - lx as f64,
            pos.y as f64 - ly as f64,
            pos.z as f64 - lz as f64,
        );
        if dx * dx + dy * dy + dz * dz < 100.0 * 100.0 {
            return;
        }
    }

    let new_mask = current_zone_mask(world, object_id, (pos.x, pos.y, pos.z));

    // The colour of the compass. Only sent when it changes.
    let compass = if crate::game_loop::seven_signs::dungeons::is_in_dungeon(world, object_id) {
        compass_zone::SEVEN_SIGNS
    } else if new_mask & crate::data::zone_data::ZoneKind::Peace.bit() != 0 {
        compass_zone::PEACE
    } else {
        compass_zone::GENERAL
    };
    let compass_changed = compass != flags.last_compass;

    let old_mask = flags.mask;
    if let Some(f) = world.objects.get_component_mut::<ZoneFlags>(&object_id) {
        f.mask = new_mask;
        f.last_validate = (pos.x, pos.y, pos.z);
        f.last_compass = compass;
    }

    if compass_changed {
        send_to_player(
            world,
            object_id,
            server_packets::ex_set_compass_zone_code(compass),
        );
    }

    // In water the player moves at swimming speed.
    let water_bit = crate::data::zone_data::ZoneKind::Water.bit();
    if (old_mask ^ new_mask) & water_bit != 0 {
        let swimming = new_mask & water_bit != 0;
        if let Some(speeds) = world.objects.get_component_mut::<Speeds>(&object_id) {
            speeds.swimming = swimming;
        }
        if swimming {
            crate::game_loop::character::player_info::broadcast_user_info(world, object_id);
        } else {
            // After a teleport everything is sent anyway.
            if !world
                .objects
                .get_component::<crate::model::Player>(&object_id)
                .is_some_and(|p| p.teleporting)
            {
                crate::game_loop::character::player_info::broadcast_user_info(world, object_id);
            }
        }
    }

    // This runs every time and not only when the zone changes, because a player can also
    // log in under water.
    if world.cfg.general.allow_water {
        crate::game_loop::space::water::check_water_state(world, object_id);
    }

    // A swamp makes the player slower.
    let active_swamp = if new_mask & crate::data::zone_data::ZoneKind::Swamp.bit() != 0 {
        super::effect_zones::active_swamp_at(world, object_id)
    } else {
        None
    };
    let swamp = active_swamp.map_or(1.0, |p| p.move_bonus);
    let swamp_event_id = active_swamp.map_or(0, |p| p.event_id);
    update_swamp_event_trigger(world, object_id, swamp_event_id);
    let swamp_changed = world
        .objects
        .get_component::<Speeds>(&object_id)
        .is_some_and(|s| s.swamp_multiplier != swamp);
    if swamp_changed {
        if let Some(speeds) = world.objects.get_component_mut::<Speeds>(&object_id) {
            speeds.swamp_multiplier = swamp;
        }
        // This also applies the swamp.
        crate::game_loop::helpers::recalculate_player_stats(world, object_id);
        crate::game_loop::character::player_info::broadcast_user_info(world, object_id);
    }

    // Some quests react when a player enters a zone.
    let quest_zone = world
        .quests
        .enter_zone_ids()
        .find(|&id| {
            world
                .data
                .zone_data
                .by_id(id)
                .is_some_and(|zone| zone.contains(pos.x, pos.y, pos.z))
        })
        .unwrap_or(0);
    if quest_zone != flags.quest_zone {
        if let Some(f) = world.objects.get_component_mut::<ZoneFlags>(&object_id) {
            f.quest_zone = quest_zone;
        }
        if quest_zone != 0 {
            crate::game_loop::quests::notify_enter_zone(world, object_id, quest_zone);
        }
    }

    refresh_siege_zone_flag(world, object_id);

    let in_stadium = world
        .data
        .zone_data
        .in_olympiad_stadium(pos.x, pos.y, pos.z);
    if in_stadium != flags.in_olympiad_stadium {
        if let Some(f) = world.objects.get_component_mut::<ZoneFlags>(&object_id) {
            f.in_olympiad_stadium = in_stadium;
        }
        on_olympiad_stadium_change(world, object_id, in_stadium);
    }

    // A jailed player who has left the jail is brought back.
    crate::game_loop::moderation::punishment::enforce_jail_keep_in(world, object_id);
}

/// The zones a creature stands in right now, as a mask of `ZoneKind::bit()`s,
/// with the config rules and the siege state applied.
fn current_zone_mask(world: &World, object_id: i32, pos: (i32, i32, i32)) -> u8 {
    let mut new_mask = apply_zone_config(
        world,
        object_id,
        pos,
        world.data.zone_data.mask_at(pos.0, pos.1, pos.2),
    );
    // `RequestGetOnVehicle` sets `ZoneId.PEACE` on the player until
    // `RequestGetOffVehicle` clears it: aboard a boat is a peace zone.
    if world
        .objects
        .has_component::<crate::model::boat::InVehicle>(&object_id)
    {
        new_mask |= crate::data::zone_data::ZoneKind::Peace.bit();
    }

    // A siege zone only counts while its battle runs.
    let siege_bit = ZoneKind::Siege.bit();
    if new_mask & siege_bit != 0 && pvp::active_siege_field(world, object_id).is_none() {
        new_mask &= !siege_bit;
    }
    new_mask
}

/// Entering or leaving an Olympiad stadium. Only fighters, observers and game masters may
/// stay, and everyone else is sent to town.
fn on_olympiad_stadium_change(world: &mut World, object_id: i32, entered: bool) {
    let message = if entered {
        server_packets::sm_ids::YOU_HAVE_ENTERED_A_COMBAT_ZONE
    } else {
        server_packets::sm_ids::YOU_HAVE_LEFT_A_COMBAT_ZONE
    };
    send_sm_bare_to_player(world, object_id, message);
    if entered
        && !crate::game_loop::helpers::is_gm(world, object_id)
        && !crate::game_loop::olympiad::in_match(world, object_id)
        && !crate::game_loop::olympiad::is_observing(world, object_id)
    {
        crate::game_loop::death::teleport_to_town(world, object_id, 0);
    }
}

/// Changes the zones of a player as `PeaceZoneMode` and `JailIsPvp` say. With mode 1 a
/// player whose clan is registered for a siege is not protected in any peace zone, even far
/// away from the castle.
#[cfg(test)]
pub(crate) fn apply_zone_config_for_test(
    world: &World,
    object_id: i32,
    pos: (i32, i32, i32),
    mask: u8,
) -> u8 {
    apply_zone_config(world, object_id, pos, mask)
}

fn apply_zone_config(world: &World, object_id: i32, pos: (i32, i32, i32), mask: u8) -> u8 {
    use crate::data::zone_data::ZoneKind;
    let mut mask = mask;
    let peace_bit = ZoneKind::Peace.bit();
    if mask & peace_bit != 0 {
        match world.cfg.general.peace_zone_mode {
            // Peace zones are switched off.
            2 => mask &= !peace_bit,
            // Nobody who takes part in a siege is protected.
            1 if crate::game_loop::combat::pvp::has_siege_state(world, object_id) => {
                mask &= !peace_bit
            }
            _ => {}
        }
    }
    // With `JailIsPvp` players can fight in the jail.
    if world.cfg.general.jail_is_pvp && world.data.zone_data.in_jail_zone(pos.0, pos.1, pos.2) {
        mask |= ZoneKind::Pvp.bit();
    }
    mask
}

/// A siege zone only counts while its siege runs. When that changes for a player, the
/// message, the crown and the attack icon change too. A player who leaves the zone gets a
/// PvP flag.
pub(crate) fn refresh_siege_zone_flag(world: &mut World, object_id: i32) {
    let now_active_siege = pvp::active_siege_field(world, object_id).is_some();
    let was = world
        .objects
        .get_component::<ZoneFlags>(&object_id)
        .is_some_and(|f| f.in_active_siege);
    if now_active_siege == was {
        return;
    }
    if let Some(f) = world.objects.get_component_mut::<ZoneFlags>(&object_id) {
        f.in_active_siege = now_active_siege;
        // The siege flag follows: a battle starting or ending under a player
        // who stands still flips it without any move.
        if now_active_siege {
            f.mask |= ZoneKind::Siege.bit();
        } else {
            f.mask &= !ZoneKind::Siege.bit();
        }
    }
    let msg = if now_active_siege {
        server_packets::sm_ids::YOU_HAVE_ENTERED_A_COMBAT_ZONE
    } else {
        server_packets::sm_ids::YOU_HAVE_LEFT_A_COMBAT_ZONE
    };
    send_sm_bare_to_player(world, object_id, msg);
    if now_active_siege {
        crate::game_loop::admin::mounts::enter_battlefield(world, object_id);
    }
    // The crown appears or disappears.
    crate::game_loop::character::player_info::broadcast_user_info(world, object_id);
    // The attack icon changes for everyone nearby.
    pvp::broadcast_siege_relation(world, object_id);
    if !now_active_siege {
        flag_after_a_siege(world, object_id);
    }
}

/// A player who leaves a siege battlefield is flagged, unless he steps into a
/// peace zone or into another battle zone. Leaving an arena does not flag (aCis).
fn flag_after_a_siege(world: &mut World, object_id: i32) {
    if !has_zone_flag(world, object_id, ZoneKind::Peace)
        && !pvp::in_pvp_zone(world, object_id)
        && pvp::active_siege_field(world, object_id).is_none()
    {
        pvp::flag_on_leaving_a_siege(world, object_id);
    }
}

/// A siege has started or ended, so all players in its zone must be updated.
pub(crate) fn refresh_siege_zone_for_all(world: &mut World) {
    let players: Vec<i32> = world.in_game_player_oids().collect();
    for oid in players {
        refresh_siege_zone_flag(world, oid);
    }
}

/// Whether a peace zone forbids an attack between these two. Both must be players, pets or
/// servitors. For a pet or servitor its own position counts, but the level, karma and flag
/// of the owner.
pub(crate) fn is_inside_peace_zone(world: &World, attacker_oid: i32, target_oid: i32) -> bool {
    use crate::model::Player;
    const CURSED_WEAPON_PROTECTED_MAX_LEVEL: i32 = 20;

    if !crate::game_loop::helpers::is_playable(world, attacker_oid)
        || !crate::game_loop::helpers::is_playable(world, target_oid)
    {
        return false;
    }
    if let (Some(attacking_player), Some(attacked_player)) = (
        world
            .objects
            .get_component::<Player>(&pvp::acting_player(world, attacker_oid)),
        world
            .objects
            .get_component::<Player>(&pvp::acting_player(world, target_oid)),
    ) {
        // A cursed weapon owner and a player of level 20 or less can never
        // fight each other.
        if (attacking_player.cursed_weapon_equipped_id != 0
            && attacked_player.level <= CURSED_WEAPON_PROTECTED_MAX_LEVEL)
            || (attacked_player.cursed_weapon_equipped_id != 0
                && attacking_player.level <= CURSED_WEAPON_PROTECTED_MAX_LEVEL)
        {
            return true;
        }
        // With this setting on, a player with karma can be attacked in town
        // and can attack flagged players there.
        if world
            .cfg
            .character
            .alt_karma_player_can_be_killed_in_peace_zone
        {
            let target_is_flagged = pvp::flag_of(world, pvp::acting_player(world, target_oid)) > 0;
            if attacked_player.karma > 0 || (attacking_player.karma > 0 && target_is_flagged) {
                return false;
            }
        }
    }
    let in_peace = |oid: i32| has_zone_flag(world, oid, ZoneKind::Peace);
    in_peace(attacker_oid) || in_peace(target_oid)
}

/// [`is_inside_peace_zone`], except that an attacker whose access level has
/// `allowPeaceAttack` may always attack. A summon uses its owner's access
/// level.
pub(crate) fn peace_zone_forbids_attack(world: &World, attacker_oid: i32, target_oid: i32) -> bool {
    !pvp::allows_peace_attack(world, pvp::acting_player(world, attacker_oid))
        && is_inside_peace_zone(world, attacker_oid, target_oid)
}

/// Object ids of the in-game players standing inside zone `zone_id`. Empty
/// when the zone isn't in the table (minimal test worlds fall open).
pub(crate) fn players_in_zone(world: &World, zone_id: i32) -> Vec<i32> {
    let Some(zone) = world.data.zone_data.by_id(zone_id) else {
        return Vec::new();
    };
    world
        .in_game_player_oids()
        .filter(|oid| crate::game_loop::helpers::in_zone(world, *oid, zone))
        .collect()
}

/// Sends a packet to all players in a zone, or to everyone if the zone does not exist.
pub(crate) fn broadcast_to_zone(world: &World, zone_id: i32, pkt: &[u8]) {
    if world.data.zone_data.by_id(zone_id).is_none() {
        world.broadcast_to_all_online(pkt);
        return;
    }
    for oid in players_in_zone(world, zone_id) {
        send_to_player(world, oid, pkt.to_vec());
    }
}

/// Whether the creature is in a zone of this kind. Uses the stored flags of a player, and
/// looks up the position for a pet or servitor. False for anything else.
pub(crate) fn has_zone_flag(world: &World, object_id: i32, kind: ZoneKind) -> bool {
    if let Some(flags) = world.objects.get_component::<ZoneFlags>(&object_id) {
        return flags.contains(kind);
    }
    if !crate::game_loop::helpers::is_playable(world, object_id) {
        return false;
    }
    maybe_position(world, object_id)
        .is_some_and(|p| current_zone_mask(world, object_id, (p.x, p.y, p.z)) & kind.bit() != 0)
}

/// Whether an object is in any zone of this kind. False if it has left the world.
pub(crate) fn in_zone(world: &World, object_id: i32, zone_kind: ZoneKind) -> bool {
    maybe_position(world, object_id).is_some_and(|p| {
        world
            .data
            .zone_data
            .zones_at(p.x, p.y, p.z)
            .any(|z| z.kind == zone_kind)
    })
}

/// The effect of a swamp that the client shows at the moment.
#[derive(bevy_ecs::component::Component, Debug, Clone, Copy)]
pub(crate) struct ShownSwampEvent(pub i32);

/// Shows the effect of a swamp to a player who enters it, and removes it when the player
/// leaves.
fn update_swamp_event_trigger(world: &mut World, object_id: i32, event_id: i32) {
    if world
        .objects
        .get_component::<crate::model::Player>(&object_id)
        .is_none()
    {
        return;
    }
    let shown = world
        .objects
        .get_component::<ShownSwampEvent>(&object_id)
        .map_or(0, |s| s.0);
    if shown == event_id {
        return;
    }
    if shown > 0 {
        crate::game_loop::helpers::send_to_player(
            world,
            object_id,
            crate::network::enter_world::event_trigger(shown, false),
        );
    }
    if event_id > 0 {
        crate::game_loop::helpers::send_to_player(
            world,
            object_id,
            crate::network::enter_world::event_trigger(event_id, true),
        );
        world
            .objects
            .add_components(&object_id, ShownSwampEvent(event_id));
    } else {
        world
            .objects
            .remove_component::<ShownSwampEvent>(&object_id);
    }
}
