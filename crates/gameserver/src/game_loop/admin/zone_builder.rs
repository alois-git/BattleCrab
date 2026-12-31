//! `//zone_build`: the game master clicks the corners of a new zone on the ground and saves
//! them as a file in `data/zones`. The server reads it at its next start.

use super::menu::show_admin_html_replace;
use crate::enums::AdminTeleportType;
use crate::game_loop::helpers::{nth_arg, player_name_or_empty, send_message, send_to_client};
use crate::game_loop::space::position::maybe_position;
use crate::model::Player;
use crate::network::server_packets::ex_server_primitive;
use crate::world::World;

const DRAWING: &str = "ZoneBuilder";
const GREEN: u32 = 0x00FF00;
const RED: u32 = 0xFF0000;

pub(super) fn zone_build(world: &mut World, client_id: u32, gm: i32, command: &str, args: &[&str]) {
    match command {
        "admin_zone_build_toggle" => {
            if let Some(player) = world.objects.get_component_mut::<Player>(&gm) {
                player.tele_mode = match player.tele_mode {
                    AdminTeleportType::ZoneBuild => AdminTeleportType::Normal,
                    _ => AdminTeleportType::ZoneBuild,
                };
            }
        }
        "admin_zone_build_clear" => clear(world, client_id, gm),
        "admin_zone_build_delete" => {
            let corners = world.zone_corners.entry(gm).or_default();
            if let Some(index) = nth_arg::<usize>(args, 0).filter(|i| *i < corners.len()) {
                corners.remove(index);
            }
            draw(world, client_id, gm);
        }
        "admin_zone_build_save" => save(world, client_id, gm),
        _ => {}
    }
    show_page(world, client_id, gm);
}

/// A click on the ground while the zone builder is on.
pub(crate) fn add_corner(world: &mut World, client_id: u32, gm: i32, corner: (i32, i32, i32)) {
    world.zone_corners.entry(gm).or_default().push(corner);
    draw(world, client_id, gm);
    show_page(world, client_id, gm);
}

/// Draws the zone, closed from the last corner to the first. A single corner is a short
/// upright line.
fn draw(world: &World, client_id: u32, gm: i32) {
    const MARK_HEIGHT: i32 = 50;
    let corners = world.zone_corners.get(&gm).map_or(&[][..], |c| c);
    let Some(&(x, y, z)) = corners.first() else {
        return erase(world, client_id, gm);
    };
    let mut lines = Vec::new();
    for (index, &(x, y, z)) in corners.iter().enumerate() {
        lines.push((RED, (x, y, z), (x, y, z + MARK_HEIGHT)));
        if corners.len() > 1 {
            lines.push((GREEN, (x, y, z), corners[(index + 1) % corners.len()]));
        }
    }
    let drawing = ex_server_primitive(DRAWING, x, y, z, &lines);
    send_to_client(world, client_id, drawing);
}

fn erase(world: &World, client_id: u32, gm: i32) {
    if let Some(p) = maybe_position(world, gm) {
        send_to_client(
            world,
            client_id,
            super::debug_draw::erase(DRAWING, p.x, p.y),
        );
    }
}

fn clear(world: &mut World, client_id: u32, gm: i32) {
    world.zone_corners.remove(&gm);
    erase(world, client_id, gm);
}

fn save(world: &mut World, client_id: u32, gm: i32) {
    const FEWEST_CORNERS: usize = 3;
    let corners = world.zone_corners.get(&gm).cloned().unwrap_or_default();
    if corners.len() < FEWEST_CORNERS {
        let text = format!("A zone needs at least {FEWEST_CORNERS} corners.");
        return send_message(world, client_id, &text);
    }
    let name = player_name_or_empty(world, gm);
    let now = commons::util::now_millis();
    let file = format!("data/zones/{name}-{now}.xml");
    let content = zone_file(&format!("{name}_Zone_{now}"), &corners);
    match std::fs::write(format!("{}{file}", world.data.root), content) {
        Ok(()) => {
            send_message(world, client_id, &format!("Zone saved at {file}"));
            clear(world, client_id, gm);
        }
        Err(e) => send_message(world, client_id, &format!("Failed to save zone: {e}")),
    }
}

fn zone_file(name: &str, corners: &[(i32, i32, i32)]) -> String {
    const HEIGHT_BELOW_AND_ABOVE: i32 = 1000;
    let lowest = corners.iter().map(|c| c.2).min().unwrap_or(0) - HEIGHT_BELOW_AND_ABOVE;
    let highest = corners.iter().map(|c| c.2).max().unwrap_or(0) + HEIGHT_BELOW_AND_ABOVE;
    let nodes: String = corners
        .iter()
        .map(|(x, y, _)| format!("\t\t<node X=\"{x}\" Y=\"{y}\" />\n"))
        .collect();
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<list enabled=\"true\">\n\
         \t<zone name=\"{name}\" type=\"ScriptZone\" shape=\"NPoly\" minZ=\"{lowest}\" \
         maxZ=\"{highest}\">\n{nodes}\t</zone>\n</list>\n"
    )
}

fn show_page(world: &World, client_id: u32, gm: i32) {
    let player = world.objects.get_component::<Player>(&gm);
    let is_building = player.is_some_and(|p| p.tele_mode == AdminTeleportType::ZoneBuild);
    let corners = world.zone_corners.get(&gm).map_or(&[][..], |c| c);
    let rows: String = corners
        .iter()
        .enumerate()
        .map(|(index, (x, y, z))| {
            format!(
                "<tr><td width=20>{index}</td><td width=170>{x} {y} {z}</td>\
                 <td width=70><button value=\"Delete\" action=\"bypass -h \
                 admin_zone_build_delete {index}\" width=65 height=21 \
                 back=\"L2UI_ch3.smallbutton2_over\" fore=\"L2UI_ch3.smallbutton2\"></td></tr>"
            )
        })
        .collect();
    let movement = if is_building {
        "Stop clicking"
    } else {
        "Start clicking"
    };
    let page = [
        ("movement", movement.to_string()),
        ("paths", format!("<table width=270>{rows}</table>")),
    ];
    show_admin_html_replace(world, client_id, "zone_builder.htm", &page);
}
