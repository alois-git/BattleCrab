//! Fishing, as in aCis: the Fishing skill (1312) casts the line, a fish bites after
//! a while, and the player fights it with Pumping and Reeling (`combat`) until it
//! is caught, gets away, or the time runs out. Which fish bites depends on the lure,
//! the place and the time of day.
//!
//! `fisherman` holds the Fisherman NPC (the fishing skill list and the
//! championship pages), `championship` the Fishing Championship.

pub(crate) mod championship;
pub(crate) mod combat;
pub(crate) mod fisherman;

use bevy_ecs::component::Component;

use crate::data::interlude_fishing_data::{Fish, FishingPlace, FishingPlaceKind};
use crate::data::item_data::kinds::{EtcItemType, WeaponType};
use crate::data::zone_data::ZoneKind;
use crate::game_loop::helpers::{
    client_for_player, send_message_to_player, send_sm_bare_to_player, send_to_player,
};
use crate::game_loop::net::broadcast;
use crate::game_loop::space::position::maybe_position;
use crate::model::Player;
use crate::model::components::combat::Immobilized;
use crate::model::components::skills::{Buffs, SkillBook};
use crate::model::components::space::Position;
use crate::model::inventory::{Inventory, PaperdollSlot};
use crate::network::server_packets::{self as sp, sm_ids};
use crate::scheduler::{ScheduledTask, ms_to_ticks};
use crate::world::World;

pub(crate) use combat::FishCombat;

/// Fishing Expertise, the passive that sets the fish level.
pub(crate) const FISHING_EXPERTISE_SKILL_ID: i32 = 1315;
/// Fisherman's Potion, whose buff lowers the level of the fish.
const FISHERMANS_POTION_SKILL_ID: i32 = 2274;
const HEADING_UNITS_PER_DEGREE: f64 = 65536.0 / 360.0;
/// The line lands this far ahead of the player.
const CAST_DISTANCE: i32 = 300;
/// The sight line to the water starts this far above the feet.
const SIGHT_HEIGHT: i32 = 100;
/// The bob is shown this far above the water.
const BOB_HEIGHT: i32 = 10;
/// The wait before the player learns that no fish is there.
const NO_FISH_WAIT_MS: u64 = 30_000;
/// The wait for a bite differs by up to this many seconds, up or down.
const BITE_WAIT_SPREAD_SECS: i32 = 3;
/// The chance of a bite at a spot that has been fished too often.
const FISHED_OUT_SPOT_BITE_PERCENT: i32 = 10;
/// The highest fish level.
const MAX_FISH_LEVEL: i32 = 27;

/// Present only while fishing.
#[derive(Component, Debug, Clone)]
pub(crate) struct FishingSession {
    /// Where the bob landed, shown in `UserInfo`/`CharInfo`.
    pub bait: (i32, i32, i32),
    pub lure_item_id: i32,
    /// `None` when nothing will bite.
    pub fish: Option<Fish>,
    /// Tells the task of this cast from one of an earlier cast.
    pub cast_seq: u64,
    /// The fight, once the fish bit.
    pub combat: Option<FishCombat>,
}

/// How often the player has cast the line at the same spot.
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct FishingSpot {
    last_bait: (i32, i32),
    repeated_casts: u32,
}

/// Java `Player.isFishing()`.
pub(crate) fn is_fishing(world: &World, player: i32) -> bool {
    world.objects.has_component::<FishingSession>(&player)
}

/// `(_fishX, _fishY, _fishZ)` while fishing, for `UserInfo`/`CharInfo`.
pub(crate) fn bait_location(world: &World, player: i32) -> Option<(i32, i32, i32)> {
    world
        .objects
        .get_component::<FishingSession>(&player)
        .map(|s| s.bait)
}

/// Java `Player.getFishCombat() != null`.
pub(crate) fn in_fish_combat(world: &World, player: i32) -> bool {
    world
        .objects
        .get_component::<FishingSession>(&player)
        .is_some_and(|s| s.combat.is_some())
}

/// Whether `UseItem` hooks this item onto a fishing rod.
pub(crate) fn is_hookable_lure(world: &World, item_id: i32) -> bool {
    world.data.interlude_fishing.lure(item_id).is_some()
}

