use super::do_revive;
use super::progression::restore_lost_exp;
use crate::game_loop::clans::clan_of;
use crate::game_loop::helpers;
use crate::game_loop::net::broadcast;
use crate::game_loop::seven_signs::castles;
use crate::game_loop::siege;
use crate::game_loop::space::position;
use crate::game_loop::space::position::maybe_position;

use crate::model::Player;
use crate::model::components::combat::Intent;
use crate::model::components::space::Movement;
use crate::model::components::space::Position;
use crate::model::seven_signs::Cabal;
use crate::network::client_packets as cp;
use crate::network::server_packets;
use crate::world::World;

/// The restart type of the "To castle" button.
const TO_CASTLE: i32 = 2;
/// The restart type of the "To siege HQ" button.
const TO_SIEGE_HQ: i32 = 3;
/// The restart type of the "Fixed" button, which revives the player on the spot.
const FIXED: i32 = 4;

pub(crate) fn handle_request_restart_point(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(pkt) = cp::combat::RequestRestartPoint::read(body) else {
        return;
    };
    let Some(object_id) = world.player_oid(client_id) else {
        return;
    };
    if !helpers::is_dead(world, object_id) || crate::game_loop::olympiad::in_match(world, object_id)
    {
        return;
    }
    // A GM comes back to life on the spot with all lost XP. Nobody else can.
    if pkt.point_type == FIXED {
        if helpers::is_gm(world, object_id) {
            restore_lost_exp(world, object_id, 100.0);
            do_revive(world, object_id);
        } else {
            tracing::warn!(
                "Player {object_id} called RestartPointPacket - Fixed and he isn't a GM!"
            );
        }
        return;
    }
    // In a clan hall war without a flag, the owner or challenger restarts inside the hall.
    let mut inner_spawn = None;
    if pkt.point_type == TO_SIEGE_HQ && !may_restart_at_headquarters(world, object_id) {
        inner_spawn = flag_war_inner_spawn(world, object_id);
        if inner_spawn.is_none() {
            return;
        }
    }
    let pick = if world.cfg.character.random_respawn_in_town {
        world.roll(64) as usize
    } else {
        0
    };
    // At the clan hall the player gets back a part of the lost XP, if the hall has that
    // function.
    let clanhall_spawn = clanhall_restart_location(world, object_id, pkt.point_type);
    if clanhall_spawn.is_some() {
        restore_clanhall_exp(world, object_id);
    }
    // Everyone who may not restart at the castle or headquarters goes to town.
    let siege_spawn = siege_restart_location(world, object_id, pkt.point_type, pick);
    // The castle can give back a part of the lost XP too.
    if pkt.point_type == TO_CASTLE && siege_spawn.is_some() {
        restore_castle_exp(world, object_id);
    }
    let Some((x, y, z)) = inner_spawn
        .or(clanhall_spawn)
        .or(siege_spawn)
        .or_else(|| town_respawn_of(world, object_id, pick))
    else {
        return;
    };
    if let Some(p) = world.objects.get_component_mut::<Player>(&object_id) {
        p.in_seven_signs_dungeon = false;
        p.pending_revive = true;
    }
    teleport_player(world, object_id, x, y, z);
}

/// Whether the player may come back to life on the spot. Only game masters can.
fn allows_fixed_res(world: &World, player_oid: i32) -> bool {
    world
        .objects
        .get_component::<Player>(&player_oid)
        .is_some_and(|p| p.access_level_def(&world.data).allow_fixed_res)
}

