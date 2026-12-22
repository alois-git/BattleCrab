//! CT_0 Interlude fishing: the Fishing skill (1312) casts the line, a
//! `LookingForFishTask` waits for a bite, then the pumping/reeling mini-game
//! (`combat`) is fought until the fish is caught, gets away, or the time runs
//! out. Ported from CT_0 `Player.startFishing` / `startLookingForFishTask` /
//! `startFishCombat` / `endFishing`, `LookingForFishTask` and the `Fishing`
//! skill effect.
//!
//! `fisherman` holds the Fisherman NPC (the fishing skill list and the
//! championship pages), `championship` the Fishing Championship.

pub(crate) mod championship;
pub(crate) mod combat;
pub(crate) mod fisherman;

use bevy_ecs::component::Component;

use crate::data::interlude_fishing_data::Fish;
use crate::data::item_data::kinds::{EtcItemType, WeaponType};
use crate::data::zone_data::ZoneKind;
use crate::game_loop::helpers::{
    client_for_player, is_dead, send_message_to_player, send_sm_bare_to_player, send_to_player,
};
use crate::game_loop::net::broadcast;
use crate::game_loop::space::position::maybe_position;
use crate::model::Player;
use crate::model::components::combat::Immobilized;
use crate::model::components::skills::{Buffs, SkillBook};
use crate::model::inventory::{Inventory, PaperdollSlot};
use crate::network::server_packets::{self as sp, sm_ids};
use crate::scheduler::{ScheduledTask, ms_to_ticks};
use crate::world::World;

pub(crate) use combat::FishCombat;

/// Fishing Expertise, the passive that sets the fish level.
pub(crate) const FISHING_EXPERTISE_SKILL_ID: i32 = 1315;
/// Fisherman's Potion, whose buff caps the fish level.
const FISHERMANS_POTION_SKILL_ID: i32 = 2274;
/// Java's `Fishing` effect: the bob lands 90 to 250 units ahead.
const MIN_BAIT_DISTANCE: i32 = 90;
const MAX_BAIT_DISTANCE: i32 = 250;
/// `LookingForFishTask` first runs 10 s after the cast, and gives up 10 s
/// after the fish's `startCombatTime`.
const LOOK_FIRST_DELAY_MS: u64 = 10_000;
const LOOK_GRACE_MS: u64 = 10_000;
/// The Hot Springs Lure.
const HOT_SPRINGS_LURE: i32 = 8548;
/// The Old Box group a Hot Springs Lure can haul in.
const HOT_SPRINGS_FISH_GROUP: i32 = 10;
/// The highest fish level.
const MAX_FISH_LEVEL: i32 = 27;
/// Java's `fish.setFishGroup(-1)`: a lure used at the wrong time of day
/// catches nothing.
const NO_BITE_GROUP: i32 = -1;

/// Java `Player._fishing` and the state around it (`_fishX/Y/Z`, `_lure`,
/// `_fish`, `_taskForFish`, `_fishCombat`). Present only while fishing.
#[derive(Component, Debug, Clone)]
pub(crate) struct FishingSession {
    /// Where the bob landed (`_fishX/Y/Z`), shown in `UserInfo`/`CharInfo`.
    pub bait: (i32, i32, i32),
    /// The lure the cast used (`_lure.getId()`).
    pub lure_item_id: i32,
    /// The fish on the line (`_fish`, a copy of the table row); its group is
    /// `-1` when the lure does not fit the time of day.
    pub fish: Fish,
    /// The live `LookingForFishTask`, if any.
    pub looking: Option<LookingForFish>,
    /// The mini-game, once the fish bit (`_fishCombat`).
    pub combat: Option<FishCombat>,
}