/// The fishing shots, the only items `UseItem` allows while fishing.
pub(crate) fn is_fishing_shot(item_id: i32) -> bool {
    (6535..=6540).contains(&item_id)
}

/// CT_0 `UseItem`'s lure branch: with a fishing rod in hand, using a lure
/// hooks it in the left hand. `true` when the item was hooked.
pub(crate) fn hook_lure(world: &mut World, player: i32, item_object_id: i32) -> bool {
    let rod = paperdoll_item_id(world, player, PaperdollSlot::RHand);
    if rod == 0 || world.data.item_data.weapon_type(rod) != WeaponType::FishingRod {
        return false;
    }
    let is_lure = world
        .objects
        .get_component::<Inventory>(&player)
        .and_then(|inv| inv.by_object_id(item_object_id))
        .is_some_and(|item| is_hookable_lure(world, item.item_id));
    if !is_lure {
        return false;
    }
    if let Some(inv) = world.objects.get_component_mut::<Inventory>(&player) {
        inv.equip_ammunition(item_object_id);
    }
    crate::game_loop::character::player_info::broadcast_user_info(world, player);
    crate::game_loop::character::inventory::send_inventory_item_list(world, player);
    true
}

/// CT_0 `BowCrossRodListener.notifyUnequiped`: a fishing rod leaving the
/// right hand takes the lure off the left. Called after every paperdoll
/// change; returns the lure's object id when one was taken off.
pub(crate) fn unhook_lure_without_rod(world: &mut World, player: i32) -> Option<i32> {
    let rod = paperdoll_item_id(world, player, PaperdollSlot::RHand);
    if rod != 0 && world.data.item_data.weapon_type(rod) == WeaponType::FishingRod {
        return None;
    }
    let lure = paperdoll_item_id(world, player, PaperdollSlot::LHand);
    let is_lure = world
        .data
        .item_data
        .get(lure)
        .is_some_and(|t| t.etc_item_type == EtcItemType::Lure);
    if !is_lure {
        return None;
    }
    world
        .objects
        .get_component_mut::<Inventory>(&player)
        .and_then(|inv| {
            inv.unequip_body_part(crate::data::item_data::SLOT_L_HAND)
                .pop()
        })
}

fn skill_level(world: &World, player: i32, skill_id: i32) -> i32 {
    world
        .objects
        .get_component::<SkillBook>(&player)
        .and_then(|b| b.0.get(&skill_id).copied())
        .unwrap_or(0)
}

fn player_level(world: &World, player: i32) -> i32 {
    world
        .objects
        .get_component::<Player>(&player)
        .map_or(1, |p| p.level)
}

fn paperdoll_item_id(world: &World, player: i32, slot: PaperdollSlot) -> i32 {
    world
        .objects
        .get_component::<Inventory>(&player)
        .map_or(0, |inv| inv.paperdoll_item_id(slot))
}

/// The game-time night test the lures follow (`GameTimeTaskManager.isNight`).
fn is_night_now(world: &World) -> bool {
    crate::game_loop::upkeep::game_time::is_night_at(world.now_millis())
}

// ---------------------------------------------------------------------------
// The Fishing skill effect
// ---------------------------------------------------------------------------