/// The restart buttons that a dead player sees. The client can only ask for one of these.
///
/// While somebody offers a resurrection there is no "To village" button.
pub(crate) fn die_options(world: &World, player_oid: i32) -> server_packets::DieOptions {
    use crate::model::siege::SiegeClanType;
    let mut opts = server_packets::DieOptions {
        to_village: world
            .objects
            .get_component::<Player>(&player_oid)
            .is_some_and(|p| p.revive_request.is_none()),
        fixed_res: allows_fixed_res(world, player_oid),
        ..Default::default()
    };
    let Some(clan_id) = clan_of(world, player_oid) else {
        return opts;
    };
    opts.to_clan_hall = world.clan_halls.values().any(|h| h.owner_id == clan_id);
    opts.to_castle = world.clans.get(&clan_id).is_some_and(|c| c.castle_id > 0);
    // Attackers of a clan hall within 10,000 units can always choose the headquarters.
    opts.to_outpost = nearby_hall_attacked_by(world, player_oid, clan_id).is_some();

    // Only for a player who died on a battlefield.
    let Some(castle_id) = world
        .objects
        .get_component::<Position>(&player_oid)
        .and_then(|p| world.data.zone_data.siege_castle_at(p.x, p.y, p.z))
    else {
        return opts;
    };
    let Some(siege) = world.sieges.get(&castle_id).filter(|s| s.in_progress) else {
        return opts;
    };
    let role = siege
        .clans
        .iter()
        .find(|c| c.clan_id == clan_id)
        .map(|c| c.kind);
    let is_castle_defence = role != Some(SiegeClanType::Attacker)
        && (siege.is_defender(clan_id)
            || world
                .clans
                .get(&clan_id)
                .is_some_and(|c| c.castle_id == castle_id));
    // Defenders also get the button for a castle they do not own.
    opts.to_castle |= is_castle_defence;
    // Attackers of a castle need a flag that still stands.
    opts.to_outpost |= role == Some(SiegeClanType::Attacker)
        && !is_castle_defence
        && siege.flag_of(clan_id).is_some();
    opts
}

const NEARBY_HALL_RANGE: f64 = 10_000.0;

/// The siegable hall within 10 000 of the player, if their clan attacks it.
fn nearby_hall_attacked_by(world: &World, player_oid: i32, clan_id: i32) -> Option<i32> {
    let pos = world.objects.get_component::<Position>(&player_oid)?;
    let hall_id =
        crate::game_loop::hall_siege::nearby_hall(world, pos.x, pos.y, NEARBY_HALL_RANGE)?;
    world
        .hall_sieges
        .get(&hall_id)
        .filter(|s| s.is_attacker(clan_id))
        .map(|_| hall_id)
}

/// Whether the player may restart at the headquarters. In a castle siege this needs a flag
/// that still stands. Otherwise it needs a clan hall nearby that the clan attacks.
fn may_restart_at_headquarters(world: &World, player_oid: i32) -> bool {
    let clan_id = clan_of(world, player_oid).unwrap_or(0);
    let Some(pos) = world.objects.get_component::<Position>(&player_oid) else {
        return false;
    };
    let castle_siege = world
        .data
        .zone_data
        .siege_castle_at(pos.x, pos.y, pos.z)
        .and_then(|castle_id| world.sieges.get(&castle_id))
        .filter(|s| s.in_progress);
    if let Some(siege) = castle_siege {
        return siege.is_attacker(clan_id) && siege.flag_of(clan_id).is_some();
    }
    crate::game_loop::hall_siege::nearby_hall(world, pos.x, pos.y, NEARBY_HALL_RANGE)
        .and_then(|hall_id| world.hall_sieges.get(&hall_id))
        .is_some_and(|s| s.is_in_siege() && s.is_attacker(clan_id) && s.flag_count(clan_id) > 0)
}

/// The clan hall with a flag war near the player, if the player's clan owns it or is on the
/// list of challengers. The siege need not be running.
fn flag_war_inner_spawn(world: &World, player_oid: i32) -> Option<(i32, i32, i32)> {
    let pos = world.objects.get_component::<Position>(&player_oid)?;
    let hall_id =
        crate::game_loop::hall_siege::nearby_hall(world, pos.x, pos.y, NEARBY_HALL_RANGE)?;
    crate::game_loop::hall_siege::flag_war::inner_spawn(world, hall_id, player_oid)
}

/// or a clan that owns no hall.
fn clanhall_restart_location(
    world: &World,
    player_oid: i32,
    point_type: i32,
) -> Option<(i32, i32, i32)> {
    if point_type != 1 {
        return None;
    }
    let clan_id = clan_of(world, player_oid)?;
    world
        .clan_halls
        .values()
        .find(|h| h.owner_id == clan_id)
        .map(|h| h.owner_restart)
}

/// Gives back the share of the lost XP that the clan hall's function promises.
fn restore_clanhall_exp(world: &mut World, player_oid: i32) {
    let Some(clan_id) = clan_of(world, player_oid) else {
        return;
    };
    let Some(hall_id) = world
        .clan_halls
        .values()
        .find(|h| h.owner_id == clan_id)
        .map(|h| h.id)
    else {
        return;
    };
    let percent = crate::game_loop::clans::hall_function::recovery_percent(
        world,
        hall_id,
        crate::model::clan_hall::HallFunction::ExpRecovery,
    );
    if percent > 0 {
        restore_lost_exp(world, player_oid, f64::from(percent));
    }
}

