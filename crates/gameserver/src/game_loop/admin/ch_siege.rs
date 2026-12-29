//! CT_0 `AdminCHSiege`: the `//chsiege_*` commands behind the siegable-hall
//! page (`html/admin/siegablehall.htm`). Every command names the hall first;
//! the page comes back after each one that gets past the checks.

use crate::game_loop::combat::target;
use crate::game_loop::hall_siege;
use crate::game_loop::helpers::send_message;
use crate::game_loop::time::{
    MILLIS_PER_DAY, MILLIS_PER_HOUR, MILLIS_PER_MINUTE, utc_from_wall_clock, wall_clock,
};
use crate::model::Player;
use crate::world::World;

/// The `//chsiege_*` commands, lowercased as the dispatch sees them.
pub(super) fn admin_chsiege(
    world: &mut World,
    client_id: u32,
    gm: i32,
    command: &str,
    args: &[&str],
) {
    if world.cfg.general.alt_dev_no_quests {
        send_message(
            world,
            client_id,
            "AltDevNoQuests = true; Clan Hall Sieges are disabled!",
        );
        return;
    }
    let Some(&raw_id) = args.first() else {
        send_message(world, client_id, "You have to specify the hall id at least");
        return;
    };
    let Some(hall_id) = find_hall(world, client_id, raw_id) else {
        send_message(
            world,
            client_id,
            &format!("Could not find he desired siegable hall ({raw_id})"),
        );
        return;
    };
    if !world.hall_sieges[&hall_id].has_engine {
        send_message(
            world,
            client_id,
            "The given hall does not have any attached siege!",
        );
        return;
    }
    let in_siege = world.hall_sieges[&hall_id].is_in_siege();
    match command {
        "admin_chsiege_startsiege" => {
            if in_siege {
                send_message(
                    world,
                    client_id,
                    "The requested clan hall is alredy in siege!",
                );
            } else {
                hall_siege::force_start(world, hall_id);
            }
        }
        "admin_chsiege_endssiege" => {
            if in_siege {
                hall_siege::end_siege(world, hall_id);
            } else {
                send_message(world, client_id, "The requested clan hall is not in siege!");
            }
        }
        "admin_chsiege_setsiegedate" => set_siege_date(world, client_id, hall_id, args.get(1)),
        "admin_chsiege_addattacker" => {
            if in_siege {
                send_message(
                    world,
                    client_id,
                    "The clan hall is in siege, cannot add attackers now.",
                );
                return;
            }
            if let Some(clan_id) = pick_clan(world, client_id, gm, hall_id, args.get(1), false) {
                hall_siege::add_attacker(world, hall_id, clan_id);
            }
        }
        "admin_chsiege_removeattacker" => {
            if in_siege {
                send_message(
                    world,
                    client_id,
                    "The clan hall is in siege, cannot remove attackers now.",
                );
                return;
            }
            if let Some(clan_id) = pick_clan(world, client_id, gm, hall_id, args.get(1), true) {
                hall_siege::remove_attacker(world, hall_id, clan_id);
            }
        }
        "admin_chsiege_clearattackers" => {
            if in_siege {
                send_message(
                    world,
                    client_id,
                    "The requested hall is in siege right now, cannot clear attacker list!",
                );
            } else {
                hall_siege::clear_attackers(world, hall_id);
            }
        }
        "admin_chsiege_listattackers" => {
            hall_siege::send_siege_info(world, client_id, gm, hall_id);
        }
        "admin_chsiege_forwardsiege" => hall_siege::forward(world, hall_id),
        // `chsiege_siegablehall` only shows the page.
        _ => {}
    }
    send_hall_page(world, client_id, raw_id, hall_id);
}

/// `getHall`: the siegable hall of a numeric id.
fn find_hall(world: &World, client_id: u32, raw_id: &str) -> Option<i32> {
    let hall_id = parse_int(raw_id);
    if hall_id == 0 {
        send_message(world, client_id, "Wrong clan hall id, unparseable id!");
        return None;
    }
    if !world.hall_sieges.contains_key(&hall_id) {
        send_message(world, client_id, "Could not find the clan hall.");
        return None;
    }
    Some(hall_id)
}

/// CT_0 `parseInt`: 0 for anything that is not a number.
fn parse_int(raw: &str) -> i32 {
    raw.parse().unwrap_or(0)
}

/// The clan to add or remove: the one named, else the GM's target's.
/// `listed` is whether the clan must already be on the list.
fn pick_clan(
    world: &World,
    client_id: u32,
    gm: i32,
    hall_id: i32,
    name: Option<&&str>,
    listed: bool,
) -> Option<i32> {
    let is_attacker = |clan_id| world.hall_sieges[&hall_id].is_attacker(clan_id);
    let (clan_id, whose) = match name {
        Some(name) => {
            let Some(clan) = world
                .clans
                .values()
                .find(|c| c.name.eq_ignore_ascii_case(name))
            else {
                send_message(world, client_id, "The given clan does not exist!");
                return None;
            };
            (clan.id, "The given clan is")
        }
        None => {
            let Some(target) = target::current(world, gm) else {
                send_message(
                    world,
                    client_id,
                    "You must target a clan member of the attacker!",
                );
                return None;
            };
            let Some(player) = world.objects.get_component::<Player>(&target) else {
                send_message(world, client_id, "You must target a player with clan!");
                return None;
            };
            if player.clan_id == 0 {
                send_message(world, client_id, "Your target does not have any clan!");
                return None;
            }
            (player.clan_id, "Your target's clan is")
        }
    };
    if listed && !is_attacker(clan_id) {
        send_message(world, client_id, &format!("{whose} not participating!"));
        return None;
    }
    if !listed && is_attacker(clan_id) {
        send_message(world, client_id, &format!("{whose} alredy participating!"));
        return None;
    }
    Some(clan_id)
}

