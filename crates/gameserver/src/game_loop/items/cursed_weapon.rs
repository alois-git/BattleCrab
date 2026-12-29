//! Cursed weapons: how they drop, change hands, grow with every kill and disappear. The
//! functions that put the curse on a player and end it are in
//! [`crate::game_loop::admin::cursed_weapons`], because game master commands use them too.
//!
//! A monster drops one by chance. Whoever picks it up is cursed, also after a relog. When
//! its time is over, the weapon disappears.

use crate::data::GameData;
use crate::game_loop::combat::pvp;
use crate::game_loop::helpers::{is_playable, send_to_client};
use crate::game_loop::space::position::maybe_position;
use crate::game_loop::time::MILLIS_PER_MINUTE;
use crate::model::Player;
use crate::model::components::skills::SkillBook;
use crate::model::components::space::Position;
use crate::model::components::stats::PlayerVitals;
use crate::model::inventory::Inventory;
use crate::network::server_packets::{self, SmParam, sm_ids};
use crate::scheduler::ScheduledTask;
use crate::world::World;

use crate::game_loop::admin::cursed_weapons::{activate, end_of_life, idx_by_item, now_millis};
use crate::game_loop::character::inventory;
use crate::game_loop::items::ground_items::{DropSource, despawn_ground_item, spawn_ground_item};
use crate::game_loop::net::broadcast;
use crate::game_loop::npc::npc_template;
use crate::game_loop::space::position::region_cell_of;

/// Creates the cursed weapons from their XML file. The caller then adds who holds them,
/// from the database.
pub(crate) fn from_config(data: &GameData) -> Vec<crate::model::cursed_weapon::CursedWeapon> {
    data.cursed_weapons
        .weapons
        .iter()
        .cloned()
        .map(|mut cw| {
            // `.max(1)`: an unloaded skill table must not store a 0 here, or
            // `level()` would clamp every stage away.
            cw.skill_max_level = data.skill_data.max_level(cw.skill_id).max(1);
            cw
        })
        .collect()
}

/// The drop chance is out of 100 000, so 50 means 0.05 %.
const DROP_RATE_SCALE: i32 = 100_000;

/// A monster killed by a player may drop a cursed weapon that is not in the world. Guards,
/// raid bosses and some others never do.
pub(crate) fn on_monster_killed(world: &mut World, monster_oid: i32, killer_oid: i32) {
    if world.cursed_weapons.is_empty() {
        return;
    }
    // Every weapon that is not in the world gets a roll. The first success drops.
    let candidates: Vec<usize> = (0..world.cursed_weapons.len())
        .filter(|&i| !world.cursed_weapons[i].is_active())
        .collect();
    if candidates.is_empty() {
        return;
    }

    let killer = pvp::acting_player(world, killer_oid);
    let eligible_killer = world
        .objects
        .get_component::<Player>(&killer)
        .is_some_and(|p| p.cursed_weapon_equipped_id == 0);
    if !eligible_killer {
        return;
    }
    // Only ordinary monsters. Raid bosses, guards and some others are left out.
    let ordinary = npc_template(world, monster_oid).is_some_and(|t| {
        t.is_monster()
            && !t.is_raid()
            && !matches!(
                t.type_name.as_str(),
                "FeedableBeast" | "FestivalMonster" | "RiftInvader"
            )
    });
    if !ordinary {
        return;
    }
    let Some(pos) = maybe_position(world, monster_oid) else {
        return;
    };

    for idx in candidates {
        let drop_rate = world.cursed_weapons[idx].drop_rate;
        if world.roll(DROP_RATE_SCALE) < drop_rate {
            drop_weapon(world, idx, killer, pos.x, pos.y, pos.z);
            break;
        }
    }
}