/// Gives back the share of the lost XP that the castle's function promises, 45 or 50
/// percent.
fn restore_castle_exp(world: &mut World, player_oid: i32) {
    let Some(clan_id) = clan_of(world, player_oid) else {
        return;
    };
    let Some(castle_id) = world
        .clans
        .get(&clan_id)
        .map(|c| c.castle_id)
        .filter(|&id| id > 0)
    else {
        return;
    };
    let Some(func) = crate::game_loop::siege::treasury::castle_function(
        world,
        castle_id,
        crate::model::castle::FUNC_RESTORE_EXP,
    ) else {
        return;
    };
    let percent = f64::from(func.level);
    restore_lost_exp(world, player_oid, percent);
}

/// Where a player restarts in connection with a siege, or `None` for the town.
///
/// - To castle: the clan that owns a castle restarts there, siege or not. A registered
///   defender restarts inside the castle under siege.
/// - To headquarters: an attacker of a castle or a clan hall restarts at the clan's flag.
///
/// The number of control towers does not matter here. It only decides whether a defender
/// can be resurrected.
fn siege_restart_location(
    world: &World,
    player_oid: i32,
    point_type: i32,
    pick: usize,
) -> Option<(i32, i32, i32)> {
    use crate::model::siege::SiegeClanType;
    let clan_id = world.objects.get_component::<Player>(&player_oid)?.clan_id;
    if clan_id == 0 {
        return None;
    }
    let own_castle_id = world.clans.get(&clan_id).map_or(0, |c| c.castle_id);
    if point_type == TO_CASTLE && own_castle_id != 0 {
        return castle_restart_point(world, own_castle_id, player_oid, pick);
    }
    let pos = world.objects.get_component::<Position>(&player_oid)?;
    let Some(castle_id) = world.data.zone_data.siege_castle_at(pos.x, pos.y, pos.z) else {
        let hall_flags = crate::game_loop::hall_siege::headquarters_of_clan(world, clan_id);
        return hall_flags
            .first()
            .filter(|_| point_type == TO_SIEGE_HQ)
            .and_then(|&flag_oid| position::pos_of(world, flag_oid));
    };
    let siege = world.sieges.get(&castle_id)?;
    if !siege.in_progress {
        return None;
    }
    let role = siege
        .clans
        .iter()
        .find(|c| c.clan_id == clan_id)
        .map(|c| c.kind);
    // The members of Dusk who help to defend the castle of another clan go to a village.
    let is_admitted_defender = role == Some(SiegeClanType::Defender)
        && world.seven_signs.player_cabal(player_oid) != Cabal::Dusk;
    match point_type {
        TO_CASTLE if is_admitted_defender => {
            castle_restart_point(world, castle_id, player_oid, pick)
        }
        TO_SIEGE_HQ if role == Some(SiegeClanType::Attacker) => {
            let flag_oid = siege.flag_of(clan_id)?;
            position::pos_of(world, flag_oid)
        }
        _ => None,
    }
}

fn castle_restart_point(
    world: &World,
    castle_id: i32,
    player_oid: i32,
    pick: usize,
) -> Option<(i32, i32, i32)> {
    world
        .data
        .castle_restart_points
        .get(&castle_id)?
        .pick(has_karma(world, player_oid), pick)
}

fn has_karma(world: &World, player_oid: i32) -> bool {
    world
        .objects
        .get_component::<Player>(&player_oid)
        .is_some_and(|p| p.karma > 0)
}

/// Teleports a player to another object. Returns false if that object has no position.
pub(crate) fn teleport_to_object(world: &mut World, subject: i32, anchor: i32) -> bool {
    let Some(pos) = maybe_position(world, anchor) else {
        return false;
    };
    teleport_player(world, subject, pos.x, pos.y, pos.z);
    true
}

/// Where a player arrives who goes to town from here. The race decides the town, and with
/// karma the player arrives outside of it.
fn town_respawn_of(world: &World, player_oid: i32, pick: usize) -> Option<(i32, i32, i32)> {
    let pos = maybe_position(world, player_oid)?;
    if let Some(point) = village_of_battlefield(world, player_oid, &pos) {
        return Some(point);
    }
    let race = helpers::player_race_or_human(world, player_oid);
    let red_pk_count = world
        .objects
        .get_component::<Player>(&player_oid)
        .filter(|p| p.karma > 0)
        .map(|p| p.pk_kills);
    world
        .data
        .map_region
        .town_respawn(pos.x, pos.y, pos.z, race, red_pk_count, pick)
}

