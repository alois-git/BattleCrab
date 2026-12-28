//! Falling damage (`EnableFallingDamage`), with the rule of the official C4
//! server.
//!
//! A walking player follows the ground of the geodata, so stepping off a cliff
//! shows as a sudden descent. The descent is added up over 800 ms. Only the
//! server's own steps count: a teleport, a boat, a fly skill or a position sent
//! by the client can never look like a fall.

use crate::data::zone_data::ZoneKind;
use crate::game_loop::abnormal::is_hp_blocked;
use crate::game_loop::helpers::{is_dead, send_sm_to_player};
use crate::model::Player;
use crate::model::components::player::AdminFlags;
use crate::model::components::space::RecentDescent;
use crate::model::components::stats::{StatModifiers, Vitals};
use crate::model::stats::Stat;
use crate::network::server_packets::{SmParam, sm_ids};
use crate::world::World;

const DESCENT_WINDOW_TICKS: u64 = 8;

/// A smaller descent is a slope or a flight of stairs, even for a player who can
/// fall from a low height only.
const MIN_FALL_HEIGHT: i32 = 100;

const WATER_DAMAGE_SHARE: f64 = 0.1;

/// Adds the steps of this tick to what each player already went down.
pub(crate) fn add_descents(world: &mut World, descents: &[(i32, i32)]) {
    let now = world.tick;
    for &(player_oid, descent) in descents {
        if let Some(recent) = world.objects.get_component_mut::<RecentDescent>(&player_oid) {
            recent.height += descent;
        } else {
            world.objects.add_components(
                &player_oid,
                RecentDescent {
                    height: descent,
                    window_end_tick: now + DESCENT_WINDOW_TICKS,
                },
            );
        }
    }
}

/// `(excess / 10)²`, where the excess is what the fall has over the safe height
/// of the class. Acrobatics (173) has a negative `Stat::Fall`, which reduces the
/// excess.
///
/// For example, a Human Fighter (safe height 250) who falls from 450 loses
/// (200 / 10)² = 400 HP.
pub(crate) fn fall_damage(world: &World, player_oid: i32, fall_height: i32) -> f64 {
    if !world.cfg.general.enable_falling_damage || fall_height <= MIN_FALL_HEIGHT {
        return 0.0;
    }
    let Some(safe_fall_height) = world
        .objects
        .get_component::<Player>(&player_oid)
        .and_then(|player| world.data.player_templates.get(player.base_class_id))
        .map(|template| template.base_safe_fall_height)
    else {
        return 0.0;
    };
    let height_over_safe = (fall_height - safe_fall_height) as f64;
    let excess = match world.objects.get_component::<StatModifiers>(&player_oid) {
        Some(modifiers) => {
            crate::model::stat_finalize::finalize(modifiers, Stat::Fall, height_over_safe)
        }
        None => height_over_safe,
    };
    if excess <= 0.0 {
        return 0.0;
    }
    let share = if crate::game_loop::space::zones::has_zone_flag(world, player_oid, ZoneKind::Water)
    {
        WATER_DAMAGE_SHARE
    } else {
        1.0
    };
    (excess / 10.0).powi(2) * share
}

/// Hurts the players whose 800 ms are over and who went down too far. A fall
/// never kills.
pub(crate) fn falling_damage_tick(world: &mut World) {
    let now = world.tick;
    let mut due: Vec<(i32, i32)> = Vec::new();
    world
        .objects
        .for_each_mut::<(&Player, &RecentDescent)>(|(player, recent)| {
            if recent.window_end_tick <= now {
                due.push((player.object_id, recent.height));
            }
        });
    for (player_oid, fall_height) in due {
        world
            .objects
            .remove_component::<RecentDescent>(&player_oid);
        let is_flying = world
            .objects
            .get_component::<Player>(&player_oid)
            .is_some_and(Player::is_flying);
        let is_invulnerable = world
            .objects
            .get_component::<AdminFlags>(&player_oid)
            .is_some_and(|flags| flags.invul)
            || is_hp_blocked(world, player_oid);
        if is_flying || is_invulnerable || is_dead(world, player_oid) {
            continue;
        }
        let Some(current_hp) = world
            .objects
            .get_component::<Vitals>(&player_oid)
            .map(|vitals| vitals.cur_hp)
        else {
            continue;
        };
        let damage = fall_damage(world, player_oid, fall_height)
            .min(current_hp - 1.0)
            .floor();
        if damage < 1.0 {
            continue;
        }
        crate::game_loop::combat::player_receive_damage_ex(
            world, player_oid, player_oid, damage, true,
        );
        send_sm_to_player(
            world,
            player_oid,
            sm_ids::YOU_RECEIVED_S1_DAMAGE_FROM_TAKING_A_HIGH_FALL,
            &[SmParam::Int(damage as i32)],
        );
    }
}
