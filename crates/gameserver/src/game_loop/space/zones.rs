//! Zone revalidation — the port of `Creature.revalidateZone(force)` +
//! `ZoneRegion.revalidateZones` + the `Player.revalidateZone` override's
//! compass-code push, driven by the `ZoneData` point queries instead of
//! per-zone character lists (each zone type's enter/exit effect is a diff
//! branch here; with three zone kinds and one consumer each, materializing
//! Java's `ZoneType._characterList` buys nothing).
//!
//! Call sites mirror Java: every movement tick (self-filtered by the
//! 100-unit `last_validate` distance), enter world / teleport / position
//! snaps with `force = true`.

use crate::data::zone_data::ZoneKind;
use crate::game_loop::combat::pvp;
use crate::game_loop::space::position::maybe_position;
use crate::model::components::space::ZoneFlags;
use crate::model::components::stats::Speeds;
use crate::network::server_packets::{self, compass_zone};
use crate::world::World;

use crate::game_loop::helpers::{send_sm_bare_to_player, send_to_player};

/// Java `Creature.revalidateZone(force)` for a player. Recomputes the
/// membership mask at the current position and applies the enter/exit
/// effects of every bit that flipped.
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

    // Compass indicator (`Player.revalidateZone`'s tail): peace icon vs
    // general, only pushed when the code changes. Siege/PvP/altered codes
    // wait for their zone types.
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

    // WaterZone.onEnter/onExit: flip the swim-speed branch and let everyone
    // (self included) re-read the speeds (Java `broadcastUserInfo`).
    let water_bit = crate::data::zone_data::ZoneKind::Water.bit();
    if (old_mask ^ new_mask) & water_bit != 0 {
        let swimming = new_mask & water_bit != 0;
        if let Some(speeds) = world.objects.get_component_mut::<Speeds>(&object_id) {
            speeds.swimming = swimming;
        }
        if swimming {
            crate::game_loop::character::player_info::broadcast_user_info(world, object_id);
        } else {
            // `onExit`: Java skips the broadcast mid-teleport (the arrival
            // sends a full UserInfo anyway).
            if !world
                .objects
                .get_component::<crate::model::Player>(&object_id)
                .is_some_and(|p| p.teleporting)
            {
                crate::game_loop::character::player_info::broadcast_user_info(world, object_id);
            }
        }
    }

    // `Player.revalidateZone`'s tail: `if (Config.ALLOW_WATER) checkWaterState()`.
    // Note this is *not* folded into the transition branch above — Java
    // re-checks on every revalidate, so a player who enters the world already
    // submerged (or is teleported in) starts drowning without ever crossing an
    // edge.
    if world.cfg.general.allow_water {
        crate::game_loop::space::water::check_water_state(world, object_id);
    }

    // SwampZone.onEnter/onExit: refresh the cached move-speed multiplier and,
    // when it actually changed, recompute the speeds and rebroadcast UserInfo
    // (Java's `broadcastUserInfo()` on both edges). The mask bit answers the
    // common "not in any swamp" case without the per-zone walk.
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
        // Speeds only — the swamp multiplier is applied inside
        // `recalculate_stats`, so a plain recompute picks it up.
        crate::game_loop::helpers::recalculate_player_stats(world, object_id);
        crate::game_loop::character::player_info::broadcast_user_info(world, object_id);
    }

    // Quest `onEnterZone` (`addEnterZoneId`): edge-triggered off the quest
    // zone the player stands in. Few zones are listened on, so the scan is
    // short.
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

    // SiegeZone.onEnter/onExit — see `refresh_siege_zone_flag`.
    refresh_siege_zone_flag(world, object_id);
    let arena_bit = ZoneKind::Pvp.bit();
    let left_an_arena = old_mask & arena_bit != 0 && new_mask & arena_bit == 0;
    if left_an_arena && !flags.in_olympiad_stadium {
        flag_after_a_battle_zone(world, object_id);
    }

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

    // CT_0's FishingZone.onEnter/onExit are empty: nothing to do here.
    // Peace/NoRestart have no enter/exit side effects — membership itself is
    // the state their consumers check (`is_inside_peace_zone`; NO_RESTART has
    // no reader in this Mobius version beyond the login-inside teleport).

    // JailZone.onExit (G31): a jailed player who has wandered out of the prison
    // is teleported straight back. Geometry-queried (jail claims no mask bit).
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

    // A `SiegeZone` hands out `ZoneId.SIEGE` only while its battle runs
    // (`SiegeZone.onEnter` returns early otherwise).
    let siege_bit = ZoneKind::Siege.bit();
    if new_mask & siege_bit != 0 && pvp::active_siege_field(world, object_id).is_none() {
        new_mask &= !siege_bit;
    }
    new_mask
}

/// `OlympiadStadiumZone.onEnter`/`onExit`: the combat-zone messages, and only
/// a fighter, an observer or a GM may stay; anyone else is sent to town.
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

