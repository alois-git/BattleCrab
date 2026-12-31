//! Riding: the commands `//ride_strider`, `//ride_wyvern` and `//unride`, and what they
//! share with the rest of the game.
//!
//! A mounted player has the speed and the size of the mount. A wyvern (`mount_type == 2`)
//! also flies.

use crate::game_loop::combat::{pvp, target};
use crate::game_loop::helpers::{
    is_gm, send_message, send_sm_bare_to_client, send_sm_bare_to_player,
};
use crate::game_loop::net::broadcast;
use crate::game_loop::siege;
use crate::game_loop::space::position::maybe_position;
use crate::game_loop::time::TICKS_PER_SECOND;
use crate::model::Player;
use crate::model::components::skills::SkillBook;
use crate::model::components::space::Collision;
use crate::model::inventory::{Inventory, PaperdollSlot};
use crate::model::skill::target::OperateType;
use crate::network::server_packets::{self, SmParam, sm_ids};
use crate::world::World;

const WYVERN_MOUNT_TYPE: u8 = 2;
const WYVERN_BREATH: i32 = 4289;

/// The mount types of the client.
pub(crate) const STRIDER: u8 = 1;
pub(crate) const WYVERN: u8 = 2;

/// What a GM can ride, with the mount type of the client: 1 strider, 2 wyvern.
pub(super) enum Mount {
    Strider,
    Wyvern,
}

impl Mount {
    fn npc_id(&self) -> i32 {
        match self {
            Mount::Strider => 12526,
            Mount::Wyvern => 12621,
        }
    }

    fn mount_type(&self) -> u8 {
        match self {
            Mount::Strider => 1,
            Mount::Wyvern => 2,
        }
    }
}

/// The target if it is another player, otherwise the GM.
pub(super) fn ride_target(world: &World, object_id: i32) -> i32 {
    target::current(world, object_id)
        .filter(|&oid| oid != object_id && world.objects.has_component::<Player>(&oid))
        .unwrap_or(object_id)
}

/// `//ride_strider` and `//ride_wyvern`: puts the target or the GM on a mount, unless they
/// are already riding or have a pet or servitor.
pub(super) fn admin_ride(world: &mut World, client_id: u32, object_id: i32, mount: Mount) {
    let target = ride_target(world, object_id);
    if has_mount_or_summon(world, target) {
        send_message(world, client_id, "Target already have a summon.");
        return;
    }
    mount_player(world, target, mount.npc_id(), mount.mount_type());
}

/// Whether the player is already riding or has a pet or servitor. Then they cannot mount.
fn has_mount_or_summon(world: &World, target: i32) -> bool {
    world
        .objects
        .get_component::<Player>(&target)
        .is_some_and(Player::is_mounted)
        || crate::game_loop::servitor::servitor_of(world, target).is_some()
        || crate::game_loop::servitor::pet_of(world, target).is_some()
}

/// Puts a player on a mount: the hands are emptied, toggle skills stop, and speed and size
/// change. The mount has the level of its rider. Returns false if the weapon cannot be
/// taken off.
pub(crate) fn mount_player(world: &mut World, target: i32, npc_id: i32, mount_type: u8) -> bool {
    // With a weapon in the hand the client would show a ghostly mount that does not move.
    if !disarm_hands(world, target) {
        return false;
    }
    stop_all_toggles(world, target);
    // An own pet keeps its level, any other mount has the level of its rider.
    let pet_level = crate::game_loop::servitor::pet_of(world, target)
        .filter(|&pet| crate::game_loop::npc::npc_id_of(world, pet) == Some(npc_id))
        .and_then(|pet| {
            world
                .objects
                .get_component::<crate::model::components::summons::PetOf>(&pet)
        })
        .map(|pet| pet.level);
    if let Some(p) = world.objects.get_component_mut::<Player>(&target) {
        p.mount_type = mount_type;
        p.mount_npc_id = npc_id;
        p.mount_level = pet_level.unwrap_or(p.level);
    }
    if mount_type == WYVERN {
        learn_wyvern_breath(world, target);
    }
    // The rider gets the size of the mount.
    if let Some(t) = world.data.npc_data.get(npc_id) {
        let (radius, height) = (t.collision_radius, t.collision_height);
        world
            .objects
            .add_components(&target, Collision { radius, height });
    }
    // A pet that the player mounts keeps its food. Otherwise the bar is full.
    let inherited = crate::game_loop::servitor::pet_of(world, target)
        .and_then(|pet| {
            world
                .objects
                .get_component::<crate::model::components::summons::PetOf>(&pet)
        })
        .map(|p| p.fed);
    start_feed(world, target, inherited);
    crate::game_loop::helpers::recalculate_player_stats_and_vitals(world, target);
    broadcast_ride(world, target, true);
    crate::game_loop::character::player_info::broadcast_user_info(world, target);
    // The client loses the visual effects when it draws the mount, so they are sent again a
    // little later.
    crate::game_loop::abnormal::schedule_visual_refresh(world, target);
    true
}