/// `setSiegeDate <DD-MM-YYYY;HH:MM>`, with CT_0's checks: its month is
/// counted from 0, so January is refused, March has 28 days and a
/// thirteenth month rolls into the next year; hour 0 is refused and hour 24
/// is midnight of the next day. The date is on the server's
/// wall clock.
fn set_siege_date(world: &mut World, client_id: u32, hall_id: i32, raw: Option<&&str>) {
    if !world.hall_sieges[&hall_id].is_registering() {
        send_message(
            world,
            client_id,
            "Cannot change siege date while hall is in siege",
        );
        return;
    }
    let Some(raw) = raw else {
        send_message(world, client_id, "The date format is incorrect. Try again.");
        return;
    };
    let parts: Vec<&str> = raw.split(';').collect();
    if parts.len() < 2 {
        send_message(
            world,
            client_id,
            "You have to specify this format DD-MM-YYYY;HH:MM",
        );
        return;
    }
    let day: Vec<&str> = parts[0].split('-').collect();
    let hour: Vec<&str> = parts[1].split(':').collect();
    if day.len() < 3 || hour.len() < 2 {
        send_message(world, client_id, "Incomplete day, hour or both!");
        return;
    }
    let d = parse_int(day[0]);
    let month = parse_int(day[1]) - 1;
    let year = parse_int(day[2]);
    let h = parse_int(hour[0]);
    let min = parse_int(hour[1]);
    let now = commons::util::now_millis();
    let this_year = commons::util::civil_from_millis(wall_clock(now)).0 as i32;
    if (month == 2 && d > 28) || d > 31 || d <= 0 || month <= 0 || month > 12 || year < this_year {
        send_message(world, client_id, "Wrong day/month/year gave!");
        return;
    }
    if h <= 0 || h > 24 || !(0..60).contains(&min) {
        send_message(world, client_id, "Wrong hour/minutes gave!");
        return;
    }
    let date = utc_from_wall_clock(lenient_date(year, month, d, h, min));
    if date <= now {
        send_message(world, client_id, "The given time is in the past!");
        return;
    }
    let text = format!(
        "{} siege: {}",
        hall_siege::hall_name(world, hall_id),
        hall_siege::flag_war::siege_date_text(date)
    );
    send_message(world, client_id, &text);
    hall_siege::set_next_siege(world, hall_id, date);
}

/// A lenient `Calendar.set`: a month past December or a day past the
/// month's end carries over. `month` counts from 0.
fn lenient_date(year: i32, month: i32, day: i32, hour: i32, minute: i32) -> i64 {
    let month_index = i64::from(year) * 12 + i64::from(month);
    let (year, month) = (month_index.div_euclid(12), month_index.rem_euclid(12) + 1);
    let first = crate::game_loop::olympiad::days_from_civil(year, month, 1);
    (first + i64::from(day) - 1) * MILLIS_PER_DAY
        + i64::from(hour) * MILLIS_PER_HOUR
        + i64::from(minute) * MILLIS_PER_MINUTE
}

/// `sendSiegableHallPage`.
fn send_hall_page(world: &World, client_id: u32, raw_id: &str, hall_id: i32) {
    let owner = world
        .clans
        .get(&hall_siege::owner_of(world, hall_id))
        .map_or_else(|| "No Owner".to_string(), |c| c.name.clone());
    super::menu::show_admin_html_replace(
        world,
        client_id,
        "siegablehall.htm",
        &[
            ("clanhallId", raw_id.to_string()),
            ("clanhallName", hall_siege::hall_name(world, hall_id)),
            ("clanhallOwner", owner),
        ],
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_date_rolls_over_like_a_lenient_calendar() {
        let day = |y, m, d| crate::game_loop::olympiad::days_from_civil(y, m, d) * MILLIS_PER_DAY;
        assert_eq!(
            lenient_date(2027, 4, 10, 20, 30),
            day(2027, 5, 10) + 20 * MILLIS_PER_HOUR + 30 * MILLIS_PER_MINUTE
        );
        // CT_0's thirteenth month is January of the next year.
        assert_eq!(
            lenient_date(2027, 12, 3, 1, 0),
            day(2028, 1, 3) + MILLIS_PER_HOUR
        );
        // February 30th is March 2nd, and hour 24 the next midnight.
        assert_eq!(lenient_date(2027, 1, 30, 24, 0), day(2027, 3, 3));
    }
}
