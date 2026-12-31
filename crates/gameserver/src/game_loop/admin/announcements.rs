//! Announcements that a game master writes down (`data/Announcements.xml`). The normal ones
//! are shown to every player who enters the world, the automatic ones come again and again.

use super::menu::show_admin_html_replace;
use crate::data::announcements::{self, Announcement};
use crate::enums::ChatType;
use crate::game_loop::helpers::{nth_arg, send_message, send_to_client};
use crate::network::server_packets::creature_say;
use crate::scheduler::{ScheduledTask, ms_to_ticks};
use crate::world::World;

const MILLIS_PER_SECOND: i64 = 1000;

fn packet(announcement: &Announcement) -> Vec<u8> {
    let chat = match announcement.is_critical {
        true => ChatType::CriticalAnnouncement,
        false => ChatType::Announcement,
    };
    creature_say(0, chat, "", &announcement.message)
}

/// Reads the file and starts the automatic announcements from the beginning.
pub(crate) fn load(world: &mut World) {
    world.announcements.list = announcements::load(&world.data.root);
    restart_automatic(world);
}

fn restart_automatic(world: &mut World) {
    // Timers from before are ignored.
    world.announcements.generation = world.announcements.generation.wrapping_add(1);
    for index in 0..world.announcements.list.len() {
        let announcement = &world.announcements.list[index];
        if let Some(repeat) = &announcement.repeat {
            let (delay, left) = (repeat.initial_delay_seconds, repeat.times);
            schedule(world, index, delay, left);
        }
    }
}

fn schedule(world: &mut World, index: usize, delay_seconds: i64, times_left: u32) {
    let task = ScheduledTask::RepeatAnnouncement {
        index,
        times_left,
        generation: world.announcements.generation,
    };
    let due = world.tick + ms_to_ticks(delay_seconds * MILLIS_PER_SECOND);
    world.scheduler.schedule(due, task);
}

/// Shows an automatic announcement and plans the next time. With `times_left` 0 it goes on
/// forever.
pub(crate) fn repeat(world: &mut World, index: usize, times_left: u32, generation: u32) {
    if world.announcements.generation != generation {
        return;
    }
    let Some(announcement) = world.announcements.list.get(index) else {
        return;
    };
    let Some(delay) = announcement.repeat.as_ref().map(|r| r.delay_seconds) else {
        return;
    };
    world.broadcast_to_all_online(&packet(announcement));
    if times_left != 1 {
        schedule(world, index, delay, times_left.saturating_sub(1));
    }
}

pub(crate) fn on_enter_world(world: &World, client_id: u32) {
    let shown = world.announcements.list.iter();
    for announcement in shown.filter(|a| a.repeat.is_none()) {
        send_to_client(world, client_id, packet(announcement));
    }
}

/// `//list_announcements`, `//list_critannouncements` and `//list_autoannouncements`.
pub(super) fn show_page(world: &World, client_id: u32, command: &str) {
    let (file, token) = match command {
        "admin_list_critannouncements" => ("critannounce.htm", "critannounces"),
        "admin_list_autoannouncements" => ("announces/autoannounce.htm", "announces"),
        _ => ("announces/announce.htm", "announces"),
    };
    let rows: String = world
        .announcements
        .list
        .iter()
        .enumerate()
        .map(|(index, announcement)| {
            let kind = match (announcement.is_critical, &announcement.repeat) {
                (false, None) => "at login".to_string(),
                (true, None) => "critical, at login".to_string(),
                (critical, Some(repeat)) => format!(
                    "{}every {} s",
                    if critical { "critical, " } else { "" },
                    repeat.delay_seconds
                ),
            };
            format!(
                "<table width=260><tr><td width=190>{} <font color=\"LEVEL\">({kind})</font></td>\
                 <td width=65><button value=\"Delete\" action=\"bypass -h \
                 admin_del_announcement {index}\" width=65 height=21 \
                 back=\"L2UI_ch3.smallbutton2_over\" fore=\"L2UI_ch3.smallbutton2\"></td></tr>\
                 </table>",
                announcement.message
            )
        })
        .collect();
    show_admin_html_replace(world, client_id, file, &[(token, rows)]);
}

/// `//add_announcement <text>`, `//add_critannouncement <text>` and
/// `//add_autoann <first delay> <delay> <times> <critical> <text>`, delays in seconds.
pub(super) fn add(world: &mut World, client_id: u32, command: &str, args: &[&str]) {
    const SHORTEST_DELAY_SECONDS: i64 = 10;
    let (is_critical, repeat, words, page) = match command {
        "admin_add_autoann" => {
            let (Some(first), Some(delay), Some(times), Some(critical)) = (
                nth_arg::<i64>(args, 0),
                nth_arg::<i64>(args, 1),
                nth_arg::<i32>(args, 2),
                nth_arg::<bool>(args, 3),
            ) else {
                let usage =
                    "Usage: //add_autoann <first delay> <delay> <times> <true|false> <text>";
                return send_message(world, client_id, usage);
            };
            if first < 0 || delay < SHORTEST_DELAY_SECONDS {
                let text = format!("The delay must be at least {SHORTEST_DELAY_SECONDS} seconds.");
                return send_message(world, client_id, &text);
            }
            let repeat = announcements::Repeat {
                initial_delay_seconds: first,
                delay_seconds: delay,
                // The page offers -1 for "forever".
                times: times.max(0) as u32,
            };
            let page = "admin_list_autoannouncements";
            (critical, Some(repeat), &args[4..], page)
        }
        "admin_add_critannouncement" => (true, None, args, "admin_list_critannouncements"),
        _ => (false, None, args, "admin_list_announcements"),
    };
    let message = words.join(" ");
    if message.is_empty() {
        return send_message(world, client_id, "The announcement has no text.");
    }
    world.announcements.list.push(Announcement {
        message,
        is_critical,
        repeat,
    });
    save_and_show(world, client_id, page);
}

/// `//del_announcement <number>`
pub(super) fn delete(world: &mut World, client_id: u32, args: &[&str]) {
    let number = nth_arg::<usize>(args, 0);
    let Some(index) = number.filter(|n| *n < world.announcements.list.len()) else {
        return send_message(world, client_id, "There is no such announcement.");
    };
    let removed = world.announcements.list.remove(index);
    let page = match (removed.repeat, removed.is_critical) {
        (Some(_), _) => "admin_list_autoannouncements",
        (None, true) => "admin_list_critannouncements",
        (None, false) => "admin_list_announcements",
    };
    save_and_show(world, client_id, page);
}

fn save_and_show(world: &mut World, client_id: u32, page: &str) {
    if let Err(e) = announcements::save(&world.data.root, &world.announcements.list) {
        send_message(world, client_id, &format!("Could not save the file: {e}"));
    }
    restart_automatic(world);
    show_page(world, client_id, page);
}

/// `//announce_announcements`: shows the announcements of the login to everybody now.
pub(super) fn announce_all(world: &World, client_id: u32) {
    let shown = world.announcements.list.iter();
    for announcement in shown.filter(|a| a.repeat.is_none()) {
        world.broadcast_to_all_online(&packet(announcement));
    }
    show_page(world, client_id, "admin_list_announcements");
}

/// `//reload_autoann`
pub(super) fn reload(world: &mut World, client_id: u32) {
    load(world);
    send_message(world, client_id, "Announcements reloaded.");
    show_page(world, client_id, "admin_list_autoannouncements");
}