/// The rider has the skill only as long as the ride lasts, so it is not saved.
fn learn_wyvern_breath(world: &mut World, rider: i32) {
    if let Some(book) = world.objects.get_component_mut::<SkillBook>(&rider) {
        book.0.insert(WYVERN_BREATH, 1);
    }
    super::refresh_skill_list(world, rider);
}

fn forget_wyvern_breath(world: &mut World, rider: i32) {
    crate::game_loop::skills::remove_player_skill(world, rider, WYVERN_BREATH);
    super::refresh_skill_list(world, rider);
}

/// Takes the weapon and the shield off. Returns false if that is impossible, because a
/// cursed weapon stays in the hand.
fn disarm_hands(world: &mut World, target: i32) -> bool {
    if world
        .objects
        .get_component::<Player>(&target)
        .is_some_and(|p| p.cursed_weapon_equipped_id != 0)
    {
        return false;
    }
    let client_id = super::helpers::client_for_player(world, target).unwrap_or(0);
    for slot in [PaperdollSlot::RHand, PaperdollSlot::LHand] {
        let Some((item_object_id, item_id, enchant)) = world
            .objects
            .get_component::<Inventory>(&target)
            .and_then(|inv| {
                let oid = inv.paperdoll_object_id(slot);
                (oid != 0).then(|| {
                    (
                        oid,
                        inv.paperdoll_item_id(slot),
                        inv.paperdoll_enchant_level(slot),
                    )
                })
            })
        else {
            continue;
        };
        crate::game_loop::items::unequip_if_worn(world, client_id, target, item_object_id);
        if enchant > 0 {
            super::helpers::send_sm_to_client(
                world,
                client_id,
                sm_ids::THE_EQUIPMENT_S1_S2_HAS_BEEN_REMOVED,
                &[SmParam::Int(enchant), SmParam::ItemName(item_id)],
            );
        } else {
            super::helpers::send_sm_to_client(
                world,
                client_id,
                sm_ids::S1_HAS_BEEN_DISARMED,
                &[SmParam::ItemName(item_id)],
            );
        }
    }
    true
}

/// Stops all toggle skills. They cannot be used while riding.
fn stop_all_toggles(world: &mut World, target: i32) {
    // Whether a skill is a toggle does not depend on its level, so level 1 is enough.
    crate::game_loop::skills::effects::expire_buffs_where(world, target, |world, buff| {
        world
            .data
            .skill_data
            .get(buff.skill_id, 1)
            .is_some_and(|s| s.operate_type == OperateType::Toggle)
    });
}