/// Drops the weapon where the monster died, starts its timer and tells everyone.
fn drop_weapon(world: &mut World, idx: usize, killer: i32, x: i32, y: i32, z: i32) {
    let (item_id, duration) = {
        let cw = &world.cursed_weapons[idx];
        (cw.item_id, cw.duration)
    };
    let oid = spawn_ground_item(world, item_id, 1, 0, x, y, z, 0, DropSource::CursedWeapon);

    // Everyone sees a red sky and feels an earthquake.
    world.broadcast_to_all_online(&server_packets::ex_red_sky(10));
    let quake = {
        let p = maybe_position(world, killer).unwrap_or(Position {
            x,
            y,
            z,
            heading: 0,
        });
        server_packets::earthquake(p.x, p.y, p.z, 14, 3)
    };
    world.broadcast_to_all_online(&quake);

    // The time already runs while the weapon lies on the ground.
    let deadline = now_millis() + (duration as i64) * MILLIS_PER_MINUTE;
    {
        let cw = &mut world.cursed_weapons[idx];
        cw.is_activated = false;
        cw.is_dropped = true;
        cw.dropped_item_oid = oid;
        cw.player_id = 0;
        cw.nb_kills = 0;
        cw.end_time = deadline;
    }
    // The client finds the name of the region from the coordinates.
    let announce = server_packets::system_message_with(
        sm_ids::S2_WAS_DROPPED_IN_THE_S1_REGION,
        &[SmParam::ZoneName { x, y, z }, SmParam::ItemName(item_id)],
    );
    world.broadcast_to_all_online(&announce);
    arm_expiry(world, idx);
}

/// Whether this is a cursed weapon that lies on the ground.
pub(crate) fn is_dropped_cursed(world: &World, item_id: i32) -> bool {
    idx_by_item(world, item_id).is_some_and(|i| world.cursed_weapons[i].is_dropped)
}

/// A player picks up a cursed weapon and is cursed. If the player already holds one, the
/// new one disappears.
pub(crate) fn try_pickup(
    world: &mut World,
    client_id: u32,
    player_oid: i32,
    item_oid: i32,
    region: (i32, i32),
    item_id: i32,
    pos: Position,
) {
    let Some(idx) = idx_by_item(world, item_id) else {
        return;
    };

    // Pickup animation to nearby, then remove the ground item.
    broadcast::broadcast_near_region(
        world,
        region,
        &server_packets::get_item(player_oid, item_oid, pos.x, pos.y, pos.z),
    );
    despawn_ground_item(world, item_oid, region);
    {
        let cw = &mut world.cursed_weapons[idx];
        cw.is_dropped = false;
        cw.dropped_item_oid = 0;
    }

    let already_cursed = world
        .objects
        .get_component::<Player>(&player_oid)
        .is_some_and(|p| p.cursed_weapon_equipped_id != 0);
    if already_cursed {
        // Nobody can hold two cursed weapons. The new one disappears, and the one in hand
        // gets the kills it needs for its next level.
        let held_id = world
            .objects
            .get_component::<Player>(&player_oid)
            .map_or(0, |p| p.cursed_weapon_equipped_id);
        if let Some(held) = idx_by_item(world, held_id) {
            world.cursed_weapons[held].nb_kills = world.cursed_weapons[held].stage_kills - 1;
            increase_kills(world, held);
        }
        world.cursed_weapons[idx].reset();
        let _ = client_id;
        return;
    }

    // The curse starts. The time goes on from the drop, it does not start again.
    activate(world, idx, player_oid);
    arm_expiry(world, idx);
}

