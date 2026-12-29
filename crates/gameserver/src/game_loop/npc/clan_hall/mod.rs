//! The NPCs of the clan halls: the auctioneer who sells the halls, the manager
//! inside and the doorman outside. All their pages are plain html files with
//! `npc_<object id>_<command>` links.

mod auctioneer;
mod doorman;
mod manager;

use super::npc_template;
use crate::data::htm_cache::read_htm_for_client;
use crate::game_loop::clans::hall_ownership::hall_by_npc_id;
use crate::game_loop::helpers::{send_action_failed, send_npc_html};
use crate::game_loop::time::{MILLIS_PER_DAY, MILLIS_PER_MINUTE, wall_clock};
use crate::world::World;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Auctioneer,
    Manager,
    Doorman,
}

fn kind_of(world: &World, npc: i32) -> Option<Kind> {
    match npc_template(world, npc)?.type_name.as_str() {
        "Auctioneer" => Some(Kind::Auctioneer),
        "ClanHallManager" => Some(Kind::Manager),
        "ClanHallDoorman" => Some(Kind::Doorman),
        _ => None,
    }
}

/// Who is talking to which NPC.
#[derive(Clone, Copy)]
struct Talk {
    client_id: u32,
    player: i32,
    npc: i32,
}

impl Talk {
    /// Reads a page of `data/html/`, fills in the values and shows it.
    fn show_page(self, world: &World, file: &str, values: &[(&str, String)]) {
        let html = self.read_page(world, file);
        let html = values
            .iter()
            .fold(html, |html, (name, value)| html.replace(name, value));
        self.show_html(world, &html);
    }

    fn read_page(self, world: &World, file: &str) -> String {
        let path = format!("{}data/html/{file}", world.data.root);
        read_htm_for_client(world, self.client_id, path)
            .unwrap_or_else(|| format!("<html><body>My Text is missing:<br>{file}</body></html>"))
    }

    fn show_html(self, world: &World, html: &str) {
        let html = html.replace("%objectId%", &self.npc.to_string());
        send_npc_html(world, self.client_id, self.npc, &html);
        send_action_failed(world, self.client_id);
    }

    /// The hall the manager or doorman belongs to.
    fn hall_id(self, world: &World) -> Option<i32> {
        hall_by_npc_id(world, npc_template(world, self.npc)?.id)
    }
}

/// Opens the first page. Returns `false` for the NPCs of other kinds.
pub(crate) fn show_chat_window(world: &World, client_id: u32, player: i32, npc: i32) -> bool {
    let talk = Talk {
        client_id,
        player,
        npc,
    };
    match kind_of(world, npc) {
        Some(Kind::Auctioneer) => auctioneer::show_first_page(world, talk),
        Some(Kind::Manager) => manager::show_first_page(world, talk),
        Some(Kind::Doorman) => doorman::show_first_page(world, talk),
        None => return false,
    }
    true
}

/// Runs a link of these pages. Returns `false` if somebody else has to answer it.
pub(crate) fn npc_bypass(
    world: &mut World,
    client_id: u32,
    player: i32,
    npc: i32,
    command: &str,
) -> bool {
    let talk = Talk {
        client_id,
        player,
        npc,
    };
    match kind_of(world, npc) {
        Some(Kind::Auctioneer) => auctioneer::run_command(world, talk, command),
        Some(Kind::Manager) => manager::run_command(world, talk, command),
        Some(Kind::Doorman) => doorman::run_command(world, talk, command),
        None => false,
    }
}

/// The furniture of the hall, for a player who comes in sight of its manager.
pub(crate) fn decoration_seen_with(world: &World, npc: i32) -> Option<Vec<u8>> {
    if kind_of(world, npc) != Some(Kind::Manager) {
        return None;
    }
    let hall_id = hall_by_npc_id(world, npc_template(world, npc)?.id)?;
    let packet = crate::game_loop::clans::hall_function::decoration_packet(world, hall_id);
    Some(packet)
}

fn is_besieged(world: &World, hall_id: i32) -> bool {
    let siege = world.hall_sieges.get(&hall_id);
    siege.is_some_and(|siege| siege.is_in_siege())
}

/// `31-12-2026 18:05`, on the server's wall clock.
fn date_and_time(utc_millis: i64) -> String {
    let wall_millis = wall_clock(utc_millis);
    let wall_day = wall_millis.div_euclid(MILLIS_PER_DAY);
    let (year, month, day) = commons::util::civil_from_days(wall_day);
    let minute_of_day = wall_millis.rem_euclid(MILLIS_PER_DAY) / MILLIS_PER_MINUTE;
    let (hour, minute) = (minute_of_day / 60, minute_of_day % 60);
    format!("{day:02}-{month:02}-{year} {hour:02}:{minute:02}")
}

/// `2026-12-31`, on the server's wall clock.
fn date(utc_millis: i64) -> String {
    let wall_day = wall_clock(utc_millis).div_euclid(MILLIS_PER_DAY);
    let (year, month, day) = commons::util::civil_from_days(wall_day);
    format!("{year}-{month:02}-{day:02}")
}
