//! The pages of castles and clan halls (`//siege`) and the commands of their buttons.

use super::guard::{self, Guard, OrReject};
use super::menu::show_admin_html_replace;
use crate::data::castle_garrisons;
use crate::game_loop::combat::{death, target};
use crate::game_loop::helpers::{nth_arg, send_message};
use crate::game_loop::npc::doors;
use crate::game_loop::olympiad::days_from_civil;
use crate::game_loop::space::position::maybe_position;
use crate::game_loop::time::format_datetime;
use crate::game_loop::time::{
    MILLIS_PER_DAY, MILLIS_PER_HOUR, MILLIS_PER_MINUTE, utc_from_wall_clock, wall_clock,
};
use crate::game_loop::{clans, hall_siege, siege};
use crate::model::clan_hall::ClanHall;
use crate::model::siege::SiegeSpawn;
use crate::network::server_packets::sm_ids;
use crate::world::World;

/// The commands of the castle page. The first argument is the name of the castle. Without
/// it the list of all castles and clan halls appears.
pub(super) fn admin_castle(
    world: &mut World,
    client_id: u32,
    gm: i32,
    command: &str,
    args: &[&str],
) {
    let castle = args.first().and_then(|name| {
        let mut castles = world.castles.iter();
        castles.find(|c| c.name.eq_ignore_ascii_case(name))
    });
    let Some((castle_id, name)) = castle.map(|c| (c.id, c.name.clone())) else {
        if let Some(name) = args.first() {
            send_message(world, client_id, &format!("Castle {name} does not exist."));
        }
        return show_residence_list(world, client_id);
    };
    let is_in_siege = world.sieges.get(&castle_id).is_some_and(|s| s.in_progress);
    let result = match command {
        "admin_add_attacker" => register_target(world, client_id, gm, castle_id, true),
        "admin_add_defender" => register_target(world, client_id, gm, castle_id, false),
        "admin_add_guard" => add_guard(world, client_id, gm, castle_id, args),
        "admin_list_siege_clans" => {
            siege::list_register_clan(world, client_id, gm, castle_id);
            Ok(())
        }
        "admin_clear_siege_list" => (!is_in_siege)
            .then(|| siege::clear_siege_rosters(world, castle_id))
            .or_msg("The siege is running, the list cannot be cleared now.")
            .map(|()| send_message(world, client_id, &format!("{name}: siege list cleared."))),
        "admin_move_defenders" => {
            let count = siege::approve_all_defenders(world, castle_id);
            let text = format!("{name}: {count} waiting clan(s) moved to the defenders.");
            send_message(world, client_id, &text);
            Ok(())
        }
        "admin_restore_doors" => {
            siege::restore_castle_doors(world, castle_id);
            send_message(world, client_id, &format!("{name}: doors restored."));
            Ok(())
        }
        "admin_startsiege" => (!is_in_siege)
            .then(|| siege::start_siege(world, castle_id))
            .or_msg("The siege is already running."),
        "admin_endsiege" => is_in_siege
            .then(|| siege::end_siege(world, castle_id))
            .or_msg("There is no siege."),
        "admin_setsiegetime" => set_siege_time(world, client_id, castle_id, args),
        "admin_setcastle" => give_castle_to_target(world, client_id, gm, castle_id),
        "admin_removecastle" => siege::owner_clan_id_opt(world, castle_id)
            .map(|_| siege::leave_castle_without_owner(world, castle_id))
            .or_msg("This castle does not have an owner.")
            .map(|()| send_message(world, client_id, &format!("{name} has no owner now."))),
        // `//siege` only shows the page.
        _ => {
            let page = [("castleName", name)];
            show_admin_html_replace(world, client_id, "castle.htm", &page);
            Ok(())
        }
    };
    guard::finish(world, client_id, result);
}

fn clan_of_target(world: &World, gm: i32) -> Guard<i32> {
    target::current_player(world, gm)
        .and_then(|player| clans::clan_of(world, player))
        .or_sm(sm_ids::INVALID_TARGET)
}

fn register_target(
    world: &mut World,
    client_id: u32,
    gm: i32,
    castle_id: i32,
    attacker: bool,
) -> Guard<()> {
    let clan_id = clan_of_target(world, gm)?;
    let outcome = siege::register_by_game_master(world, castle_id, clan_id, attacker);
    siege::send_register_outcome(world, client_id, castle_id, outcome);
    if outcome == siege::RegisterOutcome::Approved {
        let clan = clans::clan_name_or_empty(world, clan_id);
        let side = if attacker { "attack" } else { "defend" };
        let text = format!("The clan {clan} is registered to {side}.");
        send_message(world, client_id, &text);
    }
    Ok(())
}