/// The holder killed a player. The weapon counts the kill, which the client shows as the PK
/// count, and its skill gets a level at every `stageKills` kills. Each kill also shortens
/// the time by `durationLost` minutes, so the timer must be set again.
pub(crate) fn increase_kills(world: &mut World, idx: usize) {
    let (player_id, stage_kills, skill_max_level, duration_lost) = {
        let cw = &world.cursed_weapons[idx];
        (
            cw.player_id,
            cw.stage_kills.max(1),
            cw.skill_max_level.max(1),
            cw.duration_lost,
        )
    };
    world.cursed_weapons[idx].nb_kills += 1;
    let nb_kills = world.cursed_weapons[idx].nb_kills;

    if world.objects.has_component::<Player>(&player_id) {
        // The count of the weapon replaces the PK count while the player is cursed. The old
        // one comes back afterwards.
        if let Some(p) = world.objects.get_component_mut::<Player>(&player_id) {
            p.pk_kills = nb_kills;
        }
        if nb_kills % stage_kills == 0 && nb_kills <= stage_kills * (skill_max_level - 1) {
            give_skill(world, idx, player_id);
        }
        crate::game_loop::character::player_info::broadcast_user_info(world, player_id);
    }

    world.cursed_weapons[idx].end_time -= (duration_lost as i64) * MILLIS_PER_MINUTE;
    crate::game_loop::admin::cursed_weapons::save_data(world, idx);
    // The end has moved, so the timer must be set again.
    arm_expiry(world, idx);
}

/// A player was killed by the holder of a cursed weapon. Such a kill only counts for the
/// weapon and never gives PvP points, PK points or karma. Returns true if the killer holds
/// one.
pub(crate) fn on_player_kill(world: &mut World, killer_oid: i32, victim_oid: i32) -> bool {
    let equipped = world
        .objects
        .get_component::<Player>(&killer_oid)
        .map_or(0, |p| p.cursed_weapon_equipped_id);
    // Killing a pet or servitor does not count.
    if equipped == 0 || !world.objects.has_component::<Player>(&victim_oid) {
        return false;
    }
    let Some(idx) = idx_by_item(world, equipped) else {
        return false;
    };
    increase_kills(world, idx);
    true
}

/// The holder died. The weapon disappears by chance, otherwise it falls to the ground with
/// its kills and its remaining time. The roll uses `<=`, so 50 is really a chance of 51 %.
pub(crate) fn on_wielder_death(world: &mut World, victim_oid: i32, killer_oid: i32) {
    let equipped = world
        .objects
        .get_component::<Player>(&victim_oid)
        .map_or(0, |p| p.cursed_weapon_equipped_id);
    if equipped == 0 {
        return;
    }
    let Some(idx) = idx_by_item(world, equipped) else {
        return;
    };
    if world.roll(100) <= world.cursed_weapons[idx].disappear_chance {
        end_of_life(world, idx);
        return;
    }
    drop_from_wielder(world, idx, victim_oid, killer_oid);
}