/// The Fishing skill either cancels the fishing under way or casts the line.
pub(crate) fn cast_line(world: &mut World, player: i32) {
    let Some(is_gm) = world
        .objects
        .get_component::<Player>(&player)
        .map(|p| p.is_gm(&world.data))
    else {
        return;
    };
    if !world.cfg.general.allow_fishing && !is_gm {
        send_message_to_player(world, player, "Fishing is disabled!");
        return;
    }
    if is_fishing(world, player) {
        stop_fishing(world, player);
        send_sm_bare_to_player(
            world,
            player,
            sm_ids::YOUR_ATTEMPT_AT_FISHING_HAS_BEEN_CANCELLED,
        );
        return;
    }
    let rod = paperdoll_item_id(world, player, PaperdollSlot::RHand);
    if rod == 0 || world.data.item_data.weapon_type(rod) != WeaponType::FishingRod {
        send_sm_bare_to_player(
            world,
            player,
            sm_ids::YOU_DO_NOT_HAVE_A_FISHING_POLE_EQUIPPED,
        );
        return;
    }
    let lure = paperdoll_item_id(world, player, PaperdollSlot::LHand);
    if !is_hookable_lure(world, lure) {
        send_sm_bare_to_player(
            world,
            player,
            sm_ids::YOU_MUST_PUT_BAIT_ON_YOUR_HOOK_BEFORE_YOU_CAN_FISH,
        );
        return;
    }
    if world
        .objects
        .has_component::<crate::model::boat::InVehicle>(&player)
    {
        send_sm_bare_to_player(
            world,
            player,
            sm_ids::YOU_CANNOT_FISH_WHILE_RIDING_AS_A_PASSENGER_OF_A_BOAT_IT_S_AGAINST_THE_RULES,
        );
        return;
    }
    let in_store = world
        .objects
        .get_component::<Player>(&player)
        .is_some_and(|p| p.store_type != 0);
    if crate::game_loop::commerce::crafting::is_crafting(world, player) || in_store {
        send_sm_bare_to_player(
            world,
            player,
            sm_ids::YOU_CANNOT_FISH_WHILE_USING_A_RECIPE_BOOK_PRIVATE_MANUFACTURE_OR_PRIVATE_STORE,
        );
        return;
    }
    if crate::game_loop::space::zones::has_zone_flag(world, player, ZoneKind::Water) {
        send_sm_bare_to_player(world, player, sm_ids::YOU_CANNOT_FISH_WHILE_UNDER_WATER);
        return;
    }
    let Some(pos) = maybe_position(world, player) else {
        return;
    };
    let Some((bait, place)) = find_bait_spot(world, &pos) else {
        send_sm_bare_to_player(world, player, sm_ids::YOU_CAN_T_FISH_HERE);
        return;
    };
    // `destroyItem(…, equipedLeftHand, 1, …, false)`: no message.
    let client_id = client_for_player(world, player).unwrap_or(0);
    if !crate::game_loop::character::inventory::take_items(world, client_id, player, lure, 1) {
        send_sm_bare_to_player(world, player, sm_ids::YOU_DO_NOT_HAVE_ENOUGH_BAIT);
        return;
    }
    start_fishing(world, player, lure, bait, place);
}

/// Where a line cast from here lands, or `None` where nobody can fish.
fn find_bait_spot(world: &World, from: &Position) -> Option<((i32, i32, i32), FishingPlace)> {
    let direction = (f64::from(from.heading) / HEADING_UNITS_PER_DEGREE).to_radians();
    let distance = f64::from(CAST_DISTANCE);
    let x = from.x + (direction.cos() * distance) as i32;
    let y = from.y + (direction.sin() * distance) as i32;
    let sight_z = from.z + SIGHT_HEIGHT;
    if !world
        .geo
        .can_see_target(from.x, from.y, sight_z, x, y, sight_z)
    {
        return None;
    }
    let place = fishing_place_at(world, x, y)?;
    let ground_z = world.geo.has_geo(x, y).then(|| {
        let (geo_x, geo_y) = (world.geo.get_geo_x(x), world.geo.get_geo_y(y));
        world.geo.get_next_lower_z(geo_x, geo_y, sight_z)
    });
    let water_z = world
        .data
        .zone_data
        .zones_at_2d(x, y)
        .find(|zone| zone.kind == ZoneKind::Water)
        .map(|zone| zone.territory.max_z)
        .filter(|&water_z| ground_z.is_none_or(|ground_z| ground_z <= water_z));
    let dry_ground_z = ground_z.filter(|_| place.kind == FishingPlaceKind::Special);
    let bait_z = water_z.or(dry_ground_z)?;
    Some(((x, y, bait_z + BOB_HEIGHT), place))
}

fn fishing_place_at(world: &World, x: i32, y: i32) -> Option<FishingPlace> {
    world
        .data
        .zone_data
        .zones_at_2d(x, y)
        .filter(|zone| zone.kind == ZoneKind::Fishing)
        .filter_map(|zone| {
            zone.name
                .strip_prefix("fishing_place_")?
                .parse::<i32>()
                .ok()
        })
        .filter_map(|id| world.data.interlude_fishing.places.get(&id))
        .max_by_key(|place| place.kind)
        .copied()
}

// ---------------------------------------------------------------------------
// The wait for a bite
// ---------------------------------------------------------------------------