/// The guard stands where the game master stands, from the next siege on, as long as the
/// castle has no owner.
fn add_guard(
    world: &mut World,
    client_id: u32,
    gm: i32,
    castle_id: i32,
    args: &[&str],
) -> Guard<()> {
    let npc_id = nth_arg::<i32>(args, 1).or_msg("Usage: //add_guard castle npcId")?;
    crate::scripts::is_siege_guard(npc_id)
        .then_some(())
        .or_msg(format!("The NPC {npc_id} is not a siege guard."))?;
    let position = maybe_position(world, gm).or_silent()?;
    let (x, y, z) = (position.x, position.y, position.z);
    (world.data.zone_data.siege_castle_at(x, y, z) == Some(castle_id))
        .then_some(())
        .or_msg("You do not stand on the battlefield of this castle.")?;
    let guard = SiegeSpawn {
        npc_id,
        x,
        y,
        z,
        heading: position.heading,
    };
    castle_garrisons::save_guard(&world.data.root, castle_id, &guard)
        .ok()
        .or_msg("The guard could not be saved.")?;
    let garrison = world.data.garrisons.entry(castle_id).or_default();
    garrison.without_owner.push(guard);
    send_message(
        world,
        client_id,
        "The guard will stand here in the next siege, if the castle has no owner.",
    );
    Ok(())
}

fn give_castle_to_target(world: &mut World, client_id: u32, gm: i32, castle_id: i32) -> Guard<()> {
    let clan_id = clan_of_target(world, gm)?;
    let clan = clans::clan_name_or_empty(world, clan_id);
    let has_castle = world.clans.get(&clan_id).is_some_and(|c| c.castle_id != 0);
    (!has_castle)
        .then_some(())
        .or_msg(format!("The clan {clan} already owns a castle."))?;
    siege::give_castle(world, castle_id, clan_id);
    let text = format!("The clan {clan} owns the castle now.");
    send_message(world, client_id, &text);
    Ok(())
}

/// `//setsiegetime castle [month|day|hour|min value]` changes one part of the date and
/// shows it. The month is moved by the value, the others are set to it.
fn set_siege_time(world: &mut World, client_id: u32, castle_id: i32, args: &[&str]) -> Guard<()> {
    if args.len() > 1 {
        let (part, value) = args
            .get(1)
            .zip(nth_arg::<i64>(args, 2))
            .or_msg("Usage: //setsiegetime castle <month|day|hour|min> value")?;
        let is_in_siege = world.sieges.get(&castle_id).is_some_and(|s| s.in_progress);
        (!is_in_siege)
            .then_some(())
            .or_msg("The siege is running, its date cannot be changed now.")?;
        let now = commons::util::now_millis();
        let current = match siege::siege_start_millis(world, castle_id) {
            0 => now,
            date => date,
        };
        let date = change_date(wall_clock(current), part, value)
            .map(utc_from_wall_clock)
            .or_msg(format!("{value} is not a valid value for {part}."))?;
        (date > now)
            .then_some(())
            .or_msg("The given time is in the past!")?;
        siege::change_siege_date_silently(world, castle_id, date);
    }
    let castle = world.castle(castle_id).or_silent()?;
    let page = [
        ("castleName", castle.name.clone()),
        ("time", format_datetime(castle.siege_date)),
    ];
    show_admin_html_replace(world, client_id, "castlesiegetime.htm", &page);
    Ok(())
}

/// A day that the new month does not have becomes its last day.
fn change_date(wall_millis: i64, part: &str, value: i64) -> Option<i64> {
    let (mut year, mut month, mut day, mut hour, mut minute, _) =
        commons::util::civil_from_millis(wall_millis);
    match part {
        "month" if (-12..=12).contains(&value) => {
            let months = year * 12 + month - 1 + value;
            (year, month) = (months.div_euclid(12), months.rem_euclid(12) + 1);
            day = day.min(days_in_month(year, month));
        }
        "day" if (1..=days_in_month(year, month)).contains(&value) => day = value,
        "hour" if (0..24).contains(&value) => hour = value,
        "min" if (0..60).contains(&value) => minute = value,
        _ => return None,
    }
    Some(
        days_from_civil(year, month, day) * MILLIS_PER_DAY
            + hour * MILLIS_PER_HOUR
            + minute * MILLIS_PER_MINUTE,
    )
}

fn days_in_month(year: i64, month: i64) -> i64 {
    let (next_year, next_month) = if month == 12 {
        (year + 1, 1)
    } else {
        (year, month + 1)
    };
    days_from_civil(next_year, next_month, 1) - days_from_civil(year, month, 1)
}

fn show_residence_list(world: &World, client_id: u32) {
    let castles = world.castles.iter();
    let castles = castles.map(|c| link(90, &format!("siege {}", c.name), &c.name));

    let mut halls: Vec<&ClanHall> = world.clan_halls.values().collect();
    halls.sort_by_key(|hall| hall.id);
    let (auctionable, siegable): (Vec<_>, Vec<_>) =
        halls.into_iter().partition(|hall| hall.is_auctionable());
    let (free, owned): (Vec<_>, Vec<_>) =
        auctionable.into_iter().partition(|hall| hall.owner_id == 0);
    let siegable = siegable.into_iter().map(|hall| {
        let command = format!("chsiege_siegablehall {}", hall.id);
        link(134, &command, &hall.name)
    });
    let hall_links = |halls: Vec<&ClanHall>| {
        let links = halls.into_iter();
        let links = links.map(|hall| link(134, &format!("clanhall {}", hall.id), &hall.name));
        in_rows_of(2, links)
    };
    let page = [
        ("castles", in_rows_of(3, castles)),
        ("siegableHalls", in_rows_of(2, siegable)),
        ("clanhalls", hall_links(owned)),
        ("freeclanhalls", hall_links(free)),
    ];
    show_admin_html_replace(world, client_id, "castles.htm", &page);
}