/// Drops the weapon where the holder died and ends the curse. The holder gets back the
/// karma and the PK count from before.
fn drop_from_wielder(world: &mut World, idx: usize, victim_oid: i32, killer_oid: i32) {
    let (item_id, skill_id, saved_karma, saved_pk) = {
        let cw = &world.cursed_weapons[idx];
        (cw.item_id, cw.skill_id, cw.player_karma, cw.player_pk_kills)
    };
    let pos = maybe_position(world, victim_oid)
        .or_else(|| maybe_position(world, killer_oid))
        .unwrap_or(Position {
            x: 0,
            y: 0,
            z: 0,
            heading: 0,
        });

    // Take the weapon off the corpse. The cursed weapon is worn, so this goes
    // through the destroy protocol rather than a bare `remove_item`.
    crate::game_loop::items::destroy_item_by_id(world, victim_oid, item_id, 1);
    if let Some(p) = world.objects.get_component_mut::<Player>(&victim_oid) {
        p.karma = saved_karma;
        p.pk_kills = saved_pk;
        p.cursed_weapon_equipped_id = 0;
    }
    // This also removes the bonuses of the skill, for example the higher maximum CP.
    crate::game_loop::skills::remove_player_skill(world, victim_oid, skill_id);
    for void in VOID_SKILLS {
        crate::game_loop::skills::remove_player_skill(world, victim_oid, void);
    }
    crate::game_loop::admin::refresh_skill_list(world, victim_oid);
    if let Some(cid) = crate::game_loop::helpers::client_for_player(world, victim_oid) {
        inventory::send_inventory_item_list(world, victim_oid);
        // Without this the client would still show the sword in the character's hand.
        crate::game_loop::items::refresh_equip_state(world, cid, victim_oid);
    }
    crate::game_loop::character::player_info::broadcast_user_info(world, victim_oid);

    // On the ground it goes, at the corpse, exempt from auto-destroy.
    let oid = spawn_ground_item(
        world,
        item_id,
        1,
        0,
        pos.x,
        pos.y,
        pos.z,
        0,
        DropSource::CursedWeapon,
    );
    {
        let cw = &mut world.cursed_weapons[idx];
        cw.is_activated = false;
        cw.is_dropped = true;
        cw.dropped_item_oid = oid;
        // The kills and the remaining time stay for the next holder.
    }
    crate::game_loop::admin::cursed_weapons::save_data(world, idx);

    let (x, y, z) = world
        .objects
        .get_component::<Position>(&victim_oid)
        .map_or((0, 0, 0), |p| (p.x, p.y, p.z));
    let announce = server_packets::system_message_with(
        sm_ids::S2_WAS_DROPPED_IN_THE_S1_REGION,
        &[SmParam::ZoneName { x, y, z }, SmParam::ItemName(item_id)],
    );
    world.broadcast_to_all_online(&announce);
}

/// A player who enters the world and holds a cursed weapon is cursed again: the skills come
/// back and everyone is told.
///
/// If the time ended while the player was offline, the weapon is still in the bag and is
/// destroyed here.
pub(crate) fn on_enter_world(world: &mut World, client_id: u32, object_id: i32) {
    let Some(idx) = world
        .cursed_weapons
        .iter()
        .position(|cw| cw.is_activated && cw.player_id == object_id)
    else {
        destroy_stray_cursed_items(world, client_id, object_id);
        return;
    };
    let item_id = world.cursed_weapons[idx].item_id;

    // This must come first, because everything else checks it.
    if let Some(p) = world.objects.get_component_mut::<Player>(&object_id) {
        p.cursed_weapon_equipped_id = item_id;
    }
    // `cursedOnLogin`: giveSkill.
    give_skill(world, idx, object_id);

    let (x, y, z) = world
        .objects
        .get_component::<Position>(&object_id)
        .map_or((0, 0, 0), |p| (p.x, p.y, p.z));
    let announce = server_packets::system_message_with(
        sm_ids::S2_S_OWNER_HAS_LOGGED_INTO_THE_S1_REGION,
        &[SmParam::ZoneName { x, y, z }, SmParam::ItemName(item_id)],
    );
    world.broadcast_to_all_online(&announce);

    // "$s1 has $s2 minute(s) of usage time remaining." to the wielder alone.
    let minutes = (world.cursed_weapons[idx].time_left(now_millis()) / MILLIS_PER_MINUTE) as i32;
    send_to_client(
        world,
        client_id,
        server_packets::system_message_with(
            sm_ids::S1_HAS_S2_MINUTE_S_OF_USAGE_TIME_REMAINING,
            &[SmParam::ItemName(item_id), SmParam::Int(minutes)],
        ),
    );
}

/// Void Burst and Void Flow. Every holder gets them in addition to the skill of the weapon.
pub(crate) const VOID_SKILLS: [i32; 2] = [3630, 3631];