/// `PeaceZone`/`NoPvPZone`'s `Config.PEACE_ZONE_MODE` branches and
/// `JailZone`'s `Config.JAIL_IS_PVP`, applied to the geometry mask before
/// anything reads it.
///
/// Java puts these in each zone's `onEnter`, which is the same place in effect:
/// the membership flag is what every consumer tests, so adjusting the mask as
/// it is computed adjusts exactly what Java adjusts.
///
/// Two things about mode **1** worth writing down. It reads
/// `getSiegeState() != 0`, which is *not* `isInSiege()`: the former is set for
/// any registered clan member for the duration of the siege regardless of
/// where they stand, so a participant is exempt in a town peace zone miles from
/// the castle — see [`pvp::has_siege_state`](crate::game_loop::combat::pvp::has_siege_state).
/// And Java tests it in `onEnter` only, so a player whose siege state changes
/// while standing still keeps the flag they entered with; recomputing on every
/// revalidate is *more* responsive, and the difference is only reachable by
/// registering for a siege without moving.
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
            // 2 — peace zones are off entirely.
            2 => mask &= !peace_bit,
            // 1 — a siege participant is exempt.
            1 if crate::game_loop::combat::pvp::has_siege_state(world, object_id) => {
                mask &= !peace_bit
            }
            _ => {}
        }
    }
    // `JailZone.onEnter`: `if (JAIL_IS_PVP) setInsideZone(ZoneId.PVP, true)`.
    // The jail is geometry-queried rather than masked, so this asks the same
    // question the keep-in check does.
    if world.cfg.general.jail_is_pvp && world.data.zone_data.in_jail_zone(pos.0, pos.1, pos.2) {
        mask |= ZoneKind::Pvp.bit();
    }
    mask
}

/// `SiegeZone.onEnter/onExit` for one player: a siege zone is a combat zone only
/// while its castle's siege runs, which the membership mask can't express — so
/// the active-siege state is tracked separately. On a change: flip the flag, show
/// the combat-zone message, rebroadcast UserInfo (the in-siege **crown** bit,
/// Java `updatePlayerSiegeStateFlags` → `updateUserInfo`) and RelationChanged
/// (the attackable siege icon), and — on exit — flag the player.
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
    // UserInfo — the in-siege crown bit (0x80) toggles with zone presence.
    crate::game_loop::character::player_info::broadcast_user_info(world, object_id);
    // RelationChanged — the attackable siege icon vs everyone nearby.
    pvp::broadcast_siege_relation(world, object_id);
    if !now_active_siege {
        flag_after_a_battle_zone(world, object_id);
    }
}

/// On C4 a player who leaves an arena or a siege battlefield is flagged, unless
/// he steps into a peace zone or into another battle zone.
fn flag_after_a_battle_zone(world: &mut World, object_id: i32) {
    if !has_zone_flag(world, object_id, ZoneKind::Peace)
        && !pvp::in_pvp_zone(world, object_id)
        && pvp::active_siege_field(world, object_id).is_none()
    {
        pvp::flag_on_leaving_a_battle_zone(world, object_id);
    }
}

/// Java `Castle.getZone().updateZoneStatusForCharactersInside()` — on siege
/// start/end, re-run the siege-zone check for every in-game player so those
/// standing in the castle's zone gain/lose the in-siege crown + attackable icon
/// the moment the siege flips (they never crossed a zone boundary themselves).
pub(crate) fn refresh_siege_zone_for_all(world: &mut World) {
    let players: Vec<i32> = world.in_game_player_oids().collect();
    for oid in players {
        refresh_siege_zone_flag(world, oid);
    }
}

/// Java `Creature.isInsidePeaceZone(attacker, target)`: true when hostile
/// actions between these two are refused. Both must be playable: a player, a
/// pet or a servitor. Each side's zone is read where that creature stands,
/// while the cursed weapon, level, karma and flag are the owner's.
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
            let target_is_flagged =
                pvp::flag_of(world, pvp::acting_player(world, target_oid)) > 0;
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

/// Java `ZoneType.broadcastPacket` — send `pkt` to every in-game player
/// standing inside zone `zone_id`. A player outside the zone sees nothing,
/// which is the point of running it on the zone rather than a region.
///
/// Falls open to everyone online when the zone isn't in the table, matching
/// the boss-zone gates' convention: the dist always carries the zones this is
/// asked about, so only minimal test worlds reach that branch.
pub(crate) fn broadcast_to_zone(world: &World, zone_id: i32, pkt: &[u8]) {
    if world.data.zone_data.by_id(zone_id).is_none() {
        world.broadcast_to_all_online(pkt);
        return;
    }
    for oid in players_in_zone(world, zone_id) {
        send_to_player(world, oid, pkt.to_vec());
    }
}

/// `player.isInsideZone(kind)` — read off the cached [`ZoneFlags`] the movement
/// path maintains for this exact position, rather than walking the zone grid a
/// second time like [`in_zone`]. A pet or a servitor has no cached flags, so
/// its zones are looked up at its own position. `false` for anything else.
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

/// Whether an object stands in any zone of `zone_kind` right now.
///
/// The kind-based counterpart to [`crate::game_loop::helpers::in_zone`], which
/// tests one already-resolved zone: this one asks the point index, so it suits
/// the "am I in *a* water/peace/fishing zone?" checks that don't have a
/// particular zone in hand. `false` for an object that has left the world.
pub(crate) fn in_zone(world: &World, object_id: i32, zone_kind: ZoneKind) -> bool {
    maybe_position(world, object_id).is_some_and(|p| {
        world
            .data
            .zone_data
            .zones_at(p.x, p.y, p.z)
            .any(|z| z.kind == zone_kind)
    })
}

/// The swamp emitter a player was last shown (CT_0 `SwampZone` `eventId`).
#[derive(bevy_ecs::component::Component, Debug, Clone, Copy)]
pub(crate) struct ShownSwampEvent(pub i32);

/// CT_0 `SwampZone.onEnter`/`onExit`: a player slowed by a swamp with an
/// `eventId` gets `OnEventTrigger(eventId, true)`, and `false` once out.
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
        world.objects.remove_component::<ShownSwampEvent>(&object_id);
    }
}
