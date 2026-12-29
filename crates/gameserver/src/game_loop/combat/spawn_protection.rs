//! The protection of a character who has just entered the world.
//!
//! Aggressive monsters ignore a protected player, but the player can still be hurt. Only
//! their pet or servitor is invulnerable. The protection lasts for `PlayerSpawnProtection`
//! seconds, or until the player's first deliberate action.
//!
//! `PlayerTeleportProtection`, which should make a player invulnerable after a teleport,
//! has no effect. See
//! [`crate::config::character::CharacterConfig::player_teleport_protection`].

use crate::model::Player;
use crate::world::World;

/// Starts the protection of a player who enters the world.
pub(crate) fn arm(world: &mut World, player_oid: i32) {
    let secs = world.cfg.character.player_spawn_protection;
    if secs <= 0 {
        return;
    }
    let until = world.tick + secs as u64 * crate::game_loop::time::TICKS_PER_SECOND;
    if let Some(p) = world.objects.get_component_mut::<Player>(&player_oid) {
        p.spawn_protect_end_tick = until;
    }
}

pub(crate) fn is_protected(world: &World, object_id: i32) -> bool {
    world
        .objects
        .get_component::<Player>(&object_id)
        .is_some_and(|p| p.spawn_protect_end_tick > world.tick)
}

/// The player's first deliberate action ends the protection.
pub(crate) fn on_action_request(world: &mut World, client_id: u32, player_oid: i32) {
    if !is_protected(world, player_oid) {
        return;
    }
    if let Some(p) = world.objects.get_component_mut::<Player>(&player_oid) {
        p.spawn_protect_end_tick = 0;
    }
    // In a town the player needs no message, because there are no monsters.
    let in_peace = crate::game_loop::space::zones::has_zone_flag(
        world,
        player_oid,
        crate::data::zone_data::ZoneKind::Peace,
    );
    if !in_peace {
        crate::game_loop::helpers::send_message(
            world,
            client_id,
            "You are no longer protected from aggressive monsters.",
        );
    }
}