/// Gives the holder the skill of the weapon and [`VOID_SKILLS`]. The level is `1 + kills /
/// stageKills`, up to the maximum. It is not read from `CursedWeapon::level()`, which is
/// still 0 while the curse is starting.
pub(crate) fn give_skill(world: &mut World, idx: usize, target: i32) {
    let (skill_id, level) = {
        let cw = &world.cursed_weapons[idx];
        (
            cw.skill_id,
            (1 + cw.nb_kills / cw.stage_kills.max(1)).min(cw.skill_max_level.max(1)),
        )
    };
    if world.data.skill_data.get(skill_id, level).is_some()
        && let Some(book) = world.objects.get_component_mut::<SkillBook>(&target)
    {
        book.0.insert(skill_id, level);
    }
    for void in VOID_SKILLS {
        if world.data.skill_data.get(void, 1).is_some()
            && let Some(book) = world.objects.get_component_mut::<SkillBook>(&target)
        {
            book.0.insert(void, 1);
        }
    }
    // The power of the weapon comes from these passive skills. They must be active before
    // the holder is healed, because they raise the maximum CP.
    crate::game_loop::stats::passive_skills::refresh_conditioned_passives(world, target);
    crate::game_loop::admin::refresh_skill_list(world, target);
}

/// Destroys cursed weapons in the bag of a player who is not cursed, and removes their
/// skills. Such a skill can be left in the database after a crash and would give its bonus
/// at every login.
fn destroy_stray_cursed_items(world: &mut World, client_id: u32, object_id: i32) {
    let stale_skills: Vec<i32> = (0..world.cursed_weapons.len())
        .flat_map(|idx| {
            crate::game_loop::admin::cursed_weapons::curse_granted_skill_ids(world, idx)
        })
        .filter(|id| {
            world
                .objects
                .get_component::<SkillBook>(&object_id)
                .is_some_and(|b| b.0.contains_key(id))
        })
        .collect();
    if !stale_skills.is_empty() {
        for skill_id in stale_skills {
            crate::game_loop::skills::remove_player_skill(world, object_id, skill_id);
        }
        crate::game_loop::admin::refresh_skill_list(world, object_id);
        crate::game_loop::character::player_info::broadcast_user_info(world, object_id);
    }

    let item_ids: Vec<i32> = world.cursed_weapons.iter().map(|cw| cw.item_id).collect();
    let mut removed = false;
    for item_id in item_ids {
        let holds = world
            .objects
            .get_component::<Inventory>(&object_id)
            .is_some_and(|inv| inv.first_of_item(item_id).is_some());
        if !holds {
            continue;
        }
        crate::game_loop::items::destroy_item_by_id(world, object_id, item_id, 1);
        removed = true;
    }
    if !removed {
        return;
    }
    if let Some(inv) = world.objects.get_component::<Inventory>(&object_id) {
        let list = crate::network::enter_world::item_list(inv, &world.data, false);
        send_to_client(world, client_id, list);
    }
    if let Some(load) = crate::game_loop::character::inventory::load_status_update(world, object_id)
    {
        send_to_client(world, client_id, load);
    }
    // The weapon may still be worn, and the client would go on showing it.
    crate::game_loop::items::refresh_equip_state(world, client_id, object_id);
    crate::game_loop::character::player_info::broadcast_user_info(world, object_id);
}

/// Whether the player holds a cursed weapon. Such a player cannot trade, augment and so on.
pub(crate) fn is_cursed(world: &World, object_id: i32) -> bool {
    world
        .objects
        .get_component::<Player>(&object_id)
        .is_some_and(|p| p.cursed_weapon_equipped_id != 0)
}

pub(crate) fn is_cursed_item(world: &World, item_id: i32) -> bool {
    world.cursed_weapons.iter().any(|cw| cw.item_id == item_id)
}

/// A normal hit between two players takes all CP of the target if the attacker holds a
/// cursed weapon, or if a hero hits someone who holds one.
pub(crate) fn empty_cp_on_hit(world: &mut World, attacker: i32, target: i32) {
    let attacker_is_hero = world
        .objects
        .get_component::<Player>(&attacker)
        .is_some_and(|p| p.is_hero);
    if !world.objects.has_component::<Player>(&target)
        || !(is_cursed(world, attacker) || (attacker_is_hero && is_cursed(world, target)))
    {
        return;
    }
    if let Some(vitals) = world.objects.get_component_mut::<PlayerVitals>(&target) {
        vitals.cur_cp = 0.0;
    }
}