/// Gets a player off the mount, unless they are too high in the air. The food that is left
/// goes back to the pet. The timer for the food ends by itself.
pub(crate) fn dismount(world: &mut World, target: i32) {
    if !world
        .objects
        .get_component::<Player>(&target)
        .is_some_and(Player::is_mounted)
    {
        return;
    }
    let Some(pos) = maybe_position(world, target) else {
        return;
    };
    // A rider more than 300 above the ground, or very high up, must first go lower. Over
    // water it is allowed.
    let water_below = world
        .data
        .zone_data
        .zones_at(pos.x, pos.y, pos.z - 300)
        .any(|z| z.kind == crate::data::zone_data::ZoneKind::Water);
    if !water_below {
        // This asks for the timer of drowning, not for the water zone. With `AllowWater`
        // off a rider high above the sea cannot get off.
        let swimming = crate::game_loop::space::water::is_drowning_task_active(world, target);
        let client = super::helpers::client_for_player(world, target);
        if !swimming && pos.z > 10000 {
            if let Some(cid) = client {
                send_sm_bare_to_client(
                    world,
                    cid,
                    sm_ids::YOU_ARE_NOT_ALLOWED_TO_DISMOUNT_AT_THIS_LOCATION,
                );
            }
            return;
        }
        if world.geo.get_height(pos.x, pos.y, pos.z) + 300 < pos.z {
            if let Some(cid) = client {
                send_sm_bare_to_client(world, cid, sm_ids::YOU_CANNOT_DISMOUNT_FROM_THIS_ELEVATION);
            }
            return;
        }
    } else {
        // A rider who falls into the water gets another `UserInfo` after 1.5 seconds.
        // Otherwise the client would keep the running speed under water.
        world.scheduler.schedule(
            world.tick + 15,
            crate::scheduler::ScheduledTask::DismountWaterUserInfo { object_id: target },
        );
    }
    // The pet keeps the food that is left.
    let (collar, feed) = world
        .objects
        .get_component::<Player>(&target)
        .map_or((0, 0), |p| (p.mount_collar_object_id, p.mount_feed));
    if collar != 0
        && let Some(pets) = world
            .objects
            .get_component_mut::<crate::model::components::summons::PlayerPets>(&target)
        && let Some(row) = pets.0.get_mut(&collar)
    {
        row.fed = feed;
    }
    let was_flying = world
        .objects
        .get_component::<Player>(&target)
        .is_some_and(Player::is_flying);
    if was_flying {
        forget_wyvern_breath(world, target);
    }
    if let Some(p) = world.objects.get_component_mut::<Player>(&target) {
        p.mount_type = 0;
        p.mount_npc_id = 0;
        p.mount_level = 0;
        p.mount_feed = 0;
        p.mount_collar_object_id = 0;
    }
    // Empties the bar. `set_current_feed` would need the mount, which is already gone.
    super::helpers::send_to_player(
        world,
        target,
        server_packets::setup_gauge_range(target, GAUGE_GREEN, 0, 0),
    );
    restore_class_collision(world, target);
    crate::game_loop::helpers::recalculate_player_stats_and_vitals(world, target);
    broadcast_ride(world, target, false);
    crate::game_loop::character::player_info::broadcast_user_info(world, target);
    // The client would also lose the visual effects here, for example that of an invisible
    // GM.
    crate::game_loop::abnormal::schedule_visual_refresh(world, target);
}

/// `//unride`: gets the target or the GM off the mount.
pub(super) fn admin_unride(world: &mut World, object_id: i32) {
    let target = ride_target(world, object_id);
    dismount(world, target);
}

/// Gives the player the size of their class again.
fn restore_class_collision(world: &mut World, target: i32) {
    let (class_id, base_class_id) = world
        .objects
        .get_component::<Player>(&target)
        .map(|p| (p.class_id, p.base_class_id))
        .unwrap_or((0, 0));
    if let Some(t) = world
        .data
        .player_templates
        .get_or_base(class_id, base_class_id)
    {
        world.objects.add_components(
            &target,
            Collision {
                radius: t.collision_radius,
                height: t.collision_height,
            },
        );
    }
}

/// Shows to everyone around that the player mounts or dismounts.
fn broadcast_ride(world: &World, target: i32, mounted: bool) {
    let (Some(p), Some(pos)) = (
        world.objects.get_component::<Player>(&target),
        maybe_position(world, target),
    ) else {
        return;
    };
    let packet = server_packets::ride(
        target,
        mounted,
        p.mount_type,
        p.mount_npc_id,
        pos.x,
        pos.y,
        pos.z,
    );
    broadcast::broadcast_including_self(world, target, &packet);
}

/// Without `AllowRideMountsDuringSiege` nobody mounts a pet on a battlefield, except the
/// lord of the castle on a strider.
pub(crate) fn siege_forbids_mounting(world: &World, player: i32, mount_type: u8) -> bool {
    if world.cfg.feature.allow_ride_mounts_during_siege || !in_active_siege(world, player) {
        return false;
    }
    let is_lord = maybe_position(world, player)
        .and_then(|p| world.data.zone_data.siege_castle_at(p.x, p.y, p.z))
        .is_some_and(|castle_id| siege::is_castle_lord(world, player, castle_id));
    !(mount_type == STRIDER && is_lord)
}

