//! `//grandboss`: lists the grand bosses, and `//grandboss <id>` shows the state, the
//! respawn time and the players in the lair of one. The pages of Antharas and Baium also
//! have buttons that give orders to their scripts.

use super::send_message;
use crate::game_loop::npc::bosses::common::AdminOrder;
use crate::scripts::antharas::{self, ANTHARAS, NEST_ZONE};
use crate::scripts::baium::{self, BAIUM, ROOF_ZONE};
use crate::world::World;

const VALAKAS: i32 = 29028;
const VALAKAS_ZONE: i32 = 70052;
const ZAKEN_ZONE: i32 = 70053;
const FRINTEZZA_ZONE: i32 = 70054;
const QUEENANT: i32 = 29001;
const ORFEN: i32 = 29014;
const CORE: i32 = 29006;
const ZAKEN: i32 = 29022;
const FRINTEZZA: i32 = 29045;

/// The bosses the panel knows.
const PANEL_BOSSES: [i32; 8] = [
    ANTHARAS, VALAKAS, BAIUM, QUEENANT, ORFEN, CORE, ZAKEN, FRINTEZZA,
];

/// `//grandboss`: the list of bosses, or the page of one with `<id>`.
pub(super) fn admin_grandboss(world: &mut World, client_id: u32, args: &[&str]) {
    match args.first() {
        None => super::menu::show_admin_html(world, client_id, "grandboss/grandboss.htm"),
        Some(id_str) => match id_str.parse::<i32>() {
            Ok(id) => manage_html(world, client_id, id),
            Err(_) => exec_exception_nfe(world, client_id, "admin_grandboss", args, id_str),
        },
    }
}

/// Shows the page of one boss.
fn manage_html(world: &mut World, client_id: u32, boss_id: i32) {
    if !PANEL_BOSSES.contains(&boss_id) {
        send_message(world, client_id, "Wrong ID!");
        return;
    }

    // -1 means that nothing is stored for this boss.
    let status = world
        .grand_bosses
        .get(&boss_id)
        .map(|b| b.status)
        .unwrap_or(-1);
    let respawn = world
        .grand_bosses
        .get(&boss_id)
        .map(|b| b.respawn_time)
        .unwrap_or(0);

    let html_patch = match boss_id {
        ANTHARAS => "grandboss/grandboss_antharas.htm",
        VALAKAS => "grandboss/grandboss_valakas.htm",
        BAIUM => "grandboss/grandboss_baium.htm",
        QUEENANT => "grandboss/grandboss_queenant.htm",
        ORFEN => "grandboss/grandboss_orfen.htm",
        CORE => "grandboss/grandboss_core.htm",
        ZAKEN => "grandboss/grandboss_zaken.htm",
        FRINTEZZA => "grandboss/grandboss_frintezza.htm",
        _ => unreachable!(),
    };

    // For these four 3 means dead, for the others 1.
    let (text, color, dead_status) = if [ANTHARAS, VALAKAS, BAIUM, FRINTEZZA].contains(&boss_id) {
        let (t, c) = match status {
            0 => ("Alive", "00FF00"),
            1 => ("Waiting", "FFFF00"),
            2 => ("In Fight", "FF9900"),
            3 => ("Dead", "FF0000"),
            _ => ("", "FFFFFF"),
        };
        (
            if t.is_empty() {
                format!("Unk {status}")
            } else {
                t.to_string()
            },
            c,
            3,
        )
    } else {
        let (t, c) = match status {
            0 => ("Alive", "00FF00"),
            1 => ("Dead", "FF0000"),
            _ => ("", "FFFFFF"),
        };
        (
            if t.is_empty() {
                format!("Unk {status}")
            } else {
                t.to_string()
            },
            c,
            1,
        )
    };

    let respawn_str = if status == dead_status {
        format_epoch_millis(respawn)
    } else {
        "Already respawned!".to_string()
    };

    let players_inside = match boss_zone_id(boss_id) {
        Some(zone_id) => players_in_zone(world, zone_id).to_string(),
        None => "Zone not found!".to_string(),
    };

    let replacements = [
        ("bossStatus", text),
        ("bossColor", color.to_string()),
        ("respawnTime", respawn_str),
        ("playersInside", players_inside),
    ];
    super::menu::show_admin_html_replace(world, client_id, html_patch, &replacements);
}

/// Queen Ant, Orfen and Core show no zone on the page.
fn boss_zone_id(boss_id: i32) -> Option<i32> {
    match boss_id {
        ANTHARAS => Some(NEST_ZONE),
        BAIUM => Some(ROOF_ZONE),
        VALAKAS => Some(VALAKAS_ZONE),
        ZAKEN => Some(ZAKEN_ZONE),
        FRINTEZZA => Some(FRINTEZZA_ZONE),
        _ => None,
    }
}

/// How many players are in the zone.
fn players_in_zone(world: &World, zone_id: i32) -> usize {
    let Some(zone) = world.data.zone_data.zones.iter().find(|z| z.id == zone_id) else {
        return 0;
    };
    world
        .in_game_player_oids()
        .filter(|oid| {
            world
                .objects
                .get_component::<crate::model::components::space::Position>(oid)
                .is_some_and(|p| {
                    p.z >= zone.territory.min_z
                        && p.z <= zone.territory.max_z
                        && zone.territory.contains_2d(p.x, p.y)
                })
        })
        .count()
}

/// `//grandboss_skip|respawn|minions|abort <id>`, the buttons of a boss page.
pub(super) fn admin_grandboss_action(
    world: &mut World,
    client_id: u32,
    command: &str,
    args: &[&str],
) {
    let usage_name = command.strip_prefix("admin_").unwrap_or(command);
    let Some(id_str) = args.first() else {
        send_message(world, client_id, &format!("Usage: //{usage_name} Id"));
        return;
    };
    let Ok(id) = id_str.parse::<i32>() else {
        exec_exception_nfe(world, client_id, command, args, id_str);
        return;
    };
    let order = match command {
        "admin_grandboss_skip" => AdminOrder::SkipWaiting,
        "admin_grandboss_respawn" => AdminOrder::Respawn,
        "admin_grandboss_minions" => AdminOrder::DespawnMinions,
        _ => AdminOrder::AbortFight,
    };
    let answer = match (id, order) {
        (ANTHARAS, _) => Some(antharas::obey_admin(world, order)),
        (BAIUM, AdminOrder::Respawn | AdminOrder::DespawnMinions | AdminOrder::AbortFight) => {
            baium::obey_admin(world, order)
        }
        _ => {
            send_message(world, client_id, "Wrong ID!");
            return;
        }
    };
    if let Some(answer) = answer {
        send_message(world, client_id, answer);
    }
    if !matches!(order, AdminOrder::DespawnMinions) {
        manage_html(world, client_id, id);
    }
}

/// The answer to a text where a number is expected.
fn exec_exception_nfe(world: &World, client_id: u32, command: &str, args: &[&str], bad: &str) {
    let full = format!("{command} {}", args.join(" "));
    send_message(
        world,
        client_id,
        &format!(
            "Exception during execution of  '{full}': java.lang.NumberFormatException: For input string: \"{bad}\""
        ),
    );
}

/// `yyyy-MM-dd HH:mm:ss` on the server's clock.
fn format_epoch_millis(ms: i64) -> String {
    let (y, m, d, hh, mm, ss) =
        commons::util::civil_from_millis(crate::game_loop::time::wall_clock(ms));
    format!("{y:04}-{m:02}-{d:02} {hh:02}:{mm:02}:{ss:02}")
}