/// Buffs and heals do nothing between two players if one of them holds a cursed weapon. A
/// pet or a servitor counts as its owner.
pub(crate) fn blocks_support_skill(
    world: &World,
    caster: i32,
    target: i32,
    skill: &crate::model::skill::Skill,
) -> bool {
    if skill.is_bad() || !is_playable(world, caster) || !is_playable(world, target) {
        return false;
    }
    let casting_player = pvp::acting_player(world, caster);
    let target_player = pvp::acting_player(world, target);
    casting_player != target_player
        && (is_cursed(world, casting_player) || is_cursed(world, target_player))
}

/// Saves every cursed weapon in the world at shutdown.
pub(crate) fn save_all(world: &World) {
    for idx in 0..world.cursed_weapons.len() {
        if world.cursed_weapons[idx].is_active() {
            crate::game_loop::admin::cursed_weapons::save_data(world, idx);
        }
    }
}

/// Schedules the end of the weapon at its current `end_time`. An older timer does nothing
/// any more, because [`handle_expiry`] checks the time.
pub(crate) fn arm_expiry(world: &mut World, idx: usize) {
    let (item_id, end_time) = {
        let cw = &world.cursed_weapons[idx];
        (cw.item_id, cw.end_time)
    };
    crate::game_loop::time::schedule_in_ms(
        world,
        end_time - now_millis(),
        ScheduledTask::CursedWeaponExpiry { item_id },
    );
}

/// Ends the weapon, on the ground or in a player's hand, if its time is really over.
pub(crate) fn handle_expiry(world: &mut World, item_id: i32) {
    let Some(idx) = idx_by_item(world, item_id) else {
        return;
    };
    let (active, dropped, end_time, ground_oid) = {
        let cw = &world.cursed_weapons[idx];
        (
            cw.is_active(),
            cw.is_dropped,
            cw.end_time,
            cw.dropped_item_oid,
        )
    };
    if !active || now_millis() < end_time {
        return; // already gone, or a superseded (re-armed) timer
    }
    if dropped {
        // Despawn the un-grabbed ground item; `end_of_life` then announces +
        // clears the DB row + resets state (its non-activated branch).
        if let Some(region) = region_cell_of(world, ground_oid) {
            despawn_ground_item(world, ground_oid, region);
        }
    }
    end_of_life(world, idx);
}

/// `RequestCursedWeaponList` (0xD0:0x2A): the ids of all cursed weapons, whether they are
/// in the world or not.
pub(crate) fn handle_request_list(world: &World, client_id: u32) {
    let ids: Vec<i32> = world.cursed_weapons.iter().map(|cw| cw.item_id).collect();
    send_to_client(
        world,
        client_id,
        server_packets::ex_cursed_weapon_list(&ids),
    );
}

/// `RequestCursedWeaponLocation` (0xD0:0x2B): where the cursed weapons are now. Nothing is
/// sent if none is in the world.
pub(crate) fn handle_request_location(world: &World, client_id: u32) {
    let entries: Vec<(i32, i32, i32, i32, i32)> = world
        .cursed_weapons
        .iter()
        .filter(|cw| cw.is_active())
        .filter_map(|cw| {
            let holder = if cw.is_activated {
                cw.player_id
            } else {
                cw.dropped_item_oid
            };
            let pos = world.objects.get_component::<Position>(&holder)?;
            Some((cw.item_id, i32::from(cw.is_activated), pos.x, pos.y, pos.z))
        })
        .collect();
    if entries.is_empty() {
        return;
    }
    send_to_client(
        world,
        client_id,
        server_packets::ex_cursed_weapon_location(&entries),
    );
}