/// While Dawn holds the Seal of Strife, people leave a castle's battlefield for a village
/// further away.
fn village_of_battlefield(
    world: &World,
    player_oid: i32,
    position: &Position,
) -> Option<(i32, i32, i32)> {
    if castles::strife_owner(world) != Cabal::Dawn {
        return None;
    }
    let castle_id = siege::active_siege_castle_at(world, position.x, position.y, position.z)?;
    let restart_points = world.data.castle_restart_points.get(&castle_id)?;
    siege::random_village_point(world, restart_points, has_karma(world, player_oid))
}

/// Teleports a player to the town of the region they are in, to a point for their race.
/// `pick` chooses one of several points, see [`MapRegion::town_respawn`]. Without a town
/// for the region nothing happens.
///
/// [`MapRegion::town_respawn`]: crate::data::map_region::MapRegion::town_respawn
pub(crate) fn teleport_to_town(world: &mut World, player_oid: i32, pick: usize) {
    let Some((x, y, z)) = town_respawn_of(world, player_oid, pick) else {
        return;
    };
    teleport_player(world, player_oid, x, y, z);
}

/// Teleports to a random point up to `spread` away on x and y, but not behind a wall.
pub(crate) fn teleport_player_within(
    world: &mut World,
    player_oid: i32,
    (x, y, z): (i32, i32, i32),
    spread: i32,
) {
    let to_x = x - spread + world.roll(spread * 2 + 1);
    let to_y = y - spread + world.roll(spread * 2 + 1);
    let (x, y, z) = world.geo.get_valid_location(x, y, z, to_x, to_y, z);
    teleport_player(world, player_oid, x, y, z);
}

/// A random point around a destination, but not behind a wall. Without geodata
/// the walls are unknown, so the destination itself is used.
pub(crate) fn scattered_teleport_point(
    world: &mut World,
    (x, y, z): (i32, i32, i32),
) -> (i32, i32, i32) {
    let offset = world.cfg.character.teleport_offset();
    if offset <= 0 || !world.geo.has_geo(x, y) {
        return (x, y, z);
    }
    let span = offset * 2 + 1;
    let to_x = x - offset + world.roll(span);
    let to_y = y - offset + world.roll(span);
    world.geo.get_valid_location(x, y, z, to_x, to_y, z)
}

/// Teleports a player to a random point near the destination, so that several players do
/// not arrive on the same spot. [`teleport_player`] is exact.
pub(crate) fn teleport_player_scattered(
    world: &mut World,
    player_oid: i32,
    x: i32,
    y: i32,
    z: i32,
) {
    let (x, y, z) = scattered_teleport_point(world, (x, y, z));
    teleport_player(world, player_oid, x, y, z);
}

pub(crate) fn teleport_player(world: &mut World, player_oid: i32, x: i32, y: i32, z: i32) {
    if world.objects.get_component::<Player>(&player_oid).is_none() {
        return;
    }
    // The player arrives slightly above the ground.
    let z = world.geo.get_height(x, y, z) + 5;
    crate::game_loop::activities::fishing::stop_fishing(world, player_oid);
    crate::game_loop::servitor::tamed_beast::dismiss_beasts_of(world, player_oid);
    // A teleport takes the player off their boat.
    world
        .objects
        .remove_component::<crate::model::boat::InVehicle>(&player_oid);
    world.objects.remove_component::<Movement>(&player_oid);
    world.objects.remove_component::<Intent>(&player_oid);
    world
        .objects
        .remove_component::<crate::model::components::combat::QueuedAction>(&player_oid);
    // Stops the cast first. Otherwise the client would go on playing its animation at the
    // destination.
    helpers::send_to_player(world, player_oid, server_packets::action_failed());
    crate::game_loop::skills::cast::abort_cast_when_untargeted(world, player_oid);
    crate::game_loop::combat::target::drop_target_notify(world, player_oid);
    let Some(heading) = world
        .objects
        .get_component::<Position>(&player_oid)
        .map(|p| p.heading)
    else {
        return;
    };
    broadcast::broadcast_including_self(
        world,
        player_oid,
        &server_packets::teleport_to_location(player_oid, x, y, z, heading),
    );
    // The players around the old place no longer see the player.
    crate::game_loop::space::visibility::on_leave_world(world, player_oid);
    if let Some(p) = world.objects.get_component_mut::<Player>(&player_oid) {
        p.teleporting = true;
    }
    arm_teleport_watchdog(world, player_oid);
    position::set_position(world, player_oid, (x, y, z));
    // Through `World`, because it also keeps the list of players per region. Otherwise the
    // player would still get the packets of the old region.
    world.set_player_region(player_oid, crate::world::region_of(x, y));
    // An offline shop has no client that could answer, so its teleport ends here.
    if helpers::client_for_player(world, player_oid).is_none() {
        on_teleported(world, None, player_oid);
    }
}