/// Java `LookingForFishTask`'s captured fields. `seq` tells the live task
/// from a stopped one still in the scheduler.
#[derive(Debug, Clone, Copy)]
pub(crate) struct LookingForFish {
    pub seq: u64,
    pub end_tick: u64,
    pub period_ms: u64,
    pub guts_check: f64,
    pub is_noob: bool,
    pub is_upper_grade: bool,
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

/// Java `Item.isNightLure()`.
pub(crate) fn is_night_lure(item_id: i32) -> bool {
    (8505..=8513).contains(&item_id) || item_id == 8485
}

/// The lures `UseItem` hooks onto a fishing rod (CT_0's id list).
pub(crate) fn is_hookable_lure(item_id: i32) -> bool {
    (6519..=6528).contains(&item_id)
        || (7610..=7613).contains(&item_id)
        || (7807..=7809).contains(&item_id)
        || (8484..=8486).contains(&item_id)
        || (8505..=8513).contains(&item_id)
        || item_id == HOT_SPRINGS_LURE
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
    let Some(inv) = world.objects.get_component_mut::<Inventory>(&player) else {
        return false;
    };
    let Some(item_id) = inv.by_object_id(item_object_id).map(|it| it.item_id) else {
        return false;
    };
    if !is_hookable_lure(item_id) {
        return false;
    }
    inv.equip_ammunition(item_object_id);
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

/// CT_0 `handlers/skill/effects/Fishing.instant`: the Fishing skill either
/// cancels the fishing under way or casts the line.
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
        if in_fish_combat(world, player) {
            combat::do_die(world, player, false);
        } else {
            end_fishing(world, player, false);
        }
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
    let lure_is_lure = world
        .data
        .item_data
        .get(lure)
        .is_some_and(|t| t.etc_item_type == EtcItemType::Lure);
    if lure == 0 || !lure_is_lure {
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
    // A random distance first, then every distance from the farthest in.
    let radian = (f64::from(pos.heading) / 182.044444444).to_radians();
    let (sin, cos) = radian.sin_cos();
    let bait_at = |distance: i32| {
        (
            (f64::from(pos.x) + cos * f64::from(distance)) as i32,
            (f64::from(pos.y) + sin * f64::from(distance)) as i32,
        )
    };
    let first = world.roll(MAX_BAIT_DISTANCE - MIN_BAIT_DISTANCE + 1) + MIN_BAIT_DISTANCE;
    let mut found = None;
    for distance in std::iter::once(first).chain((MIN_BAIT_DISTANCE..=MAX_BAIT_DISTANCE).rev()) {
        let (x, y) = bait_at(distance);
        if let Some(z) = bait_z(world, (pos.x, pos.y, pos.z), x, y) {
            found = Some((x, y, z));
            break;
        }
    }
    let Some(bait) = found else {
        send_sm_bare_to_player(world, player, sm_ids::YOU_CAN_T_FISH_HERE);
        return;
    };
    // `destroyItem(…, equipedLeftHand, 1, …, false)`: no message.
    let client_id = client_for_player(world, player).unwrap_or(0);
    if !crate::game_loop::character::inventory::take_items(world, client_id, player, lure, 1) {
        send_sm_bare_to_player(world, player, sm_ids::YOU_DO_NOT_HAVE_ENOUGH_BAIT);
        return;
    }
    start_fishing(world, player, lure, bait);
}

/// The fishing and water zones under `(x, y)` (Java's `getZones(x, y)` walk,
/// which stops once it holds one of each), then `computeBaitZ`: the bob sits
/// on the water surface, which the caster must see and the ground must not
/// rise above.
fn bait_z(world: &World, from: (i32, i32, i32), x: i32, y: i32) -> Option<i32> {
    let mut fishing = false;
    let mut water_z = None;
    for zone in world.data.zone_data.zones_at_2d(x, y) {
        match zone.kind {
            ZoneKind::Fishing => fishing = true,
            ZoneKind::Water => water_z = Some(zone.territory.max_z),
            _ => {}
        }
        if fishing && water_z.is_some() {
            break;
        }
    }
    if !fishing {
        return None;
    }
    let z = water_z?;
    if !world.geo.can_see_target(from.0, from.1, from.2, x, y, z) {
        return None;
    }
    if world.geo.has_geo(x, y)
        && (world.geo.get_height(x, y, z) > z || world.geo.get_height(x, y, from.2) > z)
    {
        return None;
    }
    Some(z)
}

// ---------------------------------------------------------------------------
// Player.startFishing and the bite wait
// ---------------------------------------------------------------------------

/// Java `Player.startFishing(x, y, z)`.
pub(crate) fn start_fishing(world: &mut World, player: i32, lure: i32, bait: (i32, i32, i32)) {
    crate::game_loop::space::position::stop_movement(world, player);
    world.objects.add_components(&player, Immobilized);

    let level = random_fish_level(world, player);
    let grade = random_fish_grade(lure);
    let mut group = random_fish_group(world, lure, grade);
    if lure == HOT_SPRINGS_LURE
        && level >= 20
        && world.roll(47) < 5
        && in_hot_springs_fishing_place(world, bait.0, bait.1)
    {
        group = HOT_SPRINGS_FISH_GROUP;
    }
    let candidates: Vec<Fish> = world
        .data
        .interlude_fishing
        .fish_for(level, group, grade)
        .into_iter()
        .cloned()
        .collect();
    // The session exists from here on: Java sets `_fishing` before the fish
    // lookup, and its "not defined" branch ends the fishing it began.
    let Some(mut fish) = (!candidates.is_empty())
        .then(|| candidates[world.roll(candidates.len() as i32) as usize].clone())
    else {
        tracing::warn!(
            "FishData: Cannot find any fish for level: {level} group: {group} and grade: {grade}!"
        );
        let placeholder = Fish {
            fish_group_id: group,
            fish_level: level,
            fish_grade: grade,
            ..Fish::default()
        };
        insert_session(world, player, lure, bait, placeholder);
        send_message_to_player(world, player, "Error - Fish are not defined");
        end_fishing(world, player, false);
        return;
    };
    send_sm_bare_to_player(world, player, sm_ids::YOU_CAST_YOUR_LINE_AND_START_TO_FISH);
    if is_night_now(world) != is_night_lure(lure) {
        fish.fish_group_id = NO_BITE_GROUP;
    }
    let fish_group = fish.fish_group_id;
    insert_session(world, player, lure, bait, fish);
    broadcast::broadcast_including_self(
        world,
        player,
        &sp::ex_fishing_start(player, fish_group, bait, is_night_lure(lure)),
    );
    send_to_player(world, player, sp::play_music("SF_P_01"));
    start_looking_for_fish(world, player);
}

fn insert_session(world: &mut World, player: i32, lure: i32, bait: (i32, i32, i32), fish: Fish) {
    world.objects.add_components(
        &player,
        FishingSession {
            bait,
            lure_item_id: lure,
            fish,
            looking: None,
            combat: None,
        },
    );
}

/// Java `Player.isInHotSpringsFishingPlace`: retail fishing places 2 to 11.
fn in_hot_springs_fishing_place(world: &World, x: i32, y: i32) -> bool {
    world.data.zone_data.zones_at_2d(x, y).any(|zone| {
        zone.kind == ZoneKind::Fishing
            && zone
                .name
                .strip_prefix("fishing_place_")
                .and_then(|n| n.parse::<i32>().ok())
                .is_some_and(|place| (2..=11).contains(&place))
    })
}

/// Java `Player.startLookingForFishTask`: the bite check runs 10 s after
/// the cast, then every `gutsCheckTime` × a factor the lure picks.
fn start_looking_for_fish(world: &mut World, player: i32) {
    if is_dead(world, player) {
        return;
    }
    let seq = world.next_request_seq();
    let now = world.tick;
    let Some(session) = world.objects.get_component_mut::<FishingSession>(&player) else {
        return;
    };
    if session.looking.is_some() {
        return;
    }
    let lure = session.lure_item_id;
    let guts_check_time = i64::from(session.fish.guts_check_time);
    // CT_0's lists, tested in this order: 8507, 8510 and 8513 sit in both the
    // second and the third list, and the second wins.
    let factor = if [6519, 6522, 6525, 8505, 8508, 8511].contains(&lure) {
        133
    } else if [6520, 6523, 6526, 6528].contains(&lure)
        || (8505..=8513).contains(&lure)
        || (7610..=7613).contains(&lure)
        || (7807..=7809).contains(&lure)
        || (8484..=8486).contains(&lure)
    {
        100
    } else if [6521, 6524, 6527, 8507, 8510, 8513, HOT_SPRINGS_LURE].contains(&lure) {
        66
    } else {
        0
    };
    // A zero period makes Java's `scheduleAtFixedRate` throw, so no task runs.
    let period_ms = u64::try_from(guts_check_time * factor).unwrap_or(0);
    if period_ms == 0 {
        return;
    }
    let start_combat_ms = u64::try_from(session.fish.start_combat_time).unwrap_or(0) * 1000;
    session.looking = Some(LookingForFish {
        seq,
        end_tick: now + ms_to_ticks(start_combat_ms + LOOK_GRACE_MS),
        period_ms,
        guts_check: session.fish.fish_guts,
        is_noob: session.fish.fish_grade == 0,
        is_upper_grade: session.fish.fish_grade == 2,
    });
    world.scheduler.schedule(
        now + ms_to_ticks(LOOK_FIRST_DELAY_MS),
        ScheduledTask::FishingLookForFish {
            player_object_id: player,
            seq,
        },
    );
}

/// One run of `LookingForFishTask`.
pub(crate) fn handle_look_for_fish(world: &mut World, player: i32, seq: u64) {
    let Some((look, group)) = world
        .objects
        .get_component::<FishingSession>(&player)
        .and_then(|s| {
            s.looking
                .filter(|l| l.seq == seq)
                .map(|l| (l, s.fish.fish_group_id))
        })
    else {
        return;
    };
    // Fixed rate: the next run is booked before this one does anything.
    world.scheduler.schedule(
        world.tick + ms_to_ticks(look.period_ms).max(1),
        ScheduledTask::FishingLookForFish {
            player_object_id: player,
            seq,
        },
    );
    if world.tick >= look.end_tick {
        end_fishing(world, player, false);
        return;
    }
    if group == NO_BITE_GROUP {
        return;
    }
    if look.guts_check > f64::from(world.roll(100)) {
        stop_looking_for_fish(world, player);
        combat::start_fish_combat(world, player, look.is_noob, look.is_upper_grade);
    }
}

/// Java `Player.stopLookingForFishTask`.
fn stop_looking_for_fish(world: &mut World, player: i32) {
    if let Some(session) = world.objects.get_component_mut::<FishingSession>(&player) {
        session.looking = None;
    }
}

/// Java `Player.getRandomFishGrade`: beginner lures 0, luminous 2, else 1.
fn random_fish_grade(lure: i32) -> i32 {
    match lure {
        7807 | 7808 | 7809 | 8486 => 0,
        8485 | 8506 | 8509 | 8512 => 2,
        _ => 1,
    }
}

/// Java `Player.getRandomFishGroup(grade)`: the lure's colour prefers one
/// shape of fish.
fn random_fish_group(world: &World, lure: i32, grade: i32) -> i32 {
    let check = world.roll(100);
    // (preferred, second, third) for the 55/23/22 split of the coloured lures.
    let split = |a: i32, b: i32, c: i32| {
        if check <= 54 {
            a
        } else if check <= 77 {
            b
        } else {
            c
        }
    };
    let even = |a: i32, b: i32, c: i32| {
        if check <= 33 {
            a
        } else if check <= 66 {
            b
        } else {
            c
        }
    };
    match grade {
        0 => match lure {
            7807 => split(5, 4, 6),
            7808 => split(4, 6, 5),
            7809 => split(6, 5, 4),
            8486 => even(4, 5, 6),
            _ => 1,
        },
        1 => match lure {
            7610..=7613 => 3,
            6519 | 8505 | 6520 | 6521 | 8507 => normal_split(check, 1, 0, 54),
            6522 | 8508 | 6523 | 6524 | 8510 => normal_split(check, 0, 1, 54),
            6525 | 8511 | 6526 | 6527 | 8513 => normal_split(check, 2, 1, 55),
            6528 | HOT_SPRINGS_LURE | 8484 => even(0, 1, 2),
            _ => 1,
        },
        2 => match lure {
            8506 => split(8, 7, 9),
            8509 => split(7, 9, 8),
            8512 => split(9, 8, 7),
            8485 => even(7, 8, 9),
            _ => 1,
        },
        _ => 1,
    }
}

/// The normal-grade coloured lures: the preferred group up to `first_cut`,
/// then the other two shapes, then a fish box (3) above 94. The yellow
/// lures cut at 55 where the others cut at 54.
fn normal_split(check: i32, preferred: i32, second: i32, first_cut: i32) -> i32 {
    let third = 3 - preferred - second;
    if check <= first_cut {
        preferred
    } else if check <= 74 {
        second
    } else if check <= 94 {
        // The yellow lure's tail is purple (0); for green and purple it is
        // ugly (2) — `3 - preferred - second` gives both.
        third
    } else {
        3
    }
}

/// Java `Player.getRandomFishLvl`: around the Fishing Expertise level, capped
/// by a Fisherman's Potion.
fn random_fish_level(world: &World, player: i32) -> i32 {
    let mut skill = skill_level(world, player, FISHING_EXPERTISE_SKILL_ID);
    if let Some(potion_level) = world.objects.get_component::<Buffs>(&player).and_then(|b| {
        b.0.iter()
            .find(|x| x.skill_id == FISHERMANS_POTION_SKILL_ID)
            .map(|x| x.skill_level)
    }) {
        // The potion's `<power>` is 2, 5, 8 … 23 for levels 1 to 8.
        skill = skill.min(potion_level * 3 - 1);
    }
    if skill <= 0 {
        return 1;
    }
    let check = world.roll(100);
    if check <= 50 {
        skill
    } else if check <= 85 {
        (skill - 1).max(1)
    } else {
        (skill + 1).min(MAX_FISH_LEVEL)
    }
}

// ---------------------------------------------------------------------------
// Player.endFishing
// ---------------------------------------------------------------------------

/// Java `Player.endFishing(win)`.
pub(crate) fn end_fishing(world: &mut World, player: i32, win: bool) {
    let Some(session) = world.objects.remove_component::<FishingSession>(&player) else {
        return;
    };
    if session.combat.is_none() {
        send_sm_bare_to_player(
            world,
            player,
            sm_ids::BAITS_HAVE_BEEN_LOST_BECAUSE_THE_FISH_GOT_AWAY,
        );
    }
    broadcast::broadcast_including_self(world, player, &sp::ex_fishing_end(player, win));
    send_sm_bare_to_player(
        world,
        player,
        sm_ids::YOU_REEL_YOUR_LINE_IN_AND_STOP_FISHING,
    );
    world.objects.remove_component::<Immobilized>(&player);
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