fn start_fishing(
    world: &mut World,
    player: i32,
    lure: i32,
    bait: (i32, i32, i32),
    place: FishingPlace,
) {
    crate::game_loop::space::position::stop_movement(world, player);
    world.objects.add_components(&player, Immobilized);

    let repeated_casts = count_casts_at_spot(world, player, (bait.0, bait.1), place.spot_radius);
    let is_fished_out =
        repeated_casts > place.casts_per_spot && world.roll(100) >= FISHED_OUT_SPOT_BITE_PERCENT;
    let group = (!is_fished_out)
        .then(|| random_fish_group(world, lure, place.distribution_id))
        .flatten();
    let fish = group.and_then(|group| random_fish(world, player, group));

    let cast_seq = world.next_request_seq();
    let wait_ms = bite_wait_ms(world, lure, fish.as_ref());
    world.objects.add_components(
        &player,
        FishingSession {
            bait,
            lure_item_id: lure,
            fish,
            cast_seq,
            combat: None,
        },
    );
    send_sm_bare_to_player(world, player, sm_ids::YOU_CAST_YOUR_LINE_AND_START_TO_FISH);
    let is_night_lure = world
        .data
        .interlude_fishing
        .lure(lure)
        .is_some_and(|lure| lure.is_night_lure);
    broadcast::broadcast_including_self(
        world,
        player,
        &sp::ex_fishing_start(
            player,
            group.unwrap_or(0),
            bait,
            is_night_lure,
            world.cfg.general.alt_fish_championship_enabled,
        ),
    );
    send_to_player(world, player, sp::play_music("SF_P_01"));
    world.scheduler.schedule(
        world.tick + ms_to_ticks(wait_ms),
        ScheduledTask::FishingWaitOver {
            player_object_id: player,
            cast_seq,
        },
    );
}

/// How many earlier casts in a row went to this spot.
fn count_casts_at_spot(world: &mut World, player: i32, bait: (i32, i32), spot_radius: i32) -> u32 {
    let is_same_spot = |spot: &&FishingSpot| {
        let dx = i64::from(spot.last_bait.0 - bait.0);
        let dy = i64::from(spot.last_bait.1 - bait.1);
        dx * dx + dy * dy <= i64::from(spot_radius).pow(2)
    };
    let repeated_casts = world
        .objects
        .get_component::<FishingSpot>(&player)
        .filter(is_same_spot)
        .map_or(0, |spot| spot.repeated_casts + 1);
    world.objects.add_components(
        &player,
        FishingSpot {
            last_bait: bait,
            repeated_casts,
        },
    );
    repeated_casts
}

/// The group of fish that bites, or `None` when nothing does. A group is as likely
/// as its number in the place times its number for the lure.
fn random_fish_group(world: &World, lure: i32, distribution_id: i32) -> Option<i32> {
    let fishing = &world.data.interlude_fishing;
    let liked_by = fishing.lure(lure)?.liked_by;
    let distribution = fishing.distributions.get(&distribution_id)?;
    let in_place = if is_night_now(world) {
        distribution.at_night
    } else {
        distribution.by_day
    };
    if world.roll(100) >= in_place.iter().sum() {
        return None;
    }
    let weights: Vec<i32> = std::iter::zip(in_place, liked_by)
        .map(|(in_place, liked)| in_place * liked)
        .collect();
    let total = weights.iter().sum();
    if total == 0 {
        return None;
    }
    let mut left = world.roll(total);
    let group = weights.iter().position(|weight| {
        left -= weight;
        left < 0
    });
    group.map(|group| group as i32)
}

fn random_fish(world: &World, player: i32, group: i32) -> Option<Fish> {
    let level = random_fish_level(world, player);
    let candidates = world.data.interlude_fishing.fish_for(level, group);
    if candidates.is_empty() {
        return None;
    }
    Some(candidates[world.roll(candidates.len() as i32) as usize].clone())
}

fn bite_wait_ms(world: &World, lure: i32, fish: Option<&Fish>) -> u64 {
    let Some(fish) = fish else {
        return NO_FISH_WAIT_MS;
    };
    let bite_speed = world
        .data
        .interlude_fishing
        .lure(lure)
        .map_or(1.0, |lure| lure.bite_speed);
    let spread_secs = world.roll(2 * BITE_WAIT_SPREAD_SECS + 1) - BITE_WAIT_SPREAD_SECS;
    (f64::from(fish.start_combat_time + spread_secs) / bite_speed * 1000.0) as u64
}