fn link(width: i32, command: &str, text: &str) -> String {
    format!("<td fixwidth={width}><a action=\"bypass admin_{command}\">{text}</a></td>")
}

fn in_rows_of(columns: usize, cells: impl Iterator<Item = String>) -> String {
    let cells: Vec<String> = cells.collect();
    let rows: Vec<String> = cells.chunks(columns).map(|row| row.concat()).collect();
    rows.join("</tr><tr>")
}

/// The commands of the clan hall page. The first argument is the id of the hall.
pub(super) fn admin_clan_hall(
    world: &mut World,
    client_id: u32,
    gm: i32,
    command: &str,
    args: &[&str],
) {
    if args.is_empty() {
        return show_residence_list(world, client_id);
    }
    let result = clan_hall_action(world, client_id, gm, command, args);
    guard::finish(world, client_id, result);
}

fn clan_hall_action(
    world: &mut World,
    client_id: u32,
    gm: i32,
    command: &str,
    args: &[&str],
) -> Guard<()> {
    let hall_id = nth_arg::<i32>(args, 0).or_msg("Usage: //clanhall <clanHallId>")?;
    let hall = world
        .clan_halls
        .get(&hall_id)
        .or_msg(format!("Clan hall {hall_id} does not exist."))?;
    let (owner_id, restart) = (hall.owner_id, hall.owner_restart);
    match command {
        "admin_clanhallset" => {
            let clan_id = clan_of_target(world, gm)?;
            (owner_id == 0)
                .then_some(())
                .or_msg("This Clan Hall is not free!")?;
            (!clans::hall_ownership::owns_a_hall(world, clan_id))
                .then_some(())
                .or_msg("This clan already has a Clan Hall!")?;
            clans::hall_ownership::give_hall(world, hall_id, clan_id);
        }
        "admin_clanhalldel" => {
            (owner_id != 0)
                .then_some(())
                .or_msg("This Clan Hall is already free!")?;
            clans::hall_ownership::free_hall(world, hall_id);
        }
        "admin_clanhallopendoors" | "admin_clanhallclosedoors" => {
            let open = command == "admin_clanhallopendoors";
            for door in hall_siege::hall_door_oids(world, hall_id) {
                if open {
                    doors::open_door(world, door);
                } else {
                    doors::close_door(world, door);
                }
            }
            return Ok(());
        }
        "admin_clanhallteleportself" => {
            let (x, y, z) = restart;
            death::teleport_player(world, gm, x, y, z);
            return Ok(());
        }
        // `//clanhall` only shows the page.
        _ => {}
    }
    show_clan_hall(world, client_id, hall_id);
    Ok(())
}

fn show_clan_hall(world: &World, client_id: u32, hall_id: i32) {
    let Some(hall) = world.clan_halls.get(&hall_id) else {
        return;
    };
    let (file, no_owner) = if hall.is_auctionable() {
        ("clanhall.htm", "None")
    } else {
        ("siegablehall.htm", "No Owner")
    };
    let owner = world.clans.get(&hall.owner_id);
    let owner = owner.map_or_else(|| no_owner.to_string(), |clan| clan.name.clone());
    let page = [
        ("clanhallName", hall.name.clone()),
        ("clanhallId", hall_id.to_string()),
        ("clanhallOwner", owner),
    ];
    show_admin_html_replace(world, client_id, file, &page);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_part_of_a_date_changes() {
        let at = |year, month, day| days_from_civil(year, month, day) * MILLIS_PER_DAY;
        let eight_pm = 20 * MILLIS_PER_HOUR;
        let start = at(2026, 12, 31) + eight_pm;
        assert_eq!(
            change_date(start, "month", 2),
            Some(at(2027, 2, 28) + eight_pm)
        );
        assert_eq!(
            change_date(start, "month", -1),
            Some(at(2026, 11, 30) + eight_pm)
        );
        assert_eq!(
            change_date(start, "day", 5),
            Some(at(2026, 12, 5) + eight_pm)
        );
        assert_eq!(change_date(start, "hour", 0), Some(at(2026, 12, 31)));
        let quarter_past = eight_pm + 15 * MILLIS_PER_MINUTE;
        assert_eq!(
            change_date(start, "min", 15),
            Some(at(2026, 12, 31) + quarter_past)
        );
        assert_eq!(change_date(start, "day", 0), None);
        assert_eq!(change_date(start, "hour", 24), None);
        assert_eq!(change_date(start, "year", 1), None);
    }
}