const SIEGE_WYVERN_DISMOUNT_TICKS: u64 = 5 * 10;

/// What happens to riders who enter a battlefield without `AllowRideMountsDuringSiege`. The
/// lord of the castle stays on a strider or wyvern, and a GM on any mount. Everyone else
/// has to get off, from a wyvern after 5 seconds.
pub(crate) fn enter_battlefield(world: &mut World, player: i32) {
    if world.cfg.feature.allow_ride_mounts_during_siege {
        return;
    }
    if is_gm(world, player) {
        if let Some(client_id) = super::helpers::client_for_player(world, player) {
            let text = "You have entered a siege zone. GM dismount restrictions are ignored.";
            send_message(world, client_id, text);
        }
        return;
    }
    let mount_type = world
        .objects
        .get_component::<Player>(&player)
        .map_or(0, |p| p.mount_type);
    if mount_type == 0 || !siege_forbids_riding(world, player, mount_type) {
        return;
    }
    if mount_type == WYVERN {
        send_sm_bare_to_player(world, player, sm_ids::THIS_AREA_CANNOT_BE_ENTERED_WHILE_MOUNTED_ATOP_OF_A_WYVERN_YOU_WILL_BE_DISMOUNTED_FROM_YOUR_WYVERN_IF_YOU_DO_NOT_LEAVE);
        world.scheduler.schedule(
            world.tick + SIEGE_WYVERN_DISMOUNT_TICKS,
            crate::scheduler::ScheduledTask::SiegeWyvernDismount { object_id: player },
        );
    } else {
        dismount(world, player);
    }
}

fn siege_forbids_riding(world: &World, player: i32, mount_type: u8) -> bool {
    let is_lord = pvp::active_siege_castle(world, player)
        .is_some_and(|castle_id| siege::is_castle_lord(world, player, castle_id));
    !(is_lord && matches!(mount_type, STRIDER | WYVERN))
}

/// Leaving the battlefield in time cancels the dismount.
pub(crate) fn handle_siege_wyvern_dismount(world: &mut World, player: i32) {
    let on_wyvern = world
        .objects
        .get_component::<Player>(&player)
        .is_some_and(|p| p.mount_type == WYVERN);
    if on_wyvern && in_active_siege(world, player) {
        dismount(world, player);
    }
}

/// Whether the player is on the battlefield of a running siege.
pub(crate) fn in_active_siege(world: &World, object_id: i32) -> bool {
    world
        .objects
        .get_component::<crate::model::components::space::ZoneFlags>(&object_id)
        .is_some_and(|f| f.in_active_siege)
}

const FEED_TICK_SECS: u64 = 10;
/// The color of the food bar.
const GAUGE_GREEN: i32 = 3;

/// Starts the food bar of a mount, which goes down every 10 seconds. `inherited` is the
/// food of the pet that is mounted. Without it the bar is full.
pub(crate) fn start_feed(world: &mut World, target: i32, inherited: Option<i32>) {
    let Some(max) = max_feed(world, target) else {
        // This mount needs no food.
        return;
    };
    let feed = inherited.unwrap_or(max).clamp(0, max);
    if let Some(p) = world.objects.get_component_mut::<Player>(&target) {
        p.mount_feed = feed;
    }
    set_current_feed(world, target, feed);
    world.scheduler.schedule(
        world.tick + FEED_TICK_SECS * TICKS_PER_SECOND,
        crate::scheduler::ScheduledTask::MountFeedTick { player_oid: target },
    );
}

pub(crate) fn is_mount_hungry(world: &World, rider: i32) -> bool {
    world
        .objects
        .get_component::<Player>(&rider)
        .is_some_and(|p| p.is_mount_hungry(&world.data))
}

/// Sets the food and shows the bar. With a hungry mount the rider moves, attacks and casts
/// at half speed.
pub(crate) fn set_current_feed(world: &mut World, target: i32, feed: i32) {
    let Some(max) = max_feed(world, target) else {
        return;
    };
    let feed = feed.min(max);
    let was_hungry = is_mount_hungry(world, target);
    if let Some(p) = world.objects.get_component_mut::<Player>(&target) {
        p.mount_feed = feed;
    }
    send_feed_gauge(world, target, feed, max);
    if is_mount_hungry(world, target) != was_hungry {
        crate::game_loop::helpers::recalculate_player_stats_and_vitals(world, target);
        crate::game_loop::character::player_info::broadcast_user_info(world, target);
    }
}