/// The wait is over: the fish bites, or the player learns that there was none.
pub(crate) fn handle_wait_over(world: &mut World, player: i32, cast_seq: u64) {
    let Some(session) = world
        .objects
        .get_component::<FishingSession>(&player)
        .filter(|session| session.cast_seq == cast_seq)
    else {
        return;
    };
    if let Some(fish) = session.fish.clone() {
        combat::start_fish_combat(world, player, &fish);
    } else {
        let reason = sm_ids::BAITS_HAVE_BEEN_LOST_BECAUSE_THE_FISH_GOT_AWAY;
        send_sm_bare_to_player(world, player, reason);
        stop_fishing(world, player);
    }
}

/// The level of a Fisherman's Potion at work, if it lowers the fishing mastery.
fn potion_mastery_level(world: &World, player: i32) -> Option<i32> {
    let buffs = world.objects.get_component::<Buffs>(&player)?;
    let potion = buffs
        .0
        .iter()
        .find(|buff| buff.skill_id == FISHERMANS_POTION_SKILL_ID)?;
    // The potions are made for the levels 2, 5, 8 … 23.
    let mastery_level = potion.skill_level * 3 - 1;
    (mastery_level < mastery_level_of(world, player)).then_some(mastery_level)
}

fn mastery_level_of(world: &World, player: i32) -> i32 {
    skill_level(world, player, FISHING_EXPERTISE_SKILL_ID)
}

/// Around the level of the fishing mastery.
fn random_fish_level(world: &World, player: i32) -> i32 {
    let mastery_level =
        potion_mastery_level(world, player).unwrap_or_else(|| mastery_level_of(world, player));
    if mastery_level <= 0 {
        return 1;
    }
    let change = match world.roll(100) {
        ..50 => 0,
        50..85 => -1,
        _ => 1,
    };
    (mastery_level + change).clamp(1, MAX_FISH_LEVEL)
}

// ---------------------------------------------------------------------------
// The end
// ---------------------------------------------------------------------------

/// Reels the line in without a catch. Does nothing to a player who is not fishing.
pub(crate) fn stop_fishing(world: &mut World, player: i32) {
    end_fishing(world, player, false);
}

fn end_fishing(world: &mut World, player: i32, is_caught: bool) {
    let session = world.objects.remove_component::<FishingSession>(&player);
    if session.is_none() {
        return;
    }
    world.objects.remove_component::<Immobilized>(&player);
    let packet = sp::ex_fishing_end(player, is_caught);
    broadcast::broadcast_including_self(world, player, &packet);
    send_sm_bare_to_player(
        world,
        player,
        sm_ids::YOU_REEL_YOUR_LINE_IN_AND_STOP_FISHING,
    );
}

/// CT_0's `Player.useMagic` guards: while fishing only fishing skills may
/// be used, and Pumping/Reeling need a fish on the line. `Some(message)` is
/// the refusal (the second kind also sends `ActionFailed`).
pub(crate) fn refuse_skill(
    world: &World,
    player: i32,
    skill: &crate::model::skill::Skill,
) -> Option<(i16, bool)> {
    use crate::model::skill::effects::SkillEffect;
    let starts = skill
        .effects
        .iter()
        .any(|e| matches!(e, SkillEffect::FishingCast));
    let fights = skill
        .effects
        .iter()
        .any(|e| matches!(e, SkillEffect::Pumping { .. } | SkillEffect::Reeling { .. }));
    if is_fishing(world, player) && !starts && !fights {
        return Some((sm_ids::ONLY_FISHING_SKILLS_MAY_BE_USED_AT_THIS_TIME, false));
    }
    if fights && !in_fish_combat(world, player) {
        let message = if skill.id == combat::PUMPING_SKILL_ID {
            sm_ids::YOU_MAY_ONLY_USE_THE_PUMPING_SKILL_WHILE_YOU_ARE_FISHING
        } else {
            sm_ids::YOU_MAY_ONLY_USE_THE_REELING_SKILL_WHILE_YOU_ARE_FISHING
        };
        return Some((message, true));
    }
    None
}