/// `Appearing`: the client has finished loading, for example after a teleport. The player
/// becomes visible at the destination. The answer always contains a fresh `UserInfo`.
pub(crate) fn handle_appearing(world: &mut World, client_id: u32) {
    let Some(object_id) = world.player_oid(client_id) else {
        return;
    };
    if world
        .objects
        .get_component::<Player>(&object_id)
        .is_some_and(|p| p.teleporting)
    {
        on_teleported(world, Some(client_id), object_id);
    } else {
        crate::game_loop::character::player_info::send_user_info(world, object_id);
    }
}

/// Ends a teleport: the player becomes visible at the destination.
///
/// An offline shop has no client (`client_id` is `None`). Other players still see it,
/// because their own update finds it at the new place.
fn on_teleported(world: &mut World, client_id: Option<u32>, object_id: i32) {
    world.teleport_watchdog_due.remove(&object_id);
    if let Some(p) = world.objects.get_component_mut::<Player>(&object_id) {
        p.teleporting = false;
    }
    if world
        .objects
        .get_component::<Player>(&object_id)
        .is_some_and(|p| p.pending_revive)
    {
        do_revive(world, object_id);
    }
    if let Some(cid) = client_id {
        crate::game_loop::space::visibility::on_enter_world(world, cid, object_id);
    }
    crate::game_loop::servitor::bring_summon_to_owner(world, object_id);
    // This also matters for an offline shop, which is only allowed in some zones.
    crate::game_loop::space::zones::revalidate_zone(world, object_id, true);
    // Some items can only be worn in certain zones or instances.
    crate::game_loop::items::check_item_restriction(world, object_id);
    if let (Some(pkt), Some(cid)) = (
        crate::game_loop::character::player_info::user_info_packet(world, object_id),
        client_id,
    ) {
        helpers::send_to_client(world, cid, pkt);
    }
}

/// How often [`teleport_watchdog_tick`] runs: every second.
pub(crate) const TELEPORT_WATCHDOG_PERIOD: u64 = 10;

/// Remembers when to give up waiting for the client after a teleport. A second teleport
/// before the first one has ended keeps the first deadline. A timeout of 0 switches this
/// off.
fn arm_teleport_watchdog(world: &mut World, player_oid: i32) {
    let timeout = world.cfg.character.teleport_watchdog_timeout_ticks;
    if timeout == 0 {
        return;
    }
    let due = world.tick + timeout;
    world.teleport_watchdog_due.entry(player_oid).or_insert(due);
}

/// Ends teleports that the client never confirmed, for example because it hung while
/// loading. Otherwise the player would stay invisible to everyone until the next login.
pub(crate) fn teleport_watchdog_tick(world: &mut World) {
    if world.teleport_watchdog_due.is_empty() {
        return;
    }
    let due: Vec<i32> = world
        .teleport_watchdog_due
        .iter()
        .filter(|&(_, &at)| world.tick >= at)
        .map(|(&oid, _)| oid)
        .collect();
    for oid in due {
        world.teleport_watchdog_due.remove(&oid);
        if !world
            .objects
            .get_component::<Player>(&oid)
            .is_some_and(|p| p.teleporting)
        {
            continue;
        }
        // The player has logged out in the meantime.
        let Some(client_id) = helpers::client_for_player(world, oid) else {
            continue;
        };
        tracing::warn!(
            "TeleportWatchdog: forcing teleport completion for player {} (no Appearing within {} s).",
            oid,
            world.cfg.character.teleport_watchdog_timeout_ticks / 10
        );
        on_teleported(world, Some(client_id), oid);
    }
}