/// The client shows the food as the riding time left, in milliseconds. A mount eats
/// `consume` every 10 seconds.
fn send_feed_gauge(world: &World, target: i32, feed: i32, max: i32) {
    let consume = feed_consume(world, target).max(1);
    super::helpers::send_to_player(
        world,
        target,
        server_packets::setup_gauge_range(
            target,
            GAUGE_GREEN,
            feed * 10000 / consume,
            max * 10000 / consume,
        ),
    );
}

/// The mount eats. If there is not enough food, the player has to get off. The timer ends
/// when the player no longer rides.
pub(crate) fn handle_mount_feed_tick(world: &mut World, target: i32) {
    if !world
        .objects
        .get_component::<Player>(&target)
        .is_some_and(Player::is_mounted)
    {
        return;
    }
    if max_feed(world, target).is_none() {
        return;
    }
    let consume = feed_consume(world, target);
    let feed = world
        .objects
        .get_component::<Player>(&target)
        .map_or(0, |p| p.mount_feed);
    if feed > consume {
        set_current_feed(world, target, feed - consume);
        eat_carried_food(world, target);
    } else {
        set_current_feed(world, target, 0);
        // A rider in the air cannot get off, so a wyvern first brings its rider to town.
        let is_flying = world
            .objects
            .get_component::<Player>(&target)
            .is_some_and(|p| p.mount_type == WYVERN_MOUNT_TYPE);
        if is_flying {
            crate::game_loop::npc::bosses::common::send_to_town(world, target);
        }
        dismount(world, target);
        send_sm_bare_to_client(
            world,
            super::helpers::client_for_player(world, target).unwrap_or(0),
            sm_ids::YOU_ARE_OUT_OF_FEED_MOUNT_STATUS_CANCELED,
        );
        return;
    }
    world.scheduler.schedule(
        world.tick + FEED_TICK_SECS * TICKS_PER_SECOND,
        crate::scheduler::ScheduledTask::MountFeedTick { player_oid: target },
    );
}

/// A hungry mount eats food from the rider's inventory.
fn eat_carried_food(world: &mut World, rider: i32) {
    if !is_mount_hungry(world, rider) {
        return;
    }
    let mount_npc_id = world
        .objects
        .get_component::<Player>(&rider)
        .map_or(0, |p| p.mount_npc_id);
    let carried_food = world.data.pet_data.get(mount_npc_id).and_then(|mount| {
        let inventory = world.objects.get_component::<Inventory>(&rider)?;
        mount
            .food_item_ids
            .iter()
            .find_map(|&food_id| inventory.first_of_item(food_id))
            .map(|item| (item.object_id, item.item_id))
    });
    let Some((food_object_id, food_id)) = carried_food else {
        return;
    };
    crate::game_loop::items::etc_item::feed_mount(world, rider, food_object_id);
    super::helpers::send_sm_to_player(
        world,
        rider,
        sm_ids::YOUR_PET_WAS_HUNGRY_SO_IT_ATE_S1,
        &[server_packets::SmParam::ItemName(food_id)],
    );
}

/// How much the mount eats. It is more while fighting.
fn feed_consume(world: &World, target: i32) -> i32 {
    let attacking = world
        .objects
        .get_component::<crate::model::components::combat::AttackState>(&target)
        .is_some_and(|a| a.attack_end_tick > world.tick);
    mount_level_row(world, target).map_or(1, |row| {
        if attacking {
            row.consume_meal_in_battle
        } else {
            row.consume_meal_in_normal
        }
    })
}

/// The maximum of the food bar. `None` for a mount that needs no food.
fn max_feed(world: &World, target: i32) -> Option<i32> {
    mount_level_row(world, target).map(|row| row.max_meal)
}

/// The values of the mount at its level.
fn mount_level_row(world: &World, target: i32) -> Option<&crate::data::pet_data::PetLevel> {
    let p = world.objects.get_component::<Player>(&target)?;
    world
        .data
        .pet_data
        .get(p.mount_npc_id)
        .and_then(|pet| pet.level_row(p.mount_level))
}
